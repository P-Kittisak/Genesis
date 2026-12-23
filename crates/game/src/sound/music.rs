//! ดนตรีที่แต่งสดทีละท่อน แต่ละยุคมีบันไดเสียง จังหวะ และเครื่องดนตรีของตัวเอง
//! กับเสียงบรรยากาศของสิ่งที่กล้องมองอยู่

use super::{Sound, link, slide};
use gw_world::rng::Rng;
use web_sys::{AudioNode, GainNode, OscillatorType};

use OscillatorType::{Sawtooth as Saw, Sine, Square, Triangle as Tri};
use web_sys::BiquadFilterType::{Bandpass, Highpass, Lowpass};

/// สิ่งที่ดนตรีต้องรู้ในแต่ละเฟรม
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Mood {
    pub theme: usize,
    pub war: bool,
    pub winter: bool,
    /// มีสัตว์ร้ายหรือมังกรบนจอ
    pub danger: bool,
    pub place: Place,
}

/// สิ่งที่อยู่ใต้กล้อง ค่า 0..1
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Place {
    pub sea: f32,
    pub trees: f32,
    /// ยุคของเมืองที่ใกล้กลางจอ ถ้าซูมใกล้พอ
    pub town: Option<u8>,
    pub lava: bool,
    /// ซูมไกลจนได้ยินแต่ลม
    pub high: f32,
}

pub const MENU: usize = 8;
pub const ENDING: usize = 9;

#[derive(Clone, Copy, PartialEq)]
enum Voice {
    Flute,
    Pluck,
    Harp,
    Horn,
    Reed,
    Clavier,
    Piano,
    Synth,
    Pad,
    Bell,
    Bass,
}

#[derive(Clone, Copy, PartialEq)]
enum Beat {
    None,
    /// กลองหนังช้าๆ
    Tribal,
    Shaker,
    Frame,
    March,
    Tick,
    Electro,
}

struct Theme {
    /// จำนวนเขบ็ตหนึ่งชั้นต่อห้อง และต่อวินาที
    bar: usize,
    rate: f64,
    root: f32,
    scale: &'static [i32],
    /// ขั้นคอร์ดของแต่ละห้อง
    chords: [i32; 8],
    lead: Voice,
    comp: Voice,
    /// ลำดับโน้ตในคอร์ดที่แนวประสานเล่น -1 คือเว้น
    figure: &'static [i32],
    beat: Beat,
    /// ความถี่ของโน้ตทำนอง 0..1
    busy: f32,
}

const MINOR5: &[i32] = &[0, 3, 5, 7, 10];
const MAJOR5: &[i32] = &[0, 2, 4, 7, 9];
const DORIAN: &[i32] = &[0, 2, 3, 5, 7, 9, 10];
const AEOLIAN: &[i32] = &[0, 2, 3, 5, 7, 8, 10];
const MIXO: &[i32] = &[0, 2, 4, 5, 7, 9, 10];
const MAJOR: &[i32] = &[0, 2, 4, 5, 7, 9, 11];
const LYDIAN: &[i32] = &[0, 2, 4, 6, 7, 9, 11];

