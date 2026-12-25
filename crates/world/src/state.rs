//! สถานะทั้งหมดของโลก และลำดับงานในหนึ่งปี

use crate::chronicle::{Event, EventKind};
use crate::faith::Faith;
use crate::life::{self, Life, Planet, Signal};
use crate::map::{H, Map, SEA, W};
use crate::names;
use crate::path::Sail;
use crate::power::Power;
use crate::rng::Rng;
use crate::tech::{self, DISCOVERIES};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// นิสัยของผู้คน ทุกค่าอยู่ใน 0..1
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Traits {
    pub war: f32,
    pub mind: f32,
    pub trade: f32,
    pub faith: f32,
    pub roam: f32,
}

impl Traits {
    pub fn list(&self) -> [(&'static str, f32); 5] {
        [("ดุดัน", self.war), ("ใฝ่รู้", self.mind), ("ค้าขาย", self.trade), ("ศรัทธา", self.faith), ("บุกเบิก", self.roam)]
    }
    fn random(rng: &mut Rng) -> Self {
        let mut one = || rng.between(0.1, 0.9);
        Traits { war: one(), mind: one(), trade: one(), faith: one(), roam: one() }
    }
    pub(crate) fn drift(mut self, rng: &mut Rng) -> Self {
        for v in [&mut self.war, &mut self.mind, &mut self.trade, &mut self.faith, &mut self.roam] {
            *v = (*v + rng.between(-0.25, 0.25)).clamp(0.05, 0.95);
        }
        self
    }
}

/// สิ่งที่ทำให้เมืองหรืออาณาจักรจบลง
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[repr(u8)]
pub enum Cause {
    War,
    Famine,
    Plague,
    Revolt,
    Divine,
}

impl Cause {
    pub const ALL: [Cause; 5] = [Cause::War, Cause::Famine, Cause::Plague, Cause::Revolt, Cause::Divine];
    pub fn name(self) -> &'static str {
        match self {
            Cause::War => "สงคราม",
            Cause::Famine => "ทุพภิกขภัย",
            Cause::Plague => "โรคระบาด",
            Cause::Revolt => "ความแตกแยก",
            Cause::Divine => "พิโรธจากฟ้า",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Prayer {
    Rain,
    Heal,
    Save,
}

impl Prayer {
    pub fn plea(self) -> &'static str {
        match self {
            Prayer::Rain => "ขอฝน",
            Prayer::Heal => "ขอให้หายจากโรค",
            Prayer::Save => "ขอให้รอดจากศัตรู",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct City {
    pub id: u32,
    pub name: String,
    pub x: u16,
    pub y: u16,
    pub nation: u32,
    /// อาณาจักรที่ก่อตั้ง
    pub founder: u32,
    pub born: i32,
    pub pop: f32,
    /// จำนวนคนที่ผืนดินรอบเมืองเลี้ยงได้
    pub cap: f32,
    pub love: f32,
    pub fear: f32,
    pub faith: Option<u32>,
    pub plague: f32,
    /// ปีที่ยังมีภูมิต้านโรค
    pub immune_until: i32,
    /// กำแพงและขวัญกำลังใจ 0..1 หมดแล้วเมืองแตก
    pub walls: f32,
    /// ผลจากพร ค่อยๆ หมดไป
    pub grace: f32,
    pub trade: f32,
    pub prayer: Option<Prayer>,
    pub prayer_until: i32,
    /// ความเสียหายสะสมล่าสุดตามสาเหตุ ใช้บอกว่าเมืองร้างเพราะอะไร
    pub hurt: [f32; 5],
}

impl City {
    pub fn tile(&self) -> usize {
        self.y as usize * W + self.x as usize
    }
    pub fn spot(&self) -> (u16, u16) {
        (self.x, self.y)
    }
    pub fn distance(&self, other: &City) -> f32 {
        let (dx, dy) = (self.x as f32 - other.x as f32, self.y as f32 - other.y as f32);
        (dx * dx + dy * dy).sqrt()
    }
    pub fn hunger(&self) -> f32 {
        (self.pop / self.cap.max(1.0) - 1.0).clamp(0.0, 1.0)
    }
    pub(crate) fn wound(&mut self, cause: Cause, lost_share: f32) {
        self.pop *= 1.0 - lost_share.clamp(0.0, 1.0);
        self.hurt[cause as usize] += lost_share;
    }
    pub(crate) fn worst(&self) -> Cause {
        *Cause::ALL.iter().max_by(|a, b| self.hurt[**a as usize].total_cmp(&self.hurt[**b as usize])).unwrap()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Fall {
    pub year: i32,
    pub cause: Cause,
    pub by: Option<u32>,
    pub why: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Nation {
    pub id: u32,
    pub name: String,
    pub style: u8,
    pub color: [u8; 3],
    pub traits: Traits,
    pub parent: Option<u32>,
    pub born: i32,
    pub capital: u32,
    pub age: u8,
    /// บิตละหนึ่งการค้นพบ ตามลำดับใน DISCOVERIES
    pub known: u32,
    pub focus: Option<u8>,
    pub progress: f32,
    pub stability: f32,
    pub weariness: f32,
    /// ฝีมือผู้ปกครองคนปัจจุบัน -1..1
    pub ruler: f32,
    pub faith: Option<u32>,
    /// ผลรวมจากเมือง คำนวณใหม่ทุกปี
    pub pop: f32,
    pub cities: u16,
    pub love: f32,
    pub fear: f32,
    pub hunger: f32,
    /// สิ่งแวดล้อมในเขตแดน บิตตาม tech::Need
    pub assets: u16,
    pub peak: (i32, f32),
    pub lost: [u16; 5],
    /// (ปี, ประชากร, จำนวนเมือง) ทุก 20 ปี
    pub history: Vec<(i32, f32, u16)>,
    /// พลังที่ผู้คนเคยเห็น ตามลำดับ Power::ALL
    #[serde(with = "crate::save::first_nine")]
    pub seen: [f32; Power::COUNT],
    pub fall: Option<Fall>,
}

impl Nation {
    pub fn knows(&self, discovery: usize) -> bool {
        self.known >> discovery & 1 == 1
    }
    pub fn title(&self) -> String {
        let big = self.cities >= 14;
        let rank = match self.age {
            0 | 1 => "เผ่า",
            2..=5 if big => "จักรวรรดิ",
            2..=5 => "อาณาจักร",
            _ if self.traits.war > 0.7 => "จักรวรรดิ",
            _ if big => "สหพันธ์",
            _ => "สาธารณรัฐ",
        };
        format!("{rank}{}", self.name)
    }
    pub fn might(&self) -> f32 {
        let known = (0..DISCOVERIES.len()).filter(|&d| self.knows(d));
        known.map(|d| DISCOVERIES[d].war).product::<f32>() * (0.8 + 0.4 * self.traits.war)
    }
    pub fn sail(&self) -> Sail {
        if self.knows(tech::OCEANS) {
            Sail::Ocean
        } else if self.knows(tech::SAILING) {
            Sail::Coast
        } else {
            Sail::No
        }
    }
    /// จำนวนเมืองที่ปกครองไหวโดยไม่สั่นคลอน
    pub fn reach(&self) -> f32 {
        [2.0, 4.0, 6.0, 8.0, 10.0, 13.0, 18.0, 26.0][self.age as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum UnitKind {
    Settlers,
    Army,
    Caravan,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Unit {
    pub id: u32,
    pub kind: UnitKind,
    pub nation: u32,
    pub path: Vec<(u16, u16)>,
    /// ตำแหน่งบน path และตำแหน่งเมื่อปีก่อน ใช้วาดให้ต่อเนื่อง
    pub at: f32,
    pub was: f32,
    pub men: f32,
    pub home: u32,
    pub target: Option<u32>,
    /// กำลังล้อมเมือง
    pub siege: bool,
}

impl Unit {
    pub fn place(&self, at: f32) -> (f32, f32) {
        let i = (at.max(0.0) as usize).min(self.path.len() - 1);
        let j = (i + 1).min(self.path.len() - 1);
        let f = (at - i as f32).clamp(0.0, 1.0);
        let (a, b) = (self.path[i], self.path[j]);
        (a.0 as f32 + (b.0 as f32 - a.0 as f32) * f + 0.5, a.1 as f32 + (b.1 as f32 - a.1 as f32) * f + 0.5)
    }
    pub fn pos(&self) -> (f32, f32) {
        self.place(self.at)
    }
    pub fn arrived(&self) -> bool {
        self.at >= (self.path.len() - 1) as f32
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Stance {
    Peace,
    Ally,
    War,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Relation {
    /// -100..100
    pub score: f32,
    pub stance: Stance,
    pub since: i32,
    /// พรมแดนที่ติดกัน 0..1
    pub border: f32,
    pub contact: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Drought {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub until: i32,
}

/// ผลค้างของพลังที่ติดอยู่กับเมือง
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Charm {
    Ward,
    Curse,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Spell {
    pub city: u32,
    pub charm: Charm,
    pub until: i32,
}

/// มังกรที่ผู้เล่นปลุกขึ้นมา
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Beast {
    pub x: f32,
    pub y: f32,
    /// ตำแหน่งเมื่อปีก่อน ใช้วาดให้ต่อเนื่อง
    pub was: (f32, f32),
    pub until: i32,
    /// เมืองที่เพิ่งเผา
    pub last: Option<u32>,
}

#[derive(Clone)]
pub struct World {
    pub seed: u64,
    pub year: i32,
    pub map: Map,
    pub rng: Rng,
    /// เรียงตาม id เสมอ
    pub cities: Vec<City>,
    /// ลำดับคือ id อาณาจักรที่ล่มแล้วยังอยู่ในรายการ
    pub nations: Vec<Nation>,
    pub units: Vec<Unit>,
    pub faiths: Vec<Faith>,
    pub relations: BTreeMap<(u32, u32), Relation>,
    pub droughts: Vec<Drought>,
    pub spells: Vec<Spell>,
    pub beasts: Vec<Beast>,
    pub events: Vec<Event>,
    /// จำนวนเหตุการณ์แต่ละชนิดตั้งแต่ต้น
    pub tally: [u32; EventKind::COUNT],
    /// แต้มศรัทธาที่ใช้พลังได้
    pub devotion: f32,
    /// ปีและอาณาจักรที่ปล่อยยานข้ามดวงดาวลำแรก
    pub star: Option<(i32, u32)>,
    /// (ปี, ประชากรโลก) ทุก 20 ปี
    pub census: Vec<(i32, f32)>,
    pub(crate) next_id: u32,
    pub(crate) borders_dirty: bool,
    /// จดหมาย ฤดูยาว โลกร้อน สัตว์ร้าย และบัญชีของผู้เล่น
    pub life: Life,
    /// เรื่องที่รอหน้าจอมาหยิบไปแสดง ไม่ได้บันทึกลงไฟล์
    pub signals: Vec<Signal>,
}

pub const PALETTE: [[u8; 3]; 20] = [
    [214, 64, 69],
    [66, 124, 214],
    [240, 183, 56],
    [138, 92, 206],
    [38, 166, 154],
    [236, 122, 52],
    [226, 106, 168],
    [104, 178, 72],
    [92, 198, 232],
    [168, 52, 98],
    [240, 224, 120],
    [84, 84, 178],
    [198, 136, 88],
    [176, 220, 106],
    [120, 44, 52],
    [242, 164, 148],
    [32, 108, 104],
    [196, 160, 232],
    [148, 122, 40],
    [226, 232, 238],
];

impl World {
    pub fn new(seed: u64) -> World {
        World::on(seed, Planet::Green)
    }

    pub fn on(seed: u64, planet: Planet) -> World {
        let mut world = World {
            seed,
            year: 0,
            map: Map::on(seed, planet),
            rng: Rng::new(seed ^ 0x57A2),
            cities: Vec::new(),
            nations: Vec::new(),
            units: Vec::new(),
            faiths: Vec::new(),
            relations: BTreeMap::new(),
            droughts: Vec::new(),
            spells: Vec::new(),
            beasts: Vec::new(),
            events: Vec::new(),
            tally: [0; EventKind::COUNT],
            devotion: 60.0,
            star: None,
            census: Vec::new(),
            next_id: 0,
            borders_dirty: true,
            life: Life { planet, ..Life::default() },
            signals: Vec::new(),
        };
        let tribes = world.rng.range(4, 7) as usize;
        let mut apart = 70.0;
        while world.nations.len() < tribes {
            // ดาวที่อยู่ยากต้องยอมรับที่ดินที่แย่ลงเรื่อยๆ
            if !world.new_tribe(apart, if apart > 9.0 { 5.0 } else { apart * 0.5 }) {
                apart *= 0.85;
            }
        }
        world.redraw_borders();
        world.sum_nations();
        world
    }

    pub fn step(&mut self) {
        self.year += 1;
        self.map.year(self.year);
        self.weather();
        self.live_cities();
        self.sum_nations();
        self.live_nations();
        self.live_relations();
        self.move_units();
        self.live_beasts();
        self.live_life();
        self.live_faiths();
        if self.year % 5 == 0 || (self.borders_dirty && self.year % 2 == 0) {
            self.redraw_borders();
        }
        self.sum_nations();
        if self.year % 20 == 0 {
            self.trim_events();
            self.census.push((self.year, self.population()));
        }
    }

    pub fn city_index(&self, id: u32) -> Option<usize> {
        self.cities.binary_search_by_key(&id, |c| c.id).ok()
    }
    pub fn city(&self, id: u32) -> Option<&City> {
        self.city_index(id).map(|i| &self.cities[i])
    }
    pub fn city_mut(&mut self, id: u32) -> Option<&mut City> {
        self.city_index(id).map(|i| &mut self.cities[i])
    }
    pub fn nation(&self, id: u32) -> Option<&Nation> {
        self.nations.get(id as usize)
    }
    pub fn living(&self) -> impl Iterator<Item = &Nation> {
        self.nations.iter().filter(|n| n.fall.is_none())
    }
    pub fn cities_of(&self, nation: u32) -> impl Iterator<Item = &City> {
        self.cities.iter().filter(move |c| c.nation == nation)
    }
    pub fn population(&self) -> f32 {
        self.cities.iter().map(|c| c.pop).sum()
    }
    /// ยุคที่ก้าวหน้าที่สุดของโลก
    pub fn age(&self) -> u8 {
        self.living().map(|n| n.age).max().unwrap_or(0)
    }
    pub fn relation(&self, a: u32, b: u32) -> Option<&Relation> {
        self.relations.get(&(a.min(b), a.max(b)))
    }
    pub(crate) fn relation_mut(&mut self, a: u32, b: u32) -> &mut Relation {
        let year = self.year;
        self.relations.entry((a.min(b), a.max(b))).or_insert(Relation {
            score: 0.0,
            stance: Stance::Peace,
            since: year,
            border: 0.0,
            contact: false,
        })
    }
    pub fn at_war(&self, a: u32, b: u32) -> bool {
        self.relation(a, b).is_some_and(|r| r.stance == Stance::War)
    }
    /// ทุกอาณาจักรที่มีท่าทีแบบนี้ต่อ `n`
    pub fn with_stance(&self, n: u32, stance: Stance) -> Vec<u32> {
        let pairs = self.relations.iter().filter(|(k, r)| r.stance == stance && (k.0 == n || k.1 == n));
        pairs.map(|(k, _)| if k.0 == n { k.1 } else { k.0 }).collect()
    }

    pub(crate) fn fresh_id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id - 1
    }

    pub(crate) fn free_color(&mut self) -> [u8; 3] {
        let free: Vec<[u8; 3]> = PALETTE.iter().copied().filter(|c| self.living().all(|n| n.color != *c)).collect();
        *self.rng.pick(if free.is_empty() { &PALETTE } else { &free })
    }

    /// เผ่าใหม่บนที่ดินดีซึ่งยังไม่มีเจ้าของ ห่างจากเมืองอื่นอย่างน้อย `apart`
    pub(crate) fn new_tribe(&mut self, apart: f32, richness: f32) -> bool {
        let mut best: Option<(f32, u16, u16)> = None;
        for _ in 0..300 {
            let (x, y) = (self.rng.range(6, W as i32 - 6) as u16, self.rng.range(6, H as i32 - 6) as u16);
            let i = y as usize * W + x as usize;
            let far = |c: &City| (c.x as f32 - x as f32).hypot(c.y as f32 - y as f32) >= apart;
            if !self.livable(i) || self.map.owner[i] != 0 || !self.cities.iter().all(far) {
                continue;
            }
            let score = self.site_score(x, y);
            if score > richness && best.is_none_or(|b| score > b.0) {
                best = Some((score, x, y));
            }
        }
        let Some((_, x, y)) = best else { return false };
        self.plant_tribe(x, y);
        true
    }

    /// เผ่าใหม่ยุคหินที่จุดนี้ คืน id ของเมืองแรก
    pub(crate) fn plant_tribe(&mut self, x: u16, y: u16) -> u32 {
        let id = self.nations.len() as u32;
        let used: Vec<u8> = self.living().map(|n| n.style).collect();
        let fresh: Vec<u8> = (0..names::STYLES).filter(|s| !used.contains(s)).collect();
        let style =
            if fresh.is_empty() { self.rng.range(0, names::STYLES as i32) as u8 } else { *self.rng.pick(&fresh) };
        let traits = Traits::random(&mut self.rng);
        let nation = self.blank_nation(id, style, traits, None);
        let title = nation.title();
        self.nations.push(nation);
        let pop = self.rng.between(50.0, 80.0);
        let city = self.add_city(id, x, y, pop);
        self.nations[id as usize].capital = city;
        self.tell(EventKind::Tribe, 2, (x, y), [Some(id), None], format!("{title}ตั้งถิ่นฐานแห่งแรก"));
        city
    }

    pub(crate) fn blank_nation(&mut self, id: u32, style: u8, traits: Traits, parent: Option<u32>) -> Nation {
        let nations = &self.nations;
        let name = names::realm(&mut self.rng, style, |s| nations.iter().any(|n| n.name == s));
        Nation {
            id,
            name,
            style,
            color: self.free_color(),
            traits,
            parent,
            born: self.year,
            capital: 0,
            age: 0,
            known: life::born_knowing(self.life.planet),
            focus: None,
            progress: 0.0,
            stability: 0.75,
            weariness: 0.0,
            ruler: 0.0,
            faith: None,
            pop: 0.0,
            cities: 0,
            love: 0.0,
            fear: 0.0,
            hunger: 0.0,
            assets: 0,
            peak: (self.year, 0.0),
            lost: [0; 5],
            history: Vec::new(),
            seen: [0.0; Power::COUNT],
            fall: None,
        }
    }

    pub(crate) fn livable(&self, i: usize) -> bool {
        self.map.is_land(i) && self.map.elev[i] < 0.745 && self.map.elev[i] > SEA
    }

    /// ตรวจว่าทุกตัวอ้างอิงยังชี้ไปที่ของที่มีอยู่จริง
    pub fn check(&self) -> Result<(), String> {
        let ensure = |ok: bool, what: String| if ok { Ok(()) } else { Err(what) };
        ensure(self.cities.windows(2).all(|w| w[0].id < w[1].id), "เมืองไม่เรียงตาม id".into())?;
        for c in &self.cities {
            let n = self.nation(c.nation).ok_or(format!("เมือง{}ไม่มีอาณาจักร", c.name))?;
            ensure(n.fall.is_none(), format!("เมือง{}อยู่กับอาณาจักรที่ล่มแล้ว", c.name))?;
            ensure(c.pop.is_finite() && c.pop > 0.0, format!("เมือง{}มีคน {}", c.name, c.pop))?;
            ensure(self.map.is_land(c.tile()), format!("เมือง{}อยู่ในน้ำ", c.name))?;
            ensure(c.faith.is_none_or(|f| (f as usize) < self.faiths.len()), "ศาสนาหาย".into())?;
            let sane = [c.love, c.fear, c.walls, c.plague, c.grace];
            ensure(sane.iter().all(|v| (0.0..=1.0).contains(v)), format!("เมือง{}ค่าเกินช่วง {sane:?}", c.name))?;
        }
        for (i, n) in self.nations.iter().enumerate() {
            ensure(n.id as usize == i, "id อาณาจักรไม่ตรง".into())?;
            if n.fall.is_none() {
                let ours = self.city(n.capital).is_some_and(|c| c.nation == n.id);
                ensure(ours, format!("{}ไม่มีเมืองหลวง", n.name))?;
                ensure((0.0..=1.0).contains(&n.stability), format!("{}เสถียรภาพ {}", n.name, n.stability))?;
            }
        }
        for u in &self.units {
            ensure(self.nations[u.nation as usize].fall.is_none(), "หน่วยของอาณาจักรที่ล่มแล้ว".into())?;
            ensure(!u.path.is_empty() && u.men.is_finite(), "หน่วยเสีย".into())?;
        }
        for (a, b) in self.relations.keys() {
            let both = [a, b].iter().all(|n| self.nations[**n as usize].fall.is_none());
            ensure(a < b && both, format!("ความสัมพันธ์ค้าง {a}-{b}"))?;
        }
        for &o in self.map.owner.iter().filter(|o| **o != 0) {
            ensure(self.nations[o as usize - 1].fall.is_none(), "ดินแดนของอาณาจักรที่ล่มแล้ว".into())?;
        }
        ensure(self.devotion.is_finite() && self.devotion >= 0.0, "ศรัทธาผิดปกติ".into())?;
        self.check_life()
    }
}
