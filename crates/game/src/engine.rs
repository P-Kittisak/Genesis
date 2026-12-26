//! ตัวเกม: เวลา การวาด และคำสั่งจากผู้เล่น

use crate::fx::{Fx, METEOR_FALL};
use crate::gl::{Batch, Gl, Quad};
use crate::hand::Hand;
use crate::labels::{Label, Labels, Style};
use crate::scene::Scene;
use crate::sound::{self, Cue, Mood, Place};
use crate::stage::{Air, Cast, Crowd, Frustum, Grade, Ground, Inst, Stage};
use crate::store;
use glam::Vec3;
use gw_view::folk;
use gw_view::narrator::{Owl, Topic};
use gw_view::town;
use gw_view::{Camera, Pace, Relief};
use gw_world::map::{H, W};
use gw_world::{
    CastError, City, End, EventKind, FoeKind, Planet, Power, Reply, SeasonKind, Signal, Stance, Task, Tone, World,
};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::Closure;
use web_sys::HtmlCanvasElement;

pub const SPEEDS: [f32; 5] = [0.0, 1.0, 3.0, 10.0, 30.0];
/// เวลาคำนวณโลกมากสุดต่อเฟรม หน่วยมิลลิวินาที
const BUDGET: f64 = 8.0;
/// วินาทีระหว่างการปั้นแต่ละครั้งเมื่อกดค้าง
const PAINT_GAP: f32 = 0.16;
type Tick = Closure<dyn FnMut(f64)>;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pick {
    City(u32),
    Nation(u32),
    /// คนที่ k ของเมือง
    Person(u32, i32),
}

struct Falling {
    x: f32,
    y: f32,
    left: f32,
}

pub struct Game {
    pub world: World,
    pub cam: Camera,
    pub speed: usize,
    /// ความเร็วก่อนกดหยุด
    resume: usize,
    pub power: Option<Power>,
    /// หมวดพลังที่เปิดอยู่ใน Power::GROUPS
    pub group: usize,
    pub pick: Option<Pick>,
    /// ช่องบันทึก หรือ None ถ้าเป็นโลกฉากหลังของเมนู
    pub slot: Option<usize>,
    pub borders: bool,
    pub notice: Option<String>,
    /// ข่าวดีที่ต้องบอกทันที
    pub cheer: Option<String>,
    /// จดหมายที่ผู้เล่นแตะบนแผนที่ รอหน้าจอเปิด
    pub open: Option<u32>,
    /// หน้าต่างเรื่องราวเปิดอยู่ โลกหยุดรอ
    pub still: bool,
    pub owl: Owl,
    /// กล้องตามคนที่เลือก
    pub follow: bool,
    pub(crate) hand: Hand,
    /// เรื่องที่จะแสดงเมื่อปิดจดหมาย
    reply: Option<Reply>,
    /// หิมะ ดอกไม้ ความร้อน และดาว ที่กำลังแสดง
    sky: [f32; 4],
    mood: Mood,
    sense_clock: f32,
    /// วินาทีตั้งแต่ยานออก ให้ดูยานก่อนถามเรื่องตอนจบ
    pub launched: f32,
    pub fps: f32,
    pub drawn: usize,
    owed: f32,
    time: f32,
    last: f64,
    pointer: Option<(f32, f32)>,
    /// กำลังกดค้างปั้นแผ่นดิน และเวลาที่เหลือก่อนปั้นครั้งต่อไป
    painting: Option<f32>,
    falling: Vec<Falling>,
    seen_event: u32,
    /// เมืองที่มังกรแต่ละตัวเพิ่งเผา ใช้รู้ว่าเมื่อใดควรคำราม
    burnt: Vec<Option<u32>>,
    glide: Option<(f32, f32, f32)>,
    town_clock: f32,
    save_clock: f32,
    pace: Pace,
    pub level: u8,
    /// คลิปเปิดเกมบังอยู่ ไม่ต้องวาดให้เปลืองแรง
    pub asleep: bool,
    /// การ์ดจอถูกยึดคืน หยุดทุกอย่างจนกว่าจะได้กลับมา
    lost: bool,
    canvas: HtmlCanvasElement,
    gl: Gl,
    stage: Stage,
    relief: Relief,
    scene: Scene,
    fx: Fx,
    labels: Labels,
    /// บ้านเมืองกับธรรมชาติ และสิ่งที่ขยับ
    fixed: (Cast, Crowd),
    moving: (Cast, Crowd),
    flat: Vec<Inst>,
    over: Batch,
    bright: Batch,
    quads: [Vec<Quad>; 2],
    /// มุมกล้องตอนเลือกของที่มองเห็นครั้งล่าสุด
    framed: Option<[f32; 7]>,
}

/// ระดับภาพที่ผู้เล่นเลือก 0 อัตโนมัติ 1 ประหยัด 2 สูง 3 สูงสุด
pub const LEVELS: [&str; 4] = ["อัตโนมัติ", "ประหยัด", "สูง", "สูงสุด"];

fn level() -> u8 {
    store::number("graphics", 0.0).clamp(0.0, 3.0) as u8
}

/// มือถือวาดน้อยลงให้ลื่นและไม่ร้อน
fn grade(level: u8) -> Grade {
    let phone = web_sys::window().is_some_and(|w| {
        let side = |v: Result<wasm_bindgen::JsValue, _>| v.ok().and_then(|v| v.as_f64()).unwrap_or(2000.0);
        side(w.inner_width()).min(side(w.inner_height())) < 560.0
    });
    let light = Grade { samples: 2, shadow: 1024, grass: 84, rich: 0, reach: 1.0 };
    match level {
        1 => light,
        0 if phone => light,
        3 => Grade { samples: 4, shadow: 4096, grass: 230, rich: 2, reach: 1.3 },
        _ => Grade { samples: 4, shadow: 2048, grass: 160, rich: 1, reach: 1.0 },
    }
}

fn voice(kind: FoeKind) -> Cue {
    match kind {
        FoeKind::Wolves => Cue::Howl,
        FoeKind::Vine => Cue::Squelch,
        FoeKind::Saucer => Cue::Saucer,
    }
}

fn place(c: &City) -> (f32, f32) {
    (c.x as f32 + 0.5, c.y as f32 + 0.5)
}

