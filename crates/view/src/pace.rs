//! ปรับความละเอียดของภาพให้เครื่องวาดทัน

/// ช้ากว่านี้ถือว่าไม่ทัน
const LATE: f32 = 1.0 / 55.0;
const STEP: f32 = 0.85;
const LOWEST: f32 = 0.5;
/// เวลาที่รอดูผลก่อนลดขั้นต่อไป วินาที
const LOOK: f32 = 1.5;

/// ต้องลื่นต่อเนื่องเท่านี้จึงลองเพิ่มความละเอียดกลับ วินาที
const REST: f32 = 15.0;

#[derive(Clone, Debug)]
pub struct Pace {
    /// ส่วนของความละเอียดเต็ม
    pub quality: f32,
    /// เวลาต่อเฟรมเฉลี่ย
    mean: f32,
    /// ช้าหรือลื่นต่อเนื่องมานานเท่าไร
    late: f32,
    calm: f32,
    rest: f32,
    /// ความละเอียดและเวลาต่อเฟรมก่อนเริ่มลด
    before: Option<(f32, f32)>,
    /// เวลาต่อเฟรมที่เคยลดแล้วไม่ช่วย เช่นจอ 50 Hz หรือโหมดประหยัดแบต
    capped: Option<f32>,
}

impl Default for Pace {
    fn default() -> Self {
        Pace { quality: 1.0, mean: 1.0 / 60.0, late: 0.0, calm: 0.0, rest: REST, before: None, capped: None }
    }
}

impl Pace {
    /// เรียกทุกเฟรมด้วยเวลาที่ผ่านไปจริง
    pub fn frame(&mut self, real: f32) {
        self.mean += (real - self.mean) * (real * 4.0).min(1.0);
        if self.mean <= LATE {
            self.late = 0.0;
            self.before = None;
            self.calm += real;
            if self.calm > self.rest && self.quality < 1.0 {
                self.quality = (self.quality / STEP).min(1.0);
                (self.calm, self.rest) = (0.0, (self.rest * 1.5).min(240.0));
            }
            return;
        }
        self.calm = 0.0;
        self.late += real;
        if self.late < LOOK || self.capped.is_some_and(|c| self.mean < c * 1.25) {
            return;
        }
        self.late = 0.0;
        let (sharp, slow) = *self.before.get_or_insert((self.quality, self.mean));
        if self.quality > LOWEST {
            self.quality = (self.quality * STEP).max(LOWEST);
        } else if sharp > LOWEST && self.mean > slow * 0.9 {
            // ลดจนสุดแล้วไม่เร็วขึ้น ตัวถ่วงไม่ใช่จำนวนพิกเซล
            (self.quality, self.capped, self.before) = (sharp, Some(self.mean), None);
        }
    }
}
