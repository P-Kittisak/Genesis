//! ปล่อยโลกเดินเองหลายพันปี แล้วดูว่าประวัติศาสตร์เกิดขึ้นจริงและไม่ซ้ำกัน

use gw_world::{EventKind, World};
use std::collections::HashSet;
use std::thread;

const YEARS: i32 = 5000;

fn history(seed: u64) -> World {
    let mut w = World::new(seed);
    for year in 1..=YEARS {
        w.step();
        if year % 50 == 0 {
            w.check().unwrap_or_else(|e| panic!("seed {seed} ปี {year}: {e}"));
            assert!(!w.cities.is_empty(), "seed {seed} ปี {year}: ไม่เหลือคน");
        }
    }
    w
}

#[test]
fn worlds_make_their_own_history() {
    let worlds: Vec<World> = thread::scope(|s| {
        let runs: Vec<_> = (0..8).map(|seed| s.spawn(move || history(seed))).collect();
        runs.into_iter().map(|r| r.join().unwrap()).collect()
    });

    let mut winners = HashSet::new();
    let mut stars = Vec::new();
    for (seed, w) in worlds.iter().enumerate() {
        let count = |k| w.tally[k as usize];
        println!(
            "seed {seed}: ดวงดาวปี {:?} เมือง {} อาณาจักร {}/{} สงคราม {} พันธมิตร {} แยกตัว {} ล่ม {} ศาสนา {} คน {:.0}",
            w.star.map(|s| s.0),
            w.cities.len(),
            w.living().count(),
            w.nations.len(),
            count(EventKind::War),
            count(EventKind::Ally),
            count(EventKind::Split),
            count(EventKind::Fall),
            count(EventKind::Faith),
            w.population(),
        );
        for kind in
            [EventKind::War, EventKind::Peace, EventKind::Ally, EventKind::Split, EventKind::Fall, EventKind::Faith]
        {
            assert!(count(kind) > 0, "seed {seed}: ไม่มี {kind:?}");
        }
        for n in &w.nations {
            assert_eq!(n.fall.is_none(), w.cities.iter().any(|c| c.nation == n.id), "{}", n.name);
            assert!(n.fall.as_ref().is_none_or(|f| !f.why.is_empty()));
        }
        stars.push(w.star.map(|s| s.0));
        winners.extend(w.star.map(|s| (w.nations[s.1 as usize].name.clone(), s.0)));
    }
    let on_time = stars.iter().filter(|y| y.is_some_and(|y| (2000..=5000).contains(&y))).count();
    assert!(on_time >= 7, "ถึงดวงดาวในช่วงที่ตั้งไว้ {on_time}/8: {stars:?}");
    assert!(stars.iter().flatten().all(|&y| y >= 2000), "{stars:?}");
    assert!(winners.len() >= 7, "ผู้ชนะซ้ำกัน");
}

#[test]
fn same_seed_same_history() {
    let run = || {
        let mut w = World::new(42);
        (0..1200).for_each(|_| w.step());
        w.to_bytes()
    };
    assert!(run() == run());
}