#[rustfmt::skip]
static THEMES: [Theme; 10] = [
    // หิน: กลองห่างๆ กับขลุ่ยกระดูก
    Theme { bar: 8, rate: 2.6, root: 146.8, scale: MINOR5, chords: [0, 0, 3, 0, 0, 0, 2, 0], lead: Voice::Flute, comp: Voice::Pluck, figure: &[0, -1, -1, -1, 2, -1, -1, -1], beat: Beat::Tribal, busy: 0.36 },
    // เกษตรกรรม: เครื่องดีดในทุ่ง
    Theme { bar: 8, rate: 3.6, root: 196.0, scale: MAJOR5, chords: [0, 0, 3, 3, 0, 1, 3, 0], lead: Voice::Flute, comp: Voice::Pluck, figure: &[0, -1, 2, 1, -1, 2, 1, -1], beat: Beat::Shaker, busy: 0.46 },
    // สำริด: พิณในวิหาร
    Theme { bar: 6, rate: 3.4, root: 164.8, scale: DORIAN, chords: [0, 0, 3, 0, 6, 3, 4, 0], lead: Voice::Reed, comp: Voice::Harp, figure: &[0, 2, 4, 2, 4, 2], beat: Beat::Frame, busy: 0.44 },
    // เหล็ก: แตรกับทัพเรือ
    Theme { bar: 8, rate: 3.8, root: 146.8, scale: AEOLIAN, chords: [0, 5, 3, 4, 0, 5, 6, 0], lead: Voice::Horn, comp: Voice::Harp, figure: &[0, -1, 4, -1, 2, -1, 4, 2], beat: Beat::Frame, busy: 0.42 },
    // กลาง: ลูตกับขลุ่ยในลานปราสาท
    Theme { bar: 6, rate: 4.2, root: 174.6, scale: DORIAN, chords: [0, 6, 0, 4, 2, 6, 4, 0], lead: Voice::Flute, comp: Voice::Pluck, figure: &[0, 2, 4, 7, 4, 2], beat: Beat::Shaker, busy: 0.52 },
    // ฟื้นฟูวิทยาการ: ฮาร์ปซิคอร์ด
    Theme { bar: 8, rate: 4.6, root: 196.0, scale: MAJOR, chords: [0, 4, 5, 2, 3, 0, 3, 4], lead: Voice::Clavier, comp: Voice::Clavier, figure: &[0, 4, 2, 4, 7, 4, 2, 4], beat: Beat::None, busy: 0.58 },
    // อุตสาหกรรม: วอลทซ์เปียโน
    Theme { bar: 6, rate: 4.4, root: 174.6, scale: MAJOR, chords: [0, 5, 3, 4, 0, 2, 3, 4], lead: Voice::Piano, comp: Voice::Piano, figure: &[-1, -1, 2, 4, 2, 4], beat: Beat::Tick, busy: 0.5 },
    // อวกาศ: ซินธ์ลอยๆ
    Theme { bar: 8, rate: 4.8, root: 164.8, scale: LYDIAN, chords: [0, 0, 1, 1, 5, 5, 4, 1], lead: Voice::Synth, comp: Voice::Synth, figure: &[0, 2, 4, 7, 9, 7, 4, 2], beat: Beat::Electro, busy: 0.36 },
    // หน้าแรก
    Theme { bar: 6, rate: 3.0, root: 196.0, scale: MIXO, chords: [0, 3, 6, 0, 5, 3, 6, 0], lead: Voice::Flute, comp: Voice::Harp, figure: &[0, 2, 4, 7, 4, 2], beat: Beat::None, busy: 0.4 },
    // ตอนจบ
    Theme { bar: 6, rate: 3.0, root: 174.6, scale: MAJOR, chords: [0, 4, 5, 3, 0, 2, 3, 0], lead: Voice::Piano, comp: Voice::Harp, figure: &[0, 2, 4, 7, 9, 7], beat: Beat::None, busy: 0.5 },
];

const BARS: usize = 16;

pub struct Music {
    pub gain: GainNode,
    hall: GainNode,
    rng: Rng,
    theme: usize,
    /// เวลาของเขบ็ตถัดไป และลำดับในท่อน
    next: f64,
    step: usize,
    round: usize,
    /// ทำนองสองห้องสองแบบ เป็นขั้นเสียงเทียบกับคอร์ด
    motifs: [Vec<Option<i32>>; 2],
    ambient: f64,
}

impl Music {
    pub fn new(gain: GainNode, hall: GainNode) -> Music {
        Music {
            gain,
            hall,
            rng: Rng::new((js_sys::Math::random() * 1e9) as u64),
            theme: usize::MAX,
            next: 0.0,
            step: 0,
            round: 0,
            motifs: [vec![], vec![]],
            ambient: 0.0,
        }
    }