/// สภาพก่อนใช้พลัง เก็บเฉพาะที่ต้องใช้แสดงผล
struct Before {
    /// เมืองที่พลังลง สำหรับพลังที่ลงกับเมืองเดียว
    city: Option<(u32, (f32, f32))>,
    /// เมืองอื่นในอาณาจักรเดียวกันที่ได้รับผลด้วย
    realm: Vec<(f32, f32)>,
    flow: Vec<u8>,
    wood: Vec<u8>,
}

impl Before {
    fn look(w: &World, p: Power, x: f32, y: f32) -> Before {
        use Power::*;
        let whole = matches!(p, Sage | Soothe | Embolden | Friendship | Peace | Provoke | Darkness | Prophet);
        let one = whole || matches!(p, Inspire | Revolt | Plague | Ward | Curse);
        let near = |c: &City| (c.x as f32 + 0.5 - x).hypot(c.y as f32 + 0.5 - y);
        let city = w.cities.iter().filter(|c| one && near(c) <= p.radius());
        let city = city.min_by(|a, b| near(a).total_cmp(&near(b)));
        let realm = city
            .filter(|_| whole)
            .map_or(vec![], |c| w.cities_of(c.nation).filter(|o| o.id != c.id).map(place).collect());
        Before {
            city: city.map(|c| (c.id, place(c))),
            realm,
            flow: if p == River { w.map.flow.clone() } else { vec![] },
            wood: if p == Fire { w.map.wood.clone() } else { vec![] },
        }
    }
}

thread_local! {
    static GAME: RefCell<Option<Game>> = const { RefCell::new(None) };
}

/// เรียกใช้ตัวเกมจากหน้าจอ คืน None ถ้ายังไม่เริ่ม
pub fn with<R>(f: impl FnOnce(&mut Game) -> R) -> Option<R> {
    GAME.with(|g| g.try_borrow_mut().ok().and_then(|mut g| g.as_mut().map(f)))
}

pub fn now() -> f64 {
    web_sys::window().and_then(|w| w.performance()).map_or(0.0, |p| p.now())
}

fn pixel_ratio() -> f32 {
    web_sys::window().map_or(1.0, |w| w.device_pixel_ratio() as f32).clamp(1.0, 2.0)
}

/// เริ่มเกมบน canvas แล้ววาดทุกเฟรมจนปิดหน้า `each` ถูกเรียกหลังวาดเพื่ออัปเดตหน้าจอ
pub fn start(canvas: HtmlCanvasElement, each: impl Fn(&mut Game) + 'static) -> Result<(), String> {
    let game = Game::new(canvas.clone())?;
    survive_context_loss(&canvas);
    GAME.with(|g| *g.borrow_mut() = Some(game));
    let next: Rc<RefCell<Option<Tick>>> = Rc::new(RefCell::new(None));
    let again = next.clone();
    let request = |f: &Tick| {
        if let Some(w) = web_sys::window() {
            let _ = w.request_animation_frame(f.as_ref().unchecked_ref());
        }
    };
    *next.borrow_mut() = Some(Closure::new(move |t: f64| {
        with(|g| {
            g.frame(t);
            each(g);
        });
        if let Some(f) = again.borrow().as_ref() {
            request(f);
        }
    }));
    if let Some(f) = next.borrow().as_ref() {
        request(f);
    }
    Ok(())
}

/// มือถือยึดการ์ดจอคืนได้เมื่อสลับแอป บันทึกโลกไว้ แล้วเปิดหน้าใหม่กลับเข้าโลกเดิมเมื่อได้คืน
fn survive_context_loss(canvas: &HtmlCanvasElement) {
    let lost = Closure::<dyn FnMut(web_sys::Event)>::new(|e: web_sys::Event| {
        e.prevent_default();
        with(|g| {
            g.save();
            g.lost = true;
        });
    });
    let back = Closure::<dyn FnMut()>::new(|| {
        if let Some(Some(slot)) = with(|g| g.slot) {
            store::set_resume(slot);
        }
        if let Some(w) = web_sys::window() {
            let _ = w.location().reload();
        }
    });
    let _ = canvas.add_event_listener_with_callback("webglcontextlost", lost.as_ref().unchecked_ref());
    let _ = canvas.add_event_listener_with_callback("webglcontextrestored", back.as_ref().unchecked_ref());
    // อยู่ตลอดอายุของหน้า
    lost.forget();
    back.forget();
}

impl Game {
    fn new(canvas: HtmlCanvasElement) -> Result<Game, String> {
        let options = js_sys::Object::new();
        for (key, value) in [("antialias", false), ("alpha", false), ("depth", true)] {
            let _ = js_sys::Reflect::set(&options, &key.into(), &value.into());
        }
        let _ = js_sys::Reflect::set(&options, &"powerPreference".into(), &"high-performance".into());
        let raw = canvas
            .get_context_with_context_options("webgl2", &options)
            .ok()
            .flatten()
            .ok_or("เบราว์เซอร์นี้เปิด WebGL2 ไม่ได้ ลองเปิดการเร่งด้วยฮาร์ดแวร์ หรือใช้ Chrome, Edge, Firefox รุ่นใหม่")?;
        let gl: Gl = Rc::new(glow::Context::from_webgl2_context(raw.unchecked_into()));
        let stage = Stage::new(&gl, grade(level()))?;
        let kinds = stage.kit.meshes.len();
        let crowd = || Ok::<_, String>((Cast::new(kinds), Crowd::new(&gl)?));
        let batch = || Batch::new(&gl);
        let mut game = Game {
            world: World::new((js_sys::Math::random() * 1e9) as u64),
            cam: Camera::new(1280.0, 720.0),
            speed: 2,
            resume: 1,
            power: None,
            group: 0,
            pick: None,
            slot: None,
            borders: store::flag("borders", true),
            notice: None,
            cheer: None,
            open: None,
            still: false,
            owl: Owl::new(store::flag("owl", true), (js_sys::Math::random() * 1e9) as u64),
            follow: false,
            hand: Hand::default(),
            reply: None,
            sky: [0.0; 4],
            mood: Mood { theme: sound::MENU, ..Mood::default() },
            sense_clock: 0.0,
            launched: 0.0,
            fps: 60.0,
            drawn: 0,
            owed: 0.0,
            time: 0.0,
            last: 0.0,
            pointer: None,
            painting: None,
            falling: vec![],
            seen_event: 0,
            burnt: vec![],
            glide: None,
            town_clock: 0.0,
            save_clock: 0.0,
            pace: Pace::default(),
            level: level(),
            asleep: false,
            lost: false,
            stage,
            relief: Relief::default(),
            scene: Scene::new(grade(level()).reach),
            fx: Fx::new(),
            labels: Labels::new(&gl)?,
            fixed: crowd()?,
            moving: crowd()?,
            flat: vec![],
            over: batch()?,
            bright: batch()?,
            quads: Default::default(),
            framed: None,
            canvas,
            gl,
        };
        // ฉากหลังของเมนูเป็นโลกที่มีบ้านเมืองแล้ว
        for _ in 0..700 {
            game.world.step();
        }
        game.fresh_view();
        Ok(game)
    }

