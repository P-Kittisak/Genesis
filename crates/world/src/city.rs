//! ชีวิตของเมือง: อาหาร การเติบโต โรค ภัยแล้ง และการตั้งเมืองใหม่

use crate::chronicle::EventKind;
use crate::map::{Biome, FIELD, H, NO_FLOW, ROAD, Res, TOWN, W};
use crate::names;
use crate::state::*;
use crate::tech::{self, DISCOVERIES};

pub(crate) const MAX_CITIES: usize = 220;
/// รัศมีของพื้นเมืองที่ปูถนนแล้วในแต่ละยุค
const PAVED: [f32; 8] = [0.0, 0.0, 0.0, 0.9, 1.1, 1.6, 2.1, 2.7];
const RADIUS: [f32; 8] = [2.3, 2.8, 3.0, 3.2, 3.5, 3.8, 4.3, 5.0];
/// คนที่ทุ่งหญ้าหนึ่งช่องเลี้ยงได้ก่อนมีการค้นพบใดๆ
const PEOPLE_PER_FOOD: f32 = 11.0;

impl World {
    pub(crate) fn site_score(&self, x: u16, y: u16) -> f32 {
        let mut score = 0.0;
        let (mut river, mut coast, mut wealth) = (false, false, 0.0);
        for (i, _) in self.map.disc(x as f32 + 0.5, y as f32 + 0.5, 2.6) {
            score += self.map.food(i) * 0.6;
            river |= self.map.is_river(i);
            coast |= !self.map.is_land(i);
            wealth += (self.map.res[i] != Res::None) as u8 as f32 * 0.8;
        }
        score + river as u8 as f32 * 2.5 + coast as u8 as f32 * 1.2 + wealth
    }

    pub(crate) fn add_city(&mut self, nation: u32, x: u16, y: u16, pop: f32) -> u32 {
        let id = self.fresh_id();
        let style = self.nations[nation as usize].style;
        let cities = &self.cities;
        let name = names::make(&mut self.rng, style, |s| cities.iter().any(|c| c.name == s));
        let n = &self.nations[nation as usize];
        self.cities.push(City {
            id,
            name,
            x,
            y,
            nation,
            founder: nation,
            born: self.year,
            pop,
            cap: pop * 3.0,
            love: 0.1 + 0.15 * n.traits.faith,
            fear: 0.0,
            faith: n.faith,
            plague: 0.0,
            immune_until: self.year,
            walls: 1.0,
            grace: 0.0,
            trade: 0.0,
            prayer: None,
            prayer_until: 0,
            hurt: [0.0; 5],
        });
        self.borders_dirty = true;
        id
    }

    /// เมืองหายไปจากโลก ถ้าเป็นเมืองสุดท้าย อาณาจักรล่มด้วย
    pub(crate) fn lose_city(&mut self, id: u32, cause: Cause) {
        let Some(i) = self.city_index(id) else { return };
        let c = self.cities.remove(i);
        self.borders_dirty = true;
        let n = c.nation;
        self.nations[n as usize].lost[cause as usize] += 1;
        let text = format!("เมือง{}ถูกทิ้งร้างเพราะ{}", c.name, cause.name());
        self.tell(EventKind::Lost, 1, c.spot(), [Some(n), None], text);
        self.after_loss(n, cause, None, c.spot());
    }

    /// คนที่ผืนดินรอบเมืองเลี้ยงได้
    fn capacity(&self, c: &City) -> f32 {
        let n = &self.nations[c.nation as usize];
        let mine = c.nation as u16 + 1;
        let near = self.map.disc(c.x as f32 + 0.5, c.y as f32 + 0.5, RADIUS[n.age as usize]);
        let food: f32 = near
            .filter(|(i, _)| self.map.owner[*i] == mine || self.map.owner[*i] == 0)
            .map(|(i, _)| self.map.food(i))
            .sum();
        let farming: f32 = (0..DISCOVERIES.len()).filter(|&d| n.knows(d)).map(|d| DISCOVERIES[d].food).product();
        let order = 0.65 + 0.4 * n.stability;
        let season = self.season_food(n.age);
        (food * PEOPLE_PER_FOOD * farming * order * season * (1.0 + 0.3 * c.trade + 0.3 * c.grace)).max(1.0)
    }