    /// คิดทำนองใหม่ เดินทีละขั้นเป็นส่วนใหญ่ กระโดดบ้าง และจบใกล้ที่เริ่ม
    fn compose(&mut self, t: &Theme) {
        let r = &mut self.rng;
        for m in &mut self.motifs {
            let (n, mut at) = (t.bar * 2, *r.pick(&[0, 2, 4]));
            *m = (0..n)
                .map(|k| {
                    let strong = k % (t.bar / 2) == 0;
                    if !r.chance(if strong { t.busy + 0.4 } else { t.busy }) {
                        return None;
                    }
                    at += *r.pick(&[-1, -1, 1, 1, 1, -2, 2, 0, 3, -3]);
                    at = at.clamp(-2, 7);
                    if strong {
                        // จังหวะหนักลงบนโน้ตของคอร์ด
                        at = (at as f32 / 2.0).round() as i32 * 2;
                    }
                    Some(at)
                })
                .collect();
            m[0] = Some(m[0].unwrap_or(0));
        }
    }
}

fn pitch(t: &Theme, degree: i32) -> f32 {
    let n = t.scale.len() as i32;
    let semis = t.scale[degree.rem_euclid(n) as usize] + 12 * degree.div_euclid(n);
    t.root * 2f32.powf(semis as f32 / 12.0)
}

impl Sound {
    /// เรียกทุกเฟรม จองโน้ตล่วงหน้าเล็กน้อยเพื่อไม่ให้สะดุดเมื่อภาพกระตุก
    pub fn play_music(&mut self, mood: Mood) {
        let now = self.ctx.current_time();
        if self.music.ambient < now {
            let wait = self.music.rng.between(0.7, 2.0) as f64;
            self.music.ambient = now + wait;
            self.surroundings(mood);
        }
        if self.music.theme != mood.theme || self.music.next < now - 3.0 {
            // เปลี่ยนยุคหรือเพิ่งกลับมาจากแท็บอื่น เริ่มท่อนใหม่หลังเว้นหายใจ
            let first = self.music.theme == usize::MAX;
            self.music.theme = mood.theme;
            self.music.next = now + if first { 0.4 } else { 1.6 };
            (self.music.step, self.music.round) = (0, 0);
            self.music.compose(&THEMES[mood.theme]);
        }
        while self.music.next < now + 0.7 {
            let t = &THEMES[self.music.theme];
            self.bar_step(t, mood);
            let slow = if mood.winter { 0.78 } else { 1.0 } * if mood.war { 1.12 } else { 1.0 };
            self.music.next += 1.0 / (t.rate * slow);
            self.music.step += 1;
            if self.music.step == t.bar * BARS {
                (self.music.step, self.music.round) = (0, self.music.round + 1);
                if self.music.round.is_multiple_of(2) {
                    // เงียบให้ได้ยินโลกบ้าง แล้วขึ้นทำนองใหม่
                    let rest = self.music.rng.between(7.0, 18.0) as f64;
                    self.music.next += if mood.theme >= MENU { 2.0 } else { rest };
                    self.music.compose(t);
                }
            }
        }
    }

