//! ความสัมพันธ์ระหว่างอาณาจักร: พบกัน ค้าขาย ผูกมิตร รบ และสงบศึก

use crate::chronicle::EventKind;
use crate::map::{H, W};
use crate::path::{self, Sail};
use crate::state::*;
use std::collections::BTreeMap;

const MAX_UNITS: usize = 140;

impl World {
    /// หาว่าใครติดต่อกันได้ และพรมแดนติดกันแค่ไหน
    pub(crate) fn meet(&mut self) {
        let mut touch: BTreeMap<(u32, u32), f32> = BTreeMap::new();
        for y in 0..H - 1 {
            for x in 0..W - 1 {
                let i = y * W + x;
                let a = self.map.owner[i];
                for b in [self.map.owner[i + 1], self.map.owner[i + W]] {
                    if a != b && a != 0 && b != 0 {
                        *touch.entry((a.min(b) as u32 - 1, a.max(b) as u32 - 1)).or_default() += 1.0;
                    }
                }
            }
        }
        // ระยะใกล้สุดระหว่างเมืองของแต่ละคู่ เก็บเป็นตารางของอาณาจักรที่ยังอยู่
        let alive: Vec<u32> = self.living().map(|n| n.id).collect();
        let k = alive.len();
        let seat: Vec<usize> =
            self.cities.iter().map(|c| alive.binary_search(&c.nation).expect("เมืองมีเจ้าของเสมอ")).collect();
        let mut near = vec![f32::INFINITY; k * k];
        for (i, a) in self.cities.iter().enumerate() {
            for (j, b) in self.cities.iter().enumerate().skip(i + 1) {
                let cell = &mut near[seat[i].min(seat[j]) * k + seat[i].max(seat[j])];
                *cell = cell.min(a.distance(b));
            }
        }
        self.relations.values_mut().for_each(|r| (r.border, r.contact) = (0.0, false));
        for (cell, distance) in near.into_iter().enumerate().filter(|(_, d)| d.is_finite()) {
            let (a, b) = (alive[cell / k], alive[cell % k]);
            if a == b {
                continue;
            }
            let sail = self.nations[a as usize].sail().max(self.nations[b as usize].sail());
            let sight = match sail {
                Sail::No => 16.0,
                Sail::Coast => 38.0,
                Sail::Ocean => 75.0,
            };
            if distance < sight {
                let border = touch.get(&(a, b)).map_or(0.0, |t| (t / 24.0).min(1.0));
                let r = self.relation_mut(a, b);
                r.contact = true;
                r.border = border;
            }
        }
    }

    pub(crate) fn live_relations(&mut self) {
        let pairs: Vec<(u32, u32)> = self.relations.keys().copied().collect();
        for (a, b) in pairs {
            // อาจล่มไประหว่างไล่รายการนี้
            let Some(r) = self.relation(a, b).copied() else { continue };
            let noise = self.rng.between(-2.4, 2.4);
            let (na, nb) = (&self.nations[a as usize], &self.nations[b as usize]);
            let creed = match (na.faith, nb.faith) {
                (Some(x), Some(y)) if x == y => 26.0,
                (Some(_), Some(_)) => -16.0 * (na.traits.faith + nb.traits.faith),
                _ => 0.0,
            };
            let greed = -r.border * (na.traits.war + nb.traits.war) * 50.0;
            let trade = (na.traits.trade + nb.traits.trade) * 14.0;
            let goal = -2.0 + creed + greed + if r.contact { trade } else { 0.0 };
            let tired = na.weariness.max(nb.weariness);
            let years = self.year - r.since;
            let s = self.relation_mut(a, b);
            s.score = (s.score + (goal - s.score) * 0.025 + noise).clamp(-100.0, 100.0);
            match r.stance {
                Stance::Peace if r.contact && r.score < -22.0 => {
                    let reason = if creed < -14.0 && creed < greed {
                        "ศรัทธาที่ต่างกัน"
                    } else if greed < -12.0 {
                        "ดินแดน"
                    } else {
                        "ความแค้นเก่า"
                    };
                    self.consider_war(a, b, reason);
                }
                Stance::Peace if r.contact && r.score > 36.0 && self.rng.chance(0.02) => self.befriend(a, b),
                Stance::Ally if r.score < 12.0 => {
                    let s = self.relation_mut(a, b);
                    s.stance = Stance::Peace;
                    s.since += years;
                }
                Stance::War => {
                    let enough = years > 8 && self.rng.chance(0.01 + tired * 0.13);
                    if enough {
                        self.make_peace(a, b);
                    }
                }
                _ => {}
            }
        }
        self.raise_armies();
        self.send_caravans();
    }

    fn strength(&self, id: u32) -> f32 {
        let n = &self.nations[id as usize];
        n.pop * n.might() * (0.4 + 0.6 * n.stability)
    }

    fn consider_war(&mut self, a: u32, b: u32, reason: &str) {
        let will = |id: u32| self.nations[id as usize].traits.war * self.strength(id).max(1.0).ln();
        let (from, to) = if will(a) > will(b) { (a, b) } else { (b, a) };
        let n = &self.nations[from as usize];
        let busy = self.with_stance(from, Stance::War).len() >= 2;
        let calm = n.stability > 0.38 && n.weariness < 0.3 && !busy;
        let bold = self.strength(from) > self.strength(to) * (1.15 - 0.6 * n.traits.war);
        if calm && bold && self.rng.chance(0.015 + 0.06 * n.traits.war) {
            self.declare_war(from, to, reason);
        }
    }

