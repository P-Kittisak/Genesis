use gw_view::models::Kit;
use gw_view::{Camera, Relief, art::Art, town};
use gw_world::World;
use gw_world::map::{H, W};

fn land(w: &World) -> Relief {
    let mut r = Relief::default();
    assert!(r.sync(&w.map) && !r.sync(&w.map), "ต้องทำใหม่เฉพาะเมื่อแผ่นดินเปลี่ยน");
    r
}

#[test]
fn camera_finds_the_ground_under_the_pointer_at_every_angle() {
    let w = World::new(6);
    let land = land(&w);
    let mut cam = Camera::new(1600.0, 900.0);
    for (zoom, yaw, tilt) in [(8.0, 0.0, 0.0), (40.0, 0.9, 0.0), (120.0, -2.2, 0.3), (600.0, 3.0, -0.1)] {
        cam.look_at(150.0, 90.0, zoom);
        (cam.yaw, cam.tilt) = (yaw, tilt);
        cam.ride(&land, 0.0);
        for (sx, sy) in [(800.0, 520.0), (500.0, 700.0), (1200.0, 800.0)] {
            let (x, y) = cam.to_world(&land, sx, sy);
            let (px, py, _) = cam.project(glam::Vec3::new(x, land.ground(x, y), y)).unwrap();
            assert!((px - sx).abs() < 2.0 && (py - sy).abs() < 2.0, "ซูม {zoom}: {sx},{sy} กลายเป็น {px},{py}");
        }
        let eye = cam.eye();
        assert!(eye.y + cam.drop(eye.x, eye.z) > land.ground(eye.x, eye.z), "กล้องมุดดิน");
    }
}

#[test]
fn camera_zooms_toward_the_pointer_and_stays_on_the_map() {
    let w = World::new(6);
    let land = land(&w);
    let mut cam = Camera::new(1600.0, 900.0);
    cam.look_at(150.0, 90.0, 60.0);
    cam.ride(&land, 0.0);
    let before = cam.to_world(&land, 700.0, 600.0);
    cam.zoom_at(&land, 700.0, 600.0, 1.2);
    let after = cam.to_world(&land, 700.0, 600.0);
    assert!((after.0 - before.0).hypot(after.1 - before.1) < 0.6, "{before:?} {after:?}");
    cam.pan(1e9, -1e9);
    assert!((0.0..=W as f32).contains(&cam.x) && (0.0..=H as f32).contains(&cam.y));
    cam.zoom_at(&land, 0.0, 0.0, 1e9);
    assert!(cam.zoom <= cam.max_zoom());
    cam.zoom_at(&land, 0.0, 0.0, 1e-9);
    assert!(cam.zoom >= cam.min_zoom());
}

#[test]
fn relief_agrees_with_the_map_about_land_and_sea() {
    let w = World::new(9);
    let land = land(&w);
    let mut wrong = 0;
    for i in 0..W * H {
        let h = land.depth((i % W) as f32 + 0.5, (i / W) as f32 + 0.5);
        wrong += usize::from((h > 0.0) != w.map.is_land(i));
    }
    assert!(wrong < W * H / 200, "ไม่ตรงกัน {wrong} ช่อง");
    assert!(land.ground(-5.0, 3.0) == 0.0);
}

#[test]
fn models_are_whole_and_their_baked_shade_is_fresh() {
    let kit = Kit::load();
    assert!(kit.meshes.len() > 200);
    for (m, name) in kit.meshes.iter().zip(&kit.names) {
        assert!(!m.index.is_empty() && m.coarse <= m.index.len() && m.coarse > 0, "{name}");
        assert!(m.index.len().is_multiple_of(3) && m.coarse.is_multiple_of(3), "{name}");
        assert!(m.rough.is_multiple_of(3) && m.rough <= m.coarse, "{name}");
        assert!(m.middle.is_multiple_of(3) && (m.coarse..=m.index.len()).contains(&m.middle), "{name}");
        assert!(m.index.iter().all(|i| (*i as usize) < m.verts.len()), "{name}");
        assert!(m.verts.iter().all(|v| v.pos.iter().all(|p| p.is_finite() && p.abs() < 20.0)), "{name}");
        assert!(m.verts.len() < 18_000, "{name} หนักไป {}", m.verts.len());
    }
    assert!(kit.baked_is_fresh(), "แก้โมเดลแล้วต้องรัน cargo run --release -p gw-view --example bake");
}

#[test]
fn sprites_do_not_overlap_and_are_not_empty() {
    let art = Art::paint();
    let all = art.all();
    assert!(all.len() > 20);
    for (i, a) in all.iter().enumerate() {
        assert!(a.x + a.w <= art.size && a.y + a.h <= art.size && a.wide > 0.0);
        let solid = (a.y..a.y + a.h)
            .flat_map(|y| (a.x..a.x + a.w).map(move |x| (x, y)))
            .filter(|(x, y)| art.pixels[(*y as usize * art.size as usize + *x as usize) * 4 + 3] > 0)
            .count();
        assert!(solid > 0, "ภาพที่ {i} ว่าง");
        for b in &all[i + 1..] {
            let apart = a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;
            assert!(apart, "{a:?} ทับ {b:?}");
        }
    }
}

#[test]
fn towns_grow_without_moving_and_stay_dry() {
    let mut w = World::new(6);
    (0..400).for_each(|_| w.step());
    for c in &w.cities {
        let small = town::spots(c, &w.map, 10);
        let large = town::spots(c, &w.map, 50);
        assert!(!small.is_empty());
        assert_eq!(small[..], large[..small.len()], "{}", c.name);
        for s in &large {
            let i = w.map.idx(s.x.floor() as i32, s.y.floor() as i32).unwrap();
            assert!(w.map.is_land(i), "{}", c.name);
        }
    }
    assert!(town::size(2_000_000.0) > town::size(200.0) * 3);
}

/// ทุกคนมีเรื่องให้คิด ไม่เปลี่ยนใจระหว่างปี และตอบสนองต่อสิ่งที่เกิด
#[test]
fn people_have_steady_and_fitting_thoughts() {
    use gw_view::folk;
    let mut w = World::new(4);
    let mut all = std::collections::BTreeSet::new();
    for _ in 0..34 {
        (0..100).for_each(|_| w.step());
        for c in &w.cities {
            for k in 0..4 {
                let p = folk::person(&w, c, k);
                assert!(p == folk::person(&w, c, k) && !p.thought.is_empty() && (10..100).contains(&p.years));
                all.insert(p.thought);
            }
        }
    }
    assert!(all.len() > 45, "คิดซ้ำกัน {}", all.len());
    w.cities[0].prayer = None;
    let (x, y) = (w.cities[0].x as f32 + 1.0, w.cities[0].y as f32);
    w.beasts = vec![gw_world::Beast { x, y, was: (x, y), until: w.year + 9, last: None }];
    let near = folk::person(&w, &w.cities[0], 2).thought;
    assert!(
        ["มังกร", "ย้ายบ้าน", "ฟ้าผ่า", "หมาป่า", "หนวด", "หลังคา", "เผา", "ถุงเท้า", "ข้าไม่อยู่"].iter().any(|t| near.contains(t)),
        "{near}"
    );
}
