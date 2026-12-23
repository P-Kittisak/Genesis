//! ตัวเกม: เวลา การวาด และคำสั่งจากผู้เล่น

use crate::fx::{Fx, METEOR_FALL};
use crate::gl::{self, Batch, Gl, Quad};
use crate::labels::{Label, Labels, Style};
use crate::scene::Scene;
use crate::sound::{self, Cue};
use crate::store;
use crate::terrain::Terrain;
use glow::HasContext;
use gw_view::{Camera, Pace};
use gw_world::map::{H, W};
use gw_world::{CastError, City, EventKind, Power, World};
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
    /// การ์ดจอถูกยึดคืน หยุดทุกอย่างจนกว่าจะได้กลับมา
    lost: bool,
    canvas: HtmlCanvasElement,
    gl: Gl,
    terrain: Terrain,
    program: glow::Program,
    uniforms: [Option<glow::UniformLocation>; 4],
    atlas: glow::Texture,
    scene: Scene,
    fx: Fx,
    labels: Labels,
    nature: Batch,
    towns: Batch,
    shadows: Batch,
    movers: Batch,
    over: Batch,
    bright: Batch,
    scratch: [Vec<Quad>; 3],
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
        let program = gl::program(&gl, gl::SPRITE_VERTEX, gl::SPRITE_FRAGMENT)?;
        let scene = Scene::new();
        let atlas = gl::texture(&gl)?;
        let uniforms = unsafe {
            let size = scene.art.size as i32;
            let data = glow::PixelUnpackData::Slice(Some(&scene.art.pixels));
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGBA8 as i32,
                size,
                size,
                0,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                data,
            );
            ["u_cam", "u_time", "u_mode", "u_grow"].map(|n| gl.get_uniform_location(program, n))
        };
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
            lost: false,
            terrain: Terrain::new(&gl)?,
            program,
            uniforms,
            atlas,
            scene,
            fx: Fx::new(),
            labels: Labels::new(&gl)?,
            nature: batch()?,
            towns: batch()?,
            shadows: batch()?,
            movers: batch()?,
            over: batch()?,
            bright: batch()?,
            scratch: Default::default(),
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
        self.falling.clear();
        self.fx.clear();
        self.terrain.forget();
        self.scene.forget();
        self.labels.forget();
        self.seen_event = self.world.tally.iter().sum();
        self.burnt = self.world.beasts.iter().map(|b| b.last).collect();
        let home = self.world.cities.iter().max_by(|a, b| a.pop.total_cmp(&b.pop)).map(|c| (c.x, c.y));
        if let Some((x, y)) = home {
            self.cam.look_at(x as f32 + 0.5, y as f32 + 0.5, 30.0 * self.ratio());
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
        pixel_ratio() * self.pace.quality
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
        if self.lost {
            return;
        }
        let real = ((t - self.last) / 1000.0).max(0.0) as f32;
        self.last = t;
        // กลับมาจากแท็บอื่น ไม่ต้องชดเชยเวลาที่หายไป
        let dt = real.min(0.1);
        self.time += dt;
        if real < 0.5 && real > 0.0 {
            self.fps += (1.0 / real - self.fps) * 0.05;
            self.pace.frame(real);
        }
        self.resize();
        self.advance(dt);
        self.glide(dt);
        self.fx.update(dt, &self.scene.art);
        self.fx.ambient(&self.world, &self.cam, if self.speed == 0 { 0.0 } else { dt }, &self.scene.art);
        self.draw(dt);
        if self.slot.is_some() && self.speed > 0 {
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
        if w != self.cam.width || h != self.cam.height {
            self.canvas.set_width(w as u32);
            self.canvas.set_height(h as u32);
            self.cam.resize(w, h);
        }
    }

    fn advance(&mut self, dt: f32) {
        for k in (0..self.falling.len()).rev() {
            self.falling[k].left -= dt;
            if self.falling[k].left <= 0.0 {
                let f = self.falling.remove(k);
                self.fx.impact(&self.scene.art, f.x, f.y);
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
        self.owed += dt * SPEEDS[self.speed];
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
                            sound::cue(Cue::Star);
                        }
                    }
                    EventKind::Age if playing && weight == 3 => sound::cue(Cue::Age),
                    // เดินเวลาเร็วแล้วสงครามเกิดถี่ จะกลายเป็นเสียงรบกวน
                    EventKind::War if playing && self.speed <= 2 && self.in_view(x, y) => sound::cue(Cue::War),
                    _ => {}
                }
            }
            self.seen_event = total;
        }
        let burnt: Vec<_> = self.world.beasts.iter().map(|b| b.last).collect();
        if burnt != self.burnt {
            let loud = self.world.beasts.iter().any(|b| !self.burnt.contains(&b.last) && self.in_view(b.x, b.y));
            if loud && self.slot.is_some() && self.speed <= 3 {
                sound::cue(Cue::Roar);
            }
            self.burnt = burnt;
        }
    }

    fn glide(&mut self, dt: f32) {
        if self.slot.is_none() {
            // เมนู: กล้องลอยช้าๆ เหนือโลก
            let a = self.time * 0.05;
            self.cam.pan(-a.cos() * dt * 14.0 * self.ratio(), -(a * 1.7).sin() * dt * 9.0 * self.ratio());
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
        let zoom = self.cam.zoom.max(26.0 * self.ratio());
        self.glide = Some((x, y, zoom));
    }

    pub fn pan(&mut self, dx: f32, dy: f32) {
        self.glide = None;
        let r = self.ratio();
        self.cam.pan(dx * r, dy * r);
    }

    pub fn zoom(&mut self, at: Option<(f32, f32)>, factor: f32) {
        self.glide = None;
        let r = self.ratio();
        let (x, y) = at.map_or((self.cam.width / 2.0, self.cam.height / 2.0), |p| (p.0 * r, p.1 * r));
        self.cam.zoom_at(x, y, factor);
    }

    pub fn hover(&mut self, at: Option<(f32, f32)>) {
        self.pointer = at;
    }

    fn in_view(&self, x: f32, y: f32) -> bool {
        let (sx, sy) = self.cam.to_screen(x, y);
        (0.0..self.cam.width).contains(&sx) && (0.0..self.cam.height).contains(&sy)
    }

    /// เลือกพลังลำดับที่ `k` ของหมวดที่เปิดอยู่ เลือกซ้ำคือเลิกใช้
    pub fn choose(&mut self, k: usize) {
        let p = Power::GROUPS[self.group].1[k];
        self.power = if self.power == Some(p) { None } else { Some(p) };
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

    fn world_at(&self, x: f32, y: f32) -> (f32, f32) {
        let r = self.ratio();
        self.cam.to_world(x * r, y * r)
    }

    /// คลิกที่จุดบนจอ: ใช้พลังที่เลือกไว้ หรือเลือกเมือง
    pub fn click(&mut self, sx: f32, sy: f32) {
        let (x, y) = self.world_at(sx, sy);
        let Some(power) = self.power else {
            self.pick = self.find(x, y);
            if self.pick.is_some() {
                sound::cue(Cue::Pick);
            }
            return;
        };
        if self.world.devotion < power.cost() {
            self.notice = Some(format!("ศรัทธาไม่พอ {}ใช้ {:.0}", power.name(), power.cost()));
            sound::cue(Cue::Deny);
            return;
        }
        if power == Power::Meteor {
            if (0.0..W as f32).contains(&x) && (0.0..H as f32).contains(&y) && self.falling.is_empty() {
                self.fx.cast(power, x, y);
                sound::power(power);
                self.falling.push(Falling { x, y, left: METEOR_FALL });
            }
            return;
        }
        let before = Before::look(&self.world, power, x, y);
        if self.strike(power, x, y) {
            sound::power(power);
            self.show(power, before, x, y);
        }
    }

    /// แสดงผลของพลังตรงจุดที่มีผลจริง ไม่ใช่แค่ใต้เมาส์
    fn show(&mut self, power: Power, before: Before, x: f32, y: f32) {
        use Power::*;
        let w = &self.world;
        let art = &self.scene.art;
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

    fn find(&self, x: f32, y: f32) -> Option<Pick> {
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
        // บ้านเมืองเปลี่ยนช้า สร้างรายการใหม่ไม่กี่ครั้งต่อวินาทีก็พอ
        self.town_clock -= dt;
        if self.town_clock <= 0.0 {
            self.town_clock = 0.4;
            self.terrain.sync(&self.gl, &self.world);
            let [a, b, _] = &mut self.scratch;
            self.scene.towns(&self.world, a, b);
            self.towns.upload(&self.gl, a);
            self.shadows.upload(&self.gl, b);
            self.scene.nature(&self.world, a);
            self.nature.upload(&self.gl, a);
        }
        let [movers, over, bright] = &mut self.scratch;
        movers.clear();
        over.clear();
        bright.clear();
        let part = self.owed.clamp(0.0, 1.0);
        self.scene.people(&self.world, &self.cam, self.time, part, movers, over);
        self.fx.draw(&self.scene.art, &self.cam, over, bright);
        self.movers.upload(&self.gl, movers);
        self.over.upload(&self.gl, over);
        self.bright.upload(&self.gl, bright);

        let mut cam = self.cam;
        if self.fx.shake > 0.0 {
            let a = self.fx.shake.powi(2) * 0.35;
            cam.x += (self.time * 71.0).sin() * a;
            cam.y += (self.time * 57.0).cos() * a;
        }
        let brush = match (self.power, self.pointer) {
            (Some(p), Some((sx, sy))) if !p.worldwide() => {
                let (x, y) = self.world_at(sx, sy);
                [x, y, p.radius(), if self.world.devotion >= p.cost() { 1.0 } else { 2.0 }]
            }
            _ => match self.pick {
                Some(Pick::City(id)) => {
                    self.world.city(id).map_or([0.0; 4], |c| [c.x as f32 + 0.5, c.y as f32 + 0.5, 3.0, 1.0])
                }
                _ => [0.0; 4],
            },
        };
        let gl = &self.gl;
        let zoom = cam.zoom / self.ratio();
        unsafe {
            gl.viewport(0, 0, cam.width as i32, cam.height as i32);
            gl.disable(glow::BLEND);
            gl.disable(glow::DEPTH_TEST);
            gl.depth_mask(true);
            gl.clear(glow::DEPTH_BUFFER_BIT);
            self.terrain.draw(gl, &cam, self.time, brush, self.borders);

            gl.use_program(Some(self.program));
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.atlas));
            let [u_cam, u_time, u_mode, u_grow] = &self.uniforms;
            gl.uniform_4_f32(u_cam.as_ref(), cam.x, cam.y, 2.0 * cam.zoom / cam.width, -2.0 * cam.zoom / cam.height);
            gl.uniform_1_f32(u_time.as_ref(), self.time);
            let grow = (13.0 / zoom).clamp(1.0, 1.9);
            let mode = |m: i32, g: f32| {
                gl.uniform_1_i32(u_mode.as_ref(), m);
                gl.uniform_1_f32(u_grow.as_ref(), g);
            };
            gl.enable(glow::BLEND);
            gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
            mode(1, grow);
            self.shadows.draw(gl);

            gl.disable(glow::BLEND);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LEQUAL);
            mode(0, grow);
            self.towns.draw(gl);
            mode(0, 1.0);
            self.nature.draw(gl);
            self.movers.draw(gl);

            gl.disable(glow::DEPTH_TEST);
            gl.enable(glow::BLEND);
            mode(1, 1.0);
            self.over.draw(gl);
            gl.blend_func(glow::SRC_ALPHA, glow::ONE);
            self.bright.draw(gl);
            gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
        }
        self.drawn = self.nature.len + self.towns.len + self.movers.len + self.over.len + self.bright.len;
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
                    let (sx, sy) = cam.to_screen(x / total, y / total);
                    let color = n.color.map(|v| 255 - (255 - v) / 3);
                    list.push(Label { text: n.name.clone(), style: Style::Nation, x: sx, y: sy, color, alpha: far });
                }
            }
        }
        if far < 1.0 {
            let mut cities: Vec<_> = self.world.cities.iter().collect();
            cities.sort_by(|a, b| b.pop.total_cmp(&a.pop));
            for c in cities {
                let (x, y) = cam.to_screen(c.x as f32 + 0.5, c.y as f32 + 0.5);
                if x < -150.0 || y < -50.0 || x > cam.width + 150.0 || y > cam.height + 50.0 {
                    continue;
                }
                let capital = self.world.nations[c.nation as usize].capital == c.id;
                list.push(Label {
                    text: c.name.clone(),
                    style: if capital { Style::Capital } else { Style::City },
                    x,
                    y: y + 1.6 * cam.zoom,
                    color: if capital { [255, 224, 130] } else { [255; 3] },
                    alpha: 1.0 - far,
                });
            }
        }
        self.labels.draw(&self.gl, (cam.width, cam.height), ratio, &list);
    }
}
