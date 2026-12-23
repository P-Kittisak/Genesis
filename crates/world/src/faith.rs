//! ความรัก ความกลัว ศาสนา และแต้มศรัทธาที่ผู้เล่นใช้

use crate::chronicle::EventKind;
use crate::power::Power;
use crate::state::*;
use serde::{Deserialize, Serialize};

/// ผู้คนมองเทพของตนอย่างไร
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Creed {
    /// เกิดเองโดยไม่เคยเห็นปาฏิหาริย์
    Nature,
    Loving,
    Fearful,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Faith {
    pub id: u32,
    pub name: String,
    pub creed: Creed,
    /// ปาฏิหาริย์ที่เป็นต้นเรื่อง
    pub miracle: Option<Power>,
    pub founder: u32,
    pub born: i32,
}

impl World {
    pub(crate) fn live_faiths(&mut self) {
        let mut worship = 0.0;
        for i in 0..self.cities.len() {
            let c = &self.cities[i];
            let n = &self.nations[c.nation as usize];
            let doubt = [1.0, 1.0, 1.0, 1.0, 1.1, 0.8, 0.6, 0.45][n.age as usize];
            let calm = (0.12 + 0.22 * n.traits.faith + if c.faith.is_some() { 0.1 } else { 0.0 }) * doubt;
            let fade = 0.012 / doubt;
            // เมืองส่วนน้อยค่อยๆ เปลี่ยนตามศาสนาของอาณาจักร
            let convert = c.faith != n.faith && n.faith.is_some();
            let chance = if c.faith.is_none() { 0.06 } else { 0.012 };
            let state_faith = n.faith;
            let turned = convert && self.rng.chance(chance);
            let c = &mut self.cities[i];
            c.love = (c.love + (calm - c.love) * fade).clamp(0.0, 1.0);
            c.fear = (c.fear - c.fear * 0.018 / doubt).clamp(0.0, 1.0);
            if turned {
                c.faith = state_faith;
            }
            let believers = (1.0 + c.pop / 50.0).log2();
            worship += believers * (0.7 * c.love + 0.9 * c.fear) * if c.faith.is_some() { 1.3 } else { 1.0 };
        }
        self.devotion = (self.devotion + 0.3 + 0.45 * worship.powf(0.4)).min(self.devotion_cap().max(self.devotion));
        for id in 0..self.nations.len() as u32 {
            let n = &self.nations[id as usize];
            let ready = n.fall.is_none() && n.age >= 1 && n.faith.is_none();
            if ready && self.rng.chance(0.03 * (n.love + n.fear) * (0.4 + n.traits.faith)) {
                self.found_faith(id);
            }
        }
    }

    /// แต้มศรัทธาที่เก็บได้มากที่สุด โตตามโลก
    pub fn devotion_cap(&self) -> f32 {
        120.0 + 0.8 * self.cities.len() as f32 + 25.0 * self.age() as f32
    }

    pub(crate) fn found_faith(&mut self, id: u32) {
        let n = &self.nations[id as usize];
        let (best, seen) =
            n.seen.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map(|(i, s)| (Power::ALL[i], *s)).unwrap();
        let (creed, miracle, base) = if seen < 0.05 {
            let old = ["วิถีบรรพชน", "ลัทธิบูชาตะวัน", "วิถีแห่งสายน้ำ", "ลัทธิจันทรา", "วิถีแห่งพงไพร", "ลัทธิดาวเหนือ"];
            (Creed::Nature, None, *self.rng.pick(&old))
        } else {
            (if n.fear > n.love { Creed::Fearful } else { Creed::Loving }, Some(best), best.faith_name())
        };
        let capital = self.city(self.nations[id as usize].capital).unwrap();
        let (spot, city) = (capital.spot(), capital.name.clone());
        let used = |s: &str| self.faiths.iter().any(|f| f.name == s);
        let name = if used(base) { format!("{base}แห่ง{city}") } else { base.to_string() };
        let fid = self.faiths.len() as u32;
        self.faiths.push(Faith { id: fid, name: name.clone(), creed, miracle, founder: id, born: self.year });
        self.nations[id as usize].faith = Some(fid);
        let c = self.nations[id as usize].capital;
        self.city_mut(c).unwrap().faith = Some(fid);
        let title = self.nations[id as usize].title();
        let text = match (creed, miracle) {
            (Creed::Loving, Some(p)) => format!("ชาว{title}ตั้ง{name} เพื่อขอบคุณเทพผู้ประทาน{}", p.name()),
            (Creed::Fearful, Some(p)) => format!("ชาว{title}ตั้ง{name} เพื่ออ้อนวอนให้พ้น{}", p.name()),
            _ => format!("{name}ถือกำเนิดใน{title}"),
        };
        self.tell(EventKind::Faith, 2, spot, [Some(id), None], text);
    }

    pub(crate) fn carry_faith(&mut self, home: usize, goal: usize) {
        let Some(f) = self.cities[home].faith else { return };
        let odds = if self.cities[goal].faith.is_none() { 0.35 } else { 0.05 };
        if self.cities[goal].faith == Some(f) || !self.rng.chance(odds) {
            return;
        }
        self.cities[goal].faith = Some(f);
        let host = self.cities[goal].nation as usize;
        if self.nations[host].faith.is_none() && self.nations[host].capital == self.cities[goal].id {
            self.nations[host].faith = Some(f);
        }
    }
}
