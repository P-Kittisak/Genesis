use gw_world::map::{H, SEA, W};
use gw_world::{CastError, Power, Prayer, World};

/// โลกที่มีเมืองโตพอสมควร และศรัทธาพอใช้ได้ทุกพลัง
fn world() -> World {
    let mut w = World::new(3);
    (0..200).for_each(|_| w.step());
    w.devotion = 1000.0;
    w
}
fn at(w: &World, id: u32) -> (f32, f32) {
    let c = w.city(id).unwrap();
    (c.x as f32 + 0.5, c.y as f32 + 0.5)
}
fn biggest(w: &World) -> u32 {
    w.cities.iter().max_by(|a, b| a.pop.total_cmp(&b.pop)).unwrap().id
}

#[test]
fn rain_enriches_soil_and_is_loved_but_too_much_floods() {
    let mut w = world();
    let id = biggest(&w);
    let (x, y) = at(&w, id);
    let tile = w.city(id).unwrap().tile();
    w.map.disc(x, y, 9.0).for_each(|(i, _)| w.map.boost[i] = -50);
    let love = w.city(id).unwrap().love;
    w.cast(Power::Rain, x, y).unwrap();
    assert!(w.map.boost[tile] > -20);
    assert!(w.city(id).unwrap().love > love);
    w.map.disc(x, y, 9.0).for_each(|(i, _)| w.map.boost[i] = 90);
    let pop = w.city(id).unwrap().pop;
    let fear = w.city(id).unwrap().fear;
    w.cast(Power::Rain, x, y).unwrap();
    assert!(w.city(id).unwrap().pop < pop, "ฝนซ้ำบนดินชุ่มต้องท่วม");
    assert!(w.city(id).unwrap().fear > fear);
}

#[test]
fn rain_ends_a_drought() {
    let mut w = world();
    let (x, y) = at(&w, biggest(&w));
    // ไม่นับภัยแล้งที่เกิดเองที่อื่น
    w.droughts.clear();
    w.start_drought(x, y, 8.0, 30);
    w.cast(Power::Rain, x, y).unwrap();
    assert!(w.droughts.is_empty());
}

#[test]
fn bless_heals_and_grows() {
    let mut w = world();
    let id = biggest(&w);
    let (x, y) = at(&w, id);
    w.city_mut(id).unwrap().plague = 0.8;
    let pop = w.city(id).unwrap().pop;
    w.cast(Power::Bless, x, y).unwrap();
    let c = w.city(id).unwrap();
    assert_eq!(c.plague, 0.0);
    assert!(c.pop > pop && c.grace > 0.0);
}

#[test]
fn inspire_advances_discovery_and_needs_a_city() {
    let mut w = world();
    let id = biggest(&w);
    let n = w.city(id).unwrap().nation as usize;
    let before = (w.nations[n].known.count_ones(), w.nations[n].progress);
    let (x, y) = at(&w, id);
    w.cast(Power::Inspire, x, y).unwrap();
    let after = (w.nations[n].known.count_ones(), w.nations[n].progress);
    assert!(after > before);
    let sea =
        (0..W * H).find(|&i| w.map.disc((i % W) as f32, (i / W) as f32, 12.0).all(|t| !w.map.is_land(t.0))).unwrap();
    let devotion = w.devotion;
    assert_eq!(w.cast(Power::Inspire, (sea % W) as f32, (sea / W) as f32), Err(CastError::NoTarget));
    assert_eq!(w.devotion, devotion);
}

#[test]
fn land_rises_from_the_sea_and_sinks_back() {
    let mut w = world();
    let i = (0..W * H).find(|&i| !w.map.is_land(i) && w.map.elev[i] > SEA - 0.05).unwrap();
    let (x, y) = ((i % W) as f32 + 0.5, (i / W) as f32 + 0.5);
    let version = w.map.version;
    w.cast(Power::Raise, x, y).unwrap();
    assert!(w.map.is_land(i));
    assert!(w.map.version > version);
    (0..3).for_each(|_| w.cast(Power::Lower, x, y).unwrap());
    assert!(!w.map.is_land(i));
}