    fn fresh_view(&mut self) {
        (self.owed, self.town_clock, self.save_clock) = (0.0, 0.0, 0.0);
        (self.pick, self.power, self.glide, self.painting) = (None, None, None, None);
        (self.follow, self.still, self.reply, self.open) = (false, false, None, None);
        (self.sense_clock, self.launched) = (0.0, 0.0);
        self.sky = self.wanted_sky();
        self.world.signals.clear();
        self.owl.hush();
        self.drop_all();
        self.falling.clear();
        self.fx.clear();
        self.stage.forget();
        self.relief.forget();
        self.framed = None;
        (self.cam.yaw, self.cam.tilt) = (0.0, 0.0);
        self.scene.forget();
        self.labels.forget();
        self.seen_event = self.world.tally.iter().sum();
        self.burnt = self.world.beasts.iter().map(|b| b.last).collect();
        let home = self.world.cities.iter().max_by(|a, b| a.pop.total_cmp(&b.pop)).map(|c| (c.x, c.y));
        if let Some((x, y)) = home {
            self.cam.look_at(x as f32 + 0.5, y as f32 + 0.5, 78.0 * self.ratio());
        }
    }

    pub fn enter(&mut self, world: World, slot: Option<usize>) {
        self.world = world;
        self.slot = slot;
        self.speed = 1;
        self.fresh_view();
    }

    /// พิกเซลจริงของ canvas ต่อพิกเซล CSS
    pub fn ratio(&self) -> f32 {
        // เลือกระดับเองแล้วภาพจะคมเท่าเดิมเสมอ สูงสุดวาดใหญ่กว่าจอแล้วย่อลง
        pixel_ratio()
            * match self.level {
                0 => self.pace.quality,
                1 => 0.75,
                3 => 1.5,
                _ => 1.0,
            }
    }

    /// เปลี่ยนระดับภาพแล้วจำไว้
    pub fn set_level(&mut self, level: u8) {
        self.level = level.min(3);
        store::set_number("graphics", self.level as f32);
        self.stage.regrade(&self.gl, grade(self.level));
        self.scene.reach = self.stage.grade.reach;
        self.pace = Pace::default();
        self.framed = None;
    }

    pub fn save(&mut self) {
        self.save_clock = 0.0;
        if let Some(slot) = self.slot
            && let Err(e) = store::save(slot, &self.world)
        {
            self.notice = Some(e.to_string());
        }
    }

    fn frame(&mut self, t: f64) {
        // วาดไว้ก่อนสองสามเฟรม ปิดคลิปแล้วจะเห็นโลกทันที
        if self.lost || (self.asleep && self.time > 0.2) {
            return;
        }
        let real = ((t - self.last) / 1000.0).max(0.0) as f32;
        self.last = t;
        // กลับมาจากแท็บอื่น ไม่ต้องชดเชยเวลาที่หายไป
        let dt = real.min(0.1);
        self.time += dt;
        self.sense(dt);
        if real < 0.5 && real > 0.0 {
            self.fps += (1.0 / real - self.fps) * 0.05;
            self.pace.frame(real);
        }
        self.resize();
        self.advance(dt);
        self.glide(dt);
        self.cam.ride(&self.relief, dt);
        self.fx.update(dt, &self.stage.art);
        self.fx.ambient(&self.world, &self.cam, &self.relief, &self.scene.vents, dt, &self.stage.art);
        if let Some(kind) = self.world.season() {
            self.fx.weather(&self.stage.art, &self.cam, kind, dt);
        }
        self.draw(dt);
        if self.slot.is_some() && !self.paused() {
            self.save_clock += dt;
            if self.save_clock > 60.0 {
                self.save();
            }
        }
    }

    fn resize(&mut self) {
        let ratio = self.ratio();
        let w = (self.canvas.client_width() as f32 * ratio).round().max(1.0);
        let h = (self.canvas.client_height() as f32 * ratio).round().max(1.0);
        if w != self.cam.width || h != self.cam.height || ratio != self.cam.ratio {
            self.canvas.set_width(w as u32);
            self.canvas.set_height(h as u32);
            self.cam.resize(w, h, ratio);
        }
    }

