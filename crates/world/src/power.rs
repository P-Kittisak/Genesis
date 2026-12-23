//! พลังพระเจ้า: ทางเดียวที่ผู้เล่นเปลี่ยนโลกได้

use crate::chronicle::{Event, EventKind};
use crate::map::{H, SEA, W};
use crate::state::*;
use crate::tech;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[repr(u8)]
pub enum Power {
    Rain,
    Bless,
    Inspire,
    Raise,
    Lower,
    Lightning,
    Plague,
    Quake,
    Meteor,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CastError {
    NotEnoughFaith,
    NoTarget,
    OutOfMap,
}

impl Power {
    pub const ALL: [Power; 9] = [
        Power::Rain,
        Power::Bless,
        Power::Inspire,
        Power::Raise,
        Power::Lower,
        Power::Lightning,
        Power::Plague,
        Power::Quake,
        Power::Meteor,
    ];
    pub fn name(self) -> &'static str {
        ["ฝน", "พร", "ดลใจ", "ยกแผ่นดิน", "กดแผ่นดิน", "ฟ้าผ่า", "โรคระบาด", "แผ่นดินไหว", "อุกกาบาต"][self as usize]
    }
    pub fn gist(self) -> &'static str {
        [
            "ดินอุดมขึ้น ดับแล้งได้ แต่ถ้าดินชุ่มอยู่แล้วจะท่วม",
            "เมืองเติบโต หายจากโรค ใจสงบ",
            "การค้นพบที่เมืองนี้กำลังคิดก้าวหน้าทันที",
            "ทะเลกลายเป็นบก บกกลายเป็นเขา",
            "เขากลายเป็นที่ราบ ที่ราบจมทะเล",
            "ทำลายจุดเล็ก กองทัพแตก ไฟไหม้ป่า",
            "เริ่มโรคที่เมืองหนึ่ง แล้วลามตามคาราวาน",
            "เมืองในวงกว้างเสียหาย กำแพงพัง",
            "ล้างทั้งบริเวณ เหลือไว้แต่หลุม",
        ][self as usize]
    }
    pub(crate) fn faith_name(self) -> &'static str {
        ["วิถีแห่งสายฝน", "วิถีแห่งแสง", "วิถีแห่งปัญญา", "วิถีแห่งขุนเขา", "ลัทธิห้วงน้ำ", "ลัทธิอสุนี", "ลัทธิมรณะ", "ลัทธิธรณีพิโรธ", "ลัทธิดาวตก"]
            [self as usize]
    }
    pub fn cost(self) -> f32 {
        [12.0, 20.0, 30.0, 8.0, 8.0, 10.0, 40.0, 70.0, 150.0][self as usize]
    }
    /// รัศมีที่มีผล หน่วยเป็นช่อง
    pub fn radius(self) -> f32 {
        [6.0, 5.0, 5.0, 3.0, 3.0, 1.8, 5.0, 8.0, 6.0][self as usize]
    }
}

