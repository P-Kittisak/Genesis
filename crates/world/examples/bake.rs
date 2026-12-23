//! เขียนไฟล์บันทึกของโลกหนึ่งในหลายปีรวดเดียว ใช้ตรวจภาพของแต่ละยุค
//! cargo run --release -p gw-world --example bake -- <โฟลเดอร์> <เลขสุ่ม> <ปี>...

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = args.next().expect("ต้องระบุโฟลเดอร์");
    let seed = args.next().and_then(|s| s.parse().ok()).expect("ต้องระบุเลขสุ่ม");
    let mut w = gw_world::World::new(seed);
    for year in args.filter_map(|y| y.parse::<i32>().ok()) {
        while w.year < year {
            w.step();
        }
        std::fs::write(format!("{dir}/{year}.sav"), w.to_bytes()).unwrap();
        println!("ปี {year} ยุค {} เมือง {}", w.age(), w.cities.len());
    }
}
