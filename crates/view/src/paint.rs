//! ผืนผ้าใบเล็กๆ สำหรับวาดพิกเซลด้วยโค้ด

/// ความทึบพิเศษที่บอกตัววาดว่าพิกเซลนี้ใช้สีของอาณาจักร
pub const TINT: u8 = 200;
pub type Rgb = [u8; 3];

#[derive(Clone)]
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub px: Vec<[u8; 4]>,
}

pub fn shade(c: Rgb, by: f32) -> Rgb {
    c.map(|v| (v as f32 * by).clamp(0.0, 255.0) as u8)
}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Self {
        Canvas { w, h, px: vec![[0; 4]; (w * h) as usize] }
    }
    pub fn dot(&mut self, x: i32, y: i32, c: Rgb) {
        self.raw(x, y, [c[0], c[1], c[2], 255]);
    }
    /// พิกเซลสีอาณาจักร `light` 0..255 คือความสว่าง
    pub fn tint(&mut self, x: i32, y: i32, light: u8) {
        self.raw(x, y, [light, light, light, TINT]);
    }
    pub fn raw(&mut self, x: i32, y: i32, c: [u8; 4]) {
        if (0..self.w).contains(&x) && (0..self.h).contains(&y) {
            self.px[(y * self.w + x) as usize] = c;
        }
    }
    pub fn get(&self, x: i32, y: i32) -> [u8; 4] {
        if (0..self.w).contains(&x) && (0..self.h).contains(&y) { self.px[(y * self.w + x) as usize] } else { [0; 4] }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        for j in y..y + h {
            for i in x..x + w {
                self.dot(i, j, c);
            }
        }
    }
    pub fn tint_rect(&mut self, x: i32, y: i32, w: i32, h: i32, light: u8) {
        for j in y..y + h {
            for i in x..x + w {
                self.tint(i, j, light);
            }
        }
    }
    /// ก้อนกลมแบบมีแสงจากบนซ้าย
    pub fn ball(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: Rgb) {
        for y in 0..self.h {
            for x in 0..self.w {
                let (dx, dy) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
                if dx * dx + dy * dy <= 1.0 {
                    let light = -(dx + dy * 1.3);
                    let by = if light > 0.75 {
                        1.22
                    } else if light > -0.35 {
                        1.0
                    } else {
                        0.76
                    };
                    self.dot(x, y, shade(c, by));
                }
            }
        }
    }
    /// เส้นขอบเข้มรอบทุกอย่างที่วาดไว้
    pub fn outline(mut self, c: Rgb) -> Self {
        let old = self.clone();
        for y in 0..self.h {
            for x in 0..self.w {
                let empty = |a: [u8; 4]| a[3] == 0;
                let touch = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| !empty(old.get(x + dx, y + dy)));
                if empty(old.get(x, y)) && touch {
                    self.dot(x, y, c);
                }
            }
        }
        self
    }
    /// วาดจากข้อความ ตัวอักษรละหนึ่งพิกเซล
    pub fn text(rows: &[&str], ink: impl Fn(char) -> [u8; 4]) -> Self {
        let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0) as i32;
        let mut c = Canvas::new(w, rows.len() as i32);
        for (y, row) in rows.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                c.raw(x as i32, y as i32, ink(ch));
            }
        }
        c
    }
}
