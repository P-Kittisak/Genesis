//! บันทึกโลกลงเบราว์เซอร์ 3 ช่อง และการตั้งค่า

use gw_world::{LoadError, Planet, World, people, tech::AGES};
use web_sys::Storage;

pub const SLOTS: usize = 3;

fn storage() -> Option<Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

const CODE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn encode(data: &[u8]) -> String {
    let mut out = Vec::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let n =
            (chunk[0] as u32) << 16 | (*chunk.get(1).unwrap_or(&0) as u32) << 8 | *chunk.get(2).unwrap_or(&0) as u32;
        for k in 0..=chunk.len() {
            out.push(CODE[(n >> (18 - 6 * k)) as usize & 63]);
        }
    }
    String::from_utf8(out).unwrap_or_default()
}

fn decode(text: &str) -> Option<Vec<u8>> {
    let mut table = [255u8; 256];
    CODE.iter().enumerate().for_each(|(i, c)| table[*c as usize] = i as u8);
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    for chunk in text.as_bytes().chunks(4) {
        let mut n = 0u32;
        for (k, c) in chunk.iter().enumerate() {
            let v = table[*c as usize];
            if v == 255 {
                return None;
            }
            n |= (v as u32) << (18 - 6 * k);
        }
        out.extend_from_slice(&n.to_be_bytes()[1..chunk.len().max(1)]);
    }
    Some(out)
}

/// คำอธิบายช่องบันทึกสำหรับหน้าเมนู ไม่ต้องเปิดทั้งโลก
pub fn summary(slot: usize) -> Option<String> {
    storage()?.get_item(&format!("genesis.{slot}.about")).ok().flatten()
}

pub fn save(slot: usize, world: &World) -> Result<(), &'static str> {
    let full = "บันทึกไม่ได้ พื้นที่ของเบราว์เซอร์เต็มหรือถูกปิดไว้";
    let s = storage().ok_or(full)?;
    let place =
        if world.life.planet == Planet::Green { "".into() } else { format!("{} · ", world.life.planet.name()) };
    let folk = people(world.population());
    let about = format!("{place}ปีที่ {} · {} · {folk} คน", world.year, AGES[world.age() as usize]);
    s.set_item(&format!("genesis.{slot}"), &encode(&world.to_bytes())).map_err(|_| full)?;
    s.set_item(&format!("genesis.{slot}.about"), &about).map_err(|_| full)
}

pub fn load(slot: usize) -> Result<World, &'static str> {
    let text = storage().and_then(|s| s.get_item(&format!("genesis.{slot}")).ok().flatten()).ok_or("ไม่พบโลกในช่องนี้")?;
    let bytes = decode(&text).ok_or("ไฟล์บันทึกเสียหาย เปิดไม่ได้")?;
    World::from_bytes(&bytes).map_err(|e| match e {
        LoadError::OtherVersion => "โลกนี้บันทึกจากเกมรุ่นอื่น เปิดไม่ได้",
        LoadError::NotASave | LoadError::Damaged => "ไฟล์บันทึกเสียหาย เปิดไม่ได้",
    })
}

pub fn delete(slot: usize) {
    if let Some(s) = storage() {
        let _ = s.remove_item(&format!("genesis.{slot}"));
        let _ = s.remove_item(&format!("genesis.{slot}.about"));
    }
}

pub fn flag(name: &str, default: bool) -> bool {
    let v = storage().and_then(|s| s.get_item(&format!("genesis.set.{name}")).ok().flatten());
    v.map_or(default, |v| v == "1")
}

pub fn set_flag(name: &str, on: bool) {
    if let Some(s) = storage() {
        let _ = s.set_item(&format!("genesis.set.{name}"), if on { "1" } else { "0" });
    }
}

/// จำว่าต้องกลับเข้าโลกช่องไหนหลังเปิดหน้าใหม่
pub fn set_resume(slot: usize) {
    set_number("resume", slot as f32);
}

/// กำลังจะกลับเข้าโลกเดิมหลังเปิดหน้าใหม่
pub fn resuming() -> bool {
    number("resume", -1.0) >= 0.0
}

/// อ่านแล้วลืม
pub fn take_resume() -> Option<usize> {
    let slot = number("resume", -1.0);
    storage()?.remove_item("genesis.set.resume").ok()?;
    (slot >= 0.0 && (slot as usize) < SLOTS).then_some(slot as usize)
}

pub fn number(name: &str, default: f32) -> f32 {
    let v = storage().and_then(|s| s.get_item(&format!("genesis.set.{name}")).ok().flatten());
    v.and_then(|v| v.parse().ok()).filter(|v: &f32| v.is_finite()).unwrap_or(default)
}

pub fn set_number(name: &str, value: f32) {
    if let Some(s) = storage() {
        let _ = s.set_item(&format!("genesis.set.{name}"), &value.to_string());
    }
}
