//! ข้อมูลที่หน้าจอแสดง คัดออกมาจากโลกเป็นค่าที่เทียบกันได้ หน้าจอจึงวาดใหม่เฉพาะเมื่อเปลี่ยน

use crate::engine::{Game, Pick, SPEEDS};
use gw_view::folk;
use gw_world::rng::hash2;
use gw_world::tech::{self, AGES, DISCOVERIES, PER_AGE};
use gw_world::{Charm, Creed, End, Event, EventKind, FoeKind, Planet, Power, SeasonKind, Stance, Task, World, people};

#[derive(Clone, PartialEq, Default)]
pub struct Hud {
    pub year: i32,
    pub age: &'static str,
    pub people: String,
    pub devotion: i32,
    pub cap: i32,
    pub speed: usize,
    pub power: Option<Power>,
    /// หมวดพลังที่เปิดอยู่
    pub group: usize,
    pub fps: i32,
    pub drawn: usize,
    pub planet: Planet,
    /// จดหมายที่รอ ฉบับเก่าสุดอยู่หน้า
    pub letters: Vec<u32>,
    pub chores: Vec<Chore>,
    pub foes: Vec<(u32, FoeKind)>,
    /// ฤดูยาว และปีที่เหลือ
    pub season: Option<(SeasonKind, i32)>,
    pub heat: i32,
    pub star: Star,
}

