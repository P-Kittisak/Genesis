//! จดหมาย ฤดูยาว โลกร้อน สัตว์ร้าย มือเทพ ดาวดวงอื่น และตอนจบ

use gw_world::*;
use std::collections::BTreeMap;
use std::thread;

fn aged(seed: u64, years: i32) -> World {
    let mut w = World::new(seed);
    (0..years).for_each(|_| w.step());
    w
}

/// เมืองหนึ่งกับเมืองต่างชาติที่ใกล้ที่สุด
fn pair(w: &World) -> (u32, u32) {
    let a = &w.cities[0];
    let foreign = w.cities.iter().filter(|c| c.nation != a.nation);
    (a.id, foreign.min_by(|x, y| x.distance(a).total_cmp(&y.distance(a))).unwrap().id)
}

#[test]
fn every_answer_to_every_letter_is_safe() {
    let world = aged(5, 1400);
    thread::scope(|s| {
        for part in 0..8 {
            let world = &world;
            s.spawn(move || {
                for card in (part..LETTERS).step_by(8) {
                    for choice in 0..3 {
                        let mut w = world.clone();
                        w.devotion = 400.0;
                        let (a, b) = pair(&w);
                        let id = w.post(card, a, Some(b)).unwrap();
                        let letter = w.letter(id).unwrap();
                        let (title, body) = (letter.title(), letter.body());
                        assert!(!body.contains('{'), "{body}");
                        let options = letter.options();
                        assert!((2..=3).contains(&options.len()), "{title}");
                        assert!(options.iter().any(|o| o.cost == 0.0), "{title}: ต้องมีข้อที่ตอบได้เสมอ");
                        let Some(option) = options.get(choice) else { continue };
                        let before = w.devotion;
                        let reply = w.answer(id, choice).unwrap();
                        assert!(!reply.text.contains('{') && !reply.text.is_empty(), "{title}");
                        assert_eq!(option.task.is_some(), !w.life.deeds.is_empty(), "{title}");
                        assert!(w.devotion <= before + 60.0 - option.cost, "{title}");
                        assert!(w.letter(id).is_none());
                        w.check().unwrap_or_else(|e| panic!("{title} ข้อ {choice}: {e}"));
                        for _ in 0..60 {
                            w.step();
                            w.check().unwrap_or_else(|e| panic!("{title} ข้อ {choice} ปีต่อมา: {e}"));
                        }
                    }
                }
            });
        }
    });
}

#[test]
fn an_unaffordable_answer_changes_nothing() {
    let mut w = aged(5, 700);
    let (a, b) = pair(&w);
    let id = (0..LETTERS)
        .find_map(|k| {
            let id = w.post(k, a, Some(b))?;
            w.letter(id)?.options()[1].cost.gt(&5.0).then_some(id)
        })
        .unwrap();
    w.devotion = 1.0;
    let before = w.to_bytes();
    assert_eq!(w.answer(id, 1).unwrap_err(), CastError::NotEnoughFaith);
    assert!(before == w.to_bytes());
}

#[test]
fn letters_keep_coming_in_every_age_without_repeating_soon() {
    let mut w = World::new(3);
    let (mut per_age, mut recent, mut last) = ([0; 8], Vec::<&str>::new(), 0);
    for _ in 0..4200 {
        w.step();
        w.signals.clear();
        w.devotion = 200.0;
        while let Some(l) = w.life.letters.first() {
            let (id, title) = (l.id, l.title());
            assert!(!recent.iter().rev().take(8).any(|t| *t == title), "{title} มาซ้ำเร็วไป");
            recent.push(title);
            per_age[w.age() as usize] += 1;
            assert!(w.year - last <= 120, "เงียบไป {} ปี", w.year - last);
            last = w.year;
            let count = w.letter(id).unwrap().options().len();
            w.answer(id, w.year as usize % count).unwrap();
        }
    }
    println!("{per_age:?} {} เรื่อง", recent.iter().collect::<std::collections::BTreeSet<_>>().len());
    assert!(per_age.iter().all(|n| *n >= 3), "{per_age:?}");
}

