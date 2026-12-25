//! มือเทพ: กดค้างเพื่อหยิบ ลาก แล้ววางหรือเหวี่ยง

use crate::engine::Game;
use crate::scene::Lifted;
use crate::sound::{self, Cue};
use gw_view::narrator::Topic;
use gw_world::map::{H, W};
use gw_world::{FoeKind, Held, Landing, Planet, Task};
use wasm_bindgen::JsCast;

/// กดค้างนานเท่านี้จึงหยิบ
const PRESS: f32 = 0.34;
/// ปล่อยเร็วกว่านี้ถือว่าเหวี่ยง หน่วยพิกเซลต่อวินาที
const FLING: f32 = 750.0;

/// ช่วงเวลาที่ใช้วัดความเร็วตอนปล่อย หน่วยมิลลิวินาที
const RECENT: f64 = 110.0;

#[derive(Default)]
pub struct Hand {
    /// รอยลากล่าสุด เวลาและจุดบนจอ วัดจากเหตุการณ์จริงเพราะเฟรมหยาบเกินไป
    trail: Vec<(f64, f32, f32)>,
    /// จุดบนจอที่กดค้างอยู่ และเวลาที่เหลือก่อนหยิบ
    press: Option<(f32, f32, f32, f32)>,
    grip: Option<Grip>,
    toss: Option<Toss>,
}

struct Grip {
    what: Held,
    shown: Lifted,
    /// ยกของเหนือนิ้วเท่านี้ ไม่ให้นิ้วบัง
    above: f32,
    /// ตำแหน่งบนจอเฟรมก่อน และความเร็วที่เฉลี่ยแล้ว
    last: (f32, f32),
    seen: (f32, f32),
    speed: (f32, f32),
    swing: f32,
}

struct Toss {
    what: Held,
    shown: Lifted,
    from: (f32, f32),
    to: (f32, f32),
    t: f32,
    long: f32,
    high: f32,
    hard: bool,
}

/// สั่นเบาๆ บนมือถือที่ทำได้
pub fn buzz(ms: i32) {
    let run = || {
        let nav = js_sys::Reflect::get(web_sys::window()?.as_ref(), &"navigator".into()).ok()?;
        let f = js_sys::Reflect::get(&nav, &"vibrate".into()).ok()?.dyn_into::<js_sys::Function>().ok()?;
        f.call1(&nav, &ms.into()).ok()
    };
    let _ = run();
}

impl Game {
    pub fn press(&mut self, x: f32, y: f32, touch: bool) {
        if self.power.is_none() && self.hand.grip.is_none() {
            self.hand.press = Some((x, y, PRESS, if touch { 46.0 } else { 6.0 }));
        }
    }

    pub fn unpress(&mut self) {
        self.hand.press = None;
    }

    pub fn holding(&self) -> bool {
        self.hand.grip.is_some()
    }

    /// สิ่งที่ลอยอยู่ ฉากต้องไม่วาดซ้ำที่เดิม
    pub fn lifted(&self) -> Option<Lifted> {
        self.hand.grip.as_ref().map(|g| g.shown).or(self.hand.toss.as_ref().map(|t| t.shown))
    }

    /// จุดบนแผนที่ใต้ของที่ถือ
    pub fn dangling(&self) -> Option<(f32, f32, f32)> {
        let g = self.hand.grip.as_ref()?;
        let (x, y) = self.world_at(g.last.0, g.last.1 - g.above);
        Some((x, y, g.swing))
    }

    /// ของที่กำลังลอยลง ตำแหน่งและความสูง
    pub fn flying(&self) -> Option<(Lifted, f32, f32, f32)> {
        let t = self.hand.toss.as_ref()?;
        let f = (t.t / t.long).clamp(0.0, 1.0);
        let at = |a: f32, b: f32| a + (b - a) * f;
        let high = if t.hard { t.high * 4.0 * f * (1.0 - f) } else { t.high * (1.0 - f * f) };
        Some((t.shown, at(t.from.0, t.to.0), at(t.from.1, t.to.1), high))
    }

    pub(crate) fn drop_all(&mut self) {
        self.hand = Hand::default();
    }

    /// สิ่งที่หยิบได้ใต้จุดนี้ เด็กหลงมาก่อน แล้วหมาป่า แล้วชาวเมือง
    fn reach_for(&self, sx: f32, sy: f32) -> Option<(Held, Lifted)> {
        let (x, y) = self.world_at(sx, sy);
        let px = self.ratio() / self.cam.zoom;
        let near = |a: f32, b: f32| (a - x).hypot(b - y);
        let far = (34.0 * px).max(0.3);
        let lost = self.world.life.deeds.iter().find(|d| d.task == Task::Carry && near(d.spot.0, d.spot.1) < far);
        if let Some(d) = lost {
            return Some((Held::Child(d.id), Lifted::Child(d.id)));
        }
        let wolf = self.world.life.foes.iter().find(|f| f.kind == FoeKind::Wolves && near(f.x, f.y) < far.max(0.8));
        if let Some(f) = wolf {
            return Some((Held::Foe(f.id), Lifted::Foe(f.id)));
        }
        let (city, k) = self.person_at(sx, sy, 30.0)?;
        Some((Held::Folk(city), Lifted::Folk(city, k)))
    }

