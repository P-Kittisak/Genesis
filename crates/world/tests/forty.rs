//! พลังที่เพิ่มในรอบสอง และกติกาที่ทุกพลังต้องทำตาม

use gw_world::map::{Biome, H, Res, SEA, W};
use gw_world::{CastError, Charm, Power, Prayer, Stance, UnitKind, World};
use std::collections::BTreeSet;

fn world(seed: u64, years: i32) -> World {
    let mut w = World::new(seed);
    (0..years).for_each(|_| w.step());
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
/// เมืองแรกที่ใช้พลังนี้ได้สำเร็จ พร้อมโลกหลังใช้
fn first_success(w: &World, power: Power) -> (World, u32) {
    let ids: Vec<u32> = w.cities.iter().map(|c| c.id).collect();
    ids.into_iter()
        .find_map(|id| {
            let mut t = w.clone();
            let (x, y) = at(&t, id);
            t.cast(power, x, y).ok().map(|()| (t, id))
        })
        .unwrap_or_else(|| panic!("ใช้{}ไม่ได้เลยทั้งโลก", power.name()))
}

#[test]
fn the_list_is_complete_and_unambiguous() {
    for (k, p) in Power::ALL.into_iter().enumerate() {
        assert_eq!(p as usize, k);
        assert!(!p.name().is_empty() && !p.gist().is_empty() && p.cost() > 0.0);
    }
    let shown: Vec<Power> = Power::GROUPS.iter().flat_map(|g| g.1).collect();
    assert_eq!(shown.len(), 40);
    assert_eq!(shown.iter().map(|p| *p as u8).collect::<BTreeSet<_>>().len(), 40);
    assert_eq!(shown.iter().map(|p| p.name()).collect::<BTreeSet<_>>().len(), 40);
}

#[test]
fn any_power_anywhere_keeps_the_world_sound() {
    let runs: Vec<_> = [(1, 5), (2, 400), (3, 1300), (4, 2900)]
        .into_iter()
        .map(|(seed, years)| {
            std::thread::spawn(move || {
                let mut w = world(seed, years);
                let mut used = BTreeSet::new();
                for round in 0..160usize {
                    let power = Power::ALL[round * 7 % 40];
                    // สลับระหว่างเมือง จุดทั่วแผนที่ และขอบโลก
                    let (x, y) = match (round / 40 + round) % 4 {
                        0 | 1 => at(&w, w.cities[round * 31 % w.cities.len()].id),
                        2 => ((round * 97 % W) as f32 + 0.5, (round * 61 % H) as f32 + 0.5),
                        _ => (if round % 3 == 0 { 0.0 } else { W as f32 - 0.01 }, (round * 13 % H) as f32),
                    };
                    w.devotion = 1000.0;
                    let before = w.to_bytes();
                    match w.cast(power, x, y) {
                        Ok(()) => {
                            assert_eq!(w.devotion, 1000.0 - power.cost(), "{}", power.name());
                            used.insert(power.name());
                        }
                        Err(e) => {
                            assert_eq!(e, CastError::NoTarget, "{}", power.name());
                            assert!(!power.miss().is_empty(), "{}ไม่บอกเหตุผล", power.name());
                            assert!(w.to_bytes() == before, "{}ใช้ไม่ได้แต่โลกเปลี่ยน", power.name());
                        }
                    }
                    assert_eq!(w.check(), Ok(()), "หลัง{} โลก {seed}", power.name());
                    w.step();
                    assert_eq!(w.check(), Ok(()), "หนึ่งปีหลัง{} โลก {seed}", power.name());
                    if w.cities.is_empty() {
                        break;
                    }
                }
                used
            })
        })
        .collect();
    let used: BTreeSet<_> = runs.into_iter().flat_map(|r| r.join().unwrap()).collect();
    println!("ใช้สำเร็จ {} พลัง", used.len());
    assert!(used.len() >= 36, "{used:?}");
}

#[test]
fn powers_survive_a_save() {
    let mut a = world(5, 900);
    let id = biggest(&a);
    let (x, y) = at(&a, id);
    for p in [Power::Chill, Power::Forest, Power::Ward, Power::Curse, Power::Ore, Power::Dragon, Power::Sage] {
        a.devotion = 1000.0;
        a.cast(p, x, y).unwrap();
    }
    let dry = (0..W * H).find(|&i| a.map.is_land(i) && !a.map.is_river(i) && a.map.elev[i] > 0.5).unwrap();
    a.cast(Power::River, (dry % W) as f32 + 0.5, (dry / W) as f32 + 0.5).unwrap();
    let mut b = World::from_bytes(&a.to_bytes()).unwrap();
    assert_eq!(a.map.biome, b.map.biome);
    assert_eq!(a.map.flow, b.map.flow);
    assert!(a.map.res == b.map.res);
    for _ in 0..120 {
        a.step();
        b.step();
    }
    assert!(a.to_bytes() == b.to_bytes());
}

#[test]
fn climate_changes_for_good() {
    let w = world(3, 200);
    let i = (0..W * H).find(|&i| w.map.biome[i] == Biome::Grass && w.map.temp[i] > 0.5).unwrap();
    let (x, y) = ((i % W) as f32 + 0.5, (i / W) as f32 + 0.5);
    let mut cold = w.clone();
    (0..5).for_each(|_| cold.cast(Power::Chill, x, y).unwrap());
    assert_eq!(cold.map.biome[i], Biome::Snow);
    (0..50).for_each(|_| cold.step());
    assert_eq!(cold.map.biome[i], Biome::Snow);
    (0..5).for_each(|_| cold.devotion = 1000.0);
    (0..8).for_each(|_| cold.cast(Power::Warmth, x, y).unwrap());
    assert_ne!(cold.map.biome[i], Biome::Snow);
    let mut green = w.clone();
    green.cast(Power::Forest, x, y).unwrap();
    assert!(matches!(green.map.biome[i], Biome::Forest | Biome::Jungle), "{:?}", green.map.biome[i]);
}

#[test]
fn land_powers_shape_the_land() {
    let w = world(3, 200);
    let peak = (0..W * H).find(|&i| w.map.biome[i] == Biome::Mountain).unwrap();
    let (x, y) = ((peak % W) as f32 + 0.5, (peak / W) as f32 + 0.5);
    let mut flat = w.clone();
    (0..5).for_each(|_| flat.cast(Power::Level, x, y).unwrap());
    assert!(!matches!(flat.map.biome[peak], Biome::Mountain | Biome::Hill) && flat.map.is_land(peak));
    // ภูเขาไฟกลางทะเลเกิดเป็นเกาะ
    let deep = (0..W * H).find(|&i| w.map.elev[i] < SEA - 0.1 && i % W > 20 && i / W > 20).unwrap();
    let (x, y) = ((deep % W) as f32 + 0.5, (deep / W) as f32 + 0.5);
    let mut fire = w.clone();
    fire.cast(Power::Volcano, x, y).unwrap();
    assert!(fire.map.is_land(deep));
    // แม่น้ำไหลถึงน้ำเสมอ
    let mut wet = w.clone();
    let mut i = (0..W * H).rfind(|&i| w.map.is_land(i) && !w.map.is_river(i) && w.map.elev[i] > 0.48).unwrap();
    wet.cast(Power::River, (i % W) as f32 + 0.5, (i / W) as f32 + 0.5).unwrap();
    for _ in 0..400 {
        if !wet.map.is_land(i) {
            break;
        }
        assert!(wet.map.is_river(i), "แม่น้ำขาดตอน");
        let (dx, dy) = gw_world::map::DIRS[wet.map.flow[i] as usize];
        i = (i as i32 + dx + dy * W as i32) as usize;
    }
    assert!(!wet.map.is_land(i), "ไหลไม่ถึงทะเล");
    let count = |w: &World| w.map.res.iter().filter(|r| **r != Res::None).count();
    let (ore, _) = first_success(&w, Power::Ore);
    assert_eq!(count(&ore), count(&w) + 1);
}

#[test]
fn weather_strikes_what_it_says() {
    let w = world(3, 300);
    let (x, y) = at(&w, biggest(&w));
    let mut dry = w.clone();
    dry.cast(Power::Drought, x, y).unwrap();
    assert_eq!(dry.droughts.len(), w.droughts.len() + 1);
    dry.cast(Power::Rain, x, y).unwrap();
    assert_eq!(dry.droughts.len(), w.droughts.len(), "ฝนดับแล้งที่ผู้เล่นสร้างได้");
    let mut storm = w.clone();
    let nation = storm.cities[0].nation;
    storm.add_army(nation, 100.0, x, y);
    storm.cast(Power::Storm, x, y).unwrap();
    assert!(storm.units.iter().filter(|u| u.kind == UnitKind::Army && u.men > 30.0).count() == 0);
    let (wave, id) = first_success(&w, Power::Tsunami);
    let c = w.city(id).unwrap();
    assert!(wave.city(id).is_none_or(|a| a.pop <= c.pop));
    let inland = (0..W * H)
        .find(|&i| w.map.disc((i % W) as f32, (i / W) as f32, 11.0).all(|(j, _)| w.map.is_land(j)) && w.map.is_land(i));
    if let Some(i) = inland {
        let mut t = w.clone();
        assert_eq!(t.cast(Power::Tsunami, (i % W) as f32, (i / W) as f32), Err(CastError::NoTarget));
    }
    let mut dark = w.clone();
    dark.cast(Power::Eclipse, x, y).unwrap();
    let mean = |w: &World| w.map.boost.iter().map(|b| *b as f32).sum::<f32>();
    assert!(mean(&dark) < mean(&w));
    assert!(dark.cities.iter().zip(&w.cities).all(|(a, b)| a.fear > b.fear));
}

#[test]
fn gifts_help_people() {
    let mut w = world(3, 300);
    let id = biggest(&w);
    let (x, y) = at(&w, id);
    let c = w.city_mut(id).unwrap();
    c.pop = c.cap * 0.4;
    let pop = c.pop;
    w.cast(Power::Manna, x, y).unwrap();
    assert!(w.city(id).unwrap().pop > pop * 1.3);
    w.city_mut(id).unwrap().plague = 0.9;
    w.cast(Power::Elixir, x, y).unwrap();
    assert_eq!(w.city(id).unwrap().plague, 0.0);
    assert!(w.city(id).unwrap().immune_until > w.year + 100);
    let love = w.city(id).unwrap().love;
    w.cast(Power::Appear, x, y).unwrap();
    assert!(w.city(id).unwrap().love > love + 0.2 && w.city(id).unwrap().faith.is_some());
    let faiths = w.faiths.len();
    w.cast(Power::Prophet, x, y).unwrap();
    assert_eq!(w.faiths.len(), faiths + 1);
    let nation = w.city(id).unwrap().nation;
    assert_eq!(w.nation(nation).unwrap().faith, Some(faiths as u32));
}

#[test]
fn new_people_appear_where_asked() {
    let mut w = world(3, 100);
    let free = |w: &World, i: usize| {
        let (x, y) = ((i % W) as f32 + 0.5, (i / W) as f32 + 0.5);
        let mut t = w.clone();
        t.cast(Power::Tribe, x, y).ok().map(|()| t)
    };
    let nations = w.living().count();
    w = (0..W * H).step_by(37).find_map(|i| free(&w, i)).unwrap();
    assert_eq!(w.living().count(), nations + 1);
    let c = w.cities.last().unwrap();
    assert!(c.love > 0.7 && w.nations[c.nation as usize].age == 0);
    // ชี้ทาง: มีคนออกเดินทางแล้วไปตั้งเมืองตรงจุดนั้นจริง
    let home = at(&w, biggest(&w));
    let goal = w.map.disc(home.0, home.1, 14.0).map(|t| t.0).find_map(|i| {
        let mut t = w.clone();
        let spot = ((i % W) as u16, (i / W) as u16);
        t.cast(Power::Guide, spot.0 as f32 + 0.5, spot.1 as f32 + 0.5).ok().map(|()| (t, spot))
    });
    let (mut t, spot) = goal.unwrap();
    assert!((0..30).any(|_| {
        t.step();
        t.cities.iter().any(|c| c.spot() == spot)
    }));
}

#[test]
fn a_ward_keeps_armies_and_dragons_out() {
    let mut w = world(3, 300);
    let id = biggest(&w);
    let (x, y) = at(&w, id);
    w.cast(Power::Ward, x, y).unwrap();
    assert!(w.charmed(id, Charm::Ward));
    w.cast(Power::Dragon, x + 1.0, y).unwrap();
    let owner = w.city(id).unwrap().nation;
    for _ in 0..39 {
        w.step();
        assert!(w.beasts.iter().all(|b| b.last != Some(id)));
        assert_eq!(w.city(id).unwrap().nation, owner);
    }
    w.step();
    assert!(!w.charmed(id, Charm::Ward), "เกราะต้องหมดฤทธิ์");
}

#[test]
fn a_dragon_burns_cities_until_lightning_ends_it() {
    let mut w = world(3, 300);
    let (x, y) = at(&w, biggest(&w));
    for _ in 0..3 {
        w.cast(Power::Dragon, x, y).unwrap();
    }
    assert_eq!(w.cast(Power::Dragon, x, y), Err(CastError::NoTarget));
    w.beasts.truncate(1);
    let mut burnt = BTreeSet::new();
    let mut asked = false;
    for _ in 0..10 {
        w.step();
        burnt.extend(w.beasts[0].last);
        asked |= w.cities.iter().any(|c| c.prayer == Some(Prayer::Save));
    }
    assert!(burnt.len() >= 2 && asked);
    let (bx, by) = (w.beasts[0].x, w.beasts[0].y);
    w.devotion = 100.0;
    w.cast(Power::Lightning, bx, by).unwrap();
    assert!(w.beasts.is_empty());
    let mut old = world(3, 300);
    old.cast(Power::Dragon, x, y).unwrap();
    (0..23).for_each(|_| old.step());
    assert!(old.beasts.is_empty(), "มังกรต้องจากไปเอง");
}

#[test]
fn realms_can_be_steered() {
    let w = world(3, 900);
    let (made, id) = first_success(&w, Power::Friendship);
    let n = w.city(id).unwrap().nation;
    assert_eq!(made.with_stance(n, Stance::Ally).len(), w.with_stance(n, Stance::Ally).len() + 1);
    let (mut foes, id) = first_success(&w, Power::Provoke);
    let n = w.city(id).unwrap().nation;
    assert!(foes.with_stance(n, Stance::War).len() > w.with_stance(n, Stance::War).len());
    let (x, y) = at(&foes, id);
    foes.cast(Power::Peace, x, y).unwrap();
    assert!(foes.with_stance(n, Stance::War).is_empty());
    assert_eq!(foes.cast(Power::Peace, x, y), Err(CastError::NoTarget));

    let (split, id) = first_success(&w, Power::Revolt);
    assert_eq!(split.nations.len(), w.nations.len() + 1);
    assert_ne!(split.city(id).unwrap().nation, w.city(id).unwrap().nation);

    let id = biggest(&w);
    let n = w.city(id).unwrap().nation as usize;
    let (x, y) = at(&w, id);
    let mut t = w.clone();
    t.cast(Power::Sage, x, y).unwrap();
    assert_eq!(t.nations[n].ruler, 1.0);
    t.cast(Power::Soothe, x, y).unwrap();
    assert!(t.nations[n].traits.war < w.nations[n].traits.war);
    let calm = t.nations[n].traits.war;
    t.cast(Power::Embolden, x, y).unwrap();
    assert!(t.nations[n].traits.war > calm);
    // ลืมจนหมดได้โดยยุคไม่ค้าง
    let known = t.nations[n].known.count_ones();
    for k in 1..=known {
        t.devotion = 1000.0;
        t.cast(Power::Darkness, x, y).unwrap();
        let n = &t.nations[n];
        assert_eq!(n.known.count_ones(), known - k);
        assert!(n.known.trailing_ones() / 3 >= n.age as u32, "ยุค {} แต่รู้ {}", n.age, n.known.count_ones());
    }
    assert_eq!(t.cast(Power::Darkness, x, y), Err(CastError::NoTarget));
    (0..50).for_each(|_| t.step());
    assert_eq!(t.check(), Ok(()));
}

#[test]
fn wrath_hurts_and_judgement_spares_the_faithful() {
    let mut w = world(3, 300);
    let id = biggest(&w);
    let (x, y) = at(&w, id);
    let tile = w.city(id).unwrap().tile();
    let mut t = w.clone();
    t.cast(Power::Locusts, x, y).unwrap();
    assert!(t.map.boost[tile] < w.map.boost[tile] - 30);
    let mut t = w.clone();
    t.cast(Power::Fire, x, y).unwrap();
    assert!(t.city(id).unwrap().pop < w.city(id).unwrap().pop);
    let trees = |w: &World| w.map.wood.iter().map(|v| *v as u64).sum::<u64>();
    let grove = (0..W * H).max_by_key(|&i| w.map.wood[i]).unwrap();
    let mut t = w.clone();
    t.cast(Power::Fire, (grove % W) as f32 + 0.5, (grove / W) as f32 + 0.5).unwrap();
    assert!(trees(&t) + 5000 < trees(&w), "ไฟต้องลามในป่า");
    let mut t = w.clone();
    t.cast(Power::Curse, x, y).unwrap();
    let pop = t.city(id).unwrap().pop;
    (0..20).for_each(|_| t.step());
    assert!(t.city(id).is_none_or(|c| c.pop < pop * 0.8));

    let other = w.cities.iter().find(|c| c.id != id).unwrap().id;
    w.city_mut(id).unwrap().love = 0.9;
    w.city_mut(other).unwrap().love = 0.05;
    let (kept, lost) = (w.city(id).unwrap().pop, w.city(other).unwrap().pop);
    w.cast(Power::Judgement, x, y).unwrap();
    assert_eq!(w.city(id).unwrap().pop, kept);
    assert!(w.city(other).is_none_or(|c| c.pop < lost * 0.6));
}
