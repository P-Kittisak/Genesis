use gw_world::map::{H, W};

/// กล้องมองจากด้านบน ตำแหน่งเป็นช่องแผนที่ ซูมเป็นพิกเซลจอต่อหนึ่งช่อง
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub x: f32,
    pub y: f32,
    pub zoom: f32,
    pub width: f32,
    pub height: f32,
}

impl Camera {
    pub const MAX_ZOOM: f32 = 96.0;

    pub fn new(width: f32, height: f32) -> Self {
        let mut cam = Camera { x: W as f32 / 2.0, y: H as f32 / 2.0, zoom: 1.0, width, height };
        cam.zoom = cam.min_zoom();
        cam
    }
    /// ซูมออกสุดยังเห็นแผนที่เต็มจอ
    pub fn min_zoom(&self) -> f32 {
        (self.width / W as f32).max(self.height / H as f32).clamp(1.0, Self::MAX_ZOOM)
    }
    pub fn resize(&mut self, width: f32, height: f32) {
        // ความละเอียดที่ปรับเองเปลี่ยนขนาดภาพ แต่ต้องยังเห็นพื้นที่เท่าเดิม
        self.zoom *= width / self.width;
        (self.width, self.height) = (width, height);
        self.settle();
    }
    pub fn look_at(&mut self, x: f32, y: f32, zoom: f32) {
        (self.x, self.y, self.zoom) = (x, y, zoom);
        self.settle();
    }
    pub fn to_world(&self, sx: f32, sy: f32) -> (f32, f32) {
        (self.x + (sx - self.width / 2.0) / self.zoom, self.y + (sy - self.height / 2.0) / self.zoom)
    }
    pub fn to_screen(&self, x: f32, y: f32) -> (f32, f32) {
        ((x - self.x) * self.zoom + self.width / 2.0, (y - self.y) * self.zoom + self.height / 2.0)
    }
    pub fn pan(&mut self, dx: f32, dy: f32) {
        self.x -= dx / self.zoom;
        self.y -= dy / self.zoom;
        self.settle();
    }
    pub fn zoom_at(&mut self, sx: f32, sy: f32, factor: f32) {
        let (wx, wy) = self.to_world(sx, sy);
        self.zoom = (self.zoom * factor).clamp(self.min_zoom(), Self::MAX_ZOOM);
        self.x = wx - (sx - self.width / 2.0) / self.zoom;
        self.y = wy - (sy - self.height / 2.0) / self.zoom;
        self.settle();
    }
    fn settle(&mut self) {
        self.zoom = self.zoom.clamp(self.min_zoom(), Self::MAX_ZOOM);
        let (hw, hh) = (self.width / 2.0 / self.zoom, self.height / 2.0 / self.zoom);
        let keep = |v: f32, half: f32, size: f32| {
            if half * 2.0 >= size { size / 2.0 } else { v.clamp(half, size - half) }
        };
        self.x = keep(self.x, hw, W as f32);
        self.y = keep(self.y, hh, H as f32);
    }
}
