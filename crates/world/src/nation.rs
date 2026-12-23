//! ชีวิตของอาณาจักร: การค้นพบ เสถียรภาพ การแตกแยก และการล่มสลาย

use crate::chronicle::{EventKind, people};
use crate::state::*;
use crate::tech::{self, AGES, DISCOVERIES, PER_AGE};

impl World {
    /// รวมตัวเลขของเมืองขึ้นมาเป็นของอาณาจักร
    pub(crate) fn sum_nations(&mut self) {
        for n in &mut self.nations {
            (n.pop, n.cities, n.love, n.fear, n.hunger) = (0.0, 0, 0.0, 0.0, 0.0);
        }
        for c in &self.cities {
            let n = &mut self.nations[c.nation as usize];
            n.pop += c.pop;
            n.cities += 1;
            n.love += c.love * c.pop;
            n.fear += c.fear * c.pop;
            n.hunger += c.hunger() * c.pop;
        }
        for n in self.nations.iter_mut().filter(|n| n.cities > 0) {
            n.love /= n.pop;
            n.fear /= n.pop;
            n.hunger /= n.pop;
            if n.pop > n.peak.1 {
                n.peak = (self.year, n.pop);
            }
        }
    }

    pub(crate) fn live_nations(&mut self) {
        for id in 0..self.nations.len() as u32 {
            if self.nations[id as usize].fall.is_some() {
                continue;
            }
            self.research(id);
            self.rule(id);
            self.break_apart(id);
            let year = self.year;
            let n = &mut self.nations[id as usize];
            if year % 20 == 0 && n.fall.is_none() {
                n.history.push((year, n.pop, n.cities));
            }
        }
    }

    fn research(&mut self, id: u32) {
        let n = &self.nations[id as usize];
        let base = n.age as usize * PER_AGE;
        let open: Vec<usize> = (base..base + PER_AGE).filter(|&d| !n.knows(d)).collect();
        if open.is_empty() {
            return;
        }
        let eased = |d: usize| {
            let need = DISCOVERIES[d].need;
            if need == tech::Need::Nothing {
                1.0
            } else if n.assets & need.bit() != 0 {
                1.5
            } else {
                0.55
            }
        };
        // สิ่งที่เพื่อนบ้านรู้แล้ว เรียนตามได้เร็วกว่าคิดเอง
        let friends: Vec<u32> = self
            .relations
            .iter()
            .filter(|(k, r)| r.contact && r.stance != Stance::War && (k.0 == id || k.1 == id))
            .map(|(k, _)| if k.0 == id { k.1 } else { k.0 })
            .collect();
        let taught = |d: usize| {
            1.0 + (friends.iter().filter(|f| self.nations[**f as usize].knows(d)).count() as f32).min(4.0) * 0.45
        };
        let speed = |d: usize| eased(d) * taught(d);
        let d = match n.focus {
            Some(f) if open.contains(&(f as usize)) => f as usize,
            _ => open.iter().copied().max_by(|a, b| speed(*a).total_cmp(&speed(*b))).unwrap(),
        };
        let minds = 0.75 + 0.28 * (1.0 + n.cities as f32).ln();
        let gain = minds * (0.55 + 0.8 * n.traits.mind) * (0.3 + 0.9 * n.stability) * speed(d);
        let n = &mut self.nations[id as usize];
        n.focus = Some(d as u8);
        n.progress += gain;
        if n.progress >= tech::cost(d) {
            self.discover(id, d);
        }
    }

    pub(crate) fn discover(&mut self, id: u32, d: usize) {
        let first = !self.nations.iter().any(|n| n.knows(d));
        let spot = self.capital_spot(id);
        let n = &mut self.nations[id as usize];
        n.known |= 1 << d;
        n.progress = 0.0;
        n.focus = None;
        let title = n.title();
        let what = &DISCOVERIES[d];
        let text = if first {
            format!("{title}เป็นพวกแรกที่ค้นพบ{} {}", what.name, what.gist)
        } else {
            format!("{title}เรียนรู้{}", what.name)
        };
        self.tell(EventKind::Discovery, if first { 2 } else { 1 }, spot, [Some(id), None], text);
        let n = &self.nations[id as usize];
        let base = n.age as usize * PER_AGE;
        if !(base..base + PER_AGE).all(|d| n.knows(d)) {
            return;
        }
        if n.age as usize + 1 < AGES.len() {
            let age = n.age + 1;
            let first = !self.nations.iter().any(|n| n.age >= age);
            self.nations[id as usize].age = age;
            let title = self.nations[id as usize].title();
            let text = if first {
                format!("{title}พาโลกเข้าสู่{}", AGES[age as usize])
            } else {
                format!("{title}ก้าวเข้าสู่{}", AGES[age as usize])
            };
            self.tell(EventKind::Age, if first { 3 } else { 2 }, spot, [Some(id), None], text);
        } else {
            let first = self.star.is_none();
            let text = if first {
                self.star = Some((self.year, id));
                format!("ยานข้ามดวงดาวลำแรกของมนุษย์ออกเดินทางจาก{title}")
            } else {
                format!("{title}ปล่อยยานข้ามดวงดาว")
            };
            self.tell(EventKind::Star, 3, spot, [Some(id), None], text);
        }
    }