    fn advance(&mut self, dt: f32) {
        for k in (0..self.falling.len()).rev() {
            self.falling[k].left -= dt;
            if self.falling[k].left <= 0.0 {
                let f = self.falling.remove(k);
                self.fx.impact(&self.stage.art, f.x, f.y);
                sound::cue(Cue::Impact);
                self.strike(Power::Meteor, f.x, f.y);
            }
        }
        if let (Some(left), Some((x, y))) = (self.painting, self.pointer) {
            self.painting = Some(left - dt);
            if left <= 0.0 {
                self.click(x, y);
                self.painting = Some(PAINT_GAP);
            }
        }
        self.move_hand(dt);
        if !self.paused() {
            self.owed += dt * SPEEDS[self.speed];
        }
        let start = now();
        while self.owed >= 1.0 {
            self.world.step();
            self.owed -= 1.0;
            if now() - start > BUDGET {
                self.owed = self.owed.min(1.0);
                break;
            }
        }
        let total: u32 = self.world.tally.iter().sum();
        if total != self.seen_event {
            let fresh: Vec<_> = self
                .world
                .events
                .iter()
                .rev()
                .take_while(|e| e.serial > self.seen_event)
                .map(|e| (e.kind, e.weight, e.x as f32 + 0.5, e.y as f32 + 0.5, e.nations[0]))
                .collect();
            let playing = self.slot.is_some();
            for (kind, weight, x, y, n) in fresh {
                match kind {
                    EventKind::Star => {
                        let color = n.and_then(|n| self.world.nation(n)).map_or([255; 3], |n| n.color);
                        self.fx.launch(x, y, color);
                        if playing {
                            self.fx.fireworks(&self.stage.art, x, y, 9);
                            sound::cue(Cue::Star);
                            self.speak(Topic::Star);
                        }
                    }
                    EventKind::Age if playing && weight == 3 => {
                        sound::cue(Cue::Age);
                        sound::cue(Cue::Firework);
                        self.fx.fireworks(&self.stage.art, x, y, 6);
                        self.speak(Topic::Age(self.world.age()));
                    }
                    // เดินเวลาเร็วแล้วสงครามเกิดถี่ จะกลายเป็นเสียงรบกวน
                    EventKind::War if playing && self.speed <= 2 && self.in_view(x, y) => {
                        sound::cue(Cue::War);
                        self.speak(Topic::War);
                    }
                    EventKind::Fall if playing && self.speed <= 3 => self.speak(Topic::Fall),
                    EventKind::Faith if playing && self.speed <= 2 => self.speak(Topic::Faith),
                    _ => {}
                }
            }
            self.seen_event = total;
        }
        self.hear();
        let burnt: Vec<_> = self.world.beasts.iter().map(|b| b.last).collect();
        if burnt != self.burnt {
            let loud = self.world.beasts.iter().any(|b| !self.burnt.contains(&b.last) && self.in_view(b.x, b.y));
            if loud && self.slot.is_some() && self.speed <= 3 {
                sound::cue(Cue::Roar);
            }
            self.burnt = burnt;
        }
    }

    /// โลกไม่เดิน เพราะผู้เล่นหยุดเองหรือกำลังอ่านจดหมาย
    fn paused(&self) -> bool {
        self.speed == 0 || self.still
    }

    pub(crate) fn speak(&mut self, topic: Topic) {
        if self.slot.is_some() && self.owl.say(topic) {
            sound::cue(Cue::Babble);
        }
    }

    pub(crate) fn hurry_towns(&mut self) {
        self.town_clock = 0.0;
    }

    pub(crate) fn touchdown(&mut self, x: f32, y: f32, wet: bool, hot: bool, hard: bool) {
        if wet {
            self.fx.splash(&self.stage.art, x, y, hot);
        } else {
            self.fx.thud(&self.stage.art, x, y, hard);
        }
    }

    fn wanted_sky(&self) -> [f32; 4] {
        let season = |k: SeasonKind| if self.world.season() == Some(k) { 1.0 } else { 0.0 };
        let planet = match self.world.life.planet {
            Planet::Green => 0.0,
            Planet::Ice => 1.0,
            Planet::Lava => 2.0,
            Planet::Ocean => 3.0,
        };
        [season(SeasonKind::Winter), season(SeasonKind::Bloom), self.world.life.heat, planet]
    }

    /// ท้องฟ้า ดนตรี และอาลักษณ์ ตามสิ่งที่กำลังเกิดและสิ่งที่กล้องมองอยู่
    fn sense(&mut self, dt: f32) {
        let want = self.wanted_sky();
        for (now, want) in self.sky.iter_mut().zip(want).take(3) {
            *now += (want - *now) * (1.0 - (-dt * 0.8).exp());
        }
        self.sky[3] = want[3];
        let playing = self.slot.is_some();
        if playing && self.world.star.is_some() && self.world.life.ending.is_none() {
            self.launched += dt;
        }
        let calm = playing && !self.still && self.speed > 0;
        if self.owl.tick(dt, calm) {
            sound::cue(Cue::Babble);
        }
        self.sense_clock -= dt;
        if self.sense_clock <= 0.0 {
            self.sense_clock = 0.7;
            self.mood = self.listen();
        }
        sound::score(self.mood);
    }

    fn listen(&self) -> Mood {
        if self.slot.is_none() {
            return Mood { theme: sound::MENU, ..Mood::default() };
        }
        let (w, c) = (&self.world, &self.cam);
        let (wide, tall) = (c.width / c.zoom, c.height / c.zoom);
        let (mut sea, mut trees, mut all) = (0.0, 0.0, 0.0);
        for k in 0..81 {
            let (fx, fy) = ((k % 9) as f32 / 8.0 - 0.5, (k / 9) as f32 / 8.0 - 0.5);
            let Some(i) = w.map.idx((c.x + fx * wide) as i32, (c.y + fy * tall) as i32) else { continue };
            all += 1.0;
            sea += f32::from(!w.map.is_land(i));
            trees += w.map.wood[i] as f32 / 255.0;
        }
        let zoom = c.zoom / self.ratio();
        let near = |x: f32, y: f32| (x - c.x).hypot(y - c.y);
        let town = w.cities.iter().filter(|t| near(t.x as f32, t.y as f32) < 5.0 && zoom > 18.0);
        let town = town.map(|t| w.nations[t.nation as usize].age).next();
        let warlike = |id: u32| !w.with_stance(id, Stance::War).is_empty();
        let mut seen: Vec<u32> =
            w.cities.iter().filter(|t| self.in_view(t.x as f32, t.y as f32)).map(|t| t.nation).collect();
        seen.sort_unstable();
        seen.dedup();
        let fighting = seen.iter().filter(|n| warlike(**n)).count();
        let danger =
            w.beasts.iter().any(|b| self.in_view(b.x, b.y)) || w.life.foes.iter().any(|f| self.in_view(f.x, f.y));
        let done = w.star.is_some() && w.life.ending.is_none() && self.still;
        Mood {
            theme: if done { sound::ENDING } else { w.age() as usize },
            // สงครามเล็กๆ มีเกือบตลอด เปลี่ยนเพลงเฉพาะเมื่อที่ที่มองอยู่รบกันจริง
            war: fighting * 2 > seen.len() && fighting > 0,
            winter: w.season() == Some(SeasonKind::Winter),
            danger,
            place: Place {
                sea: sea / f32::max(all, 1.0),
                trees: (trees / f32::max(all, 1.0) * 1.6).min(1.0),
                town,
                lava: w.life.planet == Planet::Lava && sea > 0.0,
                high: (1.0 - (zoom - 5.0) / 14.0).clamp(0.0, 1.0),
            },
        }
    }

