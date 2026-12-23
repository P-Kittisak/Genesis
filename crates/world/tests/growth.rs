use gw_world::tech::{DISCOVERIES, PER_AGE};
use gw_world::{EventKind, World};
use std::collections::HashSet;

fn run(seed: u64, years: i32) -> World {
    let mut w = World::new(seed);
    (0..years).for_each(|_| w.step());
    w
}

#[test]
fn begins_with_a_few_tribes_on_land() {
    for seed in 0..12 {
        let w = World::new(seed);
        assert!((4..=6).contains(&w.nations.len()), "seed {seed}");
        assert_eq!(w.cities.len(), w.nations.len());
        assert!(w.cities.iter().all(|c| w.map.is_land(c.tile())));
        assert_eq!(w.check(), Ok(()));
    }
}

#[test]
fn people_spread_out() {
    for seed in 0..4 {
        let (a, b) = (World::new(seed), run(seed, 300));
        assert!(b.cities.len() >= a.cities.len() * 2, "seed {seed}: {}", b.cities.len());
        assert!(b.population() > a.population() * 2.0);
    }
}

#[test]
fn rich_soil_grows_more_people() {
    let grow = |boost: i8| {
        let mut w = World::new(3);
        for _ in 0..60 {
            let near: Vec<usize> = w.map.disc(w.cities[0].x as f32, w.cities[0].y as f32, 4.0).map(|t| t.0).collect();
            near.into_iter().for_each(|i| w.map.boost[i] = boost);
            w.step();
        }
        w.cities.iter().find(|c| c.id == 0).map_or(0.0, |c| c.pop)
    };
    assert!(grow(60) > grow(-60) * 1.5);
}

#[test]
fn an_age_needs_all_its_discoveries() {
    let w = run(5, 2500);
    for n in &w.nations {
        let full = (0..8).take_while(|a| (0..PER_AGE).all(|k| n.knows(a * PER_AGE + k))).count();
        assert_eq!(n.age as usize, full.min(7), "{}", n.name);
    }
    assert!(w.nations.iter().any(|n| n.age >= 2));
    assert!(w.events.iter().any(|e| e.kind == EventKind::Discovery));
    assert_eq!(DISCOVERIES.len(), 24);
}

#[test]
fn living_city_names_are_unique() {
    let w = run(2, 1500);
    let names: HashSet<&str> = w.cities.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names.len(), w.cities.len());
}
