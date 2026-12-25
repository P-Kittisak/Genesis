//! เมาส์ นิ้ว และคีย์บอร์ด

use crate::engine::{self, SPEEDS};
use crate::sound;
use std::cell::RefCell;
use web_sys::{KeyboardEvent, PointerEvent};

#[derive(Default)]
struct Hands {
    /// นิ้วหรือปุ่มที่กดอยู่: หมายเลข ตำแหน่ง
    down: Vec<(i32, f32, f32)>,
    start: (f32, f32),
    dragged: bool,
    painting: bool,
    /// คลิกขวาค้างเพื่อหมุนกล้อง
    turning: bool,
}

thread_local! {
    static HANDS: RefCell<Hands> = RefCell::default();
}

fn spot(e: &PointerEvent) -> (f32, f32) {
    (e.client_x() as f32, e.client_y() as f32)
}

pub fn down(e: &PointerEvent) {
    let (x, y) = spot(e);
    HANDS.with_borrow_mut(|h| {
        h.down.retain(|d| d.0 != e.pointer_id());
        h.down.push((e.pointer_id(), x, y));
        if h.down.len() == 1 {
            (h.start, h.dragged) = ((x, y), false);
            h.turning = e.button() == 2 || e.button() == 1;
            h.painting = e.button() == 0 && engine::with(|g| g.molds()).unwrap_or(false);
            if e.button() == 0 {
                engine::with(|g| g.press(x, y, e.pointer_type() != "mouse"));
            }
            if e.pointer_type() != "mouse" {
                // ให้เห็นวงของพลังใต้นิ้วก่อนปล่อย
                engine::with(|g| g.hover(g.power.map(|_| (x, y))));
            }
            if h.painting && e.pointer_type() == "mouse" {
                engine::with(|g| {
                    g.hover(Some((x, y)));
                    g.paint(true);
                });
            }
        } else {
            // นิ้วที่สองแตะ เปลี่ยนเป็นเลื่อนและซูม
            (h.dragged, h.painting) = (true, false);
            engine::with(|g| {
                g.paint(false);
                g.release(true);
                g.hover(None);
            });
        }
    });
}

pub fn moved(e: &PointerEvent) {
    let (x, y) = spot(e);
    HANDS.with_borrow_mut(|h| {
        let holding = engine::with(|g| g.holding()).unwrap_or(false);
        if e.pointer_type() == "mouse" || h.painting || holding {
            engine::with(|g| g.hover(Some((x, y))));
        }
        if holding {
            engine::with(|g| g.drag(x, y));
        }
        let Some(k) = h.down.iter().position(|d| d.0 == e.pointer_id()) else { return };
        let (ox, oy) = (h.down[k].1, h.down[k].2);
        if h.down.len() == 1 {
            // นิ้วสั่นกว่าเมาส์
            let slack = if e.pointer_type() == "mouse" { 6.0 } else { 12.0 };
            if (x - h.start.0).hypot(y - h.start.1) > slack && !h.dragged {
                h.dragged = true;
                engine::with(|g| g.unpress());
                if h.painting {
                    engine::with(|g| g.paint(true));
                } else if e.pointer_type() != "mouse" && !holding {
                    engine::with(|g| g.hover(None));
                }
            }
            if h.dragged && h.turning {
                engine::with(|g| g.turn((ox - x) * 0.0065, (y - oy) * 0.0045));
            } else if h.dragged && !h.painting && !holding {
                engine::with(|g| g.pan(x - ox, y - oy));
            }
        } else if h.down.len() == 2 {
            let other = h.down[1 - k];
            let before = (ox - other.1).hypot(oy - other.2).max(1.0);
            let after = (x - other.1).hypot(y - other.2).max(1.0);
            let angle = |x: f32, y: f32| (y - other.2).atan2(x - other.1);
            let twist = angle(x, y) - angle(ox, oy);
            let twist = (twist + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            engine::with(|g| {
                g.pan((x - ox) / 2.0, (y - oy) / 2.0);
                g.zoom(Some(((x + other.1) / 2.0, (y + other.2) / 2.0)), after / before);
                g.turn(twist, 0.0);
            });
        }
        (h.down[k].1, h.down[k].2) = (x, y);
    });
}

pub fn up(e: &PointerEvent, cancelled: bool) {
    let (x, y) = spot(e);
    HANDS.with_borrow_mut(|h| {
        let held = h.down.len();
        h.down.retain(|d| d.0 != e.pointer_id());
        if held == 0 {
            return;
        }
        let mouse_paint = h.painting && e.pointer_type() == "mouse";
        let holding = engine::with(|g| {
            g.paint(false);
            let holding = g.holding();
            if holding {
                g.drag(x, y);
            }
            g.release(cancelled);
            holding
        });
        if holding == Some(true) {
            h.dragged = true;
        }
        if held == 1 && !h.dragged && !cancelled && !mouse_paint {
            if e.button() == 2 {
                engine::with(|g| g.power = None);
            } else if e.button() == 0 {
                engine::with(|g| g.click(x, y));
            }
        }
        if h.down.is_empty() {
            h.painting = false;
            if e.pointer_type() != "mouse" {
                engine::with(|g| g.hover(None));
            }
        }
    });
}

/// ปุ่มที่สั่งตัวเกมโดยตรง คืน true ถ้าใช้ปุ่มนั้นแล้ว
pub fn key(e: &KeyboardEvent) -> bool {
    if e.ctrl_key() || e.alt_key() || e.meta_key() {
        return false;
    }
    let code = e.code();
    engine::with(|g| {
        if let Some(k) = code.strip_prefix("Digit").and_then(|d| d.parse::<usize>().ok()) {
            if let Some(k) = k.checked_sub(1).filter(|k| *k < 8) {
                g.choose(k);
            }
            return true;
        }
        match code.as_str() {
            "KeyQ" => g.turn_group(-1),
            "KeyE" => g.turn_group(1),
            "KeyM" => {
                let off = !sound::muted();
                sound::set_muted(off);
                g.notice = Some(
                    if off {
                        "ปิดเสียงแล้ว"
                    } else {
                        "เปิดเสียงแล้ว"
                    }
                    .into(),
                );
            }
            "Space" => g.toggle_pause(),
            "BracketLeft" | "Comma" => g.speed = g.speed.saturating_sub(1),
            "BracketRight" | "Period" => g.speed = (g.speed + 1).min(SPEEDS.len() - 1),
            "ArrowLeft" | "KeyA" => g.pan(90.0, 0.0),
            "ArrowRight" | "KeyD" => g.pan(-90.0, 0.0),
            "ArrowUp" | "KeyW" => g.pan(0.0, 90.0),
            "ArrowDown" | "KeyS" => g.pan(0.0, -90.0),
            "Equal" | "NumpadAdd" => g.zoom(None, 1.25),
            "Minus" | "NumpadSubtract" => g.zoom(None, 0.8),
            "KeyZ" => g.turn(-0.14, 0.0),
            "KeyX" => g.turn(0.14, 0.0),
            "PageUp" => g.turn(0.0, 0.08),
            "PageDown" => g.turn(0.0, -0.08),
            "Home" => g.face_north(),
            _ => return false,
        }
        true
    })
    .unwrap_or(false)
}
