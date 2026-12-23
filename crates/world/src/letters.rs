//! จดหมายจากชาวโลกถึงเทพ คำตอบแต่ละข้อมีผลจริง และบางข้อกลายเป็นคำสัญญาที่ต้องลงมือทำเอง

use crate::cards::{Act, CARDS, Card, When};
use crate::life::{FoeKind, Signal};
use crate::power::{CastError, Power};
use crate::state::*;
use serde::{Deserialize, Serialize};

const MOST_LETTERS: usize = 3;
/// จำนวนปีที่คนรอคำตอบ
const PATIENCE: i32 = 90;
/// เรื่องที่เพิ่งเล่าไปเท่านี้ฉบับล่าสุดจะไม่ซ้ำ
const REMEMBERED: usize = 12;

/// ชื่อคนทั่วไปบนโลกนี้
pub const FOLK: [&str; 40] = [
    "มะลิ",
    "ทองอิน",
    "บุญมา",
    "ชบา",
    "สายหยุด",
    "เข้ม",
    "ปลาทู",
    "กล้า",
    "ใบตอง",
    "อุ่นเรือน",
    "มิ่ง",
    "หาญ",
    "จันทร์เจ้า",
    "ตะวัน",
    "ขวัญ",
    "เปรม",
    "ลำดวน",
    "พลอย",
    "สิงห์",
    "ช้อย",
    "แก้ว",
    "ดำเกิง",
    "หมึก",
    "ละออ",
    "ข้าวปั้น",
    "ฟักทอง",
    "คำแสน",
    "รุ้ง",
    "เทียน",
    "ไพลิน",
    "โต",
    "จิ๋ว",
    "สำลี",
    "ภูผา",
    "น้ำค้าง",
    "ชูใจ",
    "เมฆ",
    "กระถิน",
    "อิ่ม",
    "ดาวเรือง",
];

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Letter {
    pub id: u32,
    pub(crate) card: u8,
    pub city: u32,
    /// เมืองของอีกฝ่ายถ้าเป็นเรื่องระหว่างสองที่
    pub other: Option<u32>,
    pub who: String,
    /// ชื่อเมือง อาณาจักร และของอีกฝ่าย ตอนที่เขียน
    names: [String; 4],
    pub born: i32,
    pub until: i32,
}

/// สิ่งที่ผู้เล่นเห็นก่อนเลือกตอบ
pub struct Choice {
    pub label: String,
    pub cost: f32,
    /// งานที่ต้องทำเองหลังเลือกข้อนี้
    pub task: Option<String>,
}

