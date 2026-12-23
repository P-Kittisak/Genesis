use gw_view::{Camera, art::Art, town};
use gw_world::World;
use gw_world::map::{H, W};

#[test]
fn camera_round_trips_and_stays_on_the_map() {
    let mut cam = Camera::new(1600.0, 900.0);
    cam.look_at(120.0, 80.0, 20.0);
    let (wx, wy) = cam.to_world(300.0, 700.0);
    let (sx, sy) = cam.to_screen(wx, wy);
    assert!((sx - 300.0).abs() < 0.01 && (sy - 700.0).abs() < 0.01);
    // ซูมแล้วจุดใต้เมาส์อยู่ที่เดิม
    cam.zoom_at(300.0, 700.0, 1.5);
    let (ax, ay) = cam.to_world(300.0, 700.0);
    assert!((ax - wx).abs() < 0.01 && (ay - wy).abs() < 0.01);
    cam.pan(1e9, -1e9);
    assert!((0.0..=W as f32).contains(&cam.x) && (0.0..=H as f32).contains(&cam.y));
    cam.zoom_at(0.0, 0.0, 1e9);
    assert!(cam.zoom <= Camera::MAX_ZOOM);
    cam.zoom_at(0.0, 0.0, 1e-9);
    assert!(cam.zoom >= cam.min_zoom());
}

#[test]
fn sprites_do_not_overlap_and_are_not_empty() {
    let art = Art::paint();
    let all = art.all();
    assert!(all.len() > 80);
    for (i, a) in all.iter().enumerate() {
        assert!(a.x + a.w <= art.size && a.y + a.h <= art.size);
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