    pub(crate) fn capital_spot(&self, id: u32) -> (u16, u16) {
        self.city(self.nations[id as usize].capital).map_or((0, 0), |c| c.spot())
    }

    fn rule(&mut self, id: u32) {
        let wars = self.with_stance(id, Stance::War).len() as f32;
        let mixed = {
            let n = &self.nations[id as usize];
            let other = self.cities_of(id).filter(|c| c.faith.is_some() && c.faith != n.faith).count();
            other as f32 / n.cities.max(1) as f32
        };
        let new_ruler = self.rng.chance(0.035).then(|| self.rng.between(-1.0, 1.0));
        let n = &mut self.nations[id as usize];
        n.weariness = (n.weariness + wars * 0.012 - if wars == 0.0 { 0.03 } else { 0.0 }).clamp(0.0, 1.0);
        let stretch = (n.cities as f32 / n.reach() - 1.0).max(0.0);
        let goal =
            0.72 + 0.16 * n.love - 0.26 * n.fear - 0.5 * n.hunger - 0.32 * n.weariness - 0.5 * stretch - 0.16 * mixed
                + 0.24 * n.ruler
                + if n.faith.is_some() { 0.05 } else { 0.0 };
        n.stability = (n.stability + (goal - n.stability) * 0.08).clamp(0.0, 1.0);
        if let Some(r) = new_ruler {
            n.ruler = r;
            if r.abs() > 0.82 && n.age >= 1 {
                let title = n.title();
                let text = if r > 0.0 {
                    format!("ผู้นำที่ปรีชาขึ้นปกครอง{title} บ้านเมืองเข้าสู่ยุคทอง")
                } else {
                    format!("ทรราชยึดอำนาจใน{title} ผู้คนเดือดร้อน")
                };
                let spot = self.capital_spot(id);
                self.tell(EventKind::Ruler, 1, spot, [Some(id), None], text);
            }
        }
    }

    fn break_apart(&mut self, id: u32) {
        // โลกที่แตกเป็นรัฐเล็กเต็มไปหมดแล้ว รัฐใหม่ตั้งตัวได้ยาก
        let room = 1.0 - self.living().count() as f32 / 30.0;
        let n = &self.nations[id as usize];
        if n.cities < 3 || room <= 0.0 {
            return;
        }
        if n.stability < 0.17 && n.cities >= 5 && self.rng.chance(0.07) {
            self.shatter(id);
        } else if n.stability < 0.48 {
            let p = (0.48 - n.stability) * 0.14 * (n.cities as f32 / 5.0).min(2.0);
            if self.rng.chance(p * room) {
                self.secede(id, None);
            }
        }
    }

    /// เมืองที่ไกลเมืองหลวงที่สุดพาเพื่อนบ้านแยกออกไป
    pub(crate) fn secede(&mut self, id: u32, chosen: Option<u32>) {
        let Some(capital) = self.city(self.nations[id as usize].capital).cloned() else { return };
        let ours: Vec<City> = self.cities_of(id).filter(|c| c.id != capital.id).cloned().collect();
        let score = |c: &City| c.distance(&capital) + 25.0 * (c.fear + c.hunger()) - 12.0 * c.love;
        let restless = ours.iter().max_by(|a, b| score(a).total_cmp(&score(b)));
        let Some(leader) = chosen.map_or(restless, |id| ours.iter().find(|c| c.id == id)) else { return };
        let limit = (ours.len() / 2).max(1);
        let mut rebels: Vec<&City> = ours.iter().filter(|c| c.distance(leader) < c.distance(&capital)).collect();
        rebels.sort_by(|a, b| a.distance(leader).total_cmp(&b.distance(leader)));
        let rebels: Vec<u32> = rebels.into_iter().take(limit).map(|c| c.id).collect();
        let old = self.nations[id as usize].title();
        let new = self.branch(id, &rebels);
        let title = self.nations[new as usize].title();
        self.nations[id as usize].lost[Cause::Revolt as usize] += rebels.len() as u16;
        self.nations[id as usize].stability = (self.nations[id as usize].stability + 0.22).min(1.0);
        let text = format!("เมือง{}นำผู้คนแยกตัวจาก{old} ตั้ง{title}", leader.name);
        self.tell(EventKind::Split, 2, leader.spot(), [Some(new), Some(id)], text);
        let fight = self.rng.chance(0.4);
        let r = self.relation_mut(id, new);
        r.score = -35.0;
        r.contact = true;
        if fight {
            self.declare_war(id, new, "ปราบกบฏ");
        }
    }

