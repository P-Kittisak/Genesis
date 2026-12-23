//! ส่วนของภาพที่ไม่ต้องใช้เบราว์เซอร์: กล้อง ภาพพิกเซล และผังเมือง

pub mod art;
mod camera;
mod pace;
mod paint;
pub mod town;

pub use camera::Camera;
pub use pace::Pace;