#[test]
fn lightning_breaks_armies_and_burns_forest() {
    let mut w = world();
    let id = biggest(&w);
    let (x, y) = at(&w, id);
    let n = w.city(id).unwrap().nation;
    w.add_army(n, 500.0, x, y);
    let i = w.city(id).unwrap().tile();
    w.map.wood[i] = 200;
    let (pop, fear) = (w.city(id).unwrap().pop, w.city(id).unwrap().fear);
    w.cast(Power::Lightning, x, y).unwrap();
    assert!(w.units.iter().map(|u| u.men).fold(0.0, f32::max) < 250.0);
    assert_eq!(w.map.wood[i], 0);
    assert!(w.city(id).unwrap().pop < pop && w.city(id).unwrap().fear > fear);
}

#[test]
fn plague_infects_and_spreads() {
    let mut spread = 0;
    // วัดจาก 60 โลกแล้วลามราว 8 ใน 10 ใช้จำนวนน้อยไปผลจะขึ้นกับโชคของเลขโลก
    for seed in 0..16 {
        let mut w = World::new(seed);
        (0..300).for_each(|_| w.step());
        w.devotion = 1000.0;
        let id = biggest(&w);
        let (x, y) = at(&w, id);
        w.cast(Power::Plague, x, y).unwrap();
        assert!(w.city(id).unwrap().plague > 0.9);
        let mut sick = std::collections::BTreeSet::new();
        for _ in 0..25 {
            sick.extend(w.cities.iter().filter(|c| c.plague > 0.0).map(|c| c.id));
            w.step();
        }
        spread += (sick.len() > 1) as i32;
        assert_eq!(w.check(), Ok(()));
    }
    assert!(spread >= 10, "ลามแค่ {spread}/16 โลก");
}

#[test]
fn quake_and_meteor_hit_an_area() {
    for (power, left) in [(Power::Quake, 0.85), (Power::Meteor, 0.4)] {
        let mut w = world();
        let id = biggest(&w);
        let (x, y) = at(&w, id);
        let (pop, ground) = (w.city(id).unwrap().pop, w.map.elev[w.city(id).unwrap().tile()]);
        let tile = w.city(id).unwrap().tile();
        w.cast(power, x, y).unwrap();
        assert!(w.city(id).map_or(0.0, |c| c.pop) < pop * left, "{power:?}");
        if power == Power::Meteor {
            assert!(w.map.elev[tile] < ground && w.map.boost[tile] < -50);
        }
        assert_eq!(w.check(), Ok(()));
    }
}

#[test]
fn answered_prayers_are_loved_more() {
    let gain = |prayer| {
        let mut w = world();
        let id = biggest(&w);
        let (x, y) = at(&w, id);
        let until = w.year + 20;
        let c = w.city_mut(id).unwrap();
        c.love = 0.2;
        c.plague = 0.5;
        c.prayer = prayer;
        c.prayer_until = until;
        w.cast(Power::Bless, x, y).unwrap();
        assert!(w.city(id).unwrap().prayer.is_none() || prayer.is_none());
        w.city(id).unwrap().love - 0.2
    };
    assert!(gain(Some(Prayer::Heal)) > gain(None) * 1.8);
}

#[test]
fn powers_cost_devotion() {
    let mut idle = vec![];
    for p in Power::ALL {
        let mut w = world();
        let (x, y) = at(&w, biggest(&w));
        w.devotion = p.cost() - 0.5;
        let before = w.to_bytes();
        assert_eq!(w.cast(p, x, y), Err(CastError::NotEnoughFaith), "{p:?}");
        assert!(before == w.to_bytes(), "{p:?} เปลี่ยนโลกทั้งที่ใช้ไม่ได้");
        // แต่ละพลังมีที่ที่ใช้ได้ต่างกัน ลองกลางเมืองก่อนแล้วไล่ทั่วแผนที่
        w.devotion = p.cost() + 5.0;
        let grid = (0..H).step_by(2).flat_map(|y| (0..W).step_by(2).map(move |x| (x as f32 + 0.5, y as f32 + 0.5)));
        let mut spots = std::iter::once((x, y)).chain(grid);
        let done = spots.any(|(x, y)| {
            let ok = w.cast(p, x, y).is_ok();
            let left = if ok { 5.0 } else { p.cost() + 5.0 };
            assert!((w.devotion - left).abs() < 0.01, "{p:?} เหลือศรัทธา {}", w.devotion);
            ok
        });
        if !done {
            idle.push(p);
        }
    }
    // โลกนี้อาจไม่มีสงครามให้ยุติหรือเพื่อนให้ผูกมิตร นอกนั้นต้องใช้ได้
    assert!(idle.iter().all(|p| matches!(p, Power::Peace | Power::Friendship | Power::Provoke)), "{idle:?}");
}

