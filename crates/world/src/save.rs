//! แปลงโลกเป็นไบต์และกลับคืน ส่วนของแผนที่ที่ไม่เคยเปลี่ยนสร้างใหม่จากเลขตั้งต้น

use crate::chronicle::{Event, EventKind};
use crate::faith::Faith;
use crate::life::Life;
use crate::map::{H, Map, NO_FLOW, Res, W};
use crate::rng::Rng;
use crate::state::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const MAGIC: [u8; 4] = *b"PTKN";
/// เพิ่มเมื่อรูปแบบข้อมูลหรือตัวสร้างแผนที่เปลี่ยน ไฟล์เก่าจะเปิดไม่ได้แทนที่จะเพี้ยน
const VERSION: u8 = 3;
/// รุ่นก่อนมีพลัง 40 อย่าง เนื้อไฟล์เหมือนรุ่นปัจจุบันแต่ไม่มี [`Extra`] ต่อท้าย
const BEFORE_EXTRA: u8 = 1;
/// รุ่นก่อนมีจดหมายและดาวดวงอื่น ไม่มี [`Alive`] ต่อท้าย
const BEFORE_LIFE: u8 = 2;
const HEAD: usize = 13;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LoadError {
    NotASave,
    OtherVersion,
    Damaged,
}

#[derive(Serialize, Deserialize)]
struct Saved {
    seed: u64,
    year: i32,
    rng: Rng,
    elev: Vec<f32>,
    boost: Vec<i8>,
    wood: Vec<u8>,
    owner: Vec<u16>,
    land_use: Vec<u8>,
    drained: Vec<u32>,
    map_version: u32,
    cities: Vec<City>,
    nations: Vec<Nation>,
    units: Vec<Unit>,
    faiths: Vec<Faith>,
    relations: BTreeMap<(u32, u32), Relation>,
    droughts: Vec<Drought>,
    events: Vec<Event>,
    tally: [u32; EventKind::COUNT],
    devotion: f32,
    star: Option<(i32, u32)>,
    census: Vec<(i32, f32)>,
    next_id: u32,
    borders_dirty: bool,
}

/// สิ่งที่เพิ่มมาในรุ่น 2 ต่อท้าย [`Saved`] เพื่อให้ไฟล์รุ่น 1 ยังเปิดได้
#[derive(Default, Serialize, Deserialize)]
struct Extra {
    /// (อาณาจักร, พลัง, เคยเห็นเท่าไร) ของพลังลำดับที่ 9 ขึ้นไป
    seen: Vec<(u32, u8, f32)>,
    /// (ช่อง, อุณหภูมิ, ความชื้น)
    climate: Vec<(u32, i8, i8)>,
    /// (ช่อง, ทิศแม่น้ำ, แร่)
    remade: Vec<(u32, u8, u8)>,
    spells: Vec<Spell>,
    beasts: Vec<Beast>,
}

/// สิ่งที่เพิ่มมาในรุ่น 3 ต่อท้าย [`Extra`]
#[derive(Default, Serialize, Deserialize)]
struct Alive {
    life: Life,
    /// โลกร้อนที่แผนที่คิดไปแล้ว ตามหลังค่าใน `life` เล็กน้อย
    heat: f32,
}

/// พลัง 9 อย่างแรกอยู่ในตัวอาณาจักรตามรูปแบบเดิม ที่เหลืออยู่ใน [`Extra`]
pub(crate) mod first_nine {
    use crate::power::Power;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub const OLD: usize = 9;

    pub fn serialize<S: Serializer>(seen: &[f32; Power::COUNT], s: S) -> Result<S::Ok, S::Error> {
        let old: [f32; OLD] = std::array::from_fn(|k| seen[k]);
        old.serialize(s)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<[f32; Power::COUNT], D::Error> {
        let old = <[f32; OLD]>::deserialize(d)?;
        Ok(std::array::from_fn(|k| old.get(k).copied().unwrap_or(0.0)))
    }
}

fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xCBF2_9CE4_8422_2325, |h, b| (h ^ *b as u64).wrapping_mul(0x100_0000_01B3))
}

