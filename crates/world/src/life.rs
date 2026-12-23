//! เรื่องที่ทำให้โลกตอบโต้ผู้เล่น: ฤดูยาว โลกร้อน สัตว์ร้าย มือเทพ และการออกไปดาวดวงอื่น
//! สุ่มจากเลขโลกกับปีโดยตรง ไม่แตะเลขสุ่มหลักของประวัติศาสตร์

use crate::chronicle::EventKind;
use crate::letters::{Deed, Letter};
use crate::map::{H, SEA, W};
use crate::power::Power;
use crate::rng::Rng;
use crate::state::*;
use crate::tech;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Planet {
    #[default]
    Green,
    Ice,
    Lava,
    Ocean,
}

impl Planet {
    pub const ALL: [Planet; 4] = [Planet::Green, Planet::Ice, Planet::Lava, Planet::Ocean];
    pub fn name(self) -> &'static str {
        match self {
            Planet::Green => "ดาวเขียว",
            Planet::Ice => "ดาวน้ำแข็ง",
            Planet::Lava => "ดาวลาวา",
            Planet::Ocean => "ดาวสมุทร",
        }
    }
    pub fn gist(self) -> &'static str {
        match self {
            Planet::Green => "อากาศดี ดินดี ฟ้าสีคุ้นตา เริ่มใหม่อย่างสบายใจ",
            Planet::Ice => "หิมะคลุมเกือบทั้งดาว มีโอเอซิสจากน้ำพุร้อน ฤดูหนาวมาบ่อยและอยู่นาน โลกร้อนที่นี่เป็นข่าวดี",
            Planet::Lava => "ทะเลเป็นลาวา แผ่นดินปะทุเองเป็นระยะ แต่เถ้าภูเขาไฟทำให้ดินอุดม",
            Planet::Ocean => "มีแต่เกาะเล็กเกาะน้อย ทุกเผ่าต่อเรือเป็นตั้งแต่เกิด พายุใหญ่เข้าฝั่งเสมอ",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum SeasonKind {
    Winter,
    Bloom,
}

/// ฤดูที่ยาวหลายปี ปีในเกมผ่านเร็วเกินกว่าจะเห็นฤดูปกติ
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Season {
    pub kind: SeasonKind,
    pub since: i32,
    pub until: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum FoeKind {
    Wolves,
    Vine,
    Saucer,
}

impl FoeKind {
    pub fn name(self) -> &'static str {
        match self {
            FoeKind::Wolves => "ฝูงหมาป่า",
            FoeKind::Vine => "หนวดยักษ์",
            FoeKind::Saucer => "จานบิน",
        }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Foe {
    pub id: u32,
    pub kind: FoeKind,
    pub x: f32,
    pub y: f32,
    /// ตำแหน่งเมื่อปีก่อน ใช้วาดให้ต่อเนื่อง
    pub was: (f32, f32),
    pub until: i32,
    /// เมืองที่เพิ่งไปก่อเรื่อง
    pub last: Option<u32>,
}

/// บัญชีของเทพ ใช้เขียนบทสรุป
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Ledger {
    /// จำนวนครั้งที่ใช้พลังแต่ละอย่าง ตามลำดับ Power::ALL
    pub casts: Vec<u32>,
    pub answered: u32,
    pub ignored: u32,
    pub kept: u32,
    pub broken: u32,
    pub carried: u32,
    pub drowned: u32,
    pub slain: u32,
    pub hottest: f32,
    pub recalled: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum End {
    /// ปล่อยให้มนุษย์เป็นอิสระ
    Free,
    /// ตามไปดูแลถึงดาวดวงใหม่
    Follow,
    /// เรียกยานกลับ ไม่ถือเป็นตอนจบ
    Recall,
}

/// โลกเก่าที่ผู้เล่นจากมา
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Past {
    pub planet: Planet,
    pub seed: u64,
    pub years: i32,
    pub title: String,
    pub crew: String,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Life {
    pub planet: Planet,
    pub season: Option<Season>,
    /// ปีที่ฤดูยาวครั้งถัดไปเริ่มได้
    pub(crate) season_rest: i32,
    /// โลกร้อน 0 ปกติ 1 เดือดจัด
    pub heat: f32,
    /// ทะเลสูงขึ้นมาแล้วกี่ขั้น
    pub sea_rise: u8,
    pub foes: Vec<Foe>,
    pub letters: Vec<Letter>,
    pub deeds: Vec<Deed>,
    /// จดหมายที่เพิ่งเคยได้ กันเรื่องซ้ำ
    pub(crate) told: Vec<u8>,
    pub(crate) next_letter: i32,
    /// เมินติดกันกี่ฉบับ ยิ่งเมินคนยิ่งเขียนมาน้อยลง
    pub(crate) unread: u8,
    /// ปีที่การหยิบคนจะทำให้ปลื้มได้อีกครั้ง
    pub(crate) hand_ready: i32,
    pub ledger: Ledger,
    pub ending: Option<(i32, End)>,
    pub past: Vec<Past>,
}

impl Life {
    /// โลกเก่าที่เพิ่งได้ระบบนี้ เรื่องต่างๆ เริ่มนับจากปีปัจจุบัน
    pub(crate) fn joining(year: i32) -> Life {
        Life { season_rest: year + 45, next_letter: year + 6, ..Life::default() }
    }
}

impl Default for Life {
    fn default() -> Life {
        Life {
            planet: Planet::Green,
            season: None,
            season_rest: 45,
            heat: 0.0,
            sea_rise: 0,
            foes: vec![],
            letters: vec![],
            deeds: vec![],
            told: vec![],
            next_letter: 9,
            unread: 0,
            hand_ready: 0,
            ledger: Ledger::default(),
            ending: None,
            past: vec![],
        }
    }
}

/// เรื่องที่เพิ่งเกิด ให้หน้าจอหยิบไปแสดง ไม่ได้บันทึกลงไฟล์
#[derive(Clone, PartialEq, Debug)]
pub enum Signal {
    Letter(u32),
    /// สัญญาสำเร็จหรือล้มเหลว ข้อความ และตำแหน่ง
    Kept(String, f32, f32),
    Broken(String, f32, f32),
    FoeCame(FoeKind, f32, f32),
    FoeBit(FoeKind, f32, f32),
    FoeDied(FoeKind, f32, f32),
    Season(SeasonKind),
    Thaw(SeasonKind),
    Flood(u8),
    Erupt(f32, f32),
    Gale(f32, f32),
}

/// สิ่งที่มือเทพกำลังหยิบอยู่
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Held {
    /// ชาวเมืองจากเมืองนี้
    Folk(u32),
    Foe(u32),
    /// เด็กหลงในสัญญาลำดับ id นี้
    Child(u32),
}

/// ผลของการวางลง
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Landing {
    /// ลงที่บ้านตัวเอง
    Home,
    /// ย้ายไปอยู่เมืองอื่น
    Moved(u32),
    /// กลางแดนร้าง เดินกลับเอง
    Wild,
    Drowned,
    /// เด็กหลงถึงบ้านแล้ว
    Found,
    FoeMoved,
    FoeDead,
}

const FUSION: usize = 22;
const STARSHIP: usize = 23;
const MOST_FOES: usize = 4;
/// ระดับโลกร้อนที่ทะเลหนุนขึ้นแต่ละขั้น
const FLOODS: [f32; 4] = [0.25, 0.45, 0.65, 0.85];

impl World {
    /// เลขสุ่มของปีนี้สำหรับเรื่องหนึ่งโดยเฉพาะ
    pub(crate) fn omen(&self, salt: u64) -> Rng {
        Rng::new(self.seed ^ (self.year as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ salt.wrapping_mul(0xD1B5_4A32))
    }

    pub(crate) fn signal(&mut self, s: Signal) {
        // ไม่มีใครมาหยิบไป เช่นโลกฉากหลังของเมนู
        if self.signals.len() >= 48 {
            self.signals.clear();
        }
        self.signals.push(s);
    }

    pub(crate) fn live_life(&mut self) {
        self.live_season();
        self.live_heat();
        self.live_foes();
        self.live_planet();
        self.live_letters();
    }

    pub fn season(&self) -> Option<SeasonKind> {
        self.life.season.map(|s| s.kind)
    }

    /// ตัวคูณอาหารจากฤดูยาว ยิ่งก้าวหน้ายิ่งทนหนาว
    pub(crate) fn season_food(&self, age: u8) -> f32 {
        match self.season() {
            Some(SeasonKind::Winter) => [0.72, 0.74, 0.78, 0.8, 0.82, 0.86, 0.92, 0.96][age as usize],
            Some(SeasonKind::Bloom) => 1.14,
            None => 1.0,
        }
    }

    pub(crate) fn begin_season(&mut self, kind: SeasonKind, years: i32) {
        self.life.season = Some(Season { kind, since: self.year, until: self.year + years });
        let text = match kind {
            SeasonKind::Winter => "เหมันต์ยาวมาเยือน หิมะตกไม่หยุดทั่วทั้งโลก",
            SeasonKind::Bloom => "วสันต์ทองมาถึง ดอกไม้บานพร้อมกันทั้งโลก",
        };
        self.tell(EventKind::Miracle, 3, self.heart_spot(), [None, None], text.into());
        self.signal(Signal::Season(kind));
    }

    fn heart_spot(&self) -> (u16, u16) {
        let big = self.cities.iter().max_by(|a, b| a.pop.total_cmp(&b.pop));
        big.map_or((W as u16 / 2, H as u16 / 2), |c| c.spot())
    }

    fn live_season(&mut self) {
        if let Some(s) = self.life.season {
            if self.year >= s.until {
                self.life.season = None;
                self.life.season_rest = self.year + if self.life.planet == Planet::Ice { 45 } else { 110 };
                self.signal(Signal::Thaw(s.kind));
            }
            return;
        }
        if self.year < self.life.season_rest || self.cities.is_empty() {
            return;
        }
        let mut r = self.omen(1);
        let (winter, bloom) = if self.life.planet == Planet::Ice { (0.03, 0.012) } else { (0.009, 0.007) };
        let roll = r.f32();
        if roll < winter {
            let years = r.range(12, 22);
            self.begin_season(SeasonKind::Winter, years);
        } else if roll < winter + bloom {
            let years = r.range(10, 18);
            self.begin_season(SeasonKind::Bloom, years);
        }
    }

    /// ไออุ่นไล่ฤดูหนาว ลมหนาวตัดฤดูดอกไม้
    pub(crate) fn push_season(&mut self, kind: SeasonKind, years: i32) {
        if let Some(s) = self.life.season.as_mut().filter(|s| s.kind == kind) {
            s.until -= years;
        }
    }

    pub(crate) fn add_heat(&mut self, by: f32) {
        self.life.heat = (self.life.heat + by).clamp(0.0, 1.0);
    }

    fn live_heat(&mut self) {
        let smoky: f32 = (self.living())
            .filter(|n| n.age >= 6 && !n.knows(FUSION))
            .map(|n| n.cities as f32 * if n.age == 6 { 1.0 } else { 1.3 })
            .sum();
        // ป่าและทะเลดูดกลับช้าๆ
        self.add_heat(smoky.powf(0.75) * 2.8e-5 - self.life.heat * 0.0016);
        self.life.ledger.hottest = self.life.ledger.hottest.max(self.life.heat);
        if (self.life.heat - self.map.heat).abs() > 0.04 {
            self.map.set_heat(self.life.heat);
            self.borders_dirty = true;
        }
        let step = self.life.sea_rise as usize;
        // น้ำแข็งที่ละลายบนดาวน้ำแข็งกลับเป็นข่าวดี
        if step < FLOODS.len() && self.life.heat > FLOODS[step] && self.life.planet != Planet::Ice {
            self.life.sea_rise += 1;
            self.flood(self.life.sea_rise);
        }
    }

    /// ทะเลหนุนกินชายฝั่งต่ำ แต่ละเมืองก่อเขื่อนกันตัวเองไว้ได้
    fn flood(&mut self, step: u8) {
        let line = SEA + 0.0052 + 0.0016 * step as f32;
        let dry: Vec<(f32, f32)> = self.cities.iter().map(|c| (c.x as f32, c.y as f32)).collect();
        let low: Vec<usize> = (0..W * H)
            .filter(|&i| self.map.is_land(i) && self.map.elev[i] < line)
            .filter(|&i| self.map.around(i).any(|j| !self.map.is_land(j)))
            .filter(|&i| {
                let (x, y) = ((i % W) as f32, (i / W) as f32);
                dry.iter().all(|c| (c.0 - x).hypot(c.1 - y) > 1.6)
            })
            .collect();
        for &i in &low {
            self.map.elev[i] = SEA - 0.002;
            self.map.refresh(i);
        }
        self.map.find_regions();
        self.map.version += 1;
        self.borders_dirty = true;
        let text = format!("โลกร้อนจนน้ำทะเลหนุนสูง แผ่นดินชายฝั่งจมหายไป {} แห่ง", low.len());
        let spot = low.first().map_or(self.heart_spot(), |i| ((i % W) as u16, (i / W) as u16));
        self.tell(EventKind::Miracle, 3, spot, [None, None], text);
        self.signal(Signal::Flood(step));
    }

    fn live_planet(&mut self) {
        let mut r = self.omen(5);
        match self.life.planet {
            Planet::Lava if r.chance(0.022) => {
                let (x, y) = (r.range(8, W as i32 - 8) as f32, r.range(8, H as i32 - 8) as f32);
                if !self.map.is_land(y as usize * W + x as usize) {
                    return;
                }
                for (i, d) in self.map.disc(x, y, 6.0) {
                    self.map.add_boost(i, if d < 2.6 { -90 } else { 60 });
                    if d < 2.6 {
                        self.map.wood[i] = 0;
                    }
                }
                self.map.version += 1;
                self.maul(x, y, 3.0, 0.12);
                self.signal(Signal::Erupt(x, y));
            }
            Planet::Ocean if r.chance(0.025) && !self.cities.is_empty() => {
                let c = &self.cities[r.range(0, self.cities.len() as i32) as usize];
                let (x, y) = (c.x as f32 + 0.5, c.y as f32 + 0.5);
                for (i, _) in self.map.disc(x, y, 5.0) {
                    self.map.add_boost(i, -18);
                }
                self.map.version += 1;
                self.maul(x, y, 4.0, 0.06);
                self.signal(Signal::Gale(x, y));
            }
            _ => {}
        }
    }

    /// ธรรมชาติทำร้ายเมืองในวง ไม่ใช่ฝีมือเทพจึงไม่มีใครกลัวคุณขึ้น
    fn maul(&mut self, x: f32, y: f32, r: f32, share: f32) {
        for c in &mut self.cities {
            if (c.x as f32 + 0.5 - x).hypot(c.y as f32 + 0.5 - y) <= r {
                c.pop = (c.pop * (1.0 - share)).max(c.pop.min(30.0));
                c.walls = (c.walls - share * 1.5).max(0.2);
            }
        }
    }

    pub fn foe(&self, id: u32) -> Option<&Foe> {
        self.life.foes.iter().find(|f| f.id == id)
    }

    pub(crate) fn unleash(&mut self, kind: FoeKind, near: u32) -> bool {
        if self.life.foes.len() >= MOST_FOES {
            return false;
        }
        let Some(c) = self.city(near) else { return false };
        let (cx, cy, name, spot, nation) = (c.x as f32 + 0.5, c.y as f32 + 0.5, c.name.clone(), c.spot(), c.nation);
        let mut r = self.omen(17 + near as u64);
        let far = match kind {
            FoeKind::Wolves => (7.0, 11.0),
            FoeKind::Vine => (2.2, 3.2),
            FoeKind::Saucer => (14.0, 22.0),
        };
        let place = (0..40).find_map(|_| {
            let (a, d) = (r.between(0.0, std::f32::consts::TAU), r.between(far.0, far.1));
            let (x, y) = (cx + a.cos() * d, cy + a.sin() * d);
            let i = self.map.idx(x.floor() as i32, y.floor() as i32)?;
            let lonely = self.cities.iter().all(|c| (c.x as f32 + 0.5 - x).hypot(c.y as f32 + 0.5 - y) > 1.9);
            (kind == FoeKind::Saucer || (self.map.is_land(i) && lonely)).then_some((x, y))
        });
        let Some((x, y)) = place else { return false };
        let years = match kind {
            FoeKind::Wolves => 14,
            FoeKind::Vine => 16,
            FoeKind::Saucer => 18,
        };
        let id = self.fresh_id();
        self.life.foes.push(Foe { id, kind, x, y, was: (x, y), until: self.year + years, last: None });
        let text = match kind {
            FoeKind::Wolves => format!("ฝูงหมาป่าหิวโซออกล่าแถบเมือง{name}"),
            FoeKind::Vine => format!("หนวดยักษ์แทงทะลุพื้นดินข้างเมือง{name}"),
            FoeKind::Saucer => format!("จานบินโผล่เหนือฟ้าแถบเมือง{name}"),
        };
        self.tell(EventKind::Miracle, 2, spot, [Some(nation), None], text);
        self.signal(Signal::FoeCame(kind, x, y));
        true
    }

    fn live_foes(&mut self) {
        let mut r = self.omen(2);
        let (roll, pick) = (r.f32(), r.f32());
        let count = |w: &World, k: FoeKind| w.life.foes.iter().filter(|f| f.kind == k).count();
        let fits = |w: &World, lo: u8, hi: u8| -> Vec<u32> {
            let ok = |c: &&City| (lo..=hi).contains(&w.nations[c.nation as usize].age) && !w.charmed(c.id, Charm::Ward);
            w.cities.iter().filter(ok).map(|c| c.id).collect()
        };
        let plan = match roll {
            v if v < 0.017 && self.year > 24 => Some((FoeKind::Wolves, 0, 1)),
            v if (0.02..0.026).contains(&v) => Some((FoeKind::Vine, 2, 5)),
            v if (0.03..0.041).contains(&v) => Some((FoeKind::Saucer, 6, 7)),
            _ => None,
        };
        if let Some((kind, lo, hi)) = plan
            && count(self, kind) == 0
        {
            let homes = fits(self, lo, hi);
            if !homes.is_empty() {
                self.unleash(kind, homes[(pick * homes.len() as f32) as usize % homes.len()]);
            }
        }
        for k in 0..self.life.foes.len() {
            let f = self.life.foes[k].clone();
            self.life.foes[k].was = (f.x, f.y);
            let away = |c: &City| (c.x as f32 + 0.5 - f.x).hypot(c.y as f32 + 0.5 - f.y);
            let open = self.cities.iter().filter(|c| !self.charmed(c.id, Charm::Ward));
            let open = open.filter(|c| f.kind == FoeKind::Vine || Some(c.id) != f.last);
            let near = open.min_by(|a, b| away(a).total_cmp(&away(b))).map(|c| (c.id, away(c), c.spot()));
            let Some((id, d, spot)) = near else { continue };
            let (speed, reach, share, walls) = match f.kind {
                FoeKind::Wolves => (1.7, 1.6, 0.06, 0.05),
                FoeKind::Vine => (0.0, 4.2, 0.02, 0.12),
                FoeKind::Saucer => (4.0, 0.6, 0.035, 0.0),
            };
            if d > reach {
                let step = (speed / d).min(1.0);
                let (x, y) = (f.x + (spot.0 as f32 + 0.5 - f.x) * step, f.y + (spot.1 as f32 + 0.5 - f.y) * step);
                let i = (y.max(0.0) as usize).min(H - 1) * W + (x.max(0.0) as usize).min(W - 1);
                // หมาป่าว่ายน้ำไม่เป็น วนอยู่ริมฝั่ง
                if f.kind == FoeKind::Saucer || self.map.is_land(i) {
                    (self.life.foes[k].x, self.life.foes[k].y) = (x, y);
                }
                continue;
            }
            self.life.foes[k].last = Some(id);
            let c = self.city_mut(id).unwrap();
            c.pop = (c.pop * (1.0 - share)).max(c.pop.min(30.0));
            c.walls = (c.walls - walls).max(0.1);
            self.signal(Signal::FoeBit(f.kind, f.x, f.y));
        }
        let year = self.year;
        self.life.foes.retain(|f| f.until > year);
    }

    /// ปราบสัตว์ร้ายในวง เมืองใกล้ๆ ซาบซึ้ง
    pub(crate) fn slay_foes(&mut self, x: f32, y: f32, r: f32, only: Option<FoeKind>) {
        let hit = |f: &Foe| {
            let size = if f.kind == FoeKind::Saucer { 1.6 } else { 0.8 };
            let near = (f.x - x).hypot(f.y - y).min((f.was.0 - x).hypot(f.was.1 - y));
            near <= r + size && only.is_none_or(|k| k == f.kind)
        };
        let dead: Vec<Foe> = self.life.foes.iter().filter(|f| hit(f)).cloned().collect();
        self.life.foes.retain(|f| !hit(f));
        for f in dead {
            self.mourn(f);
        }
    }

    fn mourn(&mut self, f: Foe) {
        self.life.ledger.slain += 1;
        let away = |c: &City| (c.x as f32 + 0.5 - f.x).hypot(c.y as f32 + 0.5 - f.y);
        let mut near: Vec<(u32, u32, f32)> = self.cities.iter().map(|c| (c.id, c.nation, away(c))).collect();
        near.retain(|c| c.2 < 13.0);
        near.sort_by(|a, b| a.2.total_cmp(&b.2));
        near.iter().for_each(|c| self.please(c.0, 0.14, Some(Prayer::Save)));
        let nation = near.first().map(|c| c.1);
        let text = match (f.kind, nation) {
            (FoeKind::Wolves, _) => "เทพขับไล่ฝูงหมาป่า ผู้คนนอนหลับเต็มตาอีกครั้ง".to_string(),
            (FoeKind::Vine, _) => "หนวดยักษ์มอดไหม้ เหลือหลุมไว้ให้เด็กๆ เล่นซ่อนหา".to_string(),
            (FoeKind::Saucer, Some(n)) => {
                self.inspire(n);
                format!("จานบินร่วงจากฟ้า {}แกะซากมันศึกษาจนฉลาดขึ้น", self.nations[n as usize].title())
            }
            (FoeKind::Saucer, None) => "จานบินร่วงจากฟ้ากลางแดนร้าง".to_string(),
        };
        let spot = ((f.x.max(0.0) as u16).min(W as u16 - 1), (f.y.max(0.0) as u16).min(H as u16 - 1));
        self.tell(EventKind::Miracle, 2, spot, [nation, None], text);
        self.signal(Signal::FoeDied(f.kind, f.x, f.y));
    }

    /// วางสิ่งที่หยิบอยู่ลงที่จุดหนึ่ง `hard` คือเหวี่ยงแรง คืน None ถ้าของนั้นไม่มีแล้ว
    pub fn put_down(&mut self, held: Held, x: f32, y: f32, hard: bool) -> Option<Landing> {
        let (x, y) = (x.clamp(0.0, W as f32 - 0.01), y.clamp(0.0, H as f32 - 0.01));
        let wet = !self.map.is_land(y as usize * W + x as usize);
        let near = |c: &City| (c.x as f32 + 0.5 - x).hypot(c.y as f32 + 0.5 - y);
        let host = self.cities.iter().filter(|c| near(c) < 3.4).min_by(|a, b| near(a).total_cmp(&near(b)));
        let host = host.map(|c| c.id);
        let fresh = self.year >= self.life.hand_ready;
        match held {
            Held::Foe(id) => {
                let k = self.life.foes.iter().position(|f| f.id == id)?;
                if wet || hard {
                    let mut f = self.life.foes.remove(k);
                    // ขอบคุณเทพจากตรงที่มันอาละวาดอยู่ ไม่ใช่ตรงที่ตก
                    (f.x, f.y) = if self.cities.iter().any(|c| near(c) < 13.0) { (x, y) } else { f.was };
                    self.mourn(f);
                    return Some(Landing::FoeDead);
                }
                let f = &mut self.life.foes[k];
                (f.x, f.y, f.was) = (x, y, (x, y));
                Some(Landing::FoeMoved)
            }
            Held::Child(deed) => {
                let k = self.life.deeds.iter().position(|d| d.id == deed)?;
                if host == Some(self.life.deeds[k].city) && !wet {
                    self.keep(k);
                    return Some(Landing::Found);
                }
                self.life.deeds[k].spot = if wet { self.life.deeds[k].spot } else { (x, y) };
                Some(if wet { Landing::Drowned } else { Landing::Wild })
            }
            Held::Folk(home) => {
                self.city(home)?;
                self.life.ledger.carried += 1;
                if wet {
                    self.life.ledger.drowned += 1;
                    self.awe(home, 0.0, 0.04);
                    let c = self.city_mut(home)?;
                    c.love = (c.love - 0.03).max(0.0);
                    c.pop = (c.pop - 1.0).max(12.0);
                    return Some(Landing::Drowned);
                }
                if hard {
                    self.awe(home, 0.0, 0.02);
                } else if fresh {
                    self.life.hand_ready = self.year + 3;
                    self.awe(home, 0.015, 0.0);
                }
                match host {
                    None => Some(Landing::Wild),
                    Some(id) if id == home => Some(Landing::Home),
                    Some(id) => {
                        self.migrate(home, id, fresh && !hard);
                        Some(Landing::Moved(id))
                    }
                }
            }
        }
    }

    fn migrate(&mut self, from: u32, to: u32, kindly: bool) {
        let Some(c) = self.city_mut(from) else { return };
        let family = (c.pop * 0.02).min(5.0);
        if c.pop - family > 14.0 {
            c.pop -= family;
            self.city_mut(to).unwrap().pop += family;
        }
        let (a, b) = (self.city(from).unwrap().nation, self.city(to).unwrap().nation);
        if kindly && a != b {
            self.awe(to, 0.02, 0.0);
            let r = self.relation_mut(a, b);
            r.score = (r.score + 5.0).min(100.0);
            r.contact = true;
        }
    }

    /// จบเรื่องของยานลำแรก
    pub fn finish(&mut self, end: End) {
        let Some((_, crew)) = self.star else { return };
        if self.life.ending.is_some() {
            return;
        }
        let title = self.nation(crew).map_or(String::new(), |n| n.title());
        let text = match end {
            End::Recall => {
                self.star = None;
                self.life.ledger.recalled += 1;
                self.cities.iter_mut().for_each(|c| c.fear = (c.fear + 0.18).min(1.0));
                for n in self.nations.iter_mut().filter(|n| n.fall.is_none()) {
                    if n.knows(STARSHIP) {
                        n.known &= !(1 << STARSHIP);
                        n.stability = (n.stability - 0.15).max(0.0);
                        (n.focus, n.progress) = (None, 0.0);
                    }
                }
                format!("เทพดึงยานของ{title}กลับลงมา มนุษย์ก้มหน้าซ่อมยานเงียบๆ")
            }
            End::Free => {
                self.life.ending = Some((self.year, end));
                for c in &mut self.cities {
                    c.love = (c.love + 0.25).min(1.0);
                    c.grace = 1.0;
                }
                "เทพปล่อยมือจากมนุษย์ และมนุษย์เรียนรู้ที่จะยิ้มให้ฟ้าโดยไม่ต้องขออะไร".to_string()
            }
            End::Follow => {
                self.life.ending = Some((self.year, end));
                self.cities.iter_mut().for_each(|c| c.love = (c.love + 0.12).min(1.0));
                format!("เทพก้าวขึ้นยานของ{title} ที่นั่งริมหน้าต่างถูกจองไว้ให้แล้ว")
            }
        };
        let spot = self.capital_spot(crew);
        self.tell(EventKind::Star, 3, spot, [Some(crew), None], text);
    }

    /// ฉายาของผู้เล่นจากสิ่งที่ทำมาทั้งหมด
    pub fn god_title(&self) -> &'static str {
        let l = &self.life.ledger;
        let total: u32 = l.casts.iter().sum();
        let group = |k: usize| -> u32 {
            Power::GROUPS[k].1.iter().map(|p| l.casts.get(*p as usize).copied().unwrap_or(0)).sum()
        };
        let (love, fear) = self.hearts();
        if total < 12 && l.answered < 4 {
            "เทพผู้นั่งดูเฉยๆ"
        } else if l.drowned >= 12 {
            "เทพผู้มือลื่น"
        } else if group(4) * 3 > total && fear > love {
            "เทพแห่งพิโรธ"
        } else if l.answered + l.kept >= 24 {
            "เทพผู้ตอบจดหมายทุกฉบับ"
        } else if l.slain >= 10 {
            "เทพนักปราบ"
        } else if group(1) * 2 > total {
            "เทพช่างปั้น"
        } else if group(3) * 5 > total * 2 {
            "เทพหลังม่านบัลลังก์"
        } else if love > fear + 0.12 {
            "เทพผู้เป็นที่รัก"
        } else if fear > love {
            "เทพที่ไม่มีใครกล้าสบตา"
        } else {
            "เทพผู้คาดเดาไม่ได้"
        }
    }

    /// ความรักและความกลัวเฉลี่ยทั้งโลก
    pub fn hearts(&self) -> (f32, f32) {
        let all = self.population().max(1.0);
        let sum = |f: fn(&City) -> f32| self.cities.iter().map(|c| f(c) * c.pop).sum::<f32>() / all;
        (sum(|c| c.love), sum(|c| c.fear))
    }

    /// โลกใหม่บนดาวอีกดวง มีชาวยานจากโลกนี้ลงจอดพร้อมชาวดาวเจ้าถิ่น
    pub fn voyage(&self, seed: u64, planet: Planet) -> World {
        let mut w = World::on(seed, planet);
        let Some((_, crew)) = self.star else { return w };
        let old = &self.nations[crew as usize];
        // ลงจอดห่างจากเจ้าถิ่นบนที่ดินดีที่สุดที่หาได้
        let before = w.nations.len();
        let mut apart = 40.0;
        while w.nations.len() == before && apart > 6.0 {
            w.new_tribe(apart, 3.0);
            apart *= 0.8;
        }
        if w.nations.len() > before {
            // ชื่อพ้องกับเจ้าถิ่นโดยบังเอิญ
            w.nations.iter_mut().filter(|n| n.name == old.name).for_each(|n| n.name += "โบราณ");
            let n = &mut w.nations[before];
            (n.name, n.style, n.traits) = (old.name.clone(), old.style, old.traits);
            // แรงกระแทกตอนลงจอดทำให้เหลือความรู้เท่ายุคหินตอนปลาย
            n.known |= 0b111;
            n.age = 1;
            let id = n.id;
            w.nations.iter_mut().filter(|o| o.color == old.color).for_each(|o| o.color = PALETTE[19]);
            w.nations[before].color = old.color;
            let title = w.nations[before].title();
            let capital = w.nations[before].capital;
            let c = w.city_mut(capital).unwrap();
            (c.pop, c.love, c.grace) = (220.0, 0.9, 1.0);
            let spot = c.spot();
            w.events.clear();
            let text =
                format!("ยานจากโลกเก่าลงจอดบน{}แรงไปหน่อย {title}เหลือแค่ไฟ เครื่องมือหิน และความเชื่อในตัวคุณ", planet.name());
            w.tell(EventKind::Star, 3, spot, [Some(id), None], text);
        }
        w.devotion = 100.0;
        w.life.past = self.life.past.clone();
        w.life.past.push(Past {
            planet: self.life.planet,
            seed: self.seed,
            years: self.year,
            title: self.god_title().into(),
            crew: old.title(),
        });
        w.redraw_borders();
        w.sum_nations();
        w
    }

    pub(crate) fn check_life(&self) -> Result<(), String> {
        let ensure = |ok: bool, what: &str| if ok { Ok(()) } else { Err(what.to_string()) };
        let l = &self.life;
        ensure((0.0..=1.0).contains(&l.heat) && (0.0..=1.0).contains(&self.map.heat), "โลกร้อนเกินช่วง")?;
        ensure(l.sea_rise as usize <= FLOODS.len(), "ทะเลหนุนเกินขั้น")?;
        let sane = |x: f32, y: f32| x.is_finite() && y.is_finite() && x.abs() < 1e4 && y.abs() < 1e4;
        ensure(l.foes.iter().all(|f| sane(f.x, f.y) && sane(f.was.0, f.was.1)), "สัตว์ร้ายหลุดแผนที่")?;
        ensure(l.foes.len() <= MOST_FOES, "สัตว์ร้ายมากไป")?;
        ensure(l.letters.iter().all(Letter::sound), "จดหมายเสีย")?;
        ensure(l.deeds.iter().all(|d| d.sound() && sane(d.spot.0, d.spot.1)), "คำสัญญาเสีย")
    }
}

/// เผ่าบนดาวสมุทรต่อเรือเป็นตั้งแต่เกิด
pub(crate) fn born_knowing(planet: Planet) -> u32 {
    if planet == Planet::Ocean { 1 << tech::SAILING } else { 0 }
}