impl World {
    pub fn cast(&mut self, power: Power, x: f32, y: f32) -> Result<(), CastError> {
        if !((0.0..W as f32).contains(&x) && (0.0..H as f32).contains(&y)) {
            return Err(CastError::OutOfMap);
        }
        if self.devotion < power.cost() {
            return Err(CastError::NotEnoughFaith);
        }
        let r = power.radius();
        let near = |c: &City| (c.x as f32 + 0.5 - x).hypot(c.y as f32 + 0.5 - y);
        let hit: Vec<(u32, f32)> = self.cities.iter().map(|c| (c.id, near(c))).filter(|c| c.1 <= r).collect();
        let closest = hit.iter().min_by(|a, b| a.1.total_cmp(&b.1)).map(|c| c.0);
        if matches!(power, Power::Inspire | Power::Plague) && closest.is_none() {
            return Err(CastError::NoTarget);
        }
        self.devotion -= power.cost();
        // คนที่อยู่ใกล้พอจะเห็น จดจำว่าเทพของตนทำอะไร
        let watchers: Vec<u32> = self.cities.iter().filter(|c| near(c) <= r + 6.0).map(|c| c.nation).collect();
        for n in watchers {
            let n = &mut self.nations[n as usize];
            n.seen[power as usize] += 1.0 / n.cities.max(1) as f32;
        }
        let year = self.year;
        match power {
            Power::Rain => {
                let tiles: Vec<usize> = self.map.disc(x, y, r).map(|t| t.0).filter(|&i| self.map.is_land(i)).collect();
                let wet = tiles.iter().map(|&i| self.map.boost[i] as f32).sum::<f32>() / tiles.len().max(1) as f32;
                let flood = wet > 68.0;
                tiles.iter().for_each(|&i| self.map.add_boost(i, if flood { -45 } else { 45 }));
                self.droughts.retain(|d| (d.x - x).hypot(d.y - y) > d.r + r * 0.5);
                for &(id, _) in &hit {
                    if flood {
                        self.hurt(id, Cause::Divine, 0.1, 0.12);
                    } else {
                        self.please(id, 0.05, Some(Prayer::Rain));
                    }
                }
            }
            Power::Bless => {
                for &(id, _) in &hit {
                    self.please(id, 0.1, Some(Prayer::Heal));
                    let c = self.city_mut(id).unwrap();
                    if c.plague > 0.0 {
                        c.immune_until = year + 60;
                    }
                    c.plague = 0.0;
                    c.grace = 1.0;
                    c.walls = 1.0;
                    c.pop *= 1.08;
                    let n = c.nation as usize;
                    self.nations[n].stability = (self.nations[n].stability + 0.05).min(1.0);
                }
            }
            Power::Inspire => {
                let id = closest.unwrap();
                self.please(id, 0.06, None);
                self.inspire(self.city(id).unwrap().nation);
            }
            Power::Raise | Power::Lower => {
                let sign = if power == Power::Raise { 1.0 } else { -1.0 };
                for (i, d) in self.map.disc(x, y, r) {
                    let push = sign * 0.11 * (1.0 - (d / r).powi(2) * 0.8);
                    self.map.elev[i] = (self.map.elev[i] + push).clamp(0.05, 0.98);
                }
                self.reshape(x, y, r);
                for &(id, _) in &hit {
                    let (love, fear) = if sign > 0.0 { (0.03, 0.03) } else { (0.0, 0.08) };
                    if let Some(c) = self.city_mut(id) {
                        c.love = (c.love + love).min(1.0);
                        c.fear = (c.fear + fear).min(1.0);
                    }
                }
            }
            Power::Lightning => {
                for (i, _) in self.map.disc(x, y, r) {
                    self.map.wood[i] = 0;
                    self.map.add_boost(i, -20);
                }
                self.map.version += 1;
                let mut saved = Vec::new();
                for u in &mut self.units {
                    let p = u.pos();
                    if (p.0 - x).hypot(p.1 - y) <= r + 0.7 {
                        u.men *= 0.25;
                        if u.siege {
                            saved.extend(u.target);
                        }
                    }
                }
                self.units.retain(|u| u.men >= 1.0);
                for &(id, _) in &hit {
                    // ผ่ากองทัพที่ล้อมเมือง คนในเมืองถือว่าเทพมาช่วย
                    if saved.contains(&id) {
                        self.please(id, 0.08, Some(Prayer::Save));
                    } else {
                        self.hurt(id, Cause::Divine, 0.08, 0.12);
                    }
                }
            }
            Power::Plague => {
                let i = self.city_index(closest.unwrap()).unwrap();
                self.cities[i].immune_until = year;
                self.infect(i, 1.0);
                self.cities[i].fear = (self.cities[i].fear + 0.12).min(1.0);
            }
            Power::Quake => self.shake(x, y, r, 1.0),
            Power::Meteor => {
                for (i, d) in self.map.disc(x, y, r) {
                    let near = 1.0 - d / r;
                    let floor = if self.map.is_land(i) { SEA + 0.006 } else { 0.05 };
                    let rim = if (0.55..0.8).contains(&(d / r)) { 0.05 } else { 0.0 };
                    self.map.elev[i] = (self.map.elev[i] - 0.2 * near * near + rim).clamp(floor, 0.98);
                    self.map.boost[i] = -100;
                    self.map.wood[i] = 0;
                    self.map.land_use[i] = 0;
                }
                self.reshape(x, y, r);
                self.units.retain(|u| (u.pos().0 - x).hypot(u.pos().1 - y) > r);
                for &(id, d) in &hit {
                    self.hurt(id, Cause::Divine, 0.97 - 0.4 * d / r, 0.45);
                }
                // เห็นแสงวาบกันทั้งโลก
                self.cities.iter_mut().for_each(|c| c.fear = (c.fear + 0.08).min(1.0));
            }
        }
        self.map.version += 1;
        self.bury();
        self.chronicle_miracle(power, x, y, closest);
        self.sum_nations();
        if self.borders_dirty {
            self.redraw_borders();
        }
        Ok(())
    }