impl World {
    pub fn to_bytes(&self) -> Vec<u8> {
        let w = self.clone();
        let climate = (0..W * H).filter(|&i| w.map.warm[i] != 0 || w.map.damp[i] != 0);
        let extra = Extra {
            seen: (w.nations.iter())
                .flat_map(|n| n.seen.iter().enumerate().skip(first_nine::OLD).map(|(k, s)| (n.id, k as u8, *s)))
                .filter(|s| s.2 > 0.0)
                .collect(),
            climate: climate.map(|i| (i as u32, w.map.warm[i], w.map.damp[i])).collect(),
            remade: w.map.remade.iter().map(|&i| (i, w.map.flow[i as usize], w.map.res[i as usize] as u8)).collect(),
            spells: w.spells,
            beasts: w.beasts,
        };
        let alive = Alive { life: w.life, heat: w.map.heat };
        let saved = Saved {
            seed: w.seed,
            year: w.year,
            rng: w.rng,
            elev: w.map.elev,
            boost: w.map.boost,
            wood: w.map.wood,
            owner: w.map.owner,
            land_use: w.map.land_use,
            drained: w.map.drained,
            map_version: w.map.version,
            cities: w.cities,
            nations: w.nations,
            units: w.units,
            faiths: w.faiths,
            relations: w.relations,
            droughts: w.droughts,
            events: w.events,
            tally: w.tally,
            devotion: w.devotion,
            star: w.star,
            census: w.census,
            next_id: w.next_id,
            borders_dirty: w.borders_dirty,
        };
        let mut body = postcard::to_allocvec(&saved).expect("ข้อมูลในหน่วยความจำแปลงได้เสมอ");
        body.extend(postcard::to_allocvec(&extra).expect("ข้อมูลในหน่วยความจำแปลงได้เสมอ"));
        body.extend(postcard::to_allocvec(&alive).expect("ข้อมูลในหน่วยความจำแปลงได้เสมอ"));
        let mut out = Vec::with_capacity(body.len() + HEAD);
        out.extend(MAGIC);
        out.push(VERSION);
        out.extend(checksum(&body).to_le_bytes());
        out.extend(body);
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<World, LoadError> {
        if bytes.len() < HEAD || bytes[..4] != MAGIC {
            return Err(LoadError::NotASave);
        }
        if ![VERSION, BEFORE_LIFE, BEFORE_EXTRA].contains(&bytes[4]) {
            return Err(LoadError::OtherVersion);
        }
        let body = &bytes[HEAD..];
        if checksum(body).to_le_bytes() != bytes[5..HEAD] {
            return Err(LoadError::Damaged);
        }
        let (mut s, rest): (Saved, &[u8]) = postcard::take_from_bytes(body).map_err(|_| LoadError::Damaged)?;
        let (extra, rest): (Extra, &[u8]) = match bytes[4] {
            BEFORE_EXTRA => (Extra::default(), rest),
            _ => postcard::take_from_bytes(rest).map_err(|_| LoadError::Damaged)?,
        };
        let alive: Alive = match bytes[4] {
            BEFORE_EXTRA | BEFORE_LIFE => Alive { life: Life::joining(s.year), heat: 0.0 },
            _ => postcard::from_bytes(rest).map_err(|_| LoadError::Damaged)?,
        };
        let n = W * H;
        let sizes = [s.elev.len(), s.boost.len(), s.wood.len(), s.owner.len(), s.land_use.len()];
        if sizes.iter().any(|&len| len != n) {
            return Err(LoadError::Damaged);
        }
        let mut map = Map::on(s.seed, alive.life.planet);
        let changed: Vec<usize> = (0..n).filter(|&i| map.elev[i] != s.elev[i]).collect();
        map.elev = s.elev;
        if alive.heat != 0.0 {
            map.set_heat(alive.heat);
        }
        for &(i, warm, damp) in &extra.climate {
            let i = i as usize;
            if i >= n {
                return Err(LoadError::Damaged);
            }
            (map.warm[i], map.damp[i]) = (warm, damp);
            map.refresh(i);
        }
        changed.into_iter().for_each(|i| map.refresh(i));
        if s.drained.iter().any(|&i| i as usize >= n) {
            return Err(LoadError::Damaged);
        }
        for &i in &s.drained {
            (map.flow[i as usize], map.res[i as usize]) = (NO_FLOW, Res::None);
        }
        map.drained = s.drained;
        for &(i, flow, res) in &extra.remade {
            let known = Res::ALL.into_iter().find(|r| *r as u8 == res).unwrap_or(Res::None);
            if i as usize >= n || (flow != NO_FLOW && flow > 7) {
                return Err(LoadError::Damaged);
            }
            (map.flow[i as usize], map.res[i as usize]) = (flow, known);
            map.remade.insert(i);
        }
        for (nation, power, seen) in extra.seen {
            let slot = s.nations.get_mut(nation as usize).and_then(|n| n.seen.get_mut(power as usize));
            *slot.ok_or(LoadError::Damaged)? = seen;
        }
        (map.boost, map.wood, map.owner, map.land_use) = (s.boost, s.wood, s.owner, s.land_use);
        map.find_regions();
        map.version = s.map_version;
        let world = World {
            seed: s.seed,
            year: s.year,
            map,
            rng: s.rng,
            cities: s.cities,
            nations: s.nations,
            units: s.units,
            faiths: s.faiths,
            relations: s.relations,
            droughts: s.droughts,
            spells: extra.spells,
            beasts: extra.beasts,
            events: s.events,
            tally: s.tally,
            devotion: s.devotion,
            star: s.star,
            census: s.census,
            next_id: s.next_id,
            borders_dirty: s.borders_dirty,
            life: alive.life,
            signals: Vec::new(),
        };
        world.check().map_err(|_| LoadError::Damaged)?;
        Ok(world)
    }
}

/// ไฟล์จากรุ่นที่ปล่อยไปแล้วต้องเปิดได้ และเล่นต่อได้ตามปกติ
#[test]
fn saves_from_released_versions_still_open() {
    let mut w = World::new(6);
    (0..800).for_each(|_| w.step());
    let new = w.to_bytes();
    let size = |v: Vec<u8>| v.len();
    let alive = size(postcard::to_allocvec(&Alive { life: w.life.clone(), heat: w.map.heat }).unwrap());
    let (_, rest): (Saved, &[u8]) = postcard::take_from_bytes(&new[HEAD..]).unwrap();
    for (version, cut) in [(BEFORE_LIFE, alive), (BEFORE_EXTRA, rest.len())] {
        let body = &new[HEAD..new.len() - cut];
        let old = [&MAGIC[..], &[version], &checksum(body).to_le_bytes(), body].concat();
        let mut again = World::from_bytes(&old).unwrap();
        assert_eq!((again.year, again.cities.len()), (w.year, w.cities.len()));
        assert_eq!(again.life, Life::joining(w.year));
        (0..200).for_each(|_| again.step());
        again.check().unwrap();
        assert!(!again.life.letters.is_empty() || again.life.ledger.ignored > 0);
    }
}
