//! เขียนแผ่นภาพทั้งหมดเป็น RGBA ดิบ 512x512 ไว้ตรวจด้วยตา
fn main() {
    let path = std::env::args().nth(1).expect("ใช้: sheet <ไฟล์ปลายทาง>");
    std::fs::write(path, gw_view::art::Art::paint().pixels).unwrap();
}