    pub(crate) fn move_hand(&mut self, dt: f32) {
        if let Some((x, y, left, above)) = self.hand.press {
            self.hand.press = (left > dt).then_some((x, y, left - dt, above));
            if left <= dt
                && let Some((what, shown)) = self.reach_for(x, y)
            {
                self.hand.grip =
                    Some(Grip { what, shown, above, last: (x, y), seen: (x, y), speed: (0.0, 0.0), swing: 0.0 });
                self.hover(Some((x, y)));
                self.follow = false;
                sound::cue(Cue::Grab);
                buzz(14);
                self.speak(Topic::Grab);
            }
        }
        let gone = |g: &Game, h: Held| match h {
            Held::Folk(c) => g.world.city(c).is_none(),
            Held::Foe(f) => g.world.foe(f).is_none(),
            Held::Child(d) => !g.world.life.deeds.iter().any(|x| x.id == d),
        };
        if self.hand.grip.as_ref().is_some_and(|g| gone(self, g.what)) {
            self.hand.grip = None;
        }
        let pointer = self.pointer();
        let (wide, tall) = (self.cam.width / self.ratio(), self.cam.height / self.ratio());
        if let (Some(g), Some((x, y))) = (self.hand.grip.as_mut(), pointer) {
            let blend = 1.0 - (-dt * 16.0).exp();
            let v = ((x - g.seen.0) / dt.max(0.004), (y - g.seen.1) / dt.max(0.004));
            g.speed.0 += (v.0 - g.speed.0) * blend;
            g.speed.1 += (v.1 - g.speed.1) * blend;
            g.swing += ((g.speed.0 / 700.0).clamp(-1.6, 1.6) - g.swing) * (1.0 - (-dt * 9.0).exp());
            (g.last, g.seen) = ((x, y), (x, y));
            // ถือไปชนขอบจอแล้วแผนที่เลื่อนตาม
            let edge = |v: f32, size: f32| ((54.0 - v).max(0.0) - (v - size + 54.0).max(0.0)) / 54.0;
            let (ex, ey) = (edge(x, wide), edge(y, tall));
            if ex != 0.0 || ey != 0.0 {
                self.pan(ex * dt * 620.0, ey * dt * 620.0);
            }
        }
        if let Some(t) = self.hand.toss.as_mut() {
            t.t += dt;
            if t.t >= t.long
                && let Some(t) = self.hand.toss.take()
            {
                self.land(t);
            }
        }
    }

    /// นิ้วหรือเมาส์ขยับระหว่างถืออยู่
    pub fn drag(&mut self, x: f32, y: f32) {
        let now = crate::engine::now();
        let trail = &mut self.hand.trail;
        trail.retain(|p| now - p.0 < RECENT);
        trail.push((now, x, y));
        if let Some(g) = &mut self.hand.grip {
            g.last = (x, y);
        }
        self.hover(Some((x, y)));
    }

    /// ความเร็วของมือตอนนี้ หน่วยพิกเซลต่อวินาที
    fn swiftness(&self) -> (f32, f32) {
        let now = crate::engine::now();
        let fresh: Vec<_> = self.hand.trail.iter().filter(|p| now - p.0 < RECENT).collect();
        let (Some(a), Some(b)) = (fresh.first(), fresh.last()) else { return (0.0, 0.0) };
        let dt = ((now - a.0) / 1000.0).max(0.016) as f32;
        ((b.1 - a.1) / dt, (b.2 - a.2) / dt)
    }

    /// ปล่อยมือ `cancel` คือวางคืนที่เดิมโดยไม่มีผล
    pub fn release(&mut self, cancel: bool) {
        self.hand.press = None;
        let Some((x, y, _)) = self.dangling() else { return };
        let Some(g) = self.hand.grip.take() else { return };
        if cancel {
            return;
        }
        // ของที่ร่วงอยู่ก่อนถึงพื้นทันที
        if let Some(t) = self.hand.toss.take() {
            self.land(t);
        }
        let speed = self.swiftness();
        self.hand.trail.clear();
        let fast = speed.0.hypot(speed.1);
        let hard = fast > FLING;
        let px = self.ratio() / self.cam.zoom;
        let far = if hard { (fast * 0.32 * px).min(26.0) / (fast * px) } else { 0.0 };
        let r = self.ratio();
        let push = self.cam.sweep(speed.0 * r, speed.1 * r);
        let to = ((x + push.0 * far).clamp(0.5, W as f32 - 0.5), (y + push.1 * far).clamp(0.5, H as f32 - 0.5));
        let gap = (to.0 - x).hypot(to.1 - y);
        if hard {
            sound::cue(Cue::Throw);
        }
        let (long, high) = if hard { (0.45 + gap * 0.03, 1.2 + gap * 0.22) } else { (0.14, 0.12) };
        self.hand.toss = Some(Toss { what: g.what, shown: g.shown, from: (x, y), to, t: 0.0, long, high, hard });
    }

    fn land(&mut self, t: Toss) {
        let (x, y) = t.to;
        let wet = !self.world.map.is_land(y as usize * W + x as usize);
        let Some(landing) = self.world.put_down(t.what, x, y, t.hard) else { return };
        self.hurry_towns();
        let hot = self.world.life.planet == Planet::Lava;
        self.touchdown(x, y, wet, hot, t.hard);
        if wet {
            sound::cue(Cue::Splash);
            buzz(30);
        } else if !t.hard {
            sound::cue(Cue::Drop);
        }
        match landing {
            Landing::Drowned if matches!(t.what, Held::Child(_)) => {
                self.notice = Some("เด็กว่ายน้ำกลับมารอที่เดิม".into());
            }
            Landing::Wild if matches!(t.what, Held::Child(_)) => {
                self.notice = Some("ยังไม่ถึงบ้าน ต้องวางใกล้เมืองของเด็ก".into());
            }
            _ => self.speak(Topic::Drop(landing, t.hard)),
        }
    }
}