    pub(crate) fn live_cities(&mut self) {
        let year = self.year;
        let mut besieged: Vec<u32> = self.units.iter().filter(|u| u.siege).filter_map(|u| u.target).collect();
        for b in &self.beasts {
            let near = |c: &&City| (c.x as f32 + 0.5 - b.x).hypot(c.y as f32 + 0.5 - b.y) < 6.0;
            besieged.extend(self.cities.iter().filter(near).map(|c| c.id));
        }
        for f in &self.life.foes {
            let near = |c: &&City| (c.x as f32 + 0.5 - f.x).hypot(c.y as f32 + 0.5 - f.y) < 4.5;
            besieged.extend(self.cities.iter().filter(near).map(|c| c.id));
        }
        let cursed: Vec<u32> = self.spells.iter().filter(|s| s.charm == Charm::Curse).map(|s| s.city).collect();
        let mut dead = Vec::new();
        for i in 0..self.cities.len() {
            let cap = self.capacity(&self.cities[i]);
            let n = &self.nations[self.cities[i].nation as usize];
            let medicine = n.knows(tech::MEDICINE);
            let roll = self.rng.f32();
            let c = &mut self.cities[i];
            c.cap = cap;
            let fill = c.pop / cap;
            if cursed.contains(&c.id) {
                c.wound(Cause::Divine, 0.018);
            } else if fill < 1.0 {
                c.pop += c.pop * 0.034 * (1.0 + c.grace) * (1.0 - fill) + 0.2;
            } else {
                let starve = ((fill - 1.0) * 0.12).min(0.12);
                c.wound(Cause::Famine, starve);
            }
            if c.plague > 0.0 {
                c.wound(Cause::Plague, c.plague * 0.075);
                c.plague -= if medicine { 0.3 } else { 0.05 + roll * 0.05 };
                if c.plague <= 0.0 {
                    c.plague = 0.0;
                    c.immune_until = year + 60;
                }
            }
            c.walls = (c.walls + 0.04).min(1.0);
            c.grace = (c.grace - 0.02).max(0.0);
            c.trade = (c.trade * 0.96).min(1.5);
            c.hurt.iter_mut().for_each(|h| *h *= 0.94);

            let dry = self.map.boost[c.tile()] < -25;
            let need = if c.plague > 0.25 {
                Some(Prayer::Heal)
            } else if besieged.contains(&c.id) {
                Some(Prayer::Save)
            } else if dry || c.hunger() > 0.15 {
                Some(Prayer::Rain)
            } else {
                None
            };
            match (c.prayer, need) {
                (None, Some(p)) if roll < 0.2 => {
                    c.prayer = Some(p);
                    c.prayer_until = year + 25;
                }
                (Some(p), _) if need != Some(p) => c.prayer = None,
                (Some(_), _) if year >= c.prayer_until => {
                    c.prayer = None;
                    c.love = (c.love - 0.06).max(0.0);
                }
                _ => {}
            }
            if c.pop < 12.0 {
                dead.push((c.id, c.worst()));
            }
        }
        for (id, cause) in dead {
            self.lose_city(id, cause);
        }
        self.spread_plague();
        self.send_settlers();
        let few = self.living().count() < 3;
        if self.rng.chance(if few { 0.03 } else { 0.0012 }) && self.cities.len() < MAX_CITIES {
            self.new_tribe(9.0, 9.0);
        }
    }

    pub(crate) fn infect(&mut self, i: usize, level: f32) -> bool {
        let c = &mut self.cities[i];
        if c.plague > 0.0 || c.immune_until > self.year {
            return false;
        }
        c.plague = level;
        true
    }

