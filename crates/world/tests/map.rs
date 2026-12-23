use gw_world::map::{Biome, DIRS, H, Map, Res, W};

#[test]
fn same_seed_same_map() {
    let (a, b) = (Map::generate(7), Map::generate(7));
    assert_eq!(a.elev, b.elev);
    assert_eq!(a.biome, b.biome);
    assert_eq!(a.flow, b.flow);
    assert_ne!(a.elev, Map::generate(8).elev);
}

#[test]
fn every_seed_has_a_livable_share_of_land() {
    for seed in 0..20 {
        let m = Map::generate(seed);
        let land = (0..W * H).filter(|&i| m.is_land(i)).count() as f32 / (W * H) as f32;
        assert!((0.25..0.60).contains(&land), "seed {seed}: {land}");
        let farmland = (0..W * H).filter(|&i| m.is_land(i) && m.food(i) > 0.7).count();
        assert!(farmland > 4000, "seed {seed}: {farmland}");
    }
}

#[test]
fn rivers_reach_water() {
    for seed in 0..20 {
        let m = Map::generate(seed);
        let mut rivers = 0;
        for start in (0..W * H).filter(|&i| m.flow[i] != 255) {
            rivers += 1;
            let mut i = start;
            let mut steps = 0;
            while m.is_land(i) {
                assert!(m.flow[i] < 8, "seed {seed}: แม่น้ำขาดกลางทาง");
                let (dx, dy) = DIRS[m.flow[i] as usize];
                i = m.idx((i % W) as i32 + dx, (i / W) as i32 + dy).unwrap();
                steps += 1;
                assert!(steps < W * H, "seed {seed}: แม่น้ำวน");
            }
        }
        assert!(rivers > 150, "seed {seed}: {rivers}");
    }
}

#[test]
fn every_resource_exists_on_land() {
    for seed in 0..20 {
        let m = Map::generate(seed);
        for r in Res::ALL {
            let spots: Vec<usize> = (0..W * H).filter(|&i| m.res[i] == r).collect();
            assert!(!spots.is_empty(), "seed {seed}: ไม่มี{}", r.name());
            assert!(spots.iter().all(|&i| m.is_land(i)));
        }
    }
}

/// ดาวแต่ละดวงต้องดูออกว่าเป็นดาวอะไรตั้งแต่แรกเห็น
#[test]
fn planets_look_like_their_names() {
    use gw_world::Planet;
    for seed in 0..6 {
        let share = |p: Planet, f: &dyn Fn(Biome) -> bool| {
            let m = Map::on(seed, p);
            let land: Vec<usize> = (0..W * H).filter(|i| m.is_land(*i)).collect();
            land.iter().filter(|i| f(m.biome[**i])).count() as f32 / land.len() as f32
        };
        let cold = |b: Biome| matches!(b, Biome::Snow | Biome::Tundra | Biome::Taiga | Biome::Mountain);
        let (ice, green) = (share(Planet::Ice, &cold), share(Planet::Green, &cold));
        assert!(ice > 0.62 && ice > green * 3.0, "{seed}: น้ำแข็ง {ice} เขียว {green}");
        // ต้องเหลือโอเอซิสพอให้คนอยู่ได้
        assert!(ice < 0.92, "{seed}: {ice}");
        let dry = |b: Biome| matches!(b, Biome::Desert | Biome::Savanna);
        assert!(share(Planet::Lava, &dry) > share(Planet::Green, &dry), "{seed}");
    }
}
