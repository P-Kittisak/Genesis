//! อบเงาซอกมุมของโมเดลทุกชิ้นลง src/models/ao.bin รันใหม่ทุกครั้งที่แก้โมเดล
use glam::{Quat, Vec3};
use gw_view::mesh::{Mesh, Rig};
use gw_view::models::Kit;
use std::sync::atomic::{AtomicUsize, Ordering};

const RAYS: usize = 48;
/// เกินระยะนี้ไม่นับว่าบัง
const REACH: f32 = 2.6;

struct Tri {
    a: Vec3,
    ab: Vec3,
    ac: Vec3,
    dense: f32,
}

struct Node {
    lo: Vec3,
    hi: Vec3,
    /// ใบ: ช่วงสามเหลี่ยม กิ่ง: ลูกซ้ายอยู่ถัดไป ลูกขวาอยู่ที่ `right`
    from: usize,
    count: usize,
    right: usize,
}

fn grow(tris: &mut [Tri], from: usize, nodes: &mut Vec<Node>) -> usize {
    let corners = |t: &Tri| [t.a, t.a + t.ab, t.a + t.ac];
    let (lo, hi) = tris.iter().flat_map(corners).fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(p), h.max(p)));
    let me = nodes.len();
    nodes.push(Node { lo, hi, from, count: tris.len(), right: 0 });
    if tris.len() > 4 {
        let axis = (hi - lo).max_position();
        tris.sort_by(|a, b| (a.a + (a.ab + a.ac) / 3.0)[axis].total_cmp(&(b.a + (b.ab + b.ac) / 3.0)[axis]));
        let half = tris.len() / 2;
        let (l, r) = tris.split_at_mut(half);
        grow(l, from, nodes);
        let right = grow(r, from + half, nodes);
        (nodes[me].count, nodes[me].right) = (0, right);
    }
    me
}

/// ระยะถึงสิ่งกีดขวางใกล้สุด และความทึบของมัน
fn cast(tris: &[Tri], nodes: &[Node], p: Vec3, d: Vec3) -> (f32, f32) {
    let inv = d.recip();
    let mut best = (REACH, 0.0);
    let mut stack = vec![0usize];
    while let Some(k) = stack.pop() {
        let n = &nodes[k];
        let (a, b) = ((n.lo - p) * inv, (n.hi - p) * inv);
        let (near, far) = (a.min(b).max_element().max(0.0), a.max(b).min_element());
        if near > far || near > best.0 {
            continue;
        }
        if n.count == 0 {
            stack.extend([k + 1, n.right]);
            continue;
        }
        for t in &tris[n.from..n.from + n.count] {
            let q = d.cross(t.ac);
            let det = t.ab.dot(q);
            if det.abs() < 1e-9 {
                continue;
            }
            let s = p - t.a;
            let u = s.dot(q) / det;
            let r = s.cross(t.ab);
            let v = d.dot(r) / det;
            let far = t.ac.dot(r) / det;
            if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && far > 1e-4 && far < best.0 {
                best = (far, t.dense);
            }
        }
    }
    best
}

fn shadow(m: &Mesh) -> Vec<u8> {
    let at = |i: u32| Vec3::from(m.verts[i as usize].pos);
    // ทรงหยาบกับทรงมนซ้อนกันอยู่ ให้ทรงมนเป็นตัวบังแสงเพียงชุดเดียว
    let mut tris: Vec<Tri> = m.index[m.rough..]
        .chunks(3)
        .map(|t| Tri {
            a: at(t[0]),
            ab: at(t[1]) - at(t[0]),
            ac: at(t[2]) - at(t[0]),
            dense: if m.verts[t[0] as usize].misc[0] == 14 { 0.42 } else { 1.0 },
        })
        .collect();
    let mut nodes = vec![];
    grow(&mut tris, 0, &mut nodes);
    let floor = !matches!(m.rig, Rig::Wings | Rig::Hover);
    let up = |k: usize| {
        let (r, a) = (((k as f32 + 0.5) / RAYS as f32).sqrt(), k as f32 * 2.399_963);
        Vec3::new(r * a.cos(), r * a.sin(), (1.0 - r * r).sqrt())
    };
    // มุมผนังมักจมอยู่ในเสาหรือคิ้ว วัดจากจุดที่ขยับเข้ากลางแผ่นแทน
    let mut inner = vec![(Vec3::ZERO, 0.0f32); m.verts.len()];
    for t in m.index.chunks(3) {
        let mid = (at(t[0]) + at(t[1]) + at(t[2])) / 3.0;
        t.iter().for_each(|i| inner[*i as usize] = (inner[*i as usize].0 + mid, inner[*i as usize].1 + 1.0));
    }
    let look = |(k, v): (usize, &gw_view::mesh::Vert)| {
        let n = Vec3::new(v.normal[0] as f32, v.normal[1] as f32, v.normal[2] as f32).normalize_or(Vec3::Y);
        let turn = Quat::from_rotation_arc(Vec3::Z, n);
        let (sum, count) = inner[k];
        let p = Vec3::from(v.pos).lerp(sum / count.max(1.0), 0.28) + n * 0.03;
        let mut dark = 0.0;
        for k in 0..RAYS {
            let d = turn * up(k);
            let (mut far, mut dense) = cast(&tris, &nodes, p, d);
            if floor && d.y < -0.01 {
                let hit = (p.y.max(0.0)) / -d.y;
                if hit < far {
                    (far, dense) = (hit, 0.55);
                }
            }
            dark += dense * (1.0 - far / REACH).max(0.0).powf(0.7);
        }
        ((1.0 - dark / RAYS as f32).clamp(0.12, 1.0) * 255.0) as u8
    };
    m.verts.iter().enumerate().map(look).collect()
}

fn main() {
    let kit = Kit::carve();
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(4, |n| (n.get() * 3 / 4).max(1));
    let mut parts: Vec<(usize, Vec<u8>)> = std::thread::scope(|s| {
        let work: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut mine = vec![];
                    loop {
                        let k = next.fetch_add(1, Ordering::Relaxed);
                        let Some(m) = kit.meshes.get(k) else { return mine };
                        mine.push((k, shadow(m)));
                    }
                })
            })
            .collect();
        work.into_iter().flat_map(|w| w.join().unwrap()).collect()
    });
    parts.sort_by_key(|p| p.0);
    let mut out = kit.header();
    parts.iter().for_each(|p| out.extend(&p.1));
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/models/ao.bin");
    std::fs::write(path, &out).unwrap();
    println!("เขียน {} ไบต์", out.len());
}