    pub(crate) fn declare_war(&mut self, from: u32, to: u32, reason: &str) {
        self.begin_war(from, to, reason);
        for friend in self.with_stance(to, Stance::Ally) {
            if friend != from && !self.at_war(friend, from) && self.rng.chance(0.4) {
                self.begin_war(friend, from, "คำมั่นต่อพันธมิตร");
            }
        }
    }

    fn begin_war(&mut self, from: u32, to: u32, reason: &str) {
        let year = self.year;
        let r = self.relation_mut(from, to);
        if r.stance == Stance::War {
            return;
        }
        r.stance = Stance::War;
        r.since = year;
        r.score = r.score.min(-45.0);
        let text = format!(
            "{}ประกาศสงครามกับ{} ชนวนคือ{reason}",
            self.nations[from as usize].title(),
            self.nations[to as usize].title()
        );
        let spot = self.capital_spot(to);
        self.tell(EventKind::War, 2, spot, [Some(from), Some(to)], text);
    }

    pub(crate) fn make_peace(&mut self, a: u32, b: u32) {
        let year = self.year;
        let r = self.relation_mut(a, b);
        let years = year - r.since;
        r.stance = Stance::Peace;
        r.since = year;
        r.score = -8.0;
        for u in &mut self.units {
            if u.kind == UnitKind::Army && (u.nation == a || u.nation == b) {
                u.siege = false;
            }
        }
        let text =
            format!("{}กับ{}สงบศึกหลังรบกัน {years} ปี", self.nations[a as usize].title(), self.nations[b as usize].title());
        let spot = self.capital_spot(a);
        self.tell(EventKind::Peace, 2, spot, [Some(a), Some(b)], text);
    }

    pub(crate) fn befriend(&mut self, a: u32, b: u32) {
        if [a, b].iter().any(|n| self.with_stance(*n, Stance::Ally).len() >= 2) {
            return;
        }
        let year = self.year;
        let r = self.relation_mut(a, b);
        r.stance = Stance::Ally;
        r.since = year;
        let text = format!("{}กับ{}ผูกมิตรเป็นพันธมิตร", self.nations[a as usize].title(), self.nations[b as usize].title());
        let spot = self.capital_spot(a);
        self.tell(EventKind::Ally, 2, spot, [Some(a), Some(b)], text);
    }

    fn raise_armies(&mut self) {
        let wars: Vec<(u32, u32)> =
            self.relations.iter().filter(|(_, r)| r.stance == Stance::War).map(|(k, _)| *k).collect();
        for (a, b) in wars {
            for (from, to) in [(a, b), (b, a)] {
                let n = &self.nations[from as usize];
                let out = self.units.iter().filter(|u| u.kind == UnitKind::Army && u.nation == from).count();
                if self.units.len() >= MAX_UNITS
                    || out > (n.cities as usize / 4).min(4)
                    || n.weariness > 0.75
                    || !self.rng.chance(0.22)
                {
                    continue;
                }
                // เมืองของเราที่ใกล้เมืองศัตรูที่สุดและยังมีคนพอ
                let mut best: Option<(f32, u32, u32)> = None;
                for home in self.cities_of(from).filter(|c| c.pop > 60.0 && c.pop > c.cap * 0.25) {
                    for goal in self.cities_of(to) {
                        let d = home.distance(goal) - (home.pop / n.pop) * 14.0 + goal.walls * 4.0;
                        if best.is_none_or(|b| d < b.0) {
                            best = Some((d, home.id, goal.id));
                        }
                    }
                }
                let Some((_, home, goal)) = best else { continue };
                let (start, end) = (self.city(home).unwrap().spot(), self.city(goal).unwrap().spot());
                let sail = n.sail();
                let Some(path) = path::find(&self.map, start, end, sail, 6000) else {
                    // ไปไม่ถึงกัน สงครามก็ซาไปเอง
                    self.nations[from as usize].weariness = (n.weariness + 0.05).min(1.0);
                    continue;
                };
                let c = self.city_mut(home).unwrap();
                let men = c.pop * 0.14;
                c.pop -= men;
                self.send(UnitKind::Army, from, home, Some(goal), path, men);
            }
        }
    }

    fn send_caravans(&mut self) {
        for i in 0..self.cities.len() {
            let c = &self.cities[i];
            let n = &self.nations[c.nation as usize];
            if self.units.len() >= MAX_UNITS || c.pop < 80.0 || !self.rng.chance(0.006 + 0.03 * n.traits.trade) {
                continue;
            }
            let c = &self.cities[i];
            let out = self.units.iter().filter(|u| u.kind == UnitKind::Caravan && u.nation == c.nation).count();
            if out > n.cities as usize / 4 {
                continue;
            }
            let range = 18.0 + n.age as f32 * 9.0;
            let goals: Vec<(u32, (u16, u16))> = self
                .cities
                .iter()
                .filter(|g| {
                    g.id != c.id
                        && g.distance(c) < range
                        && (g.nation == c.nation
                            || self.relation(g.nation, c.nation).is_some_and(|r| r.contact && r.stance != Stance::War))
                })
                .map(|g| (g.id, g.spot()))
                .collect();
            if goals.is_empty() {
                continue;
            }
            let (goal, end) = *self.rng.pick(&goals);
            let (nation, home, start, sail) = (c.nation, c.id, c.spot(), n.sail());
            if let Some(path) = path::find(&self.map, start, end, sail, 3000) {
                self.send(UnitKind::Caravan, nation, home, Some(goal), path, 1.0);
            }
        }
    }
}