    fn bar_step(&mut self, t: &Theme, mood: Mood) {
        let (step, at) = (self.music.step, self.music.next);
        let (bar, k) = (step / t.bar, step % t.bar);
        let chord = t.chords[bar % 8];
        let last = bar == BARS - 1;
        // ท่อนแรกของแต่ละเพลงเปิดด้วยแนวประสานก่อน
        let opening = self.music.round.is_multiple_of(2) && bar < 2;

        if k == 0 {
            let low = pitch(t, chord) / 2.0;
            self.voice(Voice::Bass, low, at, t.bar as f64 / t.rate * 0.9, 0.17);
            if matches!(t.comp, Voice::Synth) || mood.winter || bar % 4 == 0 {
                for d in [0, 2, 4] {
                    self.voice(Voice::Pad, pitch(t, chord + d), at, t.bar as f64 / t.rate * 1.25, 0.028);
                }
            }
        }
        let figure = t.figure[k % t.figure.len()];
        if figure >= 0 && !(last && k > 0) && !(mood.winter && k % 2 == 1) {
            let accent = if k == 0 { 0.075 } else { 0.05 };
            self.voice(t.comp, pitch(t, chord + figure), at, 0.9, accent);
        }
        let which = usize::from(bar % 8 == 4 || bar % 8 == 5);
        let motif = self.music.motifs[which][step % (t.bar * 2)];
        if last && k == 0 {
            self.voice(t.lead, pitch(t, 0) * 2.0, at, 2.4, 0.11);
        } else if let Some(d) = motif.filter(|_| !opening && !last) {
            let lead = if mood.winter { Voice::Bell } else { t.lead };
            // รอบสองประดับเพิ่มเล็กน้อย
            let up = if self.music.round % 2 == 1 && self.music.rng.chance(0.14) { 1 } else { 0 };
            let hz = pitch(t, chord + d + up) * if mood.war { 1.0 } else { 2.0 };
            let long = self.music.rng.between(1.2, 2.6) as f64 / t.rate;
            self.voice(lead, hz, at, long, 0.095);
        }
        self.percussion(if mood.war { Beat::March } else { t.beat }, k, t.bar, at, mood.war);
        if mood.danger && k == 0 && bar.is_multiple_of(2) {
            let hz = pitch(t, 0) / 4.0;
            for off in [1.0, 1.06] {
                self.sing(Saw, (hz * off, hz * off), at, 1.2, 4.0, 0.05, 260.0, true);
            }
        }
    }

    fn percussion(&mut self, beat: Beat, k: usize, bar: usize, at: f64, loud: bool) {
        let half = bar / 2;
        match beat {
            Beat::None => {}
            Beat::Tribal => {
                if k == 0 || k == 5 {
                    self.thump(at, 96.0, if k == 0 { 0.2 } else { 0.12 });
                } else if k == 3 {
                    self.thump(at, 150.0, 0.07);
                }
            }
            Beat::Shaker => {
                self.tick(at, 5200.0, if k.is_multiple_of(half) { 0.028 } else { 0.014 });
                if k == 0 {
                    self.thump(at, 88.0, 0.1);
                }
            }
            Beat::Frame => {
                if k == 0 {
                    self.thump(at, 92.0, 0.15);
                } else if k == half {
                    self.thump(at, 128.0, 0.09);
                } else if k == bar - 1 {
                    self.tick(at, 3000.0, 0.03);
                }
            }
            Beat::March => {
                if k.is_multiple_of(2) {
                    self.thump(at, if k == 0 { 70.0 } else { 104.0 }, if loud { 0.2 } else { 0.12 });
                }
                self.tick(at, 2100.0, 0.03);
            }
            Beat::Tick => {
                if k == 0 {
                    self.thump(at, 80.0, 0.1);
                } else if k.is_multiple_of(2) {
                    self.tick(at, 4200.0, 0.026);
                }
            }
            Beat::Electro => {
                if k == 0 || k == half {
                    self.thump(at, 62.0, 0.17);
                }
                if k % 2 == 1 {
                    self.tick(at, 7600.0, 0.02);
                }
            }
        }
    }