    /// หยิบเรื่องที่โลกเพิ่งบอกมาแสดง
    fn hear(&mut self) {
        let news = std::mem::take(&mut self.world.signals);
        if self.slot.is_none() {
            return;
        }
        for s in news {
            match s {
                Signal::Letter(_) => {
                    sound::cue(Cue::Letter);
                    self.speak(Topic::Letter);
                }
                Signal::Kept(text, x, y) => {
                    sound::cue(Cue::Kept);
                    self.fx.hearts(&self.stage.art, x, y, 26, 0.0);
                    self.fx.cast(Power::Bless, x, y);
                    self.cheer = Some(text);
                    self.speak(Topic::Kept);
                }
                Signal::Broken(text, x, y) => {
                    sound::cue(Cue::Broken);
                    self.fx.thud(&self.stage.art, x, y, false);
                    self.notice = Some(text);
                    self.speak(Topic::Broken);
                }
                Signal::FoeCame(kind, x, y) => {
                    if self.speed <= 3 || self.in_view(x, y) {
                        sound::cue(voice(kind));
                    }
                    self.fx.thud(&self.stage.art, x, y, kind == FoeKind::Vine);
                    self.speak(Topic::Foe(kind));
                }
                Signal::FoeBit(kind, x, y) => {
                    if self.in_view(x, y) && self.speed <= 2 {
                        sound::cue(voice(kind));
                    }
                    self.fx.thud(&self.stage.art, x, y, false);
                }
                Signal::FoeDied(kind, x, y) => {
                    let color = match kind {
                        FoeKind::Wolves => [190, 190, 200],
                        FoeKind::Vine => [196, 110, 220],
                        FoeKind::Saucer => [130, 255, 200],
                    };
                    self.fx.crash(&self.stage.art, x, y, color);
                    sound::cue(Cue::Slain);
                    self.speak(Topic::Slain(kind));
                }
                Signal::Season(kind) => {
                    sound::cue(if kind == SeasonKind::Winter { Cue::Winter } else { Cue::Bloom });
                    self.speak(Topic::Season(kind));
                }
                Signal::Thaw(kind) => self.speak(Topic::Thaw(kind)),
                Signal::Flood(_) => {
                    sound::cue(Cue::Flood);
                    self.fx.shake = self.fx.shake.max(0.25);
                    self.speak(Topic::Flood);
                }
                Signal::Erupt(x, y) => {
                    self.fx.cast(Power::Volcano, x, y);
                    if self.in_view(x, y) {
                        sound::cue(Cue::Impact);
                    }
                    self.speak(Topic::Erupt);
                }
                Signal::Gale(x, y) => {
                    self.fx.cast(Power::Storm, x, y);
                    if self.in_view(x, y) {
                        sound::power(Power::Storm);
                    }
                    self.speak(Topic::Gale);
                }
            }
        }
    }

    /// ตอบจดหมาย ผลจะแสดงบนแผนที่เมื่อปิดหน้าต่าง
    pub fn answer(&mut self, id: u32, choice: usize) -> Result<Reply, String> {
        match self.world.answer(id, choice) {
            Ok(r) => {
                sound::cue(Cue::Stamp);
                self.reply = Some(r.clone());
                self.town_clock = 0.0;
                Ok(r)
            }
            Err(e) => {
                sound::cue(Cue::Deny);
                Err(match e {
                    CastError::NotEnoughFaith => "ศรัทธาไม่พอ".into(),
                    _ => "เมืองนี้ไม่มีแล้ว จดหมายส่งกลับไปไม่ถึงใคร".to_string(),
                })
            }
        }
    }

    /// ปิดหน้าต่างเรื่องราว แล้วพาไปดูผลของคำตอบล่าสุด
    pub fn resume_story(&mut self) {
        self.still = false;
        let Some(r) = self.reply.take() else { return };
        let art = &self.stage.art;
        match r.tone {
            Tone::Kind => {
                self.fx.hearts(art, r.at.0, r.at.1, 16, 0.5);
                sound::cue(Cue::Pick);
            }
            Tone::Cruel => {
                self.fx.thud(art, r.at.0, r.at.1, true);
                sound::cue(Cue::Impact);
                self.speak(Topic::Cruel);
            }
            Tone::Romance => {
                let spots: Vec<_> = std::iter::once(r.at).chain(r.other).collect();
                self.fx.cupid(art, &spots);
                sound::cue(Cue::Romance);
                self.speak(Topic::Romance);
            }
            Tone::Promise => {
                // เร่งเวลาอยู่จะผิดสัญญาก่อนได้ลงมือ
                self.speed = self.speed.min(2);
            }
        }
        self.fly_to(r.at.0, r.at.1);
        self.hear();
    }

    /// ไปที่คำสัญญา และเตรียมพลังที่ต้องใช้ไว้ให้
    pub fn attend(&mut self, deed: u32) {
        let Some(d) = self.world.life.deeds.iter().find(|d| d.id == deed) else { return };
        let (task, (x, y)) = (d.task, d.spot);
        self.pick = None;
        self.power = None;
        if let Task::Cast(p) = task {
            self.group = Power::GROUPS.iter().position(|g| g.1.contains(&p)).unwrap_or(0);
            self.power = Some(p);
        }
        self.fly_to(x, y);
    }

    pub fn finish(&mut self, end: End) {
        self.world.finish(end);
        self.launched = 0.0;
        self.town_clock = 0.0;
        self.hear();
        sound::cue(if end == End::Recall { Cue::Broken } else { Cue::Kept });
        self.speak(Topic::Ended(end));
        self.save();
    }

    /// จำนวนคนที่มองเห็นเดินอยู่ในเมืองนี้
    pub fn crowd(&self, city: u32) -> i32 {
        self.world.city(city).map_or(0, |c| folk::count(town::size(c.pop)))
    }

