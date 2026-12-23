//! เสียงทั้งหมดของเกม สังเคราะห์สดด้วย Web Audio ไม่มีไฟล์เสียง

#![allow(clippy::too_many_arguments)]

use crate::store;
use gw_world::Power;
use gw_world::rng::Rng;
use std::cell::RefCell;
use web_sys::{
    AudioBuffer, AudioContext, AudioNode, AudioParam, AudioScheduledSourceNode, BiquadFilterType, GainNode,
    OscillatorType,
};

/// เสียงที่ไม่ได้มาจากการใช้พลัง
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cue {
    Click,
    Tab,
    Select,
    Deny,
    Pick,
    /// อุกกาบาตถึงพื้น
    Impact,
    Age,
    Star,
    War,
    Roar,
}

use BiquadFilterType::{Bandpass, Highpass, Lowpass};
use OscillatorType::{Sawtooth as Saw, Sine, Square, Triangle as Tri};

struct Sound {
    ctx: AudioContext,
    master: GainNode,
    /// เสียงแห้งของปุ่ม และเสียงกว้างของพลังที่ผ่านห้องสะท้อน
    near: GainNode,
    far: GainNode,
    noise: AudioBuffer,
    rng: Rng,
    /// เวลาที่แต่ละเสียงเล่นได้อีกครั้ง
    ready: [f64; Power::COUNT + 10],
}

thread_local! {
    static SOUND: RefCell<Option<Sound>> = const { RefCell::new(None) };
}

pub fn volume() -> f32 {
    store::number("volume", 0.6).clamp(0.0, 1.0)
}
pub fn muted() -> bool {
    store::flag("mute", false)
}
pub fn set_volume(v: f32) {
    store::set_number("volume", v);
    set_muted(false);
}
pub fn set_muted(on: bool) {
    store::set_flag("mute", on);
    SOUND.with_borrow(|s| {
        if let Some(s) = s {
            let _ = s.master.gain().set_target_at_time(loudness(), s.ctx.current_time(), 0.03);
        }
    });
}
fn loudness() -> f32 {
    if muted() { 0.0 } else { volume().powi(2) * 1.6 }
}

/// เรียกเมื่อผู้เล่นคลิกหรือกดปุ่ม เบราว์เซอร์ยอมให้มีเสียงหลังจากนั้นเท่านั้น
pub fn wake() {
    SOUND.with_borrow_mut(|s| {
        if s.is_none() {
            *s = Sound::new();
        }
        // iPhone มีสถานะถูกขัดจังหวะเมื่อมีสายเข้าหรือสลับแอป ต้องปลุกเหมือนกัน
        if let Some(s) = s
            && s.ctx.state() != web_sys::AudioContextState::Running
        {
            let _ = s.ctx.resume();
        }
    });
}

pub fn power(p: Power) {
    let gap = if p.paints() { 0.32 } else { 0.12 };
    play(p as usize, gap, |s| s.cast(p));
}

pub fn cue(c: Cue) {
    let gap = match c {
        Cue::Age | Cue::War | Cue::Roar => 4.0,
        Cue::Deny => 0.25,
        _ => 0.03,
    };
    play(Power::COUNT + c as usize, gap, |s| s.cue(c));
}

fn play(slot: usize, gap: f64, f: impl FnOnce(&mut Sound)) {
    if muted() || volume() == 0.0 {
        return;
    }
    SOUND.with_borrow_mut(|s| {
        let Some(s) = s else { return };
        let now = s.ctx.current_time();
        if now >= s.ready[slot] {
            s.ready[slot] = now + gap;
            f(s);
        }
    });
}

fn link(a: &AudioNode, b: &AudioNode) {
    let _ = a.connect_with_audio_node(b);
}

/// เลื่อนค่าจาก `a` ไป `b` แบบเท่าสัดส่วน
fn slide(p: &AudioParam, a: f32, b: f32, t: f64, len: f64) {
    let _ = p.set_value_at_time(a, t);
    if a != b {
        let _ = p.exponential_ramp_to_value_at_time(b, t + len);
    }
}