    fn spread_plague(&mut self) {
        // โรคเกิดเองในเมืองแออัด
        if !self.cities.is_empty() && self.rng.chance(0.006) {
            let i = self.rng.range(0, self.cities.len() as i32) as usize;
            let n = &self.nations[self.cities[i].nation as usize];
            let crowded = self.cities[i].pop > 0.6 * self.cities[i].cap && n.age >= 1;
            if crowded && !n.knows(tech::MEDICINE) && self.infect(i, 0.8) {
                let c = &self.cities[i];
                let (spot, nation) = (c.spot(), c.nation);
                let text = format!("โรคระบาดเริ่มขึ้นที่เมือง{}", c.name);
                self.tell(EventKind::Plague, 2, spot, [Some(nation), None], text);
            }
        }
        let sick: Vec<(usize, f32)> =
            self.cities.iter().enumerate().filter(|(_, c)| c.plague > 0.2).map(|(i, c)| (i, c.plague)).collect();
        for (i, level) in sick {
            for j in 0..self.cities.len() {
                let d = self.cities[i].distance(&self.cities[j]);
                if j != i && d < 18.0 && self.rng.chance(level * 0.3 * (1.0 - d / 18.0)) {
                    self.infect(j, 0.75);
                }
            }
        }
    }

    pub fn start_drought(&mut self, x: f32, y: f32, r: f32, years: i32) {
        self.droughts.push(Drought { x, y, r, until: self.year + years });
    }

    pub(crate) fn weather(&mut self) {
        if self.rng.chance(0.014) && !self.cities.is_empty() {
            let i = self.rng.range(0, self.cities.len() as i32) as usize;
            let (r, years) = (self.rng.between(8.0, 18.0), self.rng.range(8, 24));
            let c = &self.cities[i];
            let (spot, nation) = (c.spot(), c.nation);
            let text = format!("ภัยแล้งแผ่ปกคลุมแถบเมือง{}", c.name);
            self.start_drought(spot.0 as f32, spot.1 as f32, r, years);
            self.tell(EventKind::Drought, 1, spot, [Some(nation), None], text);
        }
        for d in self.droughts.clone() {
            for (i, _) in self.map.disc(d.x, d.y, d.r) {
                if self.map.is_land(i) && self.map.boost[i] > -65 {
                    self.map.add_boost(i, if self.map.is_river(i) { -5 } else { -11 });
                }
            }
        }
        let year = self.year;
        self.droughts.retain(|d| d.until > year);
        // แผ่นดินไหวเองตามแนวเขา
        if self.rng.chance(0.004) && !self.cities.is_empty() {
            let i = self.rng.range(0, self.cities.len() as i32) as usize;
            let (x, y) = (self.cities[i].x as f32 + 0.5, self.cities[i].y as f32 + 0.5);
            if self.map.disc(x, y, 5.0).any(|(i, _)| self.map.biome[i] == Biome::Mountain) {
                let (name, spot, nation) = (self.cities[i].name.clone(), self.cities[i].spot(), self.cities[i].nation);
                self.shake(x, y, 5.0, 0.6);
                self.tell(EventKind::Quake, 2, spot, [Some(nation), None], format!("แผ่นดินไหวรุนแรงใกล้เมือง{name}"));
            }
        }
    }

    fn send_settlers(&mut self) {
        let on_the_way = self.units.iter().filter(|u| u.kind == UnitKind::Settlers).count();
        if self.cities.len() + on_the_way >= MAX_CITIES {
            return;
        }
        for i in 0..self.cities.len() {
            let c = &self.cities[i];
            let n = &self.nations[c.nation as usize];
            let crowd = c.pop / c.cap;
            let room = 1.0 - n.cities as f32 / (n.reach() * 1.7);
            let urge = (0.012 + 0.05 * n.traits.roam) * room;
            if crowd < 0.6 || c.pop < 90.0 || room <= 0.0 || n.stability < 0.4 || !self.rng.chance(urge) {
                continue;
            }
            self.settle_from(i);
        }
    }

