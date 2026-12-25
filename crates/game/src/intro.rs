//! คลิปเปิดเกม เล่นเองครั้งแรกครั้งเดียว และดูซ้ำได้จากหน้าแรก

use crate::ui::Ui;
use crate::{engine, sound, store};
use leptos::prelude::*;
use leptos::{html, task::spawn_local};
use wasm_bindgen_futures::JsFuture;

/// เปิดเสียงภายในเวลานี้ให้เริ่มคลิปใหม่ จะได้ไม่พลาดเสียงช่วงต้น
const EARLY: f64 = 8.0;

/// ควรเล่นให้ดูเองตอนนี้หรือไม่
pub fn is_due() -> bool {
    !store::flag("intro", false) && !store::resuming() && !frugal() && !still()
}

/// ผู้เล่นตั้งให้เบราว์เซอร์ประหยัดเน็ตไว้
fn frugal() -> bool {
    let look = || {
        let nav = js_sys::Reflect::get(window().as_ref(), &"navigator".into()).ok()?;
        let line = js_sys::Reflect::get(&nav, &"connection".into()).ok()?;
        js_sys::Reflect::get(&line, &"saveData".into()).ok()?.as_bool()
    };
    look().unwrap_or(false)
}

/// ผู้เล่นตั้งให้เครื่องลดภาพเคลื่อนไหว
fn still() -> bool {
    window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches())
}

fn is_tall() -> bool {
    let side = |v: Result<wasm_bindgen::JsValue, _>| v.ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
    side(window().inner_height()) > side(window().inner_width())
}

/// สถานะของคลิป
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Loading,
    /// เบราว์เซอร์ไม่ยอมให้เริ่มเอง ต้องแตะก่อน
    Waiting,
    /// เล่นอยู่ แต่เบราว์เซอร์ยอมเฉพาะแบบไม่มีเสียง
    Silent,
    Playing,
}

#[component]
pub fn Intro() -> impl IntoView {
    let ui = expect_context::<Ui>();
    view! {
        <Show when=move || ui.intro.get()>
            <Film />
        </Show>
    }
}

#[component]
fn Film() -> impl IntoView {
    let ui = expect_context::<Ui>();
    let video = NodeRef::<html::Video>::new();
    let stage = RwSignal::new(Stage::Loading);
    // ครั้งแรกที่คลิปขึ้นเอง ถ้าโหลดไม่ได้ให้เข้าเกมเงียบๆ
    let asked = store::flag("intro", false);
    engine::with(|g| g.asleep = true);
    let leave = move || {
        if let Some(v) = video.get_untracked() {
            // เลิกโหลดส่วนที่เหลือทันที ไม่เปลืองเน็ต
            let _ = v.pause();
            let _ = v.remove_attribute("src");
            v.load();
        }
        engine::with(|g| g.asleep = false);
        ui.intro.set(false);
    };
    let close = move || {
        store::set_flag("intro", true);
        leave();
    };
    let play = move |silent: bool| {
        let Some(v) = video.get_untracked() else { return };
        v.set_muted(silent);
        v.set_volume(f64::from(sound::volume().max(0.2)));
        spawn_local(async move {
            let started = match v.play() {
                Ok(p) => JsFuture::from(p).await.is_ok(),
                Err(_) => false,
            };
            if started {
                stage.set(if silent && !sound::muted() { Stage::Silent } else { Stage::Playing });
            } else if !silent {
                // ยังไม่มีการแตะหน้าจอ เบราว์เซอร์ส่วนใหญ่ยอมเฉพาะแบบไม่มีเสียง
                v.set_muted(true);
                let quiet = match v.play() {
                    Ok(p) => JsFuture::from(p).await.is_ok(),
                    Err(_) => false,
                };
                stage.set(if quiet { Stage::Silent } else { Stage::Waiting });
            } else {
                stage.set(Stage::Waiting);
            }
        });
    };
    Effect::new(move |_| {
        if video.get().is_some() {
            play(sound::muted());
        }
    });
    let tap = move || {
        let Some(v) = video.get_untracked() else { return };
        match stage.get_untracked() {
            Stage::Silent => {
                if v.current_time() < EARLY {
                    v.set_current_time(0.0);
                }
                play(false);
            }
            Stage::Waiting => play(sound::muted()),
            _ => {}
        }
    };
    let keys = window_event_listener(leptos::ev::keydown, move |e| {
        if e.code() == "Escape" {
            close();
        }
    });
    // สลับแท็บแล้วคลิปหยุดรอ ไม่ส่งเสียงอยู่ข้างหลัง
    let sight = window_event_listener(leptos::ev::visibilitychange, move |_| {
        let Some(v) = video.get_untracked() else { return };
        if document().visibility_state() == web_sys::VisibilityState::Hidden {
            let _ = v.pause();
        } else if matches!(stage.get_untracked(), Stage::Silent | Stage::Playing) {
            let _ = v.play();
        }
    });
    on_cleanup(move || {
        keys.remove();
        sight.remove();
    });
    let hint = move || match stage.get() {
        Stage::Loading => "กำลังโหลดคลิป",
        Stage::Waiting => "แตะเพื่อเล่น",
        Stage::Silent => "แตะเพื่อเปิดเสียง",
        Stage::Playing => "",
    };
    view! {
        <div class="intro" role="dialog" aria-label="คลิปเปิดเกม" on:click=move |_| tap()>
            <video
                node_ref=video
                src=if is_tall() { "assets/intro/tall.mp4" } else { "assets/intro/wide.mp4" }
                preload="auto"
                playsinline=true
                disablepictureinpicture=true
                on:ended=move |_| close()
                on:error=move |_| {
                    leave();
                    if asked {
                        ui.say("เล่นคลิปไม่ได้ ลองใหม่เมื่อต่อเน็ตได้".into(), false);
                    }
                }
            ></video>
            <Show when=move || stage.get() != Stage::Playing>
                <button class="hint" class:idle=move || stage.get() == Stage::Loading>{hint}</button>
            </Show>
            <button
                class="skip"
                on:click=move |e| {
                    e.stop_propagation();
                    close();
                }
            >
                "ข้าม"
            </button>
        </div>
    }
}

/// ปุ่มดูซ้ำในหน้าแรก
#[component]
pub fn Replay() -> impl IntoView {
    let ui = expect_context::<Ui>();
    view! {
        <button class="quiet replay" on:click=move |_| ui.intro.set(true)>
            <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 2.5v11l9-5.5z" /></svg>
            "ดูคลิปเปิดเกมอีกครั้ง"
        </button>
    }
}