#[test]
fn a_god_who_never_answers_gets_fewer_letters() {
    let w = aged(3, 3000);
    let l = &w.life.ledger;
    assert!(l.ignored > 8 && l.ignored < 40, "{}", l.ignored);
    assert!(w.life.letters.len() <= 3);
}

#[test]
fn promises_are_kept_by_casting_or_broken_by_waiting() {
    let base = aged(5, 1400);
    let mut seen = 0;
    for card in 0..LETTERS {
        let mut w = base.clone();
        let (a, b) = pair(&w);
        let id = w.post(card, a, Some(b)).unwrap();
        let Some(choice) = w.letter(id).unwrap().options().iter().position(|o| o.task.is_some()) else { continue };
        w.answer(id, choice).unwrap();
        seen += 1;
        let deed = w.life.deeds[0].clone();
        let c = w.city(a).unwrap();
        let (love, spot) = (c.love, (c.x as f32 + 0.5, c.y as f32 + 0.5));
        let mut late = w.clone();
        w.devotion = 300.0;
        match deed.task {
            Task::Cast(p) => w.cast(p, spot.0, spot.1).unwrap(),
            Task::Carry => {
                assert_eq!(w.put_down(Held::Child(deed.id), spot.0, spot.1, false), Some(Landing::Found));
            }
        }
        assert!(w.life.deeds.is_empty() && w.life.ledger.kept == 1, "{:?}", deed.task);
        assert!(w.city(a).unwrap().love > love, "{:?}", deed.task);
        assert!(w.signals.iter().any(|s| matches!(s, Signal::Kept(..))));
        (0..70).for_each(|_| late.step());
        assert!(late.city(a).is_none() || late.life.ledger.broken == 1);
        assert!(late.life.deeds.is_empty());
    }
    assert!(seen >= 7, "{seen}");
}

fn ripe(w: &World) -> &City {
    w.cities.iter().max_by(|a, b| a.pop.total_cmp(&b.pop)).unwrap()
}

#[test]
fn every_foe_appears_bites_and_can_be_stopped() {
    let found: Vec<BTreeMap<u8, u32>> = thread::scope(|s| {
        let run = |seed| {
            s.spawn(move || {
                let mut w = World::new(seed);
                let mut came = BTreeMap::new();
                for _ in 0..3600 {
                    w.step();
                    for s in std::mem::take(&mut w.signals) {
                        match s {
                            Signal::FoeCame(k, ..) => *came.entry(k as u8).or_insert(0) += 1,
                            Signal::FoeBit(k, ..) => *came.entry(10 + k as u8).or_insert(0) += 1,
                            _ => {}
                        }
                    }
                }
                came
            })
        };
        let runs: Vec<_> = (0..4).map(run).collect();
        runs.into_iter().map(|r| r.join().unwrap()).collect()
    });
    println!("{found:?}");
    for kind in [0, 1, 2, 10, 11, 12] {
        assert!(found.iter().filter(|f| f.contains_key(&kind)).count() >= 3, "ชนิด {kind} แทบไม่มา {found:?}");
    }
}

fn with_foe(kind: FoeKind) -> World {
    let mut w = aged(5, 1400);
    let c = ripe(&w);
    let (x, y) = (c.x as f32 + 2.5, c.y as f32 + 0.5);
    let id = 4_000_000;
    w.life.foes.push(Foe { id, kind, x, y, was: (x, y), until: w.year + 20, last: None });
    w.devotion = 300.0;
    w
}