    fn settle_from(&mut self, i: usize) {
        let (from, nation, id) = (self.cities[i].spot(), self.cities[i].nation, self.cities[i].id);
        let n = &self.nations[nation as usize];
        let (sail, mine) = (n.sail(), nation as u16 + 1);
        let range = 11.0 + n.age as f32 * 2.0 + if sail > crate::path::Sail::No { 22.0 } else { 0.0 };
        let mut best: Option<(f32, u16, u16)> = None;
        for _ in 0..36 {
            let x = from.0 as f32 + self.rng.between(-range, range);
            let y = from.1 as f32 + self.rng.between(-range, range);
            if x < 4.0 || y < 4.0 || x >= W as f32 - 4.0 || y >= H as f32 - 4.0 {
                continue;
            }
            let (x, y) = (x as u16, y as u16);
            let t = y as usize * W + x as usize;
            let owner = self.map.owner[t];
            let near = |p: (u16, u16)| (p.0 as f32 - x as f32).hypot(p.1 as f32 - y as f32);
            if !self.livable(t)
                || (owner != 0 && owner != mine)
                || self.cities.iter().any(|c| near(c.spot()) < 7.5)
                || self
                    .units
                    .iter()
                    .any(|u| u.kind == UnitKind::Settlers && u.path.last().is_some_and(|p| near(*p) < 7.5))
            {
                continue;
            }
            let score = self.site_score(x, y) - near(from) * 0.06;
            if score > 6.5 && best.is_none_or(|b| score > b.0) {
                best = Some((score, x, y));
            }
        }
        let Some((_, x, y)) = best else { return };
        let Some(path) = crate::path::find(&self.map, from, (x, y), sail, 5000) else { return };
        let men = self.cities[i].pop * 0.18;
        self.cities[i].pop -= men;
        self.send(UnitKind::Settlers, nation, id, None, path, men);
    }

    /// เขตแดน ไร่นา สิ่งแวดล้อมในครอบครอง และการพบกันของอาณาจักร
    pub(crate) fn redraw_borders(&mut self) {
        self.borders_dirty = false;
        let mut hold = vec![0.0f32; W * H];
        self.map.owner.fill(0);
        self.map.land_use.iter_mut().for_each(|u| *u &= ROAD);
        for c in &self.cities {
            let n = &self.nations[c.nation as usize];
            let r = 2.6 + n.age as f32 * 0.35 + c.pop.max(10.0).log10() * 0.6;
            for (i, d) in self.map.disc(c.x as f32 + 0.5, c.y as f32 + 0.5, r) {
                if self.map.is_land(i) && r - d > hold[i] {
                    hold[i] = r - d;
                    self.map.owner[i] = c.nation as u16 + 1;
                }
            }
        }
        for c in &self.cities {
            let n = &self.nations[c.nation as usize];
            let full = (c.pop / c.cap).min(1.0);
            let r = RADIUS[n.age as usize] * (0.45 + 0.55 * full);
            for (i, d) in self.map.disc(c.x as f32 + 0.5, c.y as f32 + 0.5, r) {
                let arable = matches!(
                    self.map.biome[i],
                    Biome::Grass | Biome::Savanna | Biome::Forest | Biome::Jungle | Biome::Taiga
                ) || (self.map.biome[i] == Biome::Desert && self.map.flow[i] != NO_FLOW);
                if d < 1.2 {
                    self.map.wood[i] = 0;
                }
                if d < PAVED[n.age as usize] * (0.4 + 0.6 * full) && self.map.is_land(i) {
                    self.map.land_use[i] = self.map.land_use[i] & !FIELD | TOWN;
                    self.map.wood[i] = 0;
                } else if arable && n.age >= 1 && self.map.owner[i] == c.nation as u16 + 1 {
                    self.map.land_use[i] |= FIELD;
                }
            }
        }
        for n in &mut self.nations {
            n.assets = 0;
        }
        for i in 0..W * H {
            let Some(o) = self.map.owner[i].checked_sub(1) else { continue };
            let mut bits = 0;
            if self.map.is_river(i) {
                bits |= tech::Need::River.bit();
            }
            if self.map.res[i] != Res::None {
                bits |= tech::Need::Has(self.map.res[i]).bit();
            }
            match self.map.biome[i] {
                Biome::Forest | Biome::Jungle | Biome::Taiga => bits |= tech::Need::Forest.bit(),
                Biome::Hill | Biome::Mountain => bits |= tech::Need::Hills.bit(),
                _ => {}
            }
            if self.map.around(i).any(|j| !self.map.is_land(j)) {
                bits |= tech::Need::Coast.bit();
            }
            self.nations[o as usize].assets |= bits;
        }
        self.meet();
        self.map.version += 1;
    }
}