impl Sound {
    fn new() -> Option<Sound> {
        let ctx = AudioContext::new().ok()?;
        let rate = ctx.sample_rate();
        let mut rng = Rng::new(12);
        let gain = |v: f32| {
            let g = ctx.create_gain().ok()?;
            g.gain().set_value(v);
            Some(g)
        };
        let (master, near, far, echo) = (gain(loudness())?, gain(1.0)?, gain(1.0)?, gain(0.5)?);
        // กันเสียงแตกเมื่อหลายเสียงดังพร้อมกัน
        let limit = ctx.create_dynamics_compressor().ok()?;
        limit.threshold().set_value(-14.0);
        limit.ratio().set_value(12.0);
        limit.attack().set_value(0.003);
        limit.release().set_value(0.2);
        link(&near, &limit);
        link(&far, &limit);
        link(&limit, &master);
        link(&master, &ctx.destination());

        let mut buffer = |channels: u32, seconds: f32, shape: &dyn Fn(f32) -> f32| {
            let n = (rate * seconds) as usize;
            let b = ctx.create_buffer(channels, n as u32, rate).ok()?;
            for c in 0..channels {
                let data: Vec<f32> = (0..n).map(|i| rng.between(-1.0, 1.0) * shape(i as f32 / n as f32)).collect();
                b.copy_to_channel(&data, c as i32).ok()?;
            }
            Some(b)
        };
        let noise = buffer(1, 2.0, &|_| 1.0)?;
        // ห้องสะท้อนกว้าง: เสียงซ่าที่ค่อยๆ จาง
        let hall = buffer(2, 2.4, &|f| (1.0 - f).powi(3))?;
        let room = ctx.create_convolver().ok()?;
        room.set_buffer(Some(&hall));
        link(&far, &room);
        link(&room, &echo);
        link(&echo, &limit);
        Some(Sound { ctx, master, near, far, noise, rng: Rng::new(5), ready: [0.0; Power::COUNT + 10] })
    }

    /// ซองเสียง: ดังขึ้นใน `rise` แล้วจางหมดที่ `len`
    fn envelope(&self, at: f64, rise: f64, len: f64, vol: f32, near: bool) -> Option<(GainNode, f64)> {
        let g = self.ctx.create_gain().ok()?;
        let t = self.ctx.current_time() + at;
        let p = g.gain();
        let _ = p.set_value_at_time(0.0001, t);
        let _ = p.linear_ramp_to_value_at_time(vol, t + rise);
        let _ = p.exponential_ramp_to_value_at_time(0.0001, t + len.max(rise + 0.02));
        link(&g, if near { &self.near } else { &self.far });
        Some((g, t))
    }

    /// เสียงโน้ต เลื่อนจากความถี่แรกไปความถี่หลัง
    fn tone(&self, kind: OscillatorType, hz: (f32, f32), at: f64, rise: f64, len: f64, vol: f32) {
        self.note(kind, hz, at, rise, len, vol, false);
    }
    fn note(&self, kind: OscillatorType, hz: (f32, f32), at: f64, rise: f64, len: f64, vol: f32, near: bool) {
        let Some((g, t)) = self.envelope(at, rise, len, vol, near) else { return };
        let Ok(o) = self.ctx.create_oscillator() else { return };
        o.set_type(kind);
        slide(&o.frequency(), hz.0, hz.1, t, len);
        // คลื่นเหลี่ยมบาดหู กรองให้นุ่มลง
        if matches!(kind, Saw | Square) {
            let Ok(soft) = self.ctx.create_biquad_filter() else { return };
            soft.set_type(Lowpass);
            soft.frequency().set_value((hz.0.max(hz.1) * 4.0).clamp(300.0, 3200.0));
            link(&o, &soft);
            link(&soft, &g);
        } else {
            link(&o, &g);
        }
        let _ = o.start_with_when(t);
        let _ = o.stop_with_when(t + len + 0.05);
    }

    /// เสียงซ่าผ่านตัวกรองที่เลื่อนความถี่
    fn hiss(&self, kind: BiquadFilterType, hz: (f32, f32), q: f32, at: f64, rise: f64, len: f64, vol: f32) {
        self.trembling(kind, hz, q, at, rise, len, vol, 0.0);
    }