    fn voice(&self, v: Voice, hz: f32, at: f64, len: f64, vol: f32) {
        let flat = (hz, hz);
        match v {
            Voice::Flute => {
                self.sing(Sine, flat, at, 0.07, len.max(0.35), vol, 0.0, true);
                self.sing(Tri, (hz * 2.0, hz * 2.0), at, 0.09, len.max(0.35), vol * 0.12, 0.0, true);
            }
            Voice::Pluck => {
                self.sing(Tri, flat, at, 0.004, 0.75, vol, 0.0, false);
                self.sing(Sine, (hz * 3.0, hz * 3.0), at, 0.003, 0.14, vol * 0.25, 0.0, false);
            }
            Voice::Harp => {
                self.sing(Tri, flat, at, 0.005, 1.5, vol, 0.0, true);
                self.sing(Sine, (hz * 2.0, hz * 2.0), at, 0.004, 0.5, vol * 0.3, 0.0, false);
            }
            Voice::Horn => {
                self.sing(Saw, flat, at, 0.08, len.max(0.4), vol * 0.55, 900.0, true);
                self.sing(Tri, flat, at, 0.06, len.max(0.4), vol * 0.7, 0.0, true);
            }
            Voice::Reed => self.sing(Square, flat, at, 0.05, len.max(0.3), vol * 0.42, 1300.0, true),
            Voice::Clavier => {
                self.sing(Saw, flat, at, 0.002, 0.5, vol * 0.5, 2600.0, false);
                self.sing(Square, (hz * 2.0, hz * 2.0), at, 0.002, 0.3, vol * 0.16, 3600.0, true);
            }
            Voice::Piano => {
                self.sing(Tri, flat, at, 0.004, len.max(1.1), vol * 0.95, 0.0, true);
                self.sing(Sine, (hz * 2.0, hz * 2.0), at, 0.003, 0.5, vol * 0.28, 0.0, false);
                self.sing(Sine, (hz * 4.02, hz * 4.02), at, 0.002, 0.12, vol * 0.12, 0.0, false);
            }
            Voice::Synth => {
                self.sing(Saw, (hz * 1.003, hz * 1.003), at, 0.01, len.max(0.5), vol * 0.32, 1500.0, true);
                self.sing(Sine, flat, at, 0.01, len.max(0.6), vol * 0.6, 0.0, true);
            }
            Voice::Pad => {
                for d in [0.996, 1.004] {
                    self.sing(Saw, (hz * d, hz * d), at, len * 0.35, len, vol * 0.6, 620.0, true);
                }
            }
            Voice::Bell => {
                self.sing(Sine, flat, at, 0.004, 1.9, vol * 0.7, 0.0, true);
                self.sing(Sine, (hz * 2.76, hz * 2.76), at, 0.003, 0.7, vol * 0.2, 0.0, true);
            }
            Voice::Bass => {
                self.sing(Tri, flat, at, 0.02, len, vol, 0.0, false);
                self.sing(Sine, flat, at, 0.02, len, vol * 0.6, 0.0, false);
            }
        }
    }

    /// โน้ตหนึ่งตัวของวงดนตรี `at` เป็นเวลาจริงของเครื่องเสียง
    #[allow(clippy::too_many_arguments)]
    fn sing(&self, kind: OscillatorType, hz: (f32, f32), at: f64, rise: f64, len: f64, vol: f32, cut: f32, wet: bool) {
        let (Ok(g), Ok(o)) = (self.ctx.create_gain(), self.ctx.create_oscillator()) else { return };
        let at = at.max(self.ctx.current_time());
        let p = g.gain();
        let _ = p.set_value_at_time(0.0001, at);
        let _ = p.linear_ramp_to_value_at_time(vol, at + rise);
        let _ = p.exponential_ramp_to_value_at_time(0.0001, at + len.max(rise + 0.03));
        o.set_type(kind);
        slide(&o.frequency(), hz.0, hz.1, at, len);
        if cut > 0.0 {
            let Ok(f) = self.ctx.create_biquad_filter() else { return };
            f.set_type(Lowpass);
            f.frequency().set_value(cut);
            link(&o, &f);
            link(&f, &g);
        } else {
            link(&o, &g);
        }
        self.seat(&g, wet);
        let _ = o.start_with_when(at);
        let _ = o.stop_with_when(at + len + 0.06);
    }

    fn seat(&self, node: &AudioNode, wet: bool) {
        link(node, &self.music.gain);
        if wet {
            link(node, &self.music.hall);
        }
    }