    /// อาณาจักรแตกเป็นเสี่ยง ทุกเมืองไปอยู่กับรัฐใหม่
    fn shatter(&mut self, id: u32) {
        let mut left: Vec<City> = self.cities_of(id).cloned().collect();
        let parts = (left.len() / 4).clamp(2, 5);
        let size = left.len().div_ceil(parts);
        while !left.is_empty() {
            let seed = left.remove(0);
            left.sort_by(|a, b| a.distance(&seed).total_cmp(&b.distance(&seed)));
            let mut group = vec![seed.id];
            group.extend(left.drain(..(size - 1).min(left.len())).map(|c| c.id));
            self.branch(id, &group);
            self.nations[id as usize].lost[Cause::Revolt as usize] += group.len() as u16;
        }
        self.end_nation(id, Cause::Revolt, None, None);
    }

    /// สร้างอาณาจักรใหม่จากเมืองที่ให้มา รับความรู้เดิมแต่นิสัยเพี้ยนไป
    fn branch(&mut self, from: u32, cities: &[u32]) -> u32 {
        let id = self.nations.len() as u32;
        let old = self.nations[from as usize].clone();
        let traits = old.traits.drift(&mut self.rng);
        let mut n = self.blank_nation(id, old.style, traits, Some(from));
        (n.age, n.known, n.faith, n.seen) = (old.age, old.known, old.faith, old.seen);
        n.stability = 0.68;
        n.cities = cities.len() as u16;
        n.capital = cities[0];
        self.nations.push(n);
        for c in cities {
            self.city_mut(*c).unwrap().nation = id;
        }
        self.borders_dirty = true;
        self.sum_nations();
        id
    }

    /// เรียกทุกครั้งที่อาณาจักรเสียเมือง
    pub(crate) fn after_loss(&mut self, id: u32, cause: Cause, by: Option<u32>, spot: (u16, u16)) {
        let biggest = self.cities_of(id).max_by(|a, b| a.pop.total_cmp(&b.pop)).map(|c| c.id);
        match biggest {
            None => self.end_nation(id, cause, by, Some(spot)),
            Some(big) if self.city(self.nations[id as usize].capital).is_none_or(|c| c.nation != id) => {
                self.nations[id as usize].capital = big;
                let n = &mut self.nations[id as usize];
                n.stability = (n.stability - 0.12).max(0.0);
            }
            _ => {}
        }
    }

    fn end_nation(&mut self, id: u32, cause: Cause, by: Option<u32>, spot: Option<(u16, u16)>) {
        let n = &self.nations[id as usize];
        let years = self.year - n.born;
        let mut why = match (cause, by) {
            (Cause::War, Some(b)) => format!("พ่ายแพ้แก่{}", self.nations[b as usize].title()),
            (Cause::Revolt, _) => "แตกเป็นหลายรัฐเพราะปกครองไม่ไหว".to_string(),
            (c, _) => format!("สิ้นสุดลงเพราะ{}", c.name()),
        };
        // สาเหตุสะสมที่ไม่ใช่ฟางเส้นสุดท้าย
        let other = Cause::ALL.into_iter().filter(|c| *c != cause).max_by_key(|c| n.lost[*c as usize]).unwrap();
        if n.lost[other as usize] > 1 {
            why += &format!(" หลังเสีย {} เมืองให้{}", n.lost[other as usize], other.name());
        }
        let peak = format!("เคยมีคนมากที่สุด {} ในปีที่ {}", people(n.peak.1), n.peak.0);
        let text = format!("{}ล่มสลาย อยู่มา {years} ปี {why} {peak}", n.title());
        let spot = spot.unwrap_or_else(|| self.capital_spot(id));
        let weight = if n.peak.1 > 0.08 * self.population() && years > 200 { 3 } else { 2 };
        self.tell(EventKind::Fall, weight, spot, [Some(id), by], text);
        let year = self.year;
        let n = &mut self.nations[id as usize];
        n.fall = Some(Fall { year, cause, by, why });
        n.history.push((year, 0.0, 0));
        n.cities = 0;
        self.units.retain(|u| u.nation != id);
        self.relations.retain(|k, _| k.0 != id && k.1 != id);
        for o in self.map.owner.iter_mut().filter(|o| **o == id as u16 + 1) {
            *o = 0;
        }
        self.borders_dirty = true;
    }
}