    /// เสียงซ่าที่ดังสลับเบา `beat` ครั้งต่อวินาที
    fn trembling(
        &self,
        kind: BiquadFilterType,
        hz: (f32, f32),
        q: f32,
        at: f64,
        rise: f64,
        len: f64,
        vol: f32,
        beat: f32,
    ) {
        let Some((g, t)) = self.envelope(at, rise, len, vol, false) else { return };
        let (Ok(src), Ok(f)) = (self.ctx.create_buffer_source(), self.ctx.create_biquad_filter()) else { return };
        src.set_buffer(Some(&self.noise));
        src.set_loop(true);
        f.set_type(kind);
        f.q().set_value(q);
        slide(&f.frequency(), hz.0, hz.1, t, len);
        link(&src, &f);
        if beat > 0.0 {
            let (Ok(o), Ok(wave)) = (self.ctx.create_oscillator(), self.ctx.create_gain()) else { return };
            wave.gain().set_value(0.5);
            o.frequency().set_value(beat);
            let _ = o.connect_with_audio_param(&wave.gain());
            link(&f, &wave);
            link(&wave, &g);
            let _ = o.start_with_when(t);
            let _ = o.stop_with_when(t + len + 0.05);
        } else {
            link(&f, &g);
        }
        // เริ่มคนละจุดของเสียงซ่า เสียงซ้ำจึงไม่เหมือนกันเป๊ะ
        let _ = src.start_with_when_and_grain_offset(t, (t * 7.3) % 1.9);
        let _ = AudioScheduledSourceNode::stop_with_when(&src, t + len + 0.05);
    }

    // เครื่องดนตรีที่ใช้ซ้ำ

    fn bell(&self, hz: f32, at: f64, len: f64, vol: f32) {
        self.tone(Sine, (hz, hz), at, 0.006, len, vol);
        self.tone(Sine, (hz * 2.76, hz * 2.76), at, 0.004, len * 0.45, vol * 0.3);
        self.tone(Sine, (hz * 5.4, hz * 5.4), at, 0.003, len * 0.2, vol * 0.12);
    }
    fn drum(&self, at: f64, vol: f32) {
        self.tone(Sine, (150.0, 48.0), at, 0.004, 0.34, vol);
        self.hiss(Lowpass, (900.0, 200.0), 0.7, at, 0.003, 0.1, vol * 0.5);
    }
    fn boom(&self, at: f64, vol: f32) {
        self.tone(Sine, (92.0, 28.0), at, 0.01, 1.7, vol);
        self.hiss(Lowpass, (1400.0, 60.0), 0.7, at, 0.006, 2.0, vol);
    }
    fn rumble(&self, at: f64, len: f64, vol: f32) {
        self.hiss(Lowpass, (130.0, 60.0), 1.0, at, len * 0.2, len, vol * 2.2);
        self.tone(Tri, (44.0, 33.0), at, len * 0.2, len, vol);
    }
    /// คณะเสียงร้องประสาน
    fn choir(&self, notes: &[f32], at: f64, rise: f64, len: f64, vol: f32) {
        for hz in notes {
            for detune in [0.994, 1.006] {
                self.tone(Saw, (hz * detune, hz * detune), at, rise, len, vol * 0.4);
            }
            self.tone(Sine, (*hz, *hz), at, rise, len, vol * 0.6);
        }
    }
    fn horn(&self, hz: (f32, f32), at: f64, len: f64, vol: f32) {
        self.tone(Saw, hz, at, 0.06, len, vol);
        self.tone(Tri, hz, at, 0.05, len, vol);
    }
    fn tune(&self, kind: OscillatorType, notes: &[f32], step: f64, len: f64, vol: f32) {
        for (k, hz) in notes.iter().enumerate() {
            self.tone(kind, (*hz, *hz), k as f64 * step, 0.012, len, vol);
        }
    }
    fn chimes(&self, notes: &[f32], step: f64, len: f64, vol: f32) {
        for (k, hz) in notes.iter().enumerate() {
            self.bell(*hz, k as f64 * step, len, vol);
        }
    }
    /// เสียงแตกเปรี๊ยะของไฟ
    fn crackle(&mut self, n: usize, len: f32, vol: f32) {
        for _ in 0..n {
            let (at, hz) = (self.rng.between(0.0, len) as f64, self.rng.between(1400.0, 5200.0));
            let loud = vol * self.rng.between(0.5, 1.2);
            self.hiss(Bandpass, (hz, hz), 3.0, at, 0.002, 0.035, loud);
        }
    }
    /// หยดน้ำหรือฟองอากาศ
    fn drops(&mut self, n: usize, len: f32, low: f32, vol: f32) {
        for _ in 0..n {
            let (at, hz) = (self.rng.between(0.0, len) as f64, low * self.rng.between(1.0, 2.4));
            self.tone(Sine, (hz, hz * 1.7), at, 0.004, 0.09, vol);
        }
    }
    fn roar(&self, at: f64, vol: f32) {
        for k in [1.0, 1.03, 0.51] {
            self.tone(Saw, (170.0 * k, 62.0 * k), at, 0.12, 1.5, vol * 0.6);
        }
        self.trembling(Bandpass, (900.0, 260.0), 0.8, at, 0.1, 1.6, vol * 1.6, 27.0);
    }