    /// เรื่องใหญ่บันทึกเสมอ เรื่องเล็กบันทึกเมื่อเกิดกับเมือง
    fn chronicle_miracle(&mut self, power: Power, x: f32, y: f32, city: Option<u32>) {
        let c = city.and_then(|id| self.city(id));
        let nation = c.map(|c| c.nation);
        let whom = c.map(|c| format!("เมือง{}", c.name));
        let text = match (power, whom) {
            (Power::Meteor, Some(c)) => format!("ดาวตกจากฟ้าลงใส่{c}"),
            (Power::Meteor, None) => "ดาวตกจากฟ้าลงกลางแดนร้าง".into(),
            (Power::Quake, Some(c)) => format!("เทพพิโรธ แผ่นดินไหวถล่ม{c}"),
            (Power::Plague, Some(c)) => format!("เทพส่งโรคร้ายลงมาที่{c}"),
            (Power::Lightning, Some(c)) => format!("อสุนีบาตฟาดลงที่{c}"),
            (Power::Rain, Some(c)) => format!("ฝนจากเทพโปรยลงเหนือ{c}"),
            (Power::Bless, Some(c)) => format!("แสงอันอบอุ่นอาบทั่ว{c}"),
            (Power::Inspire, Some(c)) => format!("ผู้คนใน{c}ฝันเห็นสิ่งเดียวกันในคืนเดียว"),
            (Power::Raise, Some(c)) => format!("แผ่นดินผุดขึ้นใกล้{c}"),
            (Power::Lower, Some(c)) => format!("แผ่นดินทรุดลงใกล้{c}"),
            _ => return,
        };
        let weight = if matches!(power, Power::Meteor | Power::Quake) { 2 } else { 1 };
        // ใช้พลังเดิมซ้ำที่เดิมติดกัน เล่าครั้งเดียวพอ
        let told = |e: &Event| e.year > self.year - 10 && e.text == text;
        if weight == 1 && self.events.iter().rev().take(30).any(told) {
            return;
        }
        self.tell(EventKind::Miracle, weight, (x as u16, y as u16), [nation, None], text);
    }

    fn inspire(&mut self, nation: u32) {
        let n = &mut self.nations[nation as usize];
        let base = n.age as usize * tech::PER_AGE;
        let open = (base..base + tech::PER_AGE).find(|&d| !n.knows(d));
        let Some(d) = n.focus.map(|f| f as usize).filter(|&f| !n.knows(f)).or(open) else {
            n.stability = (n.stability + 0.1).min(1.0);
            return;
        };
        n.focus = Some(d as u8);
        n.progress += tech::cost(d) * 0.4;
        if n.progress >= tech::cost(d) {
            self.discover(nation, d);
        }
    }

    /// เมืองพอใจ ถ้าตรงกับที่อธิษฐานไว้จะรักมากกว่าปกติ
    fn please(&mut self, id: u32, love: f32, answers: Option<Prayer>) {
        let c = self.city_mut(id).unwrap();
        let answered = c.prayer.is_some() && c.prayer == answers;
        if answered {
            c.prayer = None;
        }
        c.love = (c.love + love + if answered { 0.22 } else { 0.0 }).min(1.0);
        c.fear = (c.fear - love * 0.5).max(0.0);
    }

    fn hurt(&mut self, id: u32, cause: Cause, share: f32, fear: f32) {
        let Some(c) = self.city_mut(id) else { return };
        c.wound(cause, share);
        c.walls = (c.walls - share).max(0.05);
        c.fear = (c.fear + fear).min(1.0);
        c.love = (c.love - fear * 0.6).max(0.0);
    }

    /// แผ่นดินไหว แรง 1.0 คือฝีมือผู้เล่น น้อยกว่านั้นคือธรรมชาติ
    pub(crate) fn shake(&mut self, x: f32, y: f32, r: f32, force: f32) {
        let ids: Vec<(u32, f32)> = self
            .cities
            .iter()
            .map(|c| (c.id, (c.x as f32 + 0.5 - x).hypot(c.y as f32 + 0.5 - y)))
            .filter(|c| c.1 <= r)
            .collect();
        for (id, d) in ids {
            self.hurt(id, Cause::Divine, 0.32 * force * (1.0 - 0.6 * d / r), 0.22 * force);
            if let Some(c) = self.city_mut(id) {
                c.walls = 0.05;
            }
        }
    }

    /// คิดภูมิประเทศใหม่หลังความสูงเปลี่ยน และเก็บกวาดสิ่งที่จมน้ำ
    fn reshape(&mut self, x: f32, y: f32, r: f32) {
        for (i, _) in self.map.disc(x, y, r) {
            self.map.refresh(i);
        }
        self.map.find_regions();
        self.map.version += 1;
        let drowned: Vec<u32> = self.cities.iter().filter(|c| !self.map.is_land(c.tile())).map(|c| c.id).collect();
        for id in drowned {
            self.lose_city(id, Cause::Divine);
        }
        self.borders_dirty = true;
    }

    /// เมืองที่คนเหลือน้อยเกินไปถูกทิ้งร้างทันที
    fn bury(&mut self) {
        let dead: Vec<u32> = self.cities.iter().filter(|c| c.pop < 12.0).map(|c| c.id).collect();
        for id in dead {
            self.lose_city(id, Cause::Divine);
        }
    }
}
