//! พงศาวดาร: เหตุการณ์ที่โลกจดจำ

use crate::World;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[repr(u8)]
pub enum EventKind {
    Tribe,
    City,
    Lost,
    Discovery,
    Age,
    War,
    Battle,
    Peace,
    Ally,
    Split,
    Fall,
    Faith,
    Plague,
    Famine,
    Drought,
    Quake,
    Ruler,
    Miracle,
    Star,
}

impl EventKind {
    pub const COUNT: usize = 19;
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Event {
    /// ลำดับที่ไม่ซ้ำ ใช้ตามหาเหตุการณ์ใหม่
    pub serial: u32,
    pub year: i32,
    pub kind: EventKind,
    /// 1 เรื่องเล็ก 2 เรื่องของอาณาจักร 3 เรื่องของโลก
    pub weight: u8,
    pub text: String,
    pub x: u16,
    pub y: u16,
    pub nations: [Option<u32>; 2],
}

/// เรื่องเล็กเก็บไว้เท่านี้ เรื่องใหญ่เก็บตลอด
const SMALL_KEPT: usize = 300;
const TOTAL_KEPT: usize = 2000;

impl World {
    pub(crate) fn tell(
        &mut self,
        kind: EventKind,
        weight: u8,
        (x, y): (u16, u16),
        nations: [Option<u32>; 2],
        text: String,
    ) {
        self.tally[kind as usize] += 1;
        let serial = self.tally.iter().sum();
        self.events.push(Event { serial, year: self.year, kind, weight, text, x, y, nations });
    }

    pub(crate) fn trim_events(&mut self) {
        let small = self.events.iter().filter(|e| e.weight == 1).count();
        let mut drop = small.saturating_sub(SMALL_KEPT);
        self.events.retain(|e| {
            let gone = drop > 0 && e.weight == 1;
            drop -= gone as usize;
            !gone
        });
        let mut drop = self.events.len().saturating_sub(TOTAL_KEPT);
        self.events.retain(|e| {
            let gone = drop > 0 && e.weight < 3;
            drop -= gone as usize;
            !gone
        });
    }
}

/// จำนวนคนแบบอ่านง่าย
pub fn people(n: f32) -> String {
    let short = |v: f32| if v < 10.0 { format!("{v:.1}") } else { grouped(v.round() as u64) };
    if n >= 1e6 {
        format!("{} ล้าน", short(n / 1e6))
    } else if n >= 1e5 {
        format!("{} แสน", short(n / 1e5))
    } else {
        grouped(n.round() as u64)
    }
}

fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

#[test]
fn people_reads_naturally() {
    assert_eq!(people(950.4), "950");
    assert_eq!(people(12_345.0), "12,345");
    assert_eq!(people(250_000.0), "2.5 แสน");
    assert_eq!(people(1_234_000_000.0), "1,234 ล้าน");
}