    fn thump(&self, at: f64, hz: f32, vol: f32) {
        self.sing(Sine, (hz * 1.7, hz * 0.7), at, 0.004, 0.3, vol, 0.0, true);
    }

    fn tick(&self, at: f64, hz: f32, vol: f32) {
        let (Ok(src), Ok(f), Ok(g)) =
            (self.ctx.create_buffer_source(), self.ctx.create_biquad_filter(), self.ctx.create_gain())
        else {
            return;
        };
        let at = at.max(self.ctx.current_time());
        src.set_buffer(Some(&self.noise));
        f.set_type(Highpass);
        f.frequency().set_value(hz);
        let _ = g.gain().set_value_at_time(vol, at);
        let _ = g.gain().exponential_ramp_to_value_at_time(0.0001, at + 0.07);
        link(&src, &f);
        link(&f, &g);
        self.seat(&g, false);
        let _ = src.start_with_when_and_grain_offset(at, (at * 3.7) % 1.8);
        let _ = web_sys::AudioScheduledSourceNode::stop_with_when(&src, at + 0.09);
    }

    /// เสียงของที่ที่กล้องมองอยู่ เบาพอให้รู้สึกมากกว่าได้ยิน
    fn surroundings(&mut self, mood: Mood) {
        let p = mood.place;
        if super::muted() || super::volume() == 0.0 || mood.theme >= MENU {
            return;
        }
        let near = 1.0 - p.high;
        if p.lava && self.rng.chance(0.6) {
            self.drops(4, 1.4, 70.0, 0.08 * near);
            self.hiss(Lowpass, (180.0, 90.0), 0.8, 0.0, 0.8, 2.6, 0.12 * near);
        } else if self.rng.chance(p.sea * 0.75) {
            self.hiss(Bandpass, (320.0, 760.0), 0.5, 0.0, 1.5, 3.6, 0.055 * near * p.sea);
        }
        if mood.winter || self.rng.chance(0.2 + p.high * 0.5) {
            let hz = self.rng.between(260.0, 620.0);
            let loud = if mood.winter { 0.09 } else { 0.03 };
            self.hiss(Bandpass, (hz, hz * 1.5), 4.0, 0.0, 1.4, 4.0, loud);
        }
        if !mood.winter && self.rng.chance(p.trees * near * 0.9) {
            let base = self.rng.between(2300.0, 4200.0);
            for k in 0..self.rng.range(2, 6) {
                let hz = base * self.rng.between(0.88, 1.16);
                let slide = self.rng.between(0.84, 1.25);
                self.tone(Sine, (hz, hz * slide), k as f64 * 0.13, 0.012, 0.1, 0.016);
            }
        }
        let Some(age) = p.town.filter(|_| self.rng.chance(0.5)) else { return };
        match age {
            0 => self.crackle(5, 1.2, 0.05),
            1 => {
                // แพะร้อง
                self.trembling(Bandpass, (620.0, 520.0), 5.0, 0.0, 0.04, 0.45, 0.1, 17.0);
            }
            2..=4 => {
                for k in 0..self.rng.range(2, 5) {
                    self.tone(Tri, (1480.0, 1460.0), k as f64 * 0.42, 0.002, 0.16, 0.022);
                }
            }
            5 => self.bell(523.3, 0.0, 2.2, 0.03),
            6 => {
                for k in 0..4 {
                    self.hiss(Bandpass, (420.0, 260.0), 0.8, k as f64 * 0.3, 0.02, 0.2, 0.07);
                }
                if self.rng.chance(0.3) {
                    self.tone(Tri, (466.0, 440.0), 1.3, 0.05, 0.9, 0.025);
                    self.tone(Tri, (587.0, 554.0), 1.3, 0.05, 0.9, 0.02);
                }
            }
            _ => {
                let hz = self.rng.between(180.0, 300.0);
                self.hiss(Bandpass, (hz, hz * 2.0), 1.6, 0.0, 0.9, 2.2, 0.06);
            }
        }
    }
}
