//! แปลงโลกเป็นไบต์และกลับคืน ส่วนของแผนที่ที่ไม่เคยเปลี่ยนสร้างใหม่จากเลขตั้งต้น

use crate::chronicle::{Event, EventKind};
use crate::faith::Faith;
use crate::map::{H, Map, NO_FLOW, Res, W};
use crate::rng::Rng;
use crate::state::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const MAGIC: [u8; 4] = *b"PTKN";
/// เพิ่มเมื่อรูปแบบข้อมูลหรือตัวสร้างแผนที่เปลี่ยน ไฟล์เก่าจะเปิดไม่ได้แทนที่จะเพี้ยน
const VERSION: u8 = 1;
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

fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xCBF2_9CE4_8422_2325, |h, b| (h ^ *b as u64).wrapping_mul(0x100_0000_01B3))
}

impl World {
    pub fn to_bytes(&self) -> Vec<u8> {
        let w = self.clone();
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
        let body = postcard::to_allocvec(&saved).expect("ข้อมูลในหน่วยความจำแปลงได้เสมอ");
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
        if bytes[4] != VERSION {
            return Err(LoadError::OtherVersion);
        }
        let body = &bytes[HEAD..];
        if checksum(body).to_le_bytes() != bytes[5..HEAD] {
            return Err(LoadError::Damaged);
        }
        let s: Saved = postcard::from_bytes(body).map_err(|_| LoadError::Damaged)?;
        let n = W * H;
        let sizes = [s.elev.len(), s.boost.len(), s.wood.len(), s.owner.len(), s.land_use.len()];
        if sizes.iter().any(|&len| len != n) {
            return Err(LoadError::Damaged);
        }
        let mut map = Map::generate(s.seed);
        let changed: Vec<usize> = (0..n).filter(|&i| map.elev[i] != s.elev[i]).collect();
        map.elev = s.elev;
        changed.into_iter().for_each(|i| map.refresh(i));
        if s.drained.iter().any(|&i| i as usize >= n) {
            return Err(LoadError::Damaged);
        }
        for &i in &s.drained {
            (map.flow[i as usize], map.res[i as usize]) = (NO_FLOW, Res::None);
        }
        map.drained = s.drained;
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
            events: s.events,
            tally: s.tally,
            devotion: s.devotion,
            star: s.star,
            census: s.census,
            next_id: s.next_id,
            borders_dirty: s.borders_dirty,
        };
        world.check().map_err(|_| LoadError::Damaged)?;
        Ok(world)
    }
}
