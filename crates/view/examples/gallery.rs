//! ถ่ายรูปโมเดลเรียงเป็นตารางโดยไม่ต้องเปิดเกม: gallery <ไฟล์ rgba> <คำในชื่อ> [ช่องละกี่พิกเซล] [เอียง] [หมุน]
use glam::{Mat3, Vec3};
use gw_view::models::Kit;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let size: usize = args.get(3).and_then(|a| a.parse().ok()).unwrap_or(256);
    let tilt: f32 = args.get(4).and_then(|a| a.parse().ok()).unwrap_or(0.45);
    let turn: f32 = args.get(5).and_then(|a| a.parse().ok()).unwrap_or(0.6);
    let kit = Kit::load();
    let words: Vec<&str> = args[2].split(',').collect();
    let picks: Vec<usize> = (0..kit.meshes.len()).filter(|&i| words.iter().any(|w| kit.names[i].contains(w))).collect();
    let cols = 6usize.min(picks.len().max(1));
    let rows = picks.len().div_ceil(cols);
    let (w, h) = (cols * size, rows * size);
    let mut out = vec![0u8; w * h * 4];
    let mut depth = vec![f32::MIN; w * h];
    for (k, p) in out.chunks_mut(4).enumerate() {
        let sky = 150 + (k / w % size * 60 / size) as u8;
        p.copy_from_slice(&[sky - 30, sky, sky + 20, 255]);
    }
    let view = Mat3::from_rotation_x(tilt) * Mat3::from_rotation_y(turn);
    let sun = Vec3::new(0.55, 0.75, 0.5).normalize();
    for (k, &i) in picks.iter().enumerate() {
        let m = &kit.meshes[i];
        println!("{k}: {} จุด {} สามเหลี่ยม {} หยาบ {}", kit.names[i], m.verts.len(), m.index.len() / 3, m.coarse / 3);
        let pts: Vec<Vec3> = m.verts.iter().map(|v| view * Vec3::from(v.pos)).collect();
        let (lo, hi) = pts.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
        let zoom = size as f32 * 0.92 / (hi - lo).truncate().max_element();
        let mid = (lo + hi) / 2.0;
        let (ox, oy) = ((k % cols * size + size / 2) as f32, (k / cols * size + size / 2) as f32);
        let screen: Vec<Vec3> =
            pts.iter().map(|p| Vec3::new(ox + (p.x - mid.x) * zoom, oy - (p.y - mid.y) * zoom, p.z)).collect();
        for t in m.index[m.rough..].chunks(3) {
            let (a, b, c) = (screen[t[0] as usize], screen[t[1] as usize], screen[t[2] as usize]);
            let area = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
            if area >= -1e-6 {
                continue;
            }
            let vs = [0, 1, 2].map(|j| &m.verts[t[j] as usize]);
            let (x0, x1) =
                (a.x.min(b.x).min(c.x).max(0.0) as usize, a.x.max(b.x).max(c.x).min(w as f32 - 1.0) as usize);
            let (y0, y1) =
                (a.y.min(b.y).min(c.y).max(0.0) as usize, a.y.max(b.y).max(c.y).min(h as f32 - 1.0) as usize);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let p = Vec3::new(x as f32 + 0.5, y as f32 + 0.5, 0.0);
                    let e = |a: Vec3, b: Vec3| (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
                    let f = [e(b, c) / area, e(c, a) / area, e(a, b) / area];
                    if f.iter().any(|v| *v < 0.0) {
                        continue;
                    }
                    let z = a.z * f[0] + b.z * f[1] + c.z * f[2];
                    let mix = |g: &dyn Fn(usize) -> f32| (0..3).map(|j| g(j) * f[j]).sum::<f32>();
                    if vs[0].misc[0] == 14 {
                        let (u, v) = (
                            mix(&|j| vs[j].misc[2] as f32 / 255.0) - 0.5,
                            mix(&|j| vs[j].misc[3] as f32 / 255.0) - 0.5,
                        );
                        if u.abs() * 2.2 + (v * v) * 3.6 > 0.9 {
                            continue;
                        }
                    }
                    let at = y * w + x;
                    if z <= depth[at] {
                        continue;
                    }
                    depth[at] = z;
                    let n = Vec3::from([0, 1, 2].map(|a| mix(&|j| vs[j].normal[a] as f32))).normalize_or_zero();
                    let ao = mix(&|j| vs[j].misc[1] as f32 / 255.0);
                    let light = 0.42 * ao * (0.7 + n.y * 0.3) + 0.75 * n.dot(sun).max(0.0) * (0.5 + 0.5 * ao);
                    let light = if vs[0].misc[0] == 11 { 1.0 } else { light };
                    for a in 0..3 {
                        let c = mix(&|j| vs[j].color[a] as f32);
                        let dye = match vs[0].color[3] {
                            255 => [0.22, 0.6, 0.72][a],
                            200 => [0.92, 0.68, 0.5][a],
                            150 => [0.85, 0.4, 0.25][a],
                            100 => [0.35, 0.33, 0.45][a],
                            _ => 1.0,
                        };
                        out[at * 4 + a] = (c * dye * light).min(255.0) as u8;
                    }
                }
            }
        }
    }
    std::fs::write(&args[1], &out).unwrap();
    let total: (usize, usize) = kit.meshes.iter().fold((0, 0), |s, m| (s.0 + m.verts.len(), s.1 + m.index.len() / 3));
    println!("ภาพ {w} {h} ทั้งคลัง {} ชิ้น {} จุด {} สามเหลี่ยม", kit.meshes.len(), total.0, total.1);
}