    #[rustfmt::skip]
    fn cast(&mut self, p: Power) {
        use Power::*;
        match p {
            // ฟ้าฝน
            Rain => {
                self.hiss(Highpass, (2600.0, 3400.0), 0.4, 0.0, 0.5, 3.0, 0.16);
                self.hiss(Bandpass, (700.0, 500.0), 0.5, 0.0, 0.6, 2.8, 0.12);
                self.drops(16, 2.2, 900.0, 0.05);
            }
            Lightning => {
                self.hiss(Highpass, (5200.0, 900.0), 0.5, 0.0, 0.002, 0.3, 0.7);
                self.tone(Square, (880.0, 60.0), 0.0, 0.002, 0.2, 0.25);
                self.hiss(Lowpass, (700.0, 60.0), 0.8, 0.05, 0.03, 2.4, 0.9);
            }
            Drought => {
                self.hiss(Bandpass, (1100.0, 260.0), 1.6, 0.0, 0.7, 2.8, 0.4);
                self.tone(Sine, (1960.0, 1470.0), 0.0, 0.9, 2.6, 0.04);
                self.tone(Sine, (1975.0, 1460.0), 0.0, 0.9, 2.6, 0.04);
                self.tone(Tri, (147.0, 110.0), 0.2, 0.5, 2.2, 0.16);
            }
            Storm => {
                self.hiss(Bandpass, (240.0, 1300.0), 2.4, 0.0, 0.9, 1.9, 0.7);
                self.hiss(Bandpass, (1200.0, 220.0), 2.4, 1.1, 0.7, 2.2, 0.7);
                self.trembling(Lowpass, (300.0, 120.0), 0.8, 0.0, 0.4, 3.2, 0.6, 7.0);
            }
            Tsunami => {
                self.hiss(Lowpass, (140.0, 1600.0), 0.6, 0.0, 1.1, 1.6, 0.6);
                self.hiss(Lowpass, (3200.0, 220.0), 0.5, 1.1, 0.06, 2.6, 0.65);
                self.tone(Sine, (70.0, 34.0), 1.05, 0.03, 1.6, 0.6);
            }
            Chill => {
                self.hiss(Highpass, (5200.0, 6800.0), 0.6, 0.0, 0.4, 1.4, 0.05);
                self.chimes(&[2093.0, 2489.0, 1865.0, 3136.0], 0.09, 1.1, 0.07);
            }
            Warmth => {
                for hz in [220.0, 277.2, 329.6] {
                    self.tone(Tri, (hz * 0.94, hz), 0.0, 0.35, 1.5, 0.14);
                }
                self.crackle(7, 0.9, 0.12);
            }
            Eclipse => {
                self.choir(&[55.0, 82.4, 110.0, 116.5], 0.0, 1.4, 5.2, 0.2);
                self.bell(98.0, 0.0, 4.5, 0.4);
                self.hiss(Bandpass, (500.0, 140.0), 1.2, 0.3, 1.5, 4.6, 0.25);
            }
            // แผ่นดิน
            Raise => {
                self.hiss(Lowpass, (110.0, 480.0), 1.0, 0.0, 0.1, 0.6, 0.8);
                self.tone(Tri, (55.0, 120.0), 0.0, 0.05, 0.5, 0.35);
            }
            Lower => {
                self.hiss(Lowpass, (480.0, 90.0), 1.0, 0.0, 0.05, 0.6, 0.8);
                self.tone(Tri, (120.0, 46.0), 0.0, 0.03, 0.5, 0.35);
                self.drops(3, 0.4, 340.0, 0.09);
            }
            Level => {
                self.hiss(Bandpass, (420.0, 380.0), 0.9, 0.0, 0.08, 0.6, 0.5);
                self.drum(0.0, 0.3);
                self.drum(0.2, 0.22);
            }
            Forest => {
                self.trembling(Highpass, (2200.0, 3600.0), 0.5, 0.0, 0.1, 0.7, 0.14, 13.0);
                let k = self.rng.range(0, 3) as usize;
                self.tune(Tri, &[[392.0, 494.0], [440.0, 587.3], [494.0, 659.3]][k], 0.1, 0.5, 0.15);
            }
            River => {
                self.trembling(Bandpass, (500.0, 1500.0), 1.2, 0.0, 0.3, 2.4, 0.5, 5.0);
                self.drops(22, 1.9, 420.0, 0.08);
            }
            Ore => {
                self.hiss(Lowpass, (400.0, 120.0), 0.9, 0.0, 0.02, 0.5, 0.5);
                for (k, hz) in [1318.0, 1760.0, 2349.0].into_iter().enumerate() {
                    self.bell(hz, 0.12 + k as f64 * 0.13, 0.9, 0.13);
                }
            }
            Quake => {
                self.rumble(0.0, 2.8, 0.55);
                self.trembling(Lowpass, (340.0, 90.0), 0.9, 0.0, 0.1, 2.3, 0.9, 11.0);
                for at in [0.05, 0.42, 0.95, 1.5] {
                    self.drum(at, 0.4);
                }
            }
            Volcano => {
                self.boom(0.0, 0.8);
                self.rumble(0.3, 3.8, 0.5);
                self.hiss(Bandpass, (900.0, 300.0), 0.7, 0.1, 0.2, 3.0, 0.4);
                self.crackle(20, 3.0, 0.2);
            }
            // ผู้คน
            Bless => {
                self.chimes(&[523.3, 659.3, 784.0, 1046.5], 0.08, 1.8, 0.16);
                self.choir(&[261.6, 329.6, 392.0], 0.0, 0.4, 1.9, 0.09);
            }
            Manna => self.chimes(&[1568.0, 1318.5, 1174.7, 1046.5, 880.0, 784.0], 0.1, 0.9, 0.11),
            Elixir => {
                self.drops(14, 0.9, 500.0, 0.1);
                self.chimes(&[880.0, 1318.5], 0.55, 1.6, 0.14);
            }
            Ward => {
                for hz in [146.8, 220.0, 293.7, 440.0] {
                    self.tone(Saw, (hz * 0.97, hz), 0.0, 0.25, 1.5, 0.12);
                }
                self.bell(880.0, 0.32, 2.2, 0.2);
                self.hiss(Bandpass, (400.0, 3600.0), 2.0, 0.0, 0.3, 0.5, 0.2);
            }
            Tribe => {
                for at in [0.0, 0.26, 0.39, 0.65] {
                    self.drum(at, 0.45);
                }
                self.tone(Tri, (440.0, 587.3), 0.8, 0.08, 0.9, 0.2);
                self.bell(1174.7, 0.95, 1.2, 0.1);
            }
            Guide => {
                self.tone(Tri, (330.0, 330.0), 0.0, 0.05, 0.45, 0.24);
                self.tone(Tri, (494.0, 494.0), 0.32, 0.05, 1.2, 0.24);
                self.bell(1976.0, 0.36, 1.2, 0.07);
            }
            Prophet => {
                self.choir(&[196.0, 246.9, 293.7], 0.0, 0.5, 1.4, 0.13);
                self.choir(&[220.0, 293.7, 370.0], 0.9, 0.4, 1.9, 0.13);
            }
            Appear => {
                self.choir(&[130.8, 196.0, 261.6, 329.6, 392.0], 0.0, 1.0, 3.4, 0.14);
                self.chimes(&[1046.5, 1318.5, 1568.0, 2093.0, 2637.0], 0.16, 1.8, 0.07);
                self.bell(130.8, 0.0, 3.4, 0.3);
            }
            // อาณาจักร
            Inspire => self.tune(Sine, &[659.3, 784.0, 987.8, 1174.7, 1568.0], 0.065, 0.7, 0.18),
            Sage => {
                for (k, hz) in [392.0, 392.0, 523.3, 659.3].into_iter().enumerate() {
                    let at = [0.0, 0.17, 0.34, 0.58][k];
                    self.horn((hz, hz), at, if k == 3 { 1.1 } else { 0.3 }, 0.15);
                }
            }
            Soothe => {
                for (k, hz) in [659.3, 587.3, 493.9, 392.0].into_iter().enumerate() {
                    self.tone(Sine, (hz, hz), k as f64 * 0.24, 0.12, 1.1, 0.18);
                    self.tone(Sine, (hz / 2.0, hz / 2.0), k as f64 * 0.24, 0.16, 1.1, 0.1);
                }
            }
            Embolden => {
                for at in [0.0, 0.2, 0.4, 0.8] {
                    self.drum(at, 0.6);
                }
                self.horn((146.8, 146.8), 0.4, 0.5, 0.2);
                self.horn((220.0, 220.0), 0.8, 1.0, 0.2);
            }
            Friendship => {
                for (k, (a, b)) in [(523.3, 659.3), (587.3, 698.5), (659.3, 784.0)].into_iter().enumerate() {
                    let at = k as f64 * 0.17;
                    self.tone(Tri, (a, a), at, 0.02, 0.8, 0.15);
                    self.tone(Sine, (b, b), at + 0.04, 0.02, 0.8, 0.15);
                }
            }
            Peace => {
                self.bell(392.0, 0.0, 3.0, 0.32);
                self.bell(587.3, 0.5, 2.8, 0.2);
            }
            Provoke => {
                for hz in [233.1, 246.9, 349.2] {
                    self.tone(Saw, (hz, hz * 0.96), 0.0, 0.01, 0.9, 0.2);
                }
                self.drum(0.0, 0.7);
                self.hiss(Bandpass, (2600.0, 1400.0), 3.0, 0.25, 0.2, 0.8, 0.14);
            }
            Revolt => {
                self.trembling(Bandpass, (520.0, 900.0), 1.3, 0.0, 0.4, 2.0, 0.6, 6.0);
                for at in [0.0, 0.34, 0.62, 0.84, 1.0, 1.13, 1.24] {
                    self.drum(at, 0.4);
                }
                self.horn((174.6, 233.1), 0.9, 0.9, 0.14);
            }
            // พิโรธ
            Plague => {
                for (k, hz) in [220.0, 207.7, 164.8, 155.6].into_iter().enumerate() {
                    self.tone(Tri, (hz, hz * 0.96), k as f64 * 0.22, 0.05, 0.9, 0.2);
                }
                self.hiss(Bandpass, (500.0, 180.0), 2.5, 0.0, 0.4, 1.9, 0.4);
                self.drops(8, 1.3, 130.0, 0.14);
            }
            Locusts => {
                for hz in [148.0, 163.0, 211.0, 224.0] {
                    self.tone(Saw, (hz, hz * 1.16), 0.0, 0.8, 3.1, 0.1);
                }
                self.trembling(Bandpass, (2600.0, 3800.0), 1.8, 0.0, 0.8, 3.1, 0.4, 41.0);
            }
            Fire => {
                self.hiss(Bandpass, (260.0, 1100.0), 0.7, 0.0, 0.16, 1.1, 0.7);
                self.trembling(Lowpass, (700.0, 400.0), 0.7, 0.2, 0.4, 2.4, 0.4, 9.0);
                self.crackle(26, 2.2, 0.26);
            }
            Curse => {
                self.tone(Saw, (311.1, 220.0), 0.0, 0.2, 1.7, 0.16);
                self.tone(Tri, (155.6, 110.0), 0.0, 0.2, 1.9, 0.26);
                self.trembling(Bandpass, (3200.0, 1200.0), 4.0, 0.2, 0.5, 1.7, 0.35, 8.0);
            }
            Darkness => {
                for (k, hz) in [220.0, 174.6, 146.8, 103.8, 73.4].into_iter().enumerate() {
                    self.tone(Saw, (hz, hz * 0.94), k as f64 * 0.26, 0.15, 1.5, 0.2);
                }
                self.hiss(Lowpass, (1800.0, 70.0), 0.7, 0.0, 0.3, 2.4, 0.4);
            }
            Dragon => {
                self.roar(0.0, 0.5);
                self.hiss(Lowpass, (1200.0, 200.0), 0.6, 0.9, 0.2, 1.6, 0.6);
                self.boom(0.0, 0.3);
            }
            Meteor => {
                self.tone(Sine, (1700.0, 190.0), 0.0, 0.5, 1.16, 0.16);
                self.hiss(Bandpass, (3000.0, 380.0), 1.4, 0.0, 1.0, 1.2, 0.6);
            }
            Judgement => {
                for (at, hz) in [(0.0, 146.8), (0.0, 220.0), (0.7, 174.6), (0.7, 261.6), (1.4, 196.0), (1.4, 293.7)] {
                    self.horn((hz, hz), at, if at > 1.0 { 2.4 } else { 0.8 }, 0.2);
                }
                self.boom(0.0, 0.5);
                self.boom(1.4, 0.7);
                self.choir(&[98.0, 146.8, 196.0, 233.1], 1.4, 0.5, 3.4, 0.15);
            }
        }
    }