#[test]
fn lightning_the_hand_and_the_ward_all_beat_foes() {
    for kind in [FoeKind::Wolves, FoeKind::Vine, FoeKind::Saucer] {
        let base = with_foe(kind);
        let home = ripe(&base).id;
        let (x, y) = (base.life.foes[0].x, base.life.foes[0].y);

        let mut w = base.clone();
        let known = w.nations[w.city(home).unwrap().nation as usize].clone();
        w.cast(Power::Lightning, x, y).unwrap();
        assert!(w.life.foes.is_empty() && w.life.ledger.slain == 1, "{kind:?}");
        if kind == FoeKind::Saucer {
            let n = &w.nations[known.id as usize];
            assert!(n.known != known.known || n.progress > known.progress, "ซากจานบินต้องสอนอะไรได้บ้าง");
        }

        let mut w = base.clone();
        assert_eq!(w.put_down(Held::Foe(4_000_000), x + 5.0, y, true), Some(Landing::FoeDead));
        w.check().unwrap();

        let mut w = base.clone();
        let c = w.city(home).unwrap().spot();
        w.cast(Power::Ward, c.0 as f32 + 0.5, c.1 as f32 + 0.5).unwrap();
        w.signals.clear();
        w.step();
        let bitten = |w: &World| {
            let near = |x: f32, y: f32| (x - c.0 as f32).hypot(y - c.1 as f32) < 1.0;
            w.signals.iter().any(|s| matches!(s, Signal::FoeBit(_, x, y) if near(*x, *y)))
        };
        assert!(!bitten(&w), "{kind:?}");
    }
}

#[test]
fn a_long_winter_starves_the_young_and_warmth_ends_it_sooner() {
    let mut w = aged(2, 300);
    w.life.season = None;
    let mut cold = w.clone();
    cold.life.season = Some(Season { kind: SeasonKind::Winter, since: w.year, until: w.year + 18 });
    let mut thawed = cold.clone();
    thawed.devotion = 300.0;
    let c = ripe(&thawed).spot();
    (0..4).for_each(|_| thawed.cast(Power::Warmth, c.0 as f32, c.1 as f32).unwrap());
    for _ in 0..12 {
        w.step();
        cold.step();
        thawed.step();
    }
    assert!(cold.population() < w.population() * 0.97, "{} {}", cold.population(), w.population());
    assert!(cold.season().is_some() && thawed.season().is_none());
}

#[test]
fn industry_heats_the_world_and_forests_cool_it() {
    let worlds: Vec<(f32, u8, i32)> = thread::scope(|s| {
        let run = |seed| {
            s.spawn(move || {
                let mut w = World::new(seed);
                for _ in 0..4400 {
                    w.step();
                    if w.year % 20 == 0 {
                        w.check().unwrap();
                    }
                    if w.age() < 6 {
                        assert!(w.life.heat < 0.01);
                    }
                }
                (w.life.ledger.hottest, w.life.sea_rise, w.star.map_or(0, |s| s.0))
            })
        };
        let runs: Vec<_> = (0..6).map(run).collect();
        runs.into_iter().map(|r| r.join().unwrap()).collect()
    });
    println!("{worlds:?}");
    assert!(worlds.iter().filter(|w| w.0 > 0.3 && w.1 >= 1).count() >= 4, "{worlds:?}");

    let mut w = aged(5, 1400);
    w.life.heat = 0.5;
    w.devotion = 500.0;
    let c = ripe(&w).spot();
    (0..5).for_each(|_| w.cast(Power::Forest, c.0 as f32, c.1 as f32).unwrap());
    assert!(w.life.heat < 0.45);
}

#[test]
fn the_hand_moves_people_gently_and_drops_them_rudely() {
    let mut w = aged(5, 1400);
    let (a, b) = pair(&w);
    let to = w.city(b).unwrap().spot();
    let (from, host) = (w.city(a).unwrap().pop, w.city(b).unwrap().pop);
    let (x, y) = (to.0 as f32 + 0.5, to.1 as f32 + 0.5);
    let total = w.population();
    assert_eq!(w.put_down(Held::Folk(a), x, y, false), Some(Landing::Moved(b)));
    assert!(w.city(a).unwrap().pop < from && w.city(b).unwrap().pop > host);
    assert!((w.population() - total).abs() < 1.0);

    // วางซ้ำรัวๆ ไม่ได้ความรักเพิ่ม
    let love = w.city(b).unwrap().love;
    (0..50).for_each(|_| {
        w.put_down(Held::Folk(b), x, y, false);
    });
    assert!(w.city(b).unwrap().love <= love);

    let sea = (0..map::W * map::H).find(|i| !w.map.is_land(*i)).unwrap();
    let (sx, sy) = ((sea % map::W) as f32 + 0.5, (sea / map::W) as f32 + 0.5);
    let fear = w.city(a).unwrap().fear;
    assert_eq!(w.put_down(Held::Folk(a), sx, sy, false), Some(Landing::Drowned));
    assert!(w.city(a).unwrap().fear > fear);
    (0..500).for_each(|_| {
        w.put_down(Held::Folk(a), sx, sy, true);
    });
    w.check().unwrap();
    assert!(w.city(a).is_some(), "มือลื่นอย่างเดียวต้องไม่ทำให้เมืองร้าง");
    assert_eq!(w.put_down(Held::Folk(9_999_999), x, y, false), None);
    assert_eq!(w.put_down(Held::Foe(9_999_999), x, y, false), None);
}