    fn glide(&mut self, dt: f32) {
        if self.slot.is_none() {
            // เมนู: กล้องลอยช้าๆ เหนือโลก
            let a = self.time * 0.05;
            self.cam.pan(-a.cos() * dt * 14.0 * self.ratio(), -(a * 1.7).sin() * dt * 9.0 * self.ratio());
            self.cam.turn(dt * 0.02, 0.0);
        }
        if self.follow {
            match self.pick {
                Some(Pick::Person(city, k)) if !self.holding() => {
                    let at = self.world.city(city).and_then(|c| self.scene.stroll(&self.world, c, k, self.time));
                    if let Some(s) = at {
                        self.glide = Some((s.x, s.y, self.cam.zoom.max(480.0 * self.ratio())));
                    }
                }
                _ => self.follow = false,
            }
        }
        let Some((x, y, zoom)) = self.glide else { return };
        let f = 1.0 - (-dt * 5.0).exp();
        let c = &mut self.cam;
        let next = (c.x + (x - c.x) * f, c.y + (y - c.y) * f, c.zoom * (zoom / c.zoom).powf(f));
        let before = (c.x, c.y, c.zoom);
        c.look_at(next.0, next.1, next.2);
        let moved = (c.x - before.0).abs() + (c.y - before.1).abs() + (c.zoom - before.2).abs() * 0.05;
        if moved < 0.002 {
            self.glide = None;
        }
    }

    pub fn toggle_pause(&mut self) {
        if self.speed == 0 {
            self.speed = self.resume;
        } else {
            (self.resume, self.speed) = (self.speed, 0);
        }
    }

    /// พากล้องไปที่จุดหนึ่ง
    pub fn fly_to(&mut self, x: f32, y: f32) {
        let zoom = self.cam.zoom.max(64.0 * self.ratio());
        self.glide = Some((x, y, zoom));
    }

    pub fn pan(&mut self, dx: f32, dy: f32) {
        (self.glide, self.follow) = (None, false);
        self.owl.stir();
        let r = self.ratio();
        self.cam.pan(dx * r, dy * r);
    }

    pub fn zoom(&mut self, at: Option<(f32, f32)>, factor: f32) {
        (self.glide, self.follow) = (None, false);
        self.owl.stir();
        let r = self.ratio();
        let (x, y) = at.map_or((self.cam.width / 2.0, self.cam.height / 2.0), |p| (p.0 * r, p.1 * r));
        self.cam.zoom_at(&self.relief, x, y, factor);
    }

    /// หมุนและเอียงกล้อง หน่วยเรเดียน
    pub fn turn(&mut self, yaw: f32, tilt: f32) {
        self.owl.stir();
        self.cam.turn(yaw, tilt);
    }
    pub fn face_north(&mut self) {
        (self.cam.yaw, self.cam.tilt) = (0.0, 0.0);
    }

    pub fn hover(&mut self, at: Option<(f32, f32)>) {
        self.pointer = at;
    }

    pub(crate) fn pointer(&self) -> Option<(f32, f32)> {
        self.pointer
    }

    fn in_view(&self, x: f32, y: f32) -> bool {
        let p = Vec3::new(x, self.relief.ground(x, y), y);
        self.cam.project(p).is_some_and(|(sx, sy, _)| {
            (0.0..self.cam.width).contains(&sx) && (0.0..self.cam.height).contains(&sy) && self.cam.sees(p)
        })
    }

    /// เลือกพลังลำดับที่ `k` ของหมวดที่เปิดอยู่ เลือกซ้ำคือเลิกใช้
    pub fn choose(&mut self, k: usize) {
        let p = Power::GROUPS[self.group].1[k];
        self.power = if self.power == Some(p) { None } else { Some(p) };
        self.owl.stir();
        sound::cue(if self.power.is_some() { Cue::Select } else { Cue::Click });
    }

    pub fn open_group(&mut self, k: usize) {
        self.group = k;
        sound::cue(Cue::Tab);
    }

    pub fn turn_group(&mut self, by: isize) {
        let n = Power::GROUPS.len() as isize;
        self.open_group((self.group as isize + by).rem_euclid(n) as usize);
    }

    /// พลังบางอย่างกดค้างแล้วลากได้
    pub fn molds(&self) -> bool {
        self.power.is_some_and(Power::paints)
    }

    /// ลงมือทันทีที่กด คลิกสั้นกว่าหนึ่งเฟรมจึงไม่หลุด
    pub fn paint(&mut self, on: bool) {
        self.painting = on.then_some(PAINT_GAP);
        if let (true, Some((x, y))) = (on, self.pointer) {
            self.click(x, y);
        }
    }

    pub(crate) fn world_at(&self, x: f32, y: f32) -> (f32, f32) {
        let r = self.ratio();
        self.cam.to_world(&self.relief, x * r, y * r)
    }

    /// คลิกที่จุดบนจอ: ใช้พลังที่เลือกไว้ หรือเลือกเมือง
    pub fn click(&mut self, sx: f32, sy: f32) {
        let (x, y) = self.world_at(sx, sy);
        self.owl.stir();
        let Some(power) = self.power else {
            let r = self.ratio();
            if let Some(id) = self.scene.letter_at(&self.world, &self.cam, &self.relief, sx * r, sy * r) {
                self.open = Some(id);
                return;
            }
            self.pick = self.find((sx, sy), (x, y));
            self.follow = false;
            if matches!(self.pick, Some(Pick::Person(..))) {
                self.speak(Topic::Peek);
            }
            if self.pick.is_some() {
                sound::cue(Cue::Pick);
            }
            return;
        };
        if self.world.devotion < power.cost() {
            self.notice = Some(format!("ศรัทธาไม่พอ {}ใช้ {:.0}", power.name(), power.cost()));
            sound::cue(Cue::Deny);
            self.speak(Topic::Broke);
            return;
        }
        if power == Power::Meteor {
            if (0.0..W as f32).contains(&x) && (0.0..H as f32).contains(&y) && self.falling.is_empty() {
                self.fx.cast(power, x, y);
                sound::power(power);
                self.speak(Topic::Cast(power));
                self.falling.push(Falling { x, y, left: METEOR_FALL });
            }
            return;
        }
        let before = Before::look(&self.world, power, x, y);
        if self.strike(power, x, y) {
            sound::power(power);
            self.show(power, before, x, y);
            self.speak(Topic::Cast(power));
            self.hear();
        }
    }