#[test]
fn edges_of_the_map_are_safe() {
    for p in Power::ALL {
        let mut w = world();
        for (x, y) in [(0.0, 0.0), (W as f32 - 0.01, 0.0), (0.0, H as f32 - 0.01), (W as f32 - 0.01, H as f32 - 0.01)] {
            w.devotion = 1000.0;
            let _ = w.cast(p, x, y);
        }
        for (x, y) in [(-1.0, 5.0), (5.0, H as f32), (f32::NAN, 3.0)] {
            w.devotion = 1000.0;
            assert_eq!(w.cast(p, x, y), Err(CastError::OutOfMap));
            assert_eq!(w.devotion, 1000.0);
        }
        w.step();
        assert_eq!(w.check(), Ok(()));
    }
}

#[test]
fn drowning_the_last_city_ends_the_nation() {
    let mut w = World::new(3);
    w.devotion = 1000.0;
    let (id, n) = (w.cities[0].id, w.cities[0].nation as usize);
    let (x, y) = at(&w, id);
    for _ in 0..20 {
        w.devotion = 1000.0;
        w.cast(Power::Lower, x, y).unwrap();
    }
    assert!(w.city(id).is_none());
    assert!(w.nations[n].fall.is_some());
    assert_eq!(w.check(), Ok(()));
    (0..50).for_each(|_| w.step());
    assert_eq!(w.check(), Ok(()));
}

#[test]
fn repeated_small_miracles_are_told_once() {
    let mut w = World::new(3);
    (0..300).for_each(|_| w.step());
    let id = biggest(&w);
    let (x, y) = at(&w, id);
    let before = w.events.len();
    for _ in 0..5 {
        w.devotion = 1000.0;
        w.cast(Power::Rain, x, y).unwrap();
    }
    let told = w.events[before..].iter().filter(|e| e.text.contains("ฝนจากเทพ")).count();
    assert_eq!(told, 1);
}

#[test]
fn only_besieged_cities_pray_for_rescue() {
    // กำแพงพังเพราะแผ่นดินไหว ไม่มีกองทัพให้ผ่า จึงไม่ควรขอให้ช่วย
    let mut w = World::new(3);
    (0..900).for_each(|_| w.step());
    let sieges = |w: &World| -> Vec<u32> { w.units.iter().filter(|u| u.siege).filter_map(|u| u.target).collect() };
    let foes = |w: &World| -> Vec<(f32, f32)> { w.life.foes.iter().map(|f| (f.x, f.y)).collect() };
    let mut rescued = 0;
    for round in 0..300 {
        if round % 10 == 0 {
            w.devotion = 1000.0;
            let c = &w.cities[round % w.cities.len()];
            let (x, y) = (c.x as f32, c.y as f32);
            w.cast(Power::Quake, x, y).unwrap();
        }
        let (before, prowling) = (sieges(&w), foes(&w));
        w.step();
        let after = sieges(&w);
        for c in w.cities.iter().filter(|c| c.prayer == Some(Prayer::Save)) {
            if prowling.iter().any(|f| (f.0 - c.x as f32).hypot(f.1 - c.y as f32) < 6.0) {
                continue;
            }
            assert!(before.contains(&c.id) || after.contains(&c.id), "ปี {} เมือง{}ไม่มีใครล้อม", w.year, c.name);
            rescued += 1;
        }
    }
    assert!(rescued > 0, "ไม่มีเมืองใดขอให้ช่วยเลย");
}