    #[rustfmt::skip]
    fn cue(&mut self, c: Cue) {
        match c {
            Cue::Click => self.note(Tri, (620.0, 460.0), 0.0, 0.003, 0.07, 0.14, true),
            Cue::Tab => {
                self.note(Tri, (440.0, 440.0), 0.0, 0.003, 0.06, 0.13, true);
                self.note(Tri, (587.3, 587.3), 0.05, 0.003, 0.09, 0.13, true);
            }
            Cue::Select => {
                self.note(Sine, (784.0, 784.0), 0.0, 0.004, 0.12, 0.16, true);
                self.note(Sine, (1174.7, 1174.7), 0.045, 0.004, 0.16, 0.12, true);
            }
            Cue::Deny => {
                self.note(Square, (196.0, 185.0), 0.0, 0.005, 0.12, 0.13, true);
                self.note(Square, (147.0, 139.0), 0.11, 0.005, 0.18, 0.13, true);
            }
            Cue::Pick => self.note(Sine, (520.0, 700.0), 0.0, 0.005, 0.11, 0.12, true),
            Cue::Impact => {
                self.boom(0.0, 1.0);
                self.rumble(0.1, 2.6, 0.5);
                self.hiss(Highpass, (2400.0, 700.0), 0.5, 0.0, 0.002, 0.5, 0.5);
                self.crackle(14, 1.8, 0.2);
            }
            Cue::Age => {
                for (k, hz) in [392.0, 523.3, 659.3, 784.0].into_iter().enumerate() {
                    self.horn((hz, hz), k as f64 * 0.15, if k == 3 { 1.3 } else { 0.4 }, 0.08);
                }
            }
            Cue::Star => {
                self.rumble(0.0, 5.0, 0.4);
                self.hiss(Bandpass, (300.0, 2200.0), 0.8, 0.5, 1.5, 5.0, 0.35);
                for (k, hz) in [523.3, 784.0, 1046.5, 1318.5, 1568.0].into_iter().enumerate() {
                    self.bell(hz, 1.0 + k as f64 * 0.22, 2.4, 0.13);
                }
            }
            Cue::War => {
                for at in [0.0, 0.24, 0.48] {
                    self.drum(at, 0.22);
                }
                self.horn((164.8, 220.0), 0.45, 0.9, 0.07);
            }
            Cue::Roar => self.roar(0.0, 0.22),
        }
    }
}
