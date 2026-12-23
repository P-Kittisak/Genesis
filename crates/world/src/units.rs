//! ผู้อพยพ กองทัพ และคาราวานที่เดินทางบนแผนที่

use crate::chronicle::EventKind;
use crate::map::ROAD;
use crate::state::*;
use crate::tech;

impl World {
    pub(crate) fn send(
        &mut self,
        kind: UnitKind,
        nation: u32,
        home: u32,
        target: Option<u32>,
        path: Vec<(u16, u16)>,
        men: f32,
    ) {
        let id = self.fresh_id();
        self.units.push(Unit { id, kind, nation, path, at: 0.0, was: 0.0, men, home, target, siege: false });
    }

    /// วางกองทัพนิ่งไว้ที่จุดหนึ่ง ใช้ในเทสต์
    pub fn add_army(&mut self, nation: u32, men: f32, x: f32, y: f32) {
        let home = self.nations[nation as usize].capital;
        self.send(UnitKind::Army, nation, home, None, vec![(x as u16, y as u16)], men);
    }

    pub(crate) fn move_units(&mut self) {
        for u in &mut self.units {
            u.was = u.at;
            if !u.siege {
                let speed = match self.nations[u.nation as usize].age {
                    0 | 1 => 1.6,
                    2..=4 => 2.4,
                    5 => 3.2,
                    6 => 4.5,
                    _ => 6.0,
                };
                u.at = (u.at + speed).min((u.path.len() - 1) as f32);
            }
        }
        self.clash();
        let ids: Vec<u32> = self.units.iter().map(|u| u.id).collect();
        for id in ids {
            // อาจหายไปแล้วเพราะเหตุการณ์ของหน่วยก่อนหน้า
            let Some(i) = self.units.iter().position(|u| u.id == id) else { continue };
            if !self.units[i].arrived() {
                continue;
            }
            match self.units[i].kind {
                UnitKind::Settlers => {
                    let u = self.units.remove(i);
                    self.settle(u);
                }
                UnitKind::Caravan => {
                    let u = self.units.remove(i);
                    self.deliver(u);
                }
                UnitKind::Army => self.besiege(i),
            }
        }
    }

    fn settle(&mut self, u: Unit) {
        let (x, y) = *u.path.last().unwrap();
        let i = y as usize * crate::map::W + x as usize;
        let taken = self.cities.iter().any(|c| (c.x as f32 - x as f32).hypot(c.y as f32 - y as f32) < 4.0);
        let owner = self.map.owner[i];
        if !self.livable(i) || taken || (owner != 0 && owner != u.nation as u16 + 1) {
            if let Some(home) = self.city_mut(u.home) {
                home.pop += u.men;
            }
            return;
        }
        let id = self.add_city(u.nation, x, y, u.men.max(20.0));
        let home = self.city(u.home).map(|c| (c.love, c.fear, c.faith));
        let c = self.city_mut(id).unwrap();
        if let Some((love, fear, faith)) = home {
            (c.love, c.fear, c.faith) = (love, fear, faith);
        }
        let text = format!("{}ตั้งเมือง{}", self.nations[u.nation as usize].title(), self.city(id).unwrap().name);
        self.tell(EventKind::City, 1, (x, y), [Some(u.nation), None], text);
    }

    fn deliver(&mut self, u: Unit) {
        let Some(goal) = u.target.and_then(|t| self.city_index(t)) else { return };
        let Some(home) = self.city_index(u.home) else { return };
        let (host, guest) = (self.cities[goal].nation, u.nation);
        if self.at_war(host, guest) {
            return;
        }
        for i in [goal, home] {
            self.cities[i].trade = (self.cities[i].trade + 0.3).min(1.5);
        }
        // โรคและศาสนาเดินทางไปกับคาราวาน
        for (from, to) in [(home, goal), (goal, home)] {
            if self.cities[from].plague > 0.2 && self.rng.chance(0.5) {
                self.infect(to, 0.7);
            }
        }
        self.carry_faith(home, goal);
        if host != guest {
            let r = self.relation_mut(host, guest);
            r.score = (r.score + 3.0).min(100.0);
            for (learner, teacher) in [(host, guest), (guest, host)] {
                let Some(f) = self.nations[learner as usize].focus else { continue };
                if self.nations[teacher as usize].knows(f as usize) {
                    self.nations[learner as usize].progress += tech::cost(f as usize) * 0.06;
                }
            }
        }
        if self.nations[guest as usize].age >= 3 && u.path.len() < 28 {
            for (x, y) in u.path {
                let i = y as usize * crate::map::W + x as usize;
                if self.map.is_land(i) {
                    self.map.land_use[i] |= ROAD;
                }
            }
        }
    }

