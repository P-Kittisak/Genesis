use gw_world::{Power, World};
use std::time::Instant;

#[test]
fn a_loaded_world_continues_identically() {
    let mut a = World::new(9);
    (0..900).for_each(|_| a.step());
    a.devotion = 500.0;
    let c = &a.cities[0];
    let (x, y) = (c.x as f32, c.y as f32);
    a.cast(Power::Raise, x, y).unwrap();
    a.cast(Power::Meteor, x, y).unwrap();
    let mut b = World::from_bytes(&a.to_bytes()).unwrap();
    for _ in 0..500 {
        a.step();
        b.step();
    }
    assert!(a.to_bytes() == b.to_bytes());
    assert_eq!(a.map.biome, b.map.biome);
}

#[test]
fn damaged_saves_are_refused() {
    let good = World::new(1).to_bytes();
    assert!(World::from_bytes(&good).is_ok());
    assert!(World::from_bytes(&[]).is_err());
    assert!(World::from_bytes(b"hello world").is_err());
    for cut in [5, 100, good.len() / 2, good.len() - 1] {
        assert!(World::from_bytes(&good[..cut]).is_err(), "{cut}");
    }
    let mut other = good.clone();
    other[4] ^= 0xFF;
    assert!(World::from_bytes(&other).is_err(), "คนละรุ่น");
    for at in (8..good.len()).step_by(good.len() / 60) {
        let mut bad = good.clone();
        bad[at] ^= 0x55;
        assert!(World::from_bytes(&bad).is_err(), "ไบต์ {at} เสีย");
    }
}

#[test]
fn late_worlds_stay_small_and_fast() {
    let mut w = World::new(4);
    (0..3000).for_each(|_| w.step());
    let size = w.to_bytes().len();
    let start = Instant::now();
    (0..200).for_each(|_| w.step());
    let ms = start.elapsed().as_secs_f64() * 1000.0 / 200.0;
    println!("{size} ไบต์ {ms:.3} ms/ปี เมือง {}", w.cities.len());
    assert!(size < 1_200_000, "{size}");
    assert!(ms < 1.0, "{ms}");
}

/// ผู้เล่นปิดเกมได้ทุกปี ไฟล์ของโลกที่อายุเท่าไรก็ต้องเปิดได้
#[test]
fn worlds_of_every_age_load_again() {
    let runs: Vec<_> = (0..6)
        .map(|seed| {
            std::thread::spawn(move || {
                let mut w = World::new(seed);
                let mut bad = vec![];
                for _ in 0..3200 {
                    w.step();
                    if let Err(e) = w.check() {
                        bad.push(format!("โลก {seed} ปี {}: {e}", w.year));
                    }
                    if w.year % 100 == 0 && World::from_bytes(&w.to_bytes()).is_err() {
                        bad.push(format!("โลก {seed} ปี {}: เปิดไม่ได้", w.year));
                    }
                }
                bad
            })
        })
        .collect();
    let bad: Vec<String> = runs.into_iter().flat_map(|r| r.join().unwrap()).collect();
    assert!(bad.is_empty(), "{} ครั้ง เช่น {:#?}", bad.len(), &bad[..bad.len().min(12)]);
}
