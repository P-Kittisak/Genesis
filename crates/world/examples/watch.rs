//! ปล่อยโลกหลายเลขสุ่มเดินพร้อมกันแล้วสรุปเป็นตาราง ใช้ปรับสมดุล
//! cargo run --release -p gw-world --example watch -- [จำนวนโลก] [ปี] [เลขสุ่มที่อยากอ่านพงศาวดาร]

use gw_world::{EventKind, World};

fn main() {
    let args: Vec<u64> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    let (worlds, years) = (args.first().copied().unwrap_or(12), args.get(1).copied().unwrap_or(5000) as i32);
    println!("โลก ดวงดาว | ปีที่ชาติแรกเข้ายุค 1-7 | เมือง ชาติ/ทั้งหมด มากสุด | สงคราม ยึด มิตร แยก ล่ม(ใหญ่) ศาสนา โรค");
    std::thread::scope(|s| {
        let runs: Vec<_> = (0..worlds)
            .map(|seed| {
                s.spawn(move || {
                    let mut w = World::new(seed);
                    let (mut ages, mut biggest) = ([0; 8], 0);
                    for _ in 0..years {
                        w.step();
                        let age = w.age() as usize;
                        ages[1..=age].iter_mut().filter(|y| **y == 0).for_each(|y| *y = w.year);
                        biggest = biggest.max(w.living().count());
                    }
                    (w, ages, biggest)
                })
            })
            .collect();
        for run in runs {
            let (w, ages, biggest) = run.join().unwrap();
            let t = |k: EventKind| w.tally[k as usize];
            let great = w.events.iter().filter(|e| e.kind == EventKind::Fall && e.weight == 3).count();
            println!(
                "{:>3} {:>5} | {:?} | {} {}/{} {biggest} | {} {} {} {} {}({great}) {} {}",
                w.seed,
                w.star.map_or(0, |s| s.0),
                &ages[1..],
                w.cities.len(),
                w.living().count(),
                w.nations.len(),
                t(EventKind::War),
                t(EventKind::Battle),
                t(EventKind::Ally),
                t(EventKind::Split),
                t(EventKind::Fall),
                t(EventKind::Faith),
                t(EventKind::Plague),
            );
            if args.get(2) == Some(&w.seed) {
                for e in w.events.iter().filter(|e| e.weight >= 2) {
                    println!("  ปี {:>5} {}", e.year, e.text);
                }
            }
        }
    });
}
