use gw_view::Pace;

/// เล่นไปตามเวลาจริง `cost` บอกว่าแต่ละเฟรมใช้กี่วินาทีที่ความละเอียดนั้น
fn play(p: &mut Pace, seconds: f32, cost: impl Fn(f32) -> f32) {
    let mut t = 0.0;
    while t < seconds {
        let real = cost(p.quality);
        p.frame(real);
        t += real;
    }
}

#[test]
fn a_weak_gpu_gets_fewer_pixels_until_it_keeps_up() {
    let mut p = Pace::default();
    play(&mut p, 15.0, |q| (0.028 * q * q).max(1.0 / 60.0));
    assert!((0.5..0.85).contains(&p.quality), "{}", p.quality);
    // จอที่รอจังหวะ 60 Hz ลดขั้นแรกแล้วยังไม่เห็นผล ต้องลองต่อ
    let mut p = Pace::default();
    play(&mut p, 15.0, |q| (0.03 * q * q * 60.0).ceil() / 60.0);
    assert!(p.quality < 0.85, "{}", p.quality);
}

#[test]
fn a_capped_browser_stays_sharp() {
    // จอ 50 Hz และโหมดประหยัดแบต 30 FPS ลดความละเอียดไปก็ไม่เร็วขึ้น
    for hz in [50.0, 30.0] {
        let mut p = Pace::default();
        play(&mut p, 20.0, |_| 1.0 / hz);
        assert_eq!(p.quality, 1.0, "{hz} Hz");
        play(&mut p, 120.0, |q| {
            assert_eq!(q, 1.0, "{hz} Hz ต้องไม่ลองซ้ำ");
            1.0 / hz
        });
    }
}

#[test]
fn sharpness_returns_after_a_busy_spell() {
    let mut p = Pace::default();
    play(&mut p, 10.0, |q| 0.03 * q * q);
    assert!(p.quality < 1.0);
    play(&mut p, 180.0, |_| 1.0 / 60.0);
    assert_eq!(p.quality, 1.0);
}

#[test]
fn a_fast_screen_is_left_alone() {
    let mut p = Pace::default();
    play(&mut p, 30.0, |_| 1.0 / 180.0);
    assert_eq!(p.quality, 1.0);
}
