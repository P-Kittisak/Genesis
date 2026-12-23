//! ผลของพลังพระเจ้าแต่ละอย่าง ทางเดียวที่ผู้เล่นเปลี่ยนโลกได้

use crate::chronicle::{Event, EventKind};
use crate::city::MAX_CITIES;
use crate::life::{FoeKind, SeasonKind};
use crate::map::{FIELD, H, Res, SEA, TOWN, W};
use crate::power::{CastError, Power};
use crate::state::*;
use crate::tech::{self, DISCOVERIES, PER_AGE};

type Hits = [(u32, f32)];
const MISS: Result<(), CastError> = Err(CastError::NoTarget);
const MOST_BEASTS: usize = 3;

impl World {
    /// ใช้พลังที่จุดหนึ่ง ถ้าใช้ไม่ได้ โลกและศรัทธาต้องไม่เปลี่ยน
    pub fn cast(&mut self, power: Power, x: f32, y: f32) -> Result<(), CastError> {
        if !((0.0..W as f32).contains(&x) && (0.0..H as f32).contains(&y)) {
            return Err(CastError::OutOfMap);
        }
        if self.devotion < power.cost() {
            return Err(CastError::NotEnoughFaith);
        }
        let r = if power.worldwide() { f32::INFINITY } else { power.radius() };
        let near = |c: &City| (c.x as f32 + 0.5 - x).hypot(c.y as f32 + 0.5 - y);
        let mut hit: Vec<(u32, f32)> = self.cities.iter().map(|c| (c.id, near(c))).filter(|c| c.1 <= r).collect();
        hit.sort_by(|a, b| a.1.total_cmp(&b.1));
        let closest = hit.first().map(|c| c.0);
        // คนที่อยู่ใกล้พอจะเห็น จดจำว่าเทพของตนทำอะไร
        let watchers: Vec<u32> = self.cities.iter().filter(|c| near(c) <= r + 6.0).map(|c| c.nation).collect();
        let shares: Vec<(u32, f32)> =
            watchers.into_iter().map(|n| (n, 1.0 / self.nations[n as usize].cities.max(1) as f32)).collect();

        use Power::*;
        match power {
            Rain | Lightning | Drought | Storm | Tsunami | Chill | Warmth | Eclipse => self.sky(power, x, y, &hit)?,
            Raise | Lower | Level | Forest | River | Ore | Quake | Volcano => self.ground(power, x, y, &hit)?,
            Bless | Manna | Elixir | Ward | Tribe | Guide | Prophet | Appear => self.folk(power, x, y, &hit)?,
            Inspire | Sage | Soothe | Embolden | Friendship | Peace | Provoke | Revolt => self.realm(power, &hit)?,
            Plague | Locusts | Fire | Curse | Darkness | Dragon | Meteor | Judgement => {
                self.wrath(power, x, y, &hit)?
            }
        }
        self.devotion -= power.cost();
        self.aftermath(power, x, y);
        for (n, share) in shares {
            self.nations[n as usize].seen[power as usize] += share;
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

    /// ผลต่อฤดูยาว โลกร้อน สัตว์ร้าย และคำสัญญา
    fn aftermath(&mut self, power: Power, x: f32, y: f32) {
        let casts = &mut self.life.ledger.casts;
        casts.resize(Power::COUNT, 0);
        casts[power as usize] += 1;
        match power {
            Power::Lightning => self.slay_foes(x, y, power.radius() + 1.2, None),
            Power::Meteor | Power::Volcano | Power::Fire => self.slay_foes(x, y, power.radius(), None),
            Power::Quake => self.slay_foes(x, y, power.radius(), Some(FoeKind::Vine)),
            Power::Storm => self.slay_foes(x, y, power.radius(), Some(FoeKind::Saucer)),
            _ => {}
        }
        match power {
            Power::Forest => self.add_heat(-0.012),
            Power::Chill => self.add_heat(-0.01),
            Power::Volcano => self.add_heat(-0.1),
            Power::Eclipse => self.add_heat(-0.2),
            _ => {}
        }
        match power {
            Power::Warmth => self.push_season(SeasonKind::Winter, 2),
            Power::Chill => self.push_season(SeasonKind::Bloom, 2),
            _ => {}
        }
        self.fulfil(power, x, y);
    }

    fn sky(&mut self, power: Power, x: f32, y: f32, hit: &Hits) -> Result<(), CastError> {
        let r = power.radius();
        match power {
            Power::Rain => {
                let tiles = self.land_near(x, y, r);
                let wet = tiles.iter().map(|&i| self.map.boost[i] as f32).sum::<f32>() / tiles.len().max(1) as f32;
                let flood = wet > 68.0;
                tiles.iter().for_each(|&i| self.map.add_boost(i, if flood { -45 } else { 45 }));
                self.droughts.retain(|d| (d.x - x).hypot(d.y - y) > d.r + r * 0.5);
                for &(id, _) in hit {
                    if flood {
                        self.hurt(id, Cause::Divine, 0.1, 0.12);
                    } else {
                        self.please(id, 0.05, Some(Prayer::Rain));
                    }
                }
            }
            Power::Lightning => {
                for (i, _) in self.map.disc(x, y, r) {
                    self.map.wood[i] = 0;
                    self.map.add_boost(i, -20);
                }
                self.slay_beasts(x, y, r + 1.2);
                self.batter(x, y, r, hit, 0.08, 0.08);
            }
            Power::Drought => {
                let tiles = self.land_near(x, y, r);
                if tiles.is_empty() {
                    return MISS;
                }
                tiles.iter().for_each(|&i| self.map.add_boost(i, -40));
                self.start_drought(x, y, r, 18);
                hit.iter().for_each(|h| self.hurt(h.0, Cause::Famine, 0.02, 0.12));
            }
            Power::Storm => {
                for (i, _) in self.map.disc(x, y, r) {
                    self.map.wood[i] /= 3;
                }
                self.batter(x, y, r, hit, 0.1, 0.5);
            }
            Power::Tsunami => {
                let shore: Vec<usize> = self
                    .land_near(x, y, r)
                    .into_iter()
                    .filter(|&i| {
                        let (tx, ty) = ((i % W) as f32 + 0.5, (i / W) as f32 + 0.5);
                        self.map.disc(tx, ty, 3.0).any(|(j, _)| !self.map.is_land(j))
                    })
                    .collect();
                if shore.is_empty() {
                    return MISS;
                }
                for &i in &shore {
                    self.map.add_boost(i, -60);
                    self.map.wood[i] = 0;
                }
                let drowned = |u: &Unit| {
                    let (ux, uy) = u.pos();
                    (ux - x).hypot(uy - y) <= r && {
                        let i = uy as usize * W + ux as usize;
                        !self.map.is_land(i) || shore.contains(&i)
                    }
                };
                let lost: Vec<u32> = self.units.iter().filter(|u| drowned(u)).map(|u| u.id).collect();
                self.units.retain(|u| !lost.contains(&u.id));
                for &(id, _) in hit {
                    if self.city(id).is_some_and(|c| shore.contains(&c.tile())) {
                        self.hurt(id, Cause::Divine, 0.36, 0.25);
                    }
                }
            }
            Power::Chill | Power::Warmth => {
                let (warm, damp) = if power == Power::Chill { (-18, 0) } else { (18, -6) };
                let tiles: Vec<usize> = self.map.disc(x, y, r).map(|t| t.0).collect();
                for i in tiles {
                    self.map.change_climate(i, warm, damp);
                    self.map.refresh(i);
                }
                self.borders_dirty = true;
                hit.iter().for_each(|h| self.awe(h.0, 0.02, 0.03));
            }
            _ => {
                for i in 0..W * H {
                    if self.map.is_land(i) {
                        self.map.add_boost(i, -45);
                    }
                }
                hit.iter().for_each(|h| self.hurt(h.0, Cause::Famine, 0.02, 0.2));
                let text = "ตะวันมืดดับกลางวัน พืชผลล้มตายทั่วทั้งโลก".to_string();
                self.tell(EventKind::Miracle, 3, (x as u16, y as u16), [None, None], text);
            }
        }
        Ok(())
    }

    fn ground(&mut self, power: Power, x: f32, y: f32, hit: &Hits) -> Result<(), CastError> {
        let r = power.radius();
        let here = y as usize * W + x as usize;
        match power {
            Power::Raise | Power::Lower => {
                let sign = if power == Power::Raise { 1.0 } else { -1.0 };
                for (i, d) in self.map.disc(x, y, r) {
                    let push = sign * 0.11 * (1.0 - (d / r).powi(2) * 0.8);
                    self.map.elev[i] = (self.map.elev[i] + push).clamp(0.05, 0.98);
                }
                self.reshape(x, y, r);
                let (love, fear) = if sign > 0.0 { (0.03, 0.03) } else { (0.0, 0.08) };
                hit.iter().for_each(|h| self.awe(h.0, love, fear));
            }
            Power::Level => {
                let tiles = self.land_near(x, y, r);
                if tiles.is_empty() {
                    return MISS;
                }
                for i in tiles {
                    let e = self.map.elev[i];
                    self.map.elev[i] = (e + (SEA + 0.08 - e) * 0.45).max(SEA + 0.004);
                }
                self.reshape(x, y, r);
                hit.iter().for_each(|h| self.awe(h.0, 0.04, 0.01));
            }
            Power::Forest => {
                let tiles: Vec<usize> =
                    self.land_near(x, y, r).into_iter().filter(|&i| self.map.elev[i] <= 0.63).collect();
                if tiles.is_empty() {
                    return MISS;
                }
                for i in tiles {
                    let (damp, warm) = (0.57 - self.map.dampness(i), 0.31 - self.map.warmth(i));
                    let up = |v: f32| (v.max(0.0) * 100.0).ceil() as i32;
                    self.map.change_climate(i, up(warm), up(damp));
                    self.map.refresh(i);
                    self.map.boost[i] = self.map.boost[i].max(0);
                    if self.map.land_use[i] & TOWN == 0 {
                        self.map.wood[i] = self.map.wood[i].max(self.map.wild_wood(i));
                    }
                }
                self.borders_dirty = true;
                hit.iter().for_each(|h| self.awe(h.0, 0.05, 0.0));
            }
            Power::River => {
                if !self.map.carve_river(here) {
                    return MISS;
                }
                self.borders_dirty = true;
                hit.iter().for_each(|h| self.please(h.0, 0.08, Some(Prayer::Rain)));
            }
            Power::Ore => {
                let mut spots: Vec<(usize, f32)> = self.map.disc(x, y, r).collect();
                spots.sort_by(|a, b| a.1.total_cmp(&b.1));
                let free = |i: usize| self.map.is_land(i) && self.map.res[i] == Res::None;
                let Some(i) = spots.into_iter().map(|s| s.0).find(|&i| free(i)) else { return MISS };
                let owner = self.map.owner[i].checked_sub(1).map(|n| n as u32);
                let owner = owner.or_else(|| hit.first().and_then(|h| self.city(h.0)).map(|c| c.nation));
                // แร่ที่การค้นพบถัดไปของเจ้าของดินแดนต้องใช้และยังไม่มี
                let lacking = owner.and_then(|n| {
                    let n = &self.nations[n as usize];
                    (0..DISCOVERIES.len()).filter(|&d| !n.knows(d)).find_map(|d| match DISCOVERIES[d].need {
                        tech::Need::Has(r) if n.assets & DISCOVERIES[d].need.bit() == 0 => Some(r),
                        _ => None,
                    })
                });
                let res = lacking.unwrap_or_else(|| *self.rng.pick(&Res::ALL));
                self.map.bury_ore(i, res);
                self.borders_dirty = true;
                hit.iter().for_each(|h| self.awe(h.0, 0.05, 0.0));
                let place = hit.first().and_then(|h| self.city(h.0)).map(|c| format!("ใกล้เมือง{}", c.name));
                let text = format!("แผ่นดินเผย{}{}", res.name(), place.unwrap_or_else(|| "กลางแดนร้าง".into()));
                self.tell(EventKind::Miracle, 1, ((i % W) as u16, (i / W) as u16), [owner, None], text);
            }
            Power::Quake => self.shake(x, y, r, 1.0),
            _ => {
                for (i, d) in self.map.disc(x, y, r + 5.0) {
                    if d > r {
                        self.map.add_boost(i, 60);
                        continue;
                    }
                    let rough = 0.92 + 0.16 * self.rng.f32();
                    let cone = SEA + 0.02 + 0.44 * (1.0 - d / r).powf(0.8) * rough;
                    self.map.elev[i] = self.map.elev[i].max(cone).min(0.98);
                    self.map.boost[i] = -100;
                    self.map.wood[i] = 0;
                    self.map.land_use[i] = 0;
                }
                self.reshape(x, y, r);
                self.units.retain(|u| (u.pos().0 - x).hypot(u.pos().1 - y) > r);
                hit.iter().for_each(|h| self.hurt(h.0, Cause::Divine, 0.9 - 0.6 * h.1 / r, 0.4));
                if hit.is_empty() {
                    let text = "ภูเขาไฟผุดขึ้นกลางแดนร้าง".to_string();
                    self.tell(EventKind::Miracle, 2, (x as u16, y as u16), [None, None], text);
                }
            }
        }
        Ok(())
    }

    fn folk(&mut self, power: Power, x: f32, y: f32, hit: &Hits) -> Result<(), CastError> {
        let year = self.year;
        let first = hit.first().map(|h| h.0).ok_or(CastError::NoTarget);
        match power {
            Power::Bless => {
                for &(id, _) in hit {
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
            Power::Manna => {
                first?;
                for i in self.land_near(x, y, power.radius()) {
                    self.map.boost[i] = self.map.boost[i].max(70);
                }
                for &(id, _) in hit {
                    self.please(id, 0.09, Some(Prayer::Rain));
                    let c = self.city_mut(id).unwrap();
                    c.pop = c.pop.max((c.pop * 1.4).min(c.cap * 1.05));
                    c.hurt[Cause::Famine as usize] = 0.0;
                }
            }
            Power::Elixir => {
                first?;
                for &(id, _) in hit {
                    self.please(id, 0.06, Some(Prayer::Heal));
                    let c = self.city_mut(id).unwrap();
                    (c.plague, c.immune_until) = (0.0, year + 150);
                }
            }
            Power::Ward => {
                let id = first?;
                self.enchant(id, Charm::Ward, 40);
                // กองทัพที่ล้อมอยู่ต้องถอยทันที
                self.units.retain(|u| !(u.siege && u.target == Some(id)));
                self.please(id, 0.1, Some(Prayer::Save));
                self.city_mut(id).unwrap().walls = 1.0;
            }
            Power::Tribe => {
                let i = y as usize * W + x as usize;
                let far = self.cities.iter().all(|c| (c.x as f32 + 0.5 - x).hypot(c.y as f32 + 0.5 - y) >= 5.0);
                let room = self.cities.len() < MAX_CITIES && self.living().count() < 30;
                if !self.livable(i) || self.map.owner[i] != 0 || !far || !room {
                    return MISS;
                }
                let city = self.plant_tribe(x as u16, y as u16);
                let c = self.city_mut(city).unwrap();
                c.love = 0.8;
                let (nation, spot) = (c.nation, c.spot());
                let text = format!("เทพปั้นมนุษย์กลุ่มใหม่จากดิน เกิดเป็น{}", self.nations[nation as usize].title());
                self.tell(EventKind::Miracle, 2, spot, [Some(nation), None], text);
            }
            Power::Guide => return self.guide(x as u16, y as u16),
            Power::Prophet => {
                let id = first?;
                let nation = self.city(id).unwrap().nation;
                self.nations[nation as usize].seen[power as usize] += 1.0;
                self.found_faith(nation);
                let faith = self.nations[nation as usize].faith;
                for c in self.cities.iter_mut().filter(|c| c.nation == nation) {
                    c.love = (c.love + 0.12).min(1.0);
                    if c.id == id || c.faith.is_none() {
                        c.faith = faith;
                    }
                }
            }
            _ => {
                first?;
                for &(id, _) in hit {
                    self.please(id, 0.3, None);
                    let nation = self.city(id).unwrap().nation;
                    if self.nations[nation as usize].faith.is_none() {
                        self.nations[nation as usize].seen[power as usize] += 1.0;
                        self.found_faith(nation);
                    }
                    let faith = self.nations[nation as usize].faith;
                    let c = self.city_mut(id).unwrap();
                    c.faith = c.faith.or(faith);
                }
            }
        }
        Ok(())
    }

    /// พลังที่มีผลกับทั้งอาณาจักรของเมืองที่ใกล้ที่สุด
    fn realm(&mut self, power: Power, hit: &Hits) -> Result<(), CastError> {
        let city = hit.first().ok_or(CastError::NoTarget)?.0;
        let c = self.city(city).unwrap();
        let (id, spot) = (c.nation, c.spot());
        let neighbours = |w: &World| -> Vec<(u32, Relation)> {
            let ours = w.relations.iter().filter(|(k, r)| r.contact && (k.0 == id || k.1 == id));
            ours.map(|(k, r)| (if k.0 == id { k.1 } else { k.0 }, *r)).collect()
        };
        let n = &mut self.nations[id as usize];
        match power {
            Power::Inspire => {
                self.please(city, 0.06, None);
                self.inspire(id);
            }
            Power::Sage => {
                n.ruler = 1.0;
                n.stability = (n.stability + 0.12).min(1.0);
                let text = format!("เทพส่งผู้นำที่ปรีชามาปกครอง{} บ้านเมืองเข้าสู่ยุคทอง", n.title());
                self.please(city, 0.06, None);
                self.tell(EventKind::Ruler, 2, spot, [Some(id), None], text);
            }
            Power::Soothe | Power::Embolden => {
                let calm = power == Power::Soothe;
                n.traits.war = (n.traits.war + if calm { -0.3 } else { 0.3 }).clamp(0.05, 0.95);
                n.weariness = 0.0;
                n.stability = (n.stability + 0.08).min(1.0);
                if !calm {
                    self.cities.iter_mut().filter(|c| c.nation == id).for_each(|c| c.walls = 1.0);
                    let armies = self.units.iter_mut().filter(|u| u.nation == id && u.kind == UnitKind::Army);
                    armies.for_each(|u| u.men *= 1.5);
                }
                self.awe(city, 0.05, 0.0);
            }
            Power::Friendship => {
                let full = |w: &World, n: u32| w.with_stance(n, Stance::Ally).len() >= 2;
                let options = neighbours(self).into_iter().filter(|(_, r)| r.stance == Stance::Peace);
                let best = options.filter(|(o, _)| !full(self, *o)).max_by(|a, b| a.1.score.total_cmp(&b.1.score));
                let Some((other, _)) = best.filter(|_| !full(self, id)) else { return MISS };
                self.befriend(id, other);
                self.relation_mut(id, other).score = 90.0;
                self.please(city, 0.05, None);
            }
            Power::Peace => {
                let foes = self.with_stance(id, Stance::War);
                if foes.is_empty() {
                    return MISS;
                }
                for foe in foes {
                    self.make_peace(id, foe);
                    self.relation_mut(id, foe).score = 15.0;
                    self.nations[foe as usize].weariness = 0.0;
                }
                self.nations[id as usize].weariness = 0.0;
                let homes: Vec<u32> = self.cities_of(id).map(|c| c.id).collect();
                homes.into_iter().for_each(|c| self.please(c, 0.06, Some(Prayer::Save)));
            }
            Power::Provoke => {
                let options = neighbours(self).into_iter().filter(|(_, r)| r.stance != Stance::War);
                let worst = options.min_by(|a, b| a.1.score.total_cmp(&b.1.score));
                let Some((other, _)) = worst else { return MISS };
                self.declare_war(id, other, "เสียงกระซิบจากฟ้า");
            }
            _ => {
                let capital = n.capital;
                let Some(leader) = hit.iter().map(|h| h.0).find(|&c| {
                    let nation = self.city(c).unwrap().nation;
                    c != capital && self.nations[nation as usize].capital != c
                }) else {
                    return MISS;
                };
                let nation = self.city(leader).unwrap().nation;
                self.secede(nation, Some(leader));
            }
        }
        Ok(())
    }

    fn wrath(&mut self, power: Power, x: f32, y: f32, hit: &Hits) -> Result<(), CastError> {
        let r = power.radius();
        let year = self.year;
        let first = hit.first().map(|h| h.0).ok_or(CastError::NoTarget);
        match power {
            Power::Plague => {
                let i = self.city_index(first?).unwrap();
                self.cities[i].immune_until = year;
                self.infect(i, 1.0);
                self.cities[i].fear = (self.cities[i].fear + 0.12).min(1.0);
            }
            Power::Locusts => {
                let tiles = self.land_near(x, y, r);
                if tiles.is_empty() {
                    return MISS;
                }
                for i in tiles {
                    self.map.add_boost(i, if self.map.land_use[i] & FIELD != 0 { -90 } else { -45 });
                }
                hit.iter().for_each(|h| self.hurt(h.0, Cause::Famine, 0.05, 0.1));
            }
            Power::Fire => {
                let mut burnt = self.land_near(x, y, 1.6);
                if burnt.is_empty() {
                    return MISS;
                }
                let mut k = 0;
                while k < burnt.len() && burnt.len() < 320 {
                    for j in self.map.around(burnt[k]) {
                        if self.map.wood[j] > 45 && !burnt.contains(&j) {
                            burnt.push(j);
                        }
                    }
                    k += 1;
                }
                for &i in &burnt {
                    self.map.wood[i] = 0;
                    self.map.add_boost(i, -45);
                }
                let near =
                    |c: &City| self.map.disc(c.x as f32 + 0.5, c.y as f32 + 0.5, 2.2).any(|t| burnt.contains(&t.0));
                let scorched: Vec<u32> = self.cities.iter().filter(|c| near(c)).map(|c| c.id).collect();
                scorched.into_iter().for_each(|c| self.hurt(c, Cause::Divine, 0.2, 0.16));
            }
            Power::Curse => {
                let id = first?;
                self.enchant(id, Charm::Curse, 30);
                self.hurt(id, Cause::Divine, 0.03, 0.2);
            }
            Power::Darkness => {
                let city = first?;
                let c = self.city(city).unwrap();
                let (id, spot) = (c.nation, c.spot());
                let n = &mut self.nations[id as usize];
                let Some(lost) = (0..DISCOVERIES.len()).rev().find(|&d| n.knows(d)) else { return MISS };
                n.known &= !(1 << lost);
                n.age = n.age.min((lost / PER_AGE) as u8);
                (n.focus, n.progress) = (None, 0.0);
                let text = format!("ความมืดปกคลุม{} ผู้คนลืม{}", n.title(), DISCOVERIES[lost].name);
                self.awe(city, 0.0, 0.15);
                self.tell(EventKind::Miracle, 2, spot, [Some(id), None], text);
            }
            Power::Dragon => {
                if self.beasts.len() >= MOST_BEASTS {
                    return MISS;
                }
                self.beasts.push(Beast { x, y, was: (x, y), until: year + 22, last: None });
                hit.iter().for_each(|h| self.awe(h.0, 0.0, 0.1));
                let text = "มังกรตื่นขึ้นจากหลับใหล ท้องฟ้าเป็นของมัน".to_string();
                self.tell(EventKind::Miracle, 3, (x as u16, y as u16), [None, None], text);
            }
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
                hit.iter().for_each(|h| self.hurt(h.0, Cause::Divine, 0.97 - 0.4 * h.1 / r, 0.45));
                // เห็นแสงวาบกันทั้งโลก
                self.cities.iter_mut().for_each(|c| c.fear = (c.fear + 0.08).min(1.0));
                if hit.is_empty() {
                    let text = "ดาวตกจากฟ้าลงกลางแดนร้าง".to_string();
                    self.tell(EventKind::Miracle, 2, (x as u16, y as u16), [None, None], text);
                }
            }
            _ => {
                let (mut spared, mut struck) = (0, 0);
                for &(id, _) in hit {
                    if self.city(id).is_some_and(|c| c.love >= 0.3) {
                        self.please(id, 0.2, None);
                        self.city_mut(id).unwrap().grace = 1.0;
                        spared += 1;
                    } else {
                        self.hurt(id, Cause::Divine, 0.45, 0.35);
                        struck += 1;
                    }
                }
                let text = format!("วันพิพากษามาถึง {struck} เมืองถูกลงทัณฑ์ {spared} เมืองได้รับพร");
                self.tell(EventKind::Miracle, 3, (x as u16, y as u16), [None, None], text);
            }
        }
        Ok(())
    }

    fn land_near(&self, x: f32, y: f32, r: f32) -> Vec<usize> {
        self.map.disc(x, y, r).map(|t| t.0).filter(|&i| self.map.is_land(i)).collect()
    }

    /// กองทัพและคาราวานในวงแตกกระจาย เมืองที่ถูกล้อมอยู่ถือว่าเทพมาช่วย เมืองอื่นเสียหาย
    fn batter(&mut self, x: f32, y: f32, r: f32, hit: &Hits, share: f32, walls: f32) {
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
        for &(id, _) in hit {
            if saved.contains(&id) {
                self.please(id, 0.08, Some(Prayer::Save));
            } else {
                self.hurt(id, Cause::Divine, share, 0.12);
                if let Some(c) = self.city_mut(id) {
                    c.walls = (c.walls - (walls - share).max(0.0)).max(0.05);
                }
            }
        }
    }

    /// ส่งคนจากเมืองที่ใกล้ที่สุดซึ่งเดินทางไปถึงได้
    fn guide(&mut self, x: u16, y: u16) -> Result<(), CastError> {
        let i = y as usize * W + x as usize;
        let away = |p: (u16, u16)| (p.0 as f32 - x as f32).hypot(p.1 as f32 - y as f32);
        if !self.livable(i) || self.cities.len() >= MAX_CITIES || self.cities.iter().any(|c| away(c.spot()) < 4.0) {
            return MISS;
        }
        let owner = self.map.owner[i];
        let mut homes: Vec<&City> = self.cities.iter().filter(|c| c.pop > 40.0).collect();
        homes.retain(|c| owner == 0 || owner == c.nation as u16 + 1);
        homes.sort_by(|a, b| away(a.spot()).total_cmp(&away(b.spot())));
        let found = homes.into_iter().take(6).find_map(|c| {
            let sail = self.nations[c.nation as usize].sail();
            crate::path::find(&self.map, c.spot(), (x, y), sail, 6000).map(|path| (c.id, path))
        });
        let Some((home, path)) = found else { return MISS };
        self.please(home, 0.08, None);
        let c = self.city_mut(home).unwrap();
        let men = c.pop * 0.2;
        c.pop -= men;
        let (nation, spot) = (c.nation, c.spot());
        let text = format!("ชาวเมือง{}ออกเดินทางตามนิมิตไปหาแผ่นดินใหม่", c.name);
        self.send(UnitKind::Settlers, nation, home, None, path, men);
        self.tell(EventKind::Miracle, 1, spot, [Some(nation), None], text);
        Ok(())
    }

    pub(crate) fn enchant(&mut self, city: u32, charm: Charm, years: i32) {
        self.spells.retain(|s| s.city != city || s.charm != charm);
        self.spells.push(Spell { city, charm, until: self.year + years });
    }

    /// เรื่องใหญ่บันทึกเป็นเรื่องของอาณาจักร เรื่องเล็กบันทึกเมื่อเกิดกับเมือง
    fn chronicle_miracle(&mut self, power: Power, x: f32, y: f32, city: Option<u32>) {
        let Some(c) = city.and_then(|id| self.city(id)).filter(|_| !power.tale().is_empty()) else { return };
        let nation = c.nation;
        let text = power.tale().replace("{}", &format!("เมือง{}", c.name));
        let great = matches!(power, Power::Meteor | Power::Quake | Power::Volcano | Power::Tsunami | Power::Appear);
        let weight = if great { 2 } else { 1 };
        // ใช้พลังเดิมซ้ำที่เดิมติดกัน เล่าครั้งเดียวพอ
        let told = |e: &Event| e.year > self.year - 10 && e.text == text;
        if weight == 1 && self.events.iter().rev().take(30).any(told) {
            return;
        }
        self.tell(EventKind::Miracle, weight, (x as u16, y as u16), [Some(nation), None], text);
    }

    pub(crate) fn inspire(&mut self, nation: u32) {
        let n = &mut self.nations[nation as usize];
        let base = n.age as usize * PER_AGE;
        let open = (base..base + PER_AGE).find(|&d| !n.knows(d));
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
    pub(crate) fn please(&mut self, id: u32, love: f32, answers: Option<Prayer>) {
        let Some(c) = self.city_mut(id) else { return };
        let answered = c.prayer.is_some() && c.prayer == answers;
        if answered {
            c.prayer = None;
        }
        c.love = (c.love + love + if answered { 0.22 } else { 0.0 }).min(1.0);
        c.fear = (c.fear - love * 0.5).max(0.0);
    }

    /// เห็นแล้วรักหรือกลัวขึ้นโดยไม่มีใครเจ็บ
    pub(crate) fn awe(&mut self, id: u32, love: f32, fear: f32) {
        if let Some(c) = self.city_mut(id) {
            c.love = (c.love + love).min(1.0);
            c.fear = (c.fear + fear).min(1.0);
        }
    }

    pub(crate) fn hurt(&mut self, id: u32, cause: Cause, share: f32, fear: f32) {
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
    pub(crate) fn bury(&mut self) {
        let dead: Vec<u32> = self.cities.iter().filter(|c| c.pop < 12.0).map(|c| c.id).collect();
        for id in dead {
            self.lose_city(id, Cause::Divine);
        }
    }

    fn slay_beasts(&mut self, x: f32, y: f32, r: f32) {
        let before = self.beasts.len();
        self.beasts.retain(|b| (b.x - x).hypot(b.y - y) > r && (b.was.0 - x).hypot(b.was.1 - y) > r);
        if self.beasts.len() == before {
            return;
        }
        let near = |c: &&City| (c.x as f32 - x).hypot(c.y as f32 - y) < 14.0;
        let grateful: Vec<u32> = self.cities.iter().filter(near).map(|c| c.id).collect();
        grateful.into_iter().for_each(|c| self.please(c, 0.25, Some(Prayer::Save)));
        let text = "อสุนีบาตปลิดชีพมังกร ผู้คนโห่ร้องยินดี".to_string();
        self.tell(EventKind::Miracle, 2, (x as u16, y as u16), [None, None], text);
    }

    /// มังกรบินไปหาเมืองที่ใกล้ที่สุดซึ่งยังไม่เพิ่งเผา
    pub(crate) fn live_beasts(&mut self) {
        const SPEED: f32 = 4.5;
        for k in 0..self.beasts.len() {
            let b = self.beasts[k].clone();
            let away = |c: &City| (c.x as f32 + 0.5 - b.x).hypot(c.y as f32 + 0.5 - b.y);
            let open = self.cities.iter().filter(|c| Some(c.id) != b.last && !self.charmed(c.id, Charm::Ward));
            let prey = open.min_by(|a, b| away(a).total_cmp(&away(b))).map(|c| (c.id, away(c), c.spot(), c.nation));
            self.beasts[k].was = (b.x, b.y);
            let Some((id, d, spot, nation)) = prey else { continue };
            let (gx, gy) = (spot.0 as f32 + 0.5, spot.1 as f32 + 0.5);
            if d > SPEED {
                self.beasts[k].x += (gx - b.x) / d * SPEED;
                self.beasts[k].y += (gy - b.y) / d * SPEED;
                continue;
            }
            (self.beasts[k].x, self.beasts[k].y, self.beasts[k].last) = (gx, gy, Some(id));
            let text = format!("มังกรพ่นไฟใส่เมือง{}", self.city(id).unwrap().name);
            self.tell(EventKind::Miracle, 1, spot, [Some(nation), None], text);
            self.hurt(id, Cause::Divine, 0.16, 0.12);
            for (i, _) in self.map.disc(gx, gy, 2.5) {
                self.map.wood[i] = 0;
                self.map.add_boost(i, -30);
            }
        }
        let year = self.year;
        if !self.beasts.is_empty() {
            self.bury();
        }
        self.beasts.retain(|b| b.until > year);
        self.spells.retain(|s| s.until > year);
    }

    pub fn charmed(&self, city: u32, charm: Charm) -> bool {
        self.spells.iter().any(|s| s.city == city && s.charm == charm)
    }
}