impl Letter {
    fn card(&self) -> &'static Card {
        &CARDS[self.card as usize]
    }
    pub(crate) fn sound(&self) -> bool {
        (self.card as usize) < CARDS.len()
    }
    fn fill(&self, text: &str) -> String {
        let [city, nation, other, foreign] = &self.names;
        let text = text.replace("{who}", &self.who).replace("{city}", city).replace("{nation}", nation);
        text.replace("{other}", other).replace("{foreign}", foreign)
    }
    pub fn title(&self) -> &'static str {
        self.card().title
    }
    pub fn body(&self) -> String {
        self.fill(self.card().body)
    }
    pub fn from(&self) -> String {
        format!("{} เมือง{}", self.who, self.names[0])
    }
    pub fn options(&self) -> Vec<Choice> {
        let task = |acts: &[Act]| {
            acts.iter().find_map(|a| match a {
                Act::Promise(p, years) => Some(format!("ใช้{}ที่เมือง{}ภายใน {years} ปี", p.name(), self.names[0])),
                Act::Lost(years) => Some(format!("ตามหาเด็กแล้วหยิบกลับเมือง{}ภายใน {years} ปี", self.names[0])),
                _ => None,
            })
        };
        let choices = self.card().choices.iter();
        choices.map(|c| Choice { label: self.fill(c.label), cost: c.cost, task: task(c.acts) }).collect()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Task {
    /// ใช้พลังนี้ใกล้เมืองที่ขอ
    Cast(Power),
    /// หยิบเด็กหลงกลับบ้าน
    Carry,
}

/// คำสัญญาที่รอให้ลงมือทำ
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Deed {
    pub id: u32,
    pub city: u32,
    pub place: String,
    pub who: String,
    pub task: Task,
    pub until: i32,
    /// จุดที่ต้องไป เด็กหลงอยู่ตรงนี้
    pub spot: (f32, f32),
}

impl Deed {
    pub(crate) fn sound(&self) -> bool {
        !self.place.is_empty()
    }
    pub fn text(&self) -> String {
        match self.task {
            Task::Cast(p) => format!("{}ที่เมือง{}", p.name(), self.place),
            Task::Carry => format!("พาเด็กหลงกลับเมือง{}", self.place),
        }
    }
}

/// อารมณ์ของคำตอบ ใช้เลือกภาพและเสียง
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Kind,
    Cruel,
    /// กามเทพแผลงศร
    Romance,
    Promise,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Reply {
    pub text: String,
    pub tone: Tone,
    pub at: (f32, f32),
    pub other: Option<(f32, f32)>,
}

impl World {
    pub fn letter(&self, id: u32) -> Option<&Letter> {
        self.life.letters.iter().find(|l| l.id == id)
    }

    /// ตอบจดหมาย ถ้าแต้มไม่พอโลกต้องไม่เปลี่ยน
    pub fn answer(&mut self, id: u32, choice: usize) -> Result<Reply, CastError> {
        let k = self.life.letters.iter().position(|l| l.id == id).ok_or(CastError::NoTarget)?;
        let pick = self.life.letters[k].card().choices.get(choice).ok_or(CastError::NoTarget)?;
        if self.city(self.life.letters[k].city).is_none() {
            self.life.letters.remove(k);
            return Err(CastError::NoTarget);
        }
        if self.devotion < pick.cost {
            return Err(CastError::NotEnoughFaith);
        }
        let letter = self.life.letters.remove(k);
        self.devotion -= pick.cost;
        self.life.ledger.answered += 1;
        self.life.unread = 0;
        let spot = |w: &World, id: u32| w.city(id).map(|c| (c.x as f32 + 0.5, c.y as f32 + 0.5));
        let at = spot(self, letter.city).unwrap();
        let other = letter.other.and_then(|o| spot(self, o));
        pick.acts.iter().for_each(|a| self.act(a, &letter));
        self.sum_nations();
        if self.borders_dirty {
            self.redraw_borders();
        }
        let has = |f: fn(&Act) -> bool| pick.acts.iter().any(f);
        let tone = if has(|a| matches!(a, Act::Marry)) {
            Tone::Romance
        } else if has(|a| matches!(a, Act::Promise(..) | Act::Lost(_))) {
            Tone::Promise
        } else if has(|a| matches!(a, Act::Fear(_) | Act::War | Act::Split)) {
            Tone::Cruel
        } else {
            Tone::Kind
        };
        Ok(Reply { text: letter.fill(pick.reply), tone, at, other })
    }

    fn act(&mut self, act: &Act, letter: &Letter) {
        let id = letter.city;
        let Some(c) = self.city(id) else { return };
        let (nation, x, y) = (c.nation, c.x as f32 + 0.5, c.y as f32 + 0.5);
        let foreign = letter.other.and_then(|o| self.city(o)).map(|c| c.nation).filter(|n| *n != nation);
        match *act {
            Act::Love(v) => {
                let c = self.city_mut(id).unwrap();
                c.love = (c.love + v).clamp(0.0, 1.0);
            }
            Act::Fear(v) => self.awe(id, 0.0, v),
            Act::World(love, fear) => {
                for c in &mut self.cities {
                    c.love = (c.love + love).clamp(0.0, 1.0);
                    c.fear = (c.fear + fear).clamp(0.0, 1.0);
                }
            }
            Act::Grow(v) => {
                let c = self.city_mut(id).unwrap();
                c.pop = (c.pop * (1.0 + v)).max(c.pop.min(30.0));
            }
            Act::Harvest(v) => {
                let land: Vec<usize> = self.map.disc(x, y, 5.0).map(|t| t.0).filter(|i| self.map.is_land(*i)).collect();
                land.into_iter().for_each(|i| self.map.add_boost(i, v));
                self.map.version += 1;
            }
            Act::Cure => {
                let until = self.year + 60;
                let c = self.city_mut(id).unwrap();
                (c.plague, c.immune_until) = (0.0, until);
            }
            Act::Stable(v) => {
                let n = &mut self.nations[nation as usize];
                n.stability = (n.stability + v).clamp(0.0, 1.0);
            }
            Act::Grace => self.city_mut(id).unwrap().grace = 1.0,
            Act::Trade => self.city_mut(id).unwrap().trade = 1.5,
            Act::Inspire => self.inspire(nation),
            Act::Devotion(v) => self.devotion = (self.devotion + v).max(0.0),
            Act::Ward => self.enchant(id, Charm::Ward, 40),
            Act::Faith => {
                if self.nations[nation as usize].faith.is_none() {
                    self.found_faith(nation);
                }
            }
            Act::War => {
                if let Some(f) = foreign.filter(|f| !self.at_war(nation, *f)) {
                    self.declare_war(nation, f, "จดหมายที่เทพตอบ");
                }
            }
            Act::Marry => {
                let Some(f) = foreign else { return };
                if self.at_war(nation, f) {
                    self.make_peace(nation, f);
                }
                self.befriend(nation, f);
                let r = self.relation_mut(nation, f);
                r.score = r.score.max(75.0);
            }
            Act::Friend(v) => {
                if let Some(f) = foreign {
                    let r = self.relation_mut(nation, f);
                    r.score = (r.score + v).clamp(-100.0, 100.0);
                }
            }
            Act::Split => self.secede(nation, None),
            Act::Foe(kind) => {
                self.unleash(kind, id);
            }
            Act::Slay => self.slay_foes(x, y, 14.0, None),
            Act::Heat(v) => self.add_heat(v),
            Act::Promise(power, years) => self.promise(letter, Task::Cast(power), years, (x, y)),
            Act::Lost(years) => {
                let mut r = self.omen(31 + letter.id as u64);
                let far = (0..60).find_map(|_| {
                    let (a, d) = (r.between(0.0, std::f32::consts::TAU), r.between(6.0, 12.0));
                    let (cx, cy) = (x + a.cos() * d, y + a.sin() * d);
                    let i = self.map.idx(cx.floor() as i32, cy.floor() as i32)?;
                    (self.map.is_land(i) && self.map.owner[i] <= nation as u16 + 1).then_some((cx, cy))
                });
                // เกาะเล็กเกินจะหลงได้ เด็กแอบอยู่หลังบ้านนี่เอง
                let spot = far.unwrap_or((x + 1.2, y + 0.8));
                self.promise(letter, Task::Carry, years, spot);
            }
        }
    }

    fn promise(&mut self, letter: &Letter, task: Task, years: i32, spot: (f32, f32)) {
        let id = self.fresh_id();
        let (place, who) = (letter.names[0].clone(), letter.who.clone());
        self.life.deeds.push(Deed { id, city: letter.city, place, who, task, until: self.year + years, spot });
    }

    /// คำสัญญาลำดับที่ `k` สำเร็จ
    pub(crate) fn keep(&mut self, k: usize) {
        let d = self.life.deeds.remove(k);
        self.life.ledger.kept += 1;
        self.devotion += 22.0;
        let Some(c) = self.city_mut(d.city) else { return };
        c.love = (c.love + 0.25).min(1.0);
        c.grace = 1.0;
        let (nation, x, y) = (c.nation, c.x as f32 + 0.5, c.y as f32 + 0.5);
        if d.task == Task::Cast(Power::Lightning) {
            self.inspire(nation);
        }
        let text = match d.task {
            Task::Cast(_) => format!("{}แห่งเมือง{}ร้องไห้โฮ ท่านรักษาสัญญาจริงๆ", d.who, d.place),
            Task::Carry => format!("เด็กหลงกลับถึงเมือง{}แล้ว แม่กอดแน่นจนเด็กร้องว่าหายใจไม่ออก", d.place),
        };
        self.signal(Signal::Kept(text, x, y));
    }

    /// พลังที่เพิ่งใช้ตรงกับที่สัญญาไว้หรือไม่
    pub(crate) fn fulfil(&mut self, power: Power, x: f32, y: f32) {
        let reach = if power.worldwide() { f32::INFINITY } else { power.radius().max(3.0) + 1.0 };
        while let Some(k) = self.life.deeds.iter().position(|d| {
            d.task == Task::Cast(power) && (d.spot.0 - x).hypot(d.spot.1 - y) <= reach && self.city(d.city).is_some()
        }) {
            self.keep(k);
        }
    }

    pub(crate) fn live_letters(&mut self) {
        let year = self.year;
        let alive: Vec<u32> = self.cities.iter().map(|c| c.id).collect();
        let there = |id: u32| alive.binary_search(&id).is_ok();
        self.life.letters.retain(|l| there(l.city) && l.other.is_none_or(there));
        self.life.deeds.retain(|d| there(d.city));
        while let Some(k) = self.life.deeds.iter().position(|d| d.until <= year) {
            let d = self.life.deeds.remove(k);
            self.life.ledger.broken += 1;
            let c = self.city_mut(d.city).unwrap();
            c.love = (c.love - 0.12).max(0.0);
            let (x, y) = (c.x as f32 + 0.5, c.y as f32 + 0.5);
            let text = match d.task {
                Task::Cast(p) => format!("เมือง{}รอ{}จนเลิกรอ เทพผิดสัญญา", d.place, p.name()),
                Task::Carry => format!("เด็กหลงเดินกลับเมือง{}เองในที่สุด และเล่าให้ทุกคนฟังว่าไม่มีใครมาช่วย", d.place),
            };
            self.signal(Signal::Broken(text, x, y));
        }
        while let Some(k) = self.life.letters.iter().position(|l| l.until <= year) {
            let l = self.life.letters.remove(k);
            self.life.ledger.ignored += 1;
            self.life.unread = self.life.unread.saturating_add(1);
            let c = self.city_mut(l.city).unwrap();
            c.love = (c.love - 0.02).max(0.0);
        }
        if year < self.life.next_letter || self.life.letters.len() >= MOST_LETTERS || self.cities.is_empty() {
            return;
        }
        let mut r = self.omen(3);
        // เทพที่ไม่เคยตอบ คนก็เขียนหาน้อยลง
        let shy = 1.0 + 0.5 * self.life.unread.min(6) as f32;
        self.life.next_letter = year + (r.range(32, 56) as f32 * shy) as i32;
        let mut options: Vec<(usize, u32, Option<u32>)> = vec![];
        for _ in 0..10 {
            let city = &self.cities[r.range(0, self.cities.len() as i32) as usize];
            for (k, card) in CARDS.iter().enumerate() {
                if self.life.told.contains(&(k as u8)) {
                    continue;
                }
                if let Some(other) = self.suits(card, city) {
                    // เรื่องที่ตรงกับสถานการณ์มาก่อนเรื่องทั่วไป
                    let weight = if card.when == When::Any { 1 } else { 3 };
                    options.extend(std::iter::repeat_n((k, city.id, other), weight));
                }
            }
        }
        if options.is_empty() {
            return;
        }
        let first = options.iter().find(|o| CARDS[o.0].when == When::First).copied();
        let (card, city, other) = first.unwrap_or_else(|| *r.pick(&options));
        self.write_home(card, city, other, r.pick(&FOLK));
    }

    fn write_home(&mut self, card: usize, city: u32, other: Option<u32>, who: &str) {
        let id = self.fresh_id();
        let names = |c: Option<&City>| {
            c.map_or((String::new(), String::new()), |c| (c.name.clone(), self.nations[c.nation as usize].title()))
        };
        let (a, b) = (names(self.city(city)), names(other.and_then(|o| self.city(o))));
        self.life.told.push(card as u8);
        if self.life.told.len() > REMEMBERED {
            self.life.told.remove(0);
        }
        self.life.letters.push(Letter {
            id,
            card: card as u8,
            city,
            other,
            who: who.into(),
            names: [a.0, a.1, b.0, b.1],
            born: self.year,
            until: self.year + PATIENCE,
        });
        self.signal(Signal::Letter(id));
    }

    /// จดหมายนี้เหมาะกับเมืองนี้ตอนนี้หรือไม่ คืนเมืองอีกฝ่ายถ้าเรื่องต้องมี
    fn suits(&self, card: &Card, c: &City) -> Option<Option<u32>> {
        let n = &self.nations[c.nation as usize];
        if !(card.ages.0..=card.ages.1).contains(&n.age) {
            return None;
        }
        let foe = |k: FoeKind, reach: f32| {
            let near = |f: &crate::life::Foe| (f.x - c.x as f32).hypot(f.y - c.y as f32) < reach;
            self.life.foes.iter().any(|f| f.kind == k && near(f))
        };
        let ok = match card.when {
            When::Any => true,
            When::First => self.life.told.is_empty() && self.life.ledger.answered == 0 && self.life.past.is_empty(),
            When::Hungry => c.hunger() > 0.1 || self.map.boost[c.tile()] < -25,
            When::Sick => c.plague > 0.2,
            When::Loved => c.love > 0.45,
            When::Feared => c.fear > 0.3,
            When::Coast => self.map.disc(c.x as f32 + 0.5, c.y as f32 + 0.5, 3.0).any(|(i, _)| !self.map.is_land(i)),
            When::Winter => self.season() == Some(crate::life::SeasonKind::Winter),
            When::Bloom => self.season() == Some(crate::life::SeasonKind::Bloom),
            When::Hot => self.life.heat > 0.15 && self.life.planet != crate::life::Planet::Ice,
            When::Foe(k) => foe(k, 18.0),
            When::Shaky => n.stability < 0.45 && n.cities >= 4,
            When::On(p) => self.life.planet == p,
            When::Star => self.star.is_some(),
            When::Friendly | When::Fighting => {
                let stance = |s: Stance| (s == Stance::War) == (card.when == When::Fighting);
                let met = |c2: &&City| {
                    let r = self.relation(c.nation, c2.nation);
                    c2.nation != c.nation && r.is_some_and(|r| r.contact && stance(r.stance))
                };
                let near = self.cities.iter().filter(met).min_by(|a, b| a.distance(c).total_cmp(&b.distance(c)));
                return near.map(|o| Some(o.id));
            }
        };
        ok.then_some(None)
    }

    /// จดหมายทุกฉบับที่มี ใช้ในการทดสอบและเครื่องมือของผู้พัฒนา
    #[doc(hidden)]
    pub fn post(&mut self, card: usize, city: u32, other: Option<u32>) -> Option<u32> {
        (card < CARDS.len()).then_some(())?;
        self.write_home(card, city, other, FOLK[card % FOLK.len()]);
        self.life.letters.last().map(|l| l.id)
    }
}

/// จำนวนจดหมายต่างเรื่องทั้งหมด
pub const LETTERS: usize = CARDS.len();