    /// แสดงผลของพลังตรงจุดที่มีผลจริง ไม่ใช่แค่ใต้เมาส์
    fn show(&mut self, power: Power, before: Before, x: f32, y: f32) {
        use Power::*;
        let w = &self.world;
        let art = &self.stage.art;
        let far = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1);
        let (x, y) = before.city.map_or((x, y), |c| c.1);
        self.fx.cast(power, x, y);
        for p in &before.realm {
            self.fx.echo(power, p.0, p.1, 0.15 + far(*p, (x, y)) * 0.03);
        }
        match power {
            River | Fire => {
                let spot = |i: usize| ((i % W) as f32 + 0.5, (i / W) as f32 + 0.5);
                for i in 0..W * H {
                    let changed = match power {
                        River => w.map.flow[i] != before.flow[i],
                        _ => w.map.wood[i] < before.wood[i],
                    };
                    if changed {
                        let p = spot(i);
                        self.fx.echo(power, p.0, p.1, far(p, (x, y)) * if power == River { 0.05 } else { 0.14 });
                    }
                }
            }
            Tsunami => {
                for (i, _) in w.map.disc(x, y, power.radius()) {
                    if w.map.is_land(i) {
                        continue;
                    }
                    let (cx, cy) = ((i % W) as f32 + 0.5, (i / W) as f32 + 0.5);
                    let (mut dx, mut dy) = (0.0, 0.0);
                    for (j, _) in w.map.disc(cx, cy, 2.6).filter(|j| w.map.is_land(j.0)) {
                        (dx, dy) = (dx + (j % W) as f32 + 0.5 - cx, dy + (j / W) as f32 + 0.5 - cy);
                    }
                    let d = dx.hypot(dy);
                    if d > 0.1 {
                        self.fx.wave(art, cx, cy, (dx / d, dy / d));
                    }
                }
            }
            Judgement => {
                for c in &w.cities {
                    let p = place(c);
                    let mercy = if c.grace > 0.0 { Bless } else { Judgement };
                    self.fx.echo(mercy, p.0, p.1, 0.2 + far(p, (self.cam.x, self.cam.y)) * 0.02);
                }
            }
            _ => {}
        }
    }

    fn strike(&mut self, power: Power, x: f32, y: f32) -> bool {
        match self.world.cast(power, x, y) {
            Ok(()) => {
                self.town_clock = 0.0;
                true
            }
            Err(e) => {
                sound::cue(Cue::Deny);
                self.notice = match e {
                    CastError::NotEnoughFaith => Some(format!("ศรัทธาไม่พอ {}ใช้ {:.0}", power.name(), power.cost())),
                    CastError::NoTarget => Some(format!("ใช้{}ไม่ได้ {}", power.name(), power.miss())),
                    CastError::OutOfMap => None,
                };
                false
            }
        }
    }

    /// ชาวเมืองใต้จุดนี้ ต้องซูมใกล้พอจะเห็นตัว
    pub(crate) fn person_at(&self, sx: f32, sy: f32, reach: f32) -> Option<(u32, i32)> {
        let r = self.ratio();
        if self.cam.zoom / r < 30.0 {
            return None;
        }
        let near = self.world_at(sx, sy);
        self.scene.walker_at(&self.world, &self.cam, &self.relief, (sx * r, sy * r), near, reach, self.time)
    }

    fn find(&self, spot: (f32, f32), (x, y): (f32, f32)) -> Option<Pick> {
        if let Some((city, k)) = self.person_at(spot.0, spot.1, 17.0) {
            return Some(Pick::Person(city, k));
        }
        let reach = (18.0 * self.ratio() / self.cam.zoom).max(1.8);
        let city = self
            .world
            .cities
            .iter()
            .map(|c| (c, (c.x as f32 + 0.5 - x).hypot(c.y as f32 + 0.5 - y)))
            .filter(|c| c.1 < reach)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((c, _)) = city {
            return Some(Pick::City(c.id));
        }
        let i = self.world.map.idx(x.floor() as i32, y.floor() as i32)?;
        self.world.map.owner[i].checked_sub(1).map(|n| Pick::Nation(n as u32))
    }

    fn draw(&mut self, dt: f32) {
        let mut stale = false;
        // บ้านเมืองเปลี่ยนช้า สร้างรายการใหม่ไม่กี่ครั้งต่อวินาทีก็พอ
        self.town_clock -= dt;
        if self.town_clock <= 0.0 {
            self.town_clock = 0.4;
            stale = true;
            let reshaped = self.relief.sync(&self.world.map);
            self.stage.sync(&self.gl, &self.world, &self.relief, reshaped);
            self.scene.build_towns(&self.world, &self.relief, &self.stage.kit);
            self.scene.build_wild(&self.world, &self.relief, &self.stage.kit, reshaped);
            if reshaped {
                self.cam.ride(&self.relief, 0.0);
            }
        } else {
            self.scene.build_wild(&self.world, &self.relief, &self.stage.kit, false);
        }
        let cam = self.cam;
        let sight = Frustum::new(&cam, &cam.matrix());
        let view = [cam.x, cam.y, cam.zoom, cam.yaw, cam.pitch(), cam.width, cam.floor];
        let focus = match (self.pick, self.dangling()) {
            (_, Some((x, y, _))) => Some((x, y, 0.5)),
            (Some(Pick::Person(id, k)), _) => {
                let c = self.world.city(id);
                c.and_then(|c| self.scene.stroll(&self.world, c, k, self.time)).map(|s| (s.x, s.y, 0.0))
            }
            _ => None,
        };
        let focus =
            focus.map(|(x, y, clear)| (Vec3::new(x, self.relief.ground(x, y) + 0.08 - cam.drop(x, y), y), clear));
        if stale || focus.is_some() || self.framed != Some(view) {
            self.framed = Some(view);
            let wolves = self.world.life.foes.iter().filter(|f| f.kind == FoeKind::Wolves);
            let lost = self.world.life.deeds.iter().filter(|d| d.task == Task::Carry).map(|d| d.spot);
            let glades: Vec<_> = wolves.map(|f| (f.x, f.y)).chain(lost).collect();
            self.scene.gather(&cam, &sight, &self.relief, focus, &glades, &mut self.fixed.0);
            self.fixed.1.upload(&self.gl, &self.fixed.0, &mut self.flat);
        }
        let [mut over, mut bright] = std::mem::take(&mut self.quads);
        over.clear();
        bright.clear();
        self.moving.0.clear();
        self.moving.0.close = self.cam.zoom / self.cam.ratio * self.scene.reach > 110.0;
        let part = self.owed.clamp(0.0, 1.0);
        let (lifted, held, flying) = (self.lifted(), self.dangling(), self.flying());
        let (land, tools, out) = (&self.relief, (&self.stage.kit, &self.stage.art), &mut self.moving.0);
        self.fx.draw(tools, &cam, land, out, &mut over, &mut bright);
        self.scene.movers(&self.world, &cam, &sight, land, tools, self.time, part, lifted, out, &mut over, &mut bright);
        if let Some((what, x, y, high)) = flying {
            let hang = (0.0, Some(high));
            self.scene.carried(&self.world, what, (x, y), hang, self.time, &cam, land, tools, out, &mut bright);
        }
        if let (Some(what), Some((x, y, swing))) = (lifted, held) {
            let hang = (swing, None);
            self.scene.carried(&self.world, what, (x, y), hang, self.time, &cam, land, tools, out, &mut bright);
        }
        self.moving.1.upload(&self.gl, &self.moving.0, &mut self.flat);
        self.over.upload(&self.gl, &over);
        self.bright.upload(&self.gl, &bright);
        self.quads = [over, bright];

        let brush = match (self.power, self.pointer) {
            _ if held.is_some() => {
                let (x, y, _) = held.unwrap_or_default();
                let i = self.world.map.idx(x.floor() as i32, y.floor() as i32);
                [x, y, 0.35, if i.is_some_and(|i| self.world.map.is_land(i)) { 1.0 } else { 2.0 }]
            }
            (Some(p), Some((sx, sy))) if !p.worldwide() => {
                let (x, y) = self.world_at(sx, sy);
                [x, y, p.radius(), if self.world.devotion >= p.cost() { 1.0 } else { 2.0 }]
            }
            _ => match self.pick {
                Some(Pick::City(id)) => {
                    self.world.city(id).map_or([0.0; 4], |c| [c.x as f32 + 0.5, c.y as f32 + 0.5, 3.4, 1.0])
                }
                Some(Pick::Person(id, k)) => self
                    .world
                    .city(id)
                    .and_then(|c| self.scene.stroll(&self.world, c, k, self.time))
                    .map_or([0.0; 4], |s| [s.x, s.y, 0.13, 1.0]),
                _ => [0.0; 4],
            },
        };
        let zoom = cam.zoom / self.ratio();
        let a = self.fx.shake.powi(2) * 0.018;
        let air = Air {
            time: self.time,
            season: self.sky,
            eclipse: self.fx.eclipse(),
            flash: self.fx.flashing(),
            shake: ((self.time * 71.0).sin() * a, (self.time * 57.0).cos() * a),
        };
        let ground = Ground { brush, borders: self.borders };
        let crowds = [&self.fixed.1, &self.moving.1];
        if let Err(e) = self.stage.draw(&self.gl, &cam, &air, &ground, crowds, [&self.over, &self.bright]) {
            self.notice = Some(format!("วาดภาพไม่ได้: {e}"));
        }
        self.drawn = self.fixed.1.count + self.moving.1.count + self.over.len + self.bright.len;
        if self.slot.is_some() {
            self.draw_labels(&cam, zoom);
        }
    }

    fn draw_labels(&mut self, cam: &Camera, zoom: f32) {
        let ratio = self.ratio();
        let mut list = Vec::new();
        // ซูมไกลเห็นชื่ออาณาจักร ซูมใกล้เห็นชื่อเมือง
        let far = ((17.0 - zoom) / 3.0).clamp(0.0, 1.0);
        let mut nations: Vec<_> = self.world.living().collect();
        nations.sort_by(|a, b| b.pop.total_cmp(&a.pop));
        if far > 0.0 {
            for n in &nations {
                let (mut x, mut y, mut total) = (0.0, 0.0, 0.0);
                for c in self.world.cities_of(n.id) {
                    x += c.x as f32 + 0.5;
                    y += c.y as f32 + 0.5;
                    total += 1.0;
                }
                if total > 0.0 {
                    let (x, y) = (x / total, y / total);
                    let p = Vec3::new(x, self.relief.ground(x, y) + 0.5, y);
                    let Some((sx, sy, _)) = cam.project(p).filter(|_| cam.sees(p)) else { continue };
                    let color = n.color.map(|v| 255 - (255 - v) / 3);
                    list.push(Label { text: n.name.clone(), style: Style::Nation, x: sx, y: sy, color, alpha: far });
                }
            }
        }
        if far < 1.0 {
            let mut cities: Vec<_> = self.world.cities.iter().collect();
            cities.sort_by(|a, b| b.pop.total_cmp(&a.pop));
            for c in cities {
                // ป้ายอยู่หน้าเมืองฝั่งกล้อง
                let (s, k) = cam.yaw.sin_cos();
                let near = 1.5f32.min(150.0 / zoom);
                let (x, y) = (c.x as f32 + 0.5 + s * near, c.y as f32 + 0.5 + k * near);
                let p = Vec3::new(x, self.relief.ground(x, y), y);
                let Some((x, y, depth)) = cam.project(p).filter(|_| cam.sees(p)) else { continue };
                let fade = 1.0 - ((depth / cam.dist() - 2.4) / 1.6).clamp(0.0, 1.0);
                if fade <= 0.0 || x < -150.0 || y < -50.0 || x > cam.width + 150.0 || y > cam.height + 50.0 {
                    continue;
                }
                let capital = self.world.nations[c.nation as usize].capital == c.id;
                list.push(Label {
                    text: c.name.clone(),
                    style: if capital { Style::Capital } else { Style::City },
                    x,
                    y,
                    color: if capital { [255, 224, 130] } else { [255; 3] },
                    alpha: (1.0 - far) * fade,
                });
            }
        }
        if let Some(Pick::Person(id, k)) = self.pick
            && self.lifted().is_none()
            && let Some(c) = self.world.city(id)
            && let Some(s) = self.scene.stroll(&self.world, c, k, self.time)
            && let Some((x, y, _)) = cam.project(Vec3::new(s.x, self.relief.ground(s.x, s.y) + 0.2, s.y))
        {
            let text = folk::person(&self.world, c, k).name.to_string();
            // ชื่อคนที่เลือกต้องไม่ถูกชื่อเมืองเบียดหาย
            list.insert(
                0,
                Label { text, style: Style::City, x, y: y - 14.0 * ratio, color: [255, 224, 130], alpha: 1.0 },
            );
        }
        self.labels.draw(&self.gl, (cam.width, cam.height), ratio, &list);
    }
}