/// คำสัญญาที่ค้างอยู่
#[derive(Clone, PartialEq)]
pub struct Chore {
    pub id: u32,
    pub text: String,
    pub child: bool,
    pub left: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Star {
    #[default]
    None,
    /// ยานออกไปแล้ว รอผู้เล่นตัดสินใจ
    Ask,
    /// จบเรื่องแล้ว ไปดาวดวงอื่นได้
    Done,
}

pub fn hud(g: &Game, debug: bool) -> Hud {
    debug_assert!(g.speed < SPEEDS.len());
    Hud {
        year: g.world.year,
        age: AGES[g.world.age() as usize],
        people: people(g.world.population()),
        devotion: g.world.devotion as i32,
        cap: g.world.devotion_cap() as i32,
        speed: g.speed,
        power: g.power,
        group: g.group,
        fps: if debug { g.fps.round() as i32 } else { 0 },
        drawn: if debug { g.drawn } else { 0 },
        planet: g.world.life.planet,
        letters: g.world.life.letters.iter().map(|l| l.id).collect(),
        chores: (g.world.life.deeds.iter())
            .map(|d| Chore { id: d.id, text: d.text(), child: d.task == Task::Carry, left: d.until - g.world.year })
            .collect(),
        foes: g.world.life.foes.iter().map(|f| (f.id, f.kind)).collect(),
        season: g.world.life.season.map(|s| (s.kind, s.until - g.world.year)),
        heat: percent(g.world.life.heat),
        star: match (g.world.star, g.world.life.ending) {
            (_, Some(_)) => Star::Done,
            (Some(_), None) => Star::Ask,
            _ => Star::None,
        },
    }
}

#[derive(Clone, PartialEq)]
pub struct Tie {
    pub id: u32,
    pub name: String,
}

#[derive(Clone, PartialEq)]
pub struct CityCard {
    pub id: u32,
    pub name: String,
    pub nation: Tie,
    pub color: String,
    pub capital: bool,
    pub people: String,
    pub fill: i32,
    pub born: i32,
    pub founder: Option<Tie>,
    pub love: i32,
    pub fear: i32,
    pub faith: Option<String>,
    pub land: &'static str,
    pub plea: Option<&'static str>,
    pub troubles: Vec<&'static str>,
    pub at: (f32, f32),
}

#[derive(Clone, PartialEq)]
pub struct NationCard {
    pub id: u32,
    pub title: String,
    pub color: String,
    pub age: &'static str,
    pub born: i32,
    pub parent: Option<Tie>,
    pub people: String,
    pub cities: u16,
    pub capital: Option<(String, (f32, f32))>,
    pub stability: i32,
    pub mood: &'static str,
    pub love: i32,
    pub fear: i32,
    pub traits: Vec<(&'static str, i32)>,
    pub faith: Option<(String, &'static str)>,
    pub focus: Option<(&'static str, i32, &'static str)>,
    pub known: Vec<(&'static str, bool)>,
    pub wars: Vec<Tie>,
    pub allies: Vec<Tie>,
    pub fall: Option<(i32, String)>,
    pub peak: (i32, String),
    pub history: Vec<(i32, f32)>,
    pub tale: Vec<Event>,
}

#[derive(Clone, PartialEq)]
pub struct PersonCard {
    pub city: Tie,
    pub nation: Tie,
    pub color: String,
    pub age: u8,
    pub person: folk::Person,
    pub follow: bool,
}

#[derive(Clone, PartialEq)]
pub enum Card {
    Person(PersonCard),
    City(CityCard),
    Nation(Box<NationCard>),
}

#[derive(Clone, PartialEq)]
pub struct Row {
    pub id: u32,
    pub title: String,
    pub color: String,
    pub age: &'static str,
    pub people: String,
    pub share: i32,
    pub cities: u16,
    pub note: Option<String>,
}

fn css(c: [u8; 3]) -> String {
    format!("rgb({} {} {})", c[0], c[1], c[2])
}
fn percent(v: f32) -> i32 {
    (v * 100.0).round() as i32
}
fn tie(w: &World, id: u32) -> Option<Tie> {
    w.nation(id).map(|n| Tie { id, name: n.title() })
}

/// การ์ดของสิ่งที่เลือกอยู่ ถ้าเมืองหายไปแล้วจะเปลี่ยนไปแสดงอาณาจักรของเมืองนั้น
pub fn card(g: &mut Game, last: Option<&Card>) -> Option<Card> {
    if let Some(Pick::Person(id, k)) = g.pick {
        if let Some(p) = person(g, id, k) {
            return Some(Card::Person(p));
        }
        // คนนี้ย้ายไปแล้ว ดูเมืองของเขาแทน
        g.pick = Some(Pick::City(id));
    }
    match g.pick? {
        Pick::Person(..) => None,
        Pick::City(id) => {
            if let Some(c) = city(&g.world, id) {
                return Some(Card::City(c));
            }
            let nation = match last {
                Some(Card::City(c)) if c.id == id => {
                    g.notice = Some(format!("เมือง{}ไม่มีแล้ว", c.name));
                    c.nation.id
                }
                _ => {
                    g.pick = None;
                    return None;
                }
            };
            g.pick = Some(Pick::Nation(nation));
            self::nation(&g.world, nation).map(|n| Card::Nation(Box::new(n)))
        }
        Pick::Nation(id) => nation(&g.world, id).map(|n| Card::Nation(Box::new(n))),
    }
}

fn person(g: &Game, id: u32, k: i32) -> Option<PersonCard> {
    let (w, c) = (&g.world, g.world.city(id)?);
    let n = w.nation(c.nation)?;
    (k < g.crowd(id)).then(|| PersonCard {
        city: Tie { id, name: c.name.clone() },
        nation: Tie { id: n.id, name: n.title() },
        color: css(n.color),
        age: n.age,
        person: folk::person(w, c, k),
        follow: g.follow,
    })
}

#[derive(Clone, PartialEq)]
pub struct LetterCard {
    pub id: u32,
    pub title: String,
    pub body: String,
    pub from: String,
    pub looks: [f32; 4],
    pub color: String,
    pub age: u8,
    /// ข้อความ ราคา คำสัญญาที่ตามมา และแต้มพอหรือไม่
    pub options: Vec<(String, i32, Option<String>, bool)>,
}

pub fn letter(w: &World, id: u32) -> Option<LetterCard> {
    let l = w.letter(id)?;
    let n = w.nation(w.city(l.city)?.nation)?;
    let options = l.options().into_iter();
    Some(LetterCard {
        id,
        title: l.title().to_string(),
        body: l.body(),
        from: l.from(),
        looks: [1, 2, 3, 4].map(|k| hash2(3000 + k, id as i32, l.city as i32)),
        color: css(n.color),
        age: n.age,
        options: options.map(|c| (c.label, c.cost as i32, c.task, w.devotion >= c.cost)).collect(),
    })
}

/// จดหมายจากยานลำแรก
pub fn farewell(w: &World) -> Option<(String, String)> {
    let (year, crew) = w.star?;
    let n = w.nation(crew)?;
    Some((n.title(), format!("เขียนจากวงโคจร ปีที่ {year}")))
}

#[derive(Clone, PartialEq)]
pub struct EndCard {
    pub end: End,
    pub title: &'static str,
    pub crew: String,
    pub facts: Vec<(&'static str, String)>,
    pub ages: Vec<(i32, String)>,
    pub past: Vec<String>,
}

pub fn ending(w: &World) -> Option<EndCard> {
    let (_, end) = w.life.ending?;
    let l = &w.life.ledger;
    let total: u32 = l.casts.iter().sum();
    let mut facts = vec![
        ("เวลาที่เฝ้าดู", format!("{} ปี", w.year)),
        ("ผู้คนตอนนี้", format!("{} คน ใน {} เมือง", people(w.population()), w.cities.len())),
        ("อาณาจักรที่ล่มสลาย", w.nations.iter().filter(|n| n.fall.is_some()).count().to_string()),
        ("ปาฏิหาริย์", format!("{total} ครั้ง")),
    ];
    let most = l.casts.iter().enumerate().max_by_key(|c| c.1).filter(|c| *c.1 > 0);
    if let Some((k, n)) = most {
        facts.push(("พลังที่ใช้บ่อยสุด", format!("{} {n} ครั้ง", Power::ALL[k].name())));
    }
    facts.push(("จดหมาย", format!("ตอบ {} เมิน {}", l.answered, l.ignored)));
    facts.push(("คำสัญญา", format!("รักษา {} ผิด {}", l.kept, l.broken)));
    if l.carried > 0 {
        facts.push(("คนที่ถูกหยิบ", format!("{} คน ตกน้ำ {}", l.carried, l.drowned)));
    }
    if l.slain > 0 {
        facts.push(("สัตว์ร้ายที่ปราบ", l.slain.to_string()));
    }
    let ages = w.events.iter().filter(|e| e.kind == EventKind::Age && e.weight == 3);
    Some(EndCard {
        end,
        title: w.god_title(),
        crew: w.star.and_then(|s| w.nation(s.1)).map_or(String::new(), |n| n.title()),
        facts,
        ages: ages.map(|e| (e.year, e.text.clone())).collect(),
        past: (w.life.past.iter())
            .map(|p| format!("{} {} ปี {} ส่ง{}ขึ้นฟ้า", p.planet.name(), p.years, p.title, p.crew))
            .collect(),
    })
}

fn city(w: &World, id: u32) -> Option<CityCard> {
    let c = w.city(id)?;
    let n = w.nation(c.nation)?;
    let mut troubles = Vec::new();
    if c.plague > 0.0 {
        troubles.push("โรคระบาด");
    }
    if c.walls < 0.7 {
        troubles.push("กำแพงเสียหาย");
    }
    if w.map.boost[c.tile()] < -25 {
        troubles.push("ดินแห้งแล้ง");
    }
    if c.hunger() > 0.05 {
        troubles.push("อาหารไม่พอ");
    }
    if c.grace > 0.0 {
        troubles.push("ได้รับพร");
    }
    if w.charmed(id, Charm::Ward) {
        troubles.push("มีเกราะสวรรค์");
    }
    if w.charmed(id, Charm::Curse) {
        troubles.push("ถูกสาป");
    }
    if w.beasts.iter().any(|b| (b.x - c.x as f32).hypot(b.y - c.y as f32) < 9.0) {
        troubles.push("มังกรอยู่ใกล้");
    }
    if w.life.foes.iter().any(|f| (f.x - c.x as f32).hypot(f.y - c.y as f32) < 9.0) {
        troubles.push("มีตัวอันตรายอยู่ใกล้");
    }
    Some(CityCard {
        id,
        name: c.name.clone(),
        nation: tie(w, c.nation)?,
        color: css(n.color),
        capital: n.capital == id,
        people: people(c.pop),
        fill: percent(c.pop / c.cap.max(1.0)),
        born: c.born,
        founder: (c.founder != c.nation).then(|| tie(w, c.founder)).flatten(),
        love: percent(c.love),
        fear: percent(c.fear),
        faith: c.faith.and_then(|f| w.faiths.get(f as usize)).map(|f| f.name.clone()),
        land: w.map.biome[c.tile()].name(),
        plea: c.prayer.map(|p| p.plea()),
        troubles,
        at: (c.x as f32 + 0.5, c.y as f32 + 0.5),
    })
}

fn nation(w: &World, id: u32) -> Option<NationCard> {
    let n = w.nation(id)?;
    let ties = |s: Stance| w.with_stance(id, s).into_iter().filter_map(|o| tie(w, o)).collect::<Vec<_>>();
    let base = n.age as usize * PER_AGE;
    let mut history: Vec<(i32, f32)> = n.history.iter().map(|h| (h.0, h.1)).collect();
    if n.fall.is_none() {
        history.push((w.year, n.pop));
    }
    let mut tale: Vec<Event> =
        w.events.iter().rev().filter(|e| e.nations.contains(&Some(id))).take(60).cloned().collect();
    tale.sort_by_key(|e| std::cmp::Reverse(e.serial));
    Some(NationCard {
        id,
        title: n.title(),
        color: css(n.color),
        age: AGES[n.age as usize],
        born: n.born,
        parent: n.parent.and_then(|p| tie(w, p)),
        people: people(n.pop),
        cities: n.cities,
        capital: w
            .city(n.capital)
            .filter(|_| n.fall.is_none())
            .map(|c| (c.name.clone(), (c.x as f32 + 0.5, c.y as f32 + 0.5))),
        stability: percent(n.stability),
        mood: match n.stability {
            s if s < 0.25 => "ใกล้แตกสลาย",
            s if s < 0.48 => "สั่นคลอน",
            s if s < 0.7 => "พอไปได้",
            _ => "มั่นคง",
        },
        love: percent(n.love),
        fear: percent(n.fear),
        traits: n.traits.list().iter().map(|(t, v)| (*t, percent(*v))).collect(),
        faith: n.faith.and_then(|f| w.faiths.get(f as usize)).map(|f| {
            let creed = match f.creed {
                Creed::Nature => "เกิดจากธรรมชาติ ยังไม่เคยเห็นปาฏิหาริย์",
                Creed::Loving => "นับถือคุณด้วยความรัก",
                Creed::Fearful => "นับถือคุณด้วยความกลัว",
            };
            (f.name.clone(), creed)
        }),
        focus: n.focus.map(|d| {
            let what = &DISCOVERIES[d as usize];
            (what.name, percent(n.progress / tech::cost(d as usize)).min(99), what.gist)
        }),
        known: (base..base + PER_AGE).map(|d| (DISCOVERIES[d].name, n.knows(d))).collect(),
        wars: ties(Stance::War),
        allies: ties(Stance::Ally),
        fall: n.fall.as_ref().map(|f| (f.year, f.why.clone())),
        peak: (n.peak.0, people(n.peak.1)),
        history,
        tale,
    })
}

/// ตารางอาณาจักร ที่ยังอยู่เรียงตามคน หรือที่ล่มแล้วเรียงจากล่าสุด
pub fn rows(w: &World, fallen: bool) -> Vec<Row> {
    let mut list: Vec<_> = w.nations.iter().filter(|n| n.fall.is_some() == fallen).collect();
    if fallen {
        list.sort_by_key(|n| std::cmp::Reverse(n.fall.as_ref().map_or(0, |f| f.year)));
    } else {
        list.sort_by(|a, b| b.pop.total_cmp(&a.pop));
    }
    let most = list.first().map_or(1.0, |n| n.pop.max(1.0));
    list.into_iter()
        .take(120)
        .map(|n| Row {
            id: n.id,
            title: n.title(),
            color: css(n.color),
            age: AGES[n.age as usize],
            people: people(if fallen { n.peak.1 } else { n.pop }),
            share: percent(n.pop / most).max(1),
            cities: n.cities,
            note: n.fall.as_ref().map(|f| format!("ปีที่ {}–{} {}", n.born, f.year, f.why)),
        })
        .collect()
}

/// พงศาวดารเรียงจากล่าสุด
pub fn chronicle(w: &World, weight: u8) -> Vec<Event> {
    w.events.iter().rev().filter(|e| e.weight >= weight).take(250).cloned().collect()
}
