//! วัดความเร็ว แยกไฟล์ไว้เพื่อไม่ให้เทสต์อื่นที่รันพร้อมกันแย่งเครื่อง

use gw_world::World;
use std::time::Instant;

#[test]
fn late_worlds_stay_small_and_fast() {
    let mut w = World::new(4);
    (0..3000).for_each(|_| w.step());
    let size = w.to_bytes().len();
    // ใช้ช่วงที่เร็วที่สุด งานอื่นของเครื่องจะได้ไม่ปนในผลวัด
    let block = |w: &mut World| {
        let start = Instant::now();
        (0..40).for_each(|_| w.step());
        start.elapsed().as_secs_f64() * 1000.0 / 40.0
    };
    let ms = (0..6).map(|_| block(&mut w)).fold(f64::MAX, f64::min);
    println!("{size} ไบต์ {ms:.3} ms/ปี เมือง {}", w.cities.len());
    assert!(size < 1_200_000, "{size}");
    // ที่ 30× ต้องเดิน 30 ปีต่อวินาที 2 ms ต่อปีคือ 6% ของเวลา เผื่อเครื่องที่กำลังทำงานอื่นอยู่
    // เครื่องของ GitHub ช้ากว่าและแบ่งกันใช้ ที่นั่นจับเฉพาะที่ช้าลงผิดปกติ
    let most = if std::env::var_os("CI").is_some() { 6.0 } else { 2.0 };
    assert!(ms < most, "{ms}");
}