    /// กองทัพศัตรูที่เดินมาเจอกันรบกันกลางทาง
    fn clash(&mut self) {
        let armies: Vec<usize> = (0..self.units.len()).filter(|&i| self.units[i].kind == UnitKind::Army).collect();
        for (k, &i) in armies.iter().enumerate() {
            for &j in &armies[k + 1..] {
                let (a, b) = (&self.units[i], &self.units[j]);
                let (pa, pb) = (a.pos(), b.pos());
                if a.men <= 0.0
                    || b.men <= 0.0
                    || (pa.0 - pb.0).hypot(pa.1 - pb.1) > 1.6
                    || !self.at_war(a.nation, b.nation)
                {
                    continue;
                }
                let force = |u: &Unit| u.men * self.nations[u.nation as usize].might();
                let (fa, fb) = (force(a) * self.rng.clone().between(0.7, 1.3), force(b));
                self.rng.bits();
                let (win, lose, odds) = if fa > fb { (i, j, fb / fa) } else { (j, i, fa / fb) };
                self.units[win].men *= 1.0 - 0.6 * odds;
                self.units[lose].men = 0.0;
                let n = self.units[lose].nation as usize;
                self.nations[n].weariness = (self.nations[n].weariness + 0.05).min(1.0);
            }
        }
        self.units.retain(|u| u.men > 0.0);
    }

    fn besiege(&mut self, i: usize) {
        let u = self.units[i].clone();
        let goal = u.target.and_then(|t| self.city_index(t));
        let Some(g) = goal.filter(|&g| self.at_war(self.cities[g].nation, u.nation)) else {
            // ไม่มีอะไรให้รบแล้ว คนกลับบ้าน
            self.units.remove(i);
            let home = self.city_index(u.home).filter(|&h| self.cities[h].nation == u.nation);
            if let Some(h) = home {
                self.cities[h].pop += u.men;
            }
            return;
        };
        if self.charmed(self.cities[g].id, Charm::Ward) {
            // เกราะสวรรค์กันไว้ กองทัพต้องกลับบ้าน
            self.units.remove(i);
            if let Some(h) = self.city_index(u.home).filter(|&h| self.cities[h].nation == u.nation) {
                self.cities[h].pop += u.men;
            }
            let n = &mut self.nations[u.nation as usize];
            n.weariness = (n.weariness + 0.08).min(1.0);
            return;
        }
        let luck = self.rng.between(0.6, 1.4);
        let c = &self.cities[g];
        let (us, them) = (&self.nations[u.nation as usize], &self.nations[c.nation as usize]);
        let fort = if them.knows(tech::MASONRY) { 1.7 } else { 1.25 };
        let guard = c.pop * 0.1 * them.might() * fort * (0.5 + 0.5 * them.stability);
        let odds = (u.men * us.might() * luck / guard.max(1.0)).clamp(0.1, 6.0);
        let loser = c.nation;
        let c = &mut self.cities[g];
        c.walls = (c.walls - 0.22 * odds.min(3.0)).max(0.0);
        c.wound(Cause::War, 0.02 * odds.min(3.0));
        let fallen = c.walls <= 0.0;
        let army = &mut self.units[i];
        army.siege = true;
        army.men *= 1.0 - (0.14 / odds).min(0.6);
        let men = army.men;
        if fallen {
            self.units.remove(i);
            self.capture(g, u.nation, men);
        } else if men < 0.25 * u.men.max(8.0) || men < 4.0 {
            self.units.remove(i);
            let n = &mut self.nations[u.nation as usize];
            n.weariness = (n.weariness + 0.06).min(1.0);
        } else {
            let n = &mut self.nations[loser as usize];
            n.weariness = (n.weariness + 0.004).min(1.0);
        }
    }

    fn capture(&mut self, g: usize, winner: u32, men: f32) {
        let c = &mut self.cities[g];
        let loser = c.nation;
        c.wound(Cause::War, 0.22);
        c.pop += men;
        c.nation = winner;
        c.walls = 0.35;
        c.prayer = None;
        c.fear = (c.fear + 0.05).min(1.0);
        let (name, spot) = (c.name.clone(), c.spot());
        let l = &mut self.nations[loser as usize];
        l.lost[Cause::War as usize] += 1;
        l.weariness = (l.weariness + 0.07).min(1.0);
        let text =
            format!("{}ยึดเมือง{name}จาก{}", self.nations[winner as usize].title(), self.nations[loser as usize].title());
        self.tell(EventKind::Battle, 1, spot, [Some(winner), Some(loser)], text);
        self.borders_dirty = true;
        self.after_loss(loser, Cause::War, Some(winner), spot);
    }
}