#[test]
fn every_planet_has_a_living_history() {
    let worlds: Vec<World> = thread::scope(|s| {
        let run = |(seed, planet)| {
            s.spawn(move || {
                let mut w = World::on(seed, planet);
                for _ in 0..5000 {
                    w.step();
                    if w.year % 100 == 0 {
                        w.check().unwrap_or_else(|e| panic!("{planet:?} {seed} ปี {}: {e}", w.year));
                        assert!(!w.cities.is_empty(), "{planet:?} {seed} ปี {}: ไม่เหลือคน", w.year);
                    }
                }
                let again = World::from_bytes(&w.to_bytes()).unwrap();
                assert_eq!(again.map.biome, w.map.biome, "{planet:?}");
                assert_eq!(again.life, w.life);
                w
            })
        };
        let runs: Vec<_> = [Planet::Ice, Planet::Lava, Planet::Ocean]
            .into_iter()
            .flat_map(|p| [(1, p), (2, p), (3, p)])
            .map(run)
            .collect();
        runs.into_iter().map(|r| r.join().unwrap()).collect()
    });
    for w in &worlds {
        let land = (0..map::W * map::H).filter(|i| w.map.is_land(*i)).count() as f32 / (map::W * map::H) as f32;
        println!(
            "{:?} บก {land:.2} เมือง {} อาณาจักร {} คน {:.0} ยุค {} ดวงดาว {:?} ร้อน {:.2}",
            w.life.planet,
            w.cities.len(),
            w.living().count(),
            w.population(),
            w.age(),
            w.star.map(|s| s.0),
            w.life.ledger.hottest,
        );
        assert!(w.cities.len() >= 12, "{:?}", w.life.planet);
    }
    assert!(worlds.iter().filter(|w| w.star.is_some()).count() >= 6);
}

fn launched() -> World {
    let mut w = World::new(1);
    while w.star.is_none() {
        w.step();
    }
    w
}

#[test]
fn the_three_endings() {
    let base = launched();
    let mut free = base.clone();
    free.finish(End::Free);
    assert_eq!(free.life.ending, Some((base.year, End::Free)));
    free.finish(End::Recall);
    assert!(free.star.is_some(), "จบแล้วเปลี่ยนใจไม่ได้");
    assert!(!free.god_title().is_empty());

    let mut back = base.clone();
    back.finish(End::Recall);
    assert!(back.star.is_none() && back.life.ending.is_none());
    back.check().unwrap();
    let mut wait = 0;
    while back.star.is_none() {
        back.step();
        wait += 1;
        assert!(wait < 600, "ยานลำใหม่ไม่ออกสักที");
    }
    assert!(wait > 5, "{wait}");

    let mut follow = base.clone();
    follow.finish(End::Follow);
    for planet in Planet::ALL {
        for seed in 0..4 {
            let mut new = follow.voyage(seed, planet);
            new.check().unwrap();
            assert_eq!(new.life.planet, planet);
            assert_eq!(new.life.past.len(), 1);
            let crew = &base.nations[base.star.unwrap().1 as usize].name;
            let landed = new.nations.iter().find(|n| n.name == *crew);
            let landed = landed.unwrap_or_else(|| panic!("ยานหาที่ลงไม่ได้ {planet:?} {seed}"));
            assert!(new.city(landed.capital).unwrap().love > 0.8);
            assert!(new.nations.len() >= 5);
            (0..300).for_each(|_| new.step());
            new.check().unwrap();
            assert!(World::from_bytes(&new.to_bytes()).is_ok());
        }
    }
}
