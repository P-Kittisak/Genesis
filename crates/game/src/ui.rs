//! หน้าจอทั้งหมด: เมนู แถบเวลา พลัง การ์ดข้อมูล และพงศาวดาร

use crate::cards::{self, Card, CityCard, Hud, NationCard, Row, Tie};
use crate::engine::{self, Pick, SPEEDS};
use crate::icons::{planet_icon, power_icon};
use crate::intro::{self, Intro, Replay};
use crate::story::{Chips, OwlTalk, Story, StoryModal, person_card};
use crate::{input, sound, store};
use gw_view::narrator::Topic;
use gw_world::{Event, EventKind, Planet, Power, World};
use leptos::html;
use leptos::prelude::*;
use std::cell::Cell;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Panel {
    Nations,
    Chronicle,
    Help,
    Settings,
}

/// สัญญาณที่ทุกส่วนของหน้าจอใช้ร่วมกัน
#[derive(Clone, Copy)]
pub struct Ui {
    playing: RwSignal<bool>,
    pub hud: RwSignal<Hud>,
    pub news: RwSignal<Vec<Event>>,
    pub card: RwSignal<Option<Card>>,
    pub panel: RwSignal<Option<Panel>>,
    /// หน้าต่างเรื่องราวที่เปิดอยู่
    pub story: RwSignal<Option<Story>>,
    /// กำลังเดินทางข้ามดาว
    pub warp: RwSignal<bool>,
    /// คลิปเปิดเกมกำลังเล่น
    pub intro: RwSignal<bool>,
    /// คำพูดของอาลักษณ์
    pub owl: RwSignal<Option<(u32, String)>>,
    rows: RwSignal<Vec<Row>>,
    fallen: RwSignal<bool>,
    tale: RwSignal<Vec<Event>>,
    all_tales: RwSignal<bool>,
    /// ข้อความ และเป็นข่าวดีหรือไม่
    notice: RwSignal<Option<(String, bool)>>,
    debug: RwSignal<bool>,
    pub slots: RwSignal<Vec<Option<String>>>,
}

impl Ui {
    fn toggle(self, p: Panel) {
        self.panel.update(|now| *now = if *now == Some(p) { None } else { Some(p) });
        self.refresh_panel();
    }
    fn refresh_panel(self) {
        match self.panel.get_untracked() {
            Some(Panel::Nations) => {
                let fallen = self.fallen.get_untracked();
                put(self.rows, engine::with(|g| cards::rows(&g.world, fallen)).unwrap_or_default());
            }
            Some(Panel::Chronicle) => {
                let weight = if self.all_tales.get_untracked() { 1 } else { 3 };
                put(self.tale, engine::with(|g| cards::chronicle(&g.world, weight)).unwrap_or_default());
            }
            _ => {}
        }
    }
    pub fn say(self, text: String, good: bool) {
        self.notice.set(Some((text, good)));
    }
    pub fn refresh_slots(self) {
        self.slots.set((0..store::SLOTS).map(store::summary).collect());
    }
    fn go(self, x: u16, y: u16) {
        engine::with(|g| g.fly_to(x as f32 + 0.5, y as f32 + 0.5));
    }
    fn choose(self, id: u32) {
        engine::with(|g| g.pick = Some(Pick::Nation(id)));
    }
    fn enter(self, slot: usize, world: World, fresh: bool) {
        let first = !store::flag("taught", false);
        engine::with(|g| {
            let planet = world.life.planet;
            g.enter(world, Some(slot));
            g.speak(match (fresh, planet) {
                (false, _) => Topic::Back,
                (true, Planet::Green) => Topic::Hello,
                (true, p) => Topic::Arrive(p),
            });
            if fresh && first {
                g.owl.teach();
            }
        });
        self.story.set(None);
        self.news.set(vec![]);
        self.card.set(None);
        self.playing.set(true);
        self.panel.set((fresh && first).then_some(Panel::Help));
        store::set_flag("taught", true);
    }
    fn leave(self) {
        engine::with(|g| {
            g.save();
            (g.slot, g.pick, g.power, g.speed) = (None, None, None, 2);
        });
        self.panel.set(None);
        self.card.set(None);
        self.story.set(None);
        self.owl.set(None);
        self.playing.set(false);
        self.refresh_slots();
    }
}

/// ตั้งค่าเฉพาะเมื่อเปลี่ยนจริง
pub fn put<T: PartialEq + Send + Sync + 'static>(signal: RwSignal<T>, value: T) {
    if signal.with_untracked(|old| *old != value) {
        signal.set(value);
    }
}

#[component]
pub fn App() -> impl IntoView {
    let ui = Ui {
        playing: RwSignal::new(false),
        hud: RwSignal::new(Hud::default()),
        news: RwSignal::new(vec![]),
        card: RwSignal::new(None),
        panel: RwSignal::new(None),
        story: RwSignal::new(None),
        warp: RwSignal::new(false),
        intro: RwSignal::new(intro::is_due()),
        owl: RwSignal::new(None),
        rows: RwSignal::new(vec![]),
        fallen: RwSignal::new(false),
        tale: RwSignal::new(vec![]),
        all_tales: RwSignal::new(false),
        notice: RwSignal::new(None),
        debug: RwSignal::new(store::flag("fps", false)),
        slots: RwSignal::new(vec![]),
    };
    provide_context(ui);
    ui.refresh_slots();
    let canvas = NodeRef::<html::Canvas>::new();
    let failed = RwSignal::new(None::<String>);

    Effect::new(move |_| {
        let Some(node) = canvas.get() else { return };
        let (quick, slow) = (Cell::new(0.0), Cell::new(0.0));
        let seen = Cell::new(0u32);
        let result = engine::start(node, move |g| {
            let t = engine::now();
            if let Some(n) = g.notice.take() {
                ui.say(n, false);
            }
            if let Some(n) = g.cheer.take() {
                ui.say(n, true);
            }
            // หน้าต่างต้องเปิดนอกรอบวาด เพราะตัวเกมยังถูกยืมอยู่
            if let Some(id) = g.open.take() {
                set_timeout(move || ui.open_letter(id), std::time::Duration::ZERO);
            }
            if g.launched > 9.0 && ui.story.with_untracked(|s| s.is_none()) {
                g.launched = f32::NEG_INFINITY;
                set_timeout(move || ui.open_farewell(), std::time::Duration::ZERO);
            }
            if g.slot.is_none() {
                seen.set(g.world.tally.iter().sum());
                return;
            }
            if t - quick.get() > 110.0 {
                quick.set(t);
                put(ui.owl, g.owl.line.clone());
                put(ui.hud, cards::hud(g, ui.debug.get_untracked()));
                let total = g.world.tally.iter().sum();
                if total != seen.get() {
                    let since = seen.replace(total);
                    let fresh: Vec<Event> = g
                        .world
                        .events
                        .iter()
                        .rev()
                        .take_while(|e| e.serial > since)
                        .filter(|e| e.weight >= 2 && e.kind != EventKind::Tribe)
                        .take(4)
                        .cloned()
                        .collect();
                    if !fresh.is_empty() {
                        ui.news.update(|n| {
                            n.extend(fresh.into_iter().rev());
                            let extra = n.len().saturating_sub(4);
                            n.drain(..extra);
                        });
                    }
                }
            }
            if t - slow.get() > 250.0 {
                slow.set(t);
                let next = ui.card.with_untracked(|last| cards::card(g, last.as_ref()));
                put(ui.card, next);
            }
        });
        if let Err(e) = result {
            failed.set(Some(e));
        } else if let Some(k) = store::take_resume()
            && let Ok(w) = store::load(k)
        {
            ui.enter(k, w, false);
        }
    });

    // เบราว์เซอร์ยอมให้เริ่มเสียงเฉพาะตอนผู้เล่นคลิกหรือกดปุ่ม
    let _ = window_event_listener(leptos::ev::pointerdown, |_| sound::wake());
    let _ = window_event_listener(leptos::ev::pointerup, |_| sound::wake());
    let _ = window_event_listener(leptos::ev::keydown, |_| sound::wake());
    let _ = window_event_listener(leptos::ev::click, |e| {
        use wasm_bindgen::JsCast;
        let at = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
        let inside = |what: &str| at.as_ref().is_some_and(|a| a.closest(what).ok().flatten().is_some());
        // ถาดพลังมีเสียงของตัวเอง
        if inside("button") && !inside(".tray") {
            sound::cue(sound::Cue::Click);
        }
    });
    set_interval(move || ui.refresh_panel(), std::time::Duration::from_millis(1000));
    let save = || {
        engine::with(|g| g.save());
    };
    let _ = window_event_listener(leptos::ev::pagehide, move |_| save());
    let _ = window_event_listener(leptos::ev::visibilitychange, move |_| {
        if document().visibility_state() == web_sys::VisibilityState::Hidden {
            save();
        }
    });
    let _ = window_event_listener(leptos::ev::keydown, move |e| {
        let field = document().active_element().filter(|a| a.tag_name() == "INPUT");
        // ช่องติ๊กไม่กินตัวอักษร ส่วนแถบเลื่อนใช้ปุ่มลูกศรและตัวเลขเอง
        let typing = field.is_some_and(|a| a.get_attribute("type").as_deref() != Some("checkbox"));
        if !ui.playing.get_untracked() || typing {
            return;
        }
        if ui.story.with_untracked(|s| s.is_some()) {
            // ระหว่างอ่านเรื่อง ปุ่มลัดของแผนที่ต้องไม่ทำงาน
            if e.code() == "Escape" {
                ui.close_story();
            } else if let Some(k) = e.code().strip_prefix("Digit").and_then(|d| d.parse::<usize>().ok()) {
                ui.answer(k.wrapping_sub(1));
            }
            return;
        }
        // ปุ่มที่โฟกัสอยู่ต้องกดด้วย Space ได้ตามปกติ
        let on_button = document().active_element().is_some_and(|a| a.tag_name() == "BUTTON");
        if on_button && e.code() == "Space" {
            return;
        }
        let plain = !e.ctrl_key() && !e.alt_key() && !e.meta_key();
        let used = plain
            && match e.code().as_str() {
                "KeyN" => {
                    ui.toggle(Panel::Nations);
                    true
                }
                "KeyC" => {
                    ui.toggle(Panel::Chronicle);
                    true
                }
                "KeyL" => {
                    if let Some(id) = ui.hud.with_untracked(|h| h.letters.first().copied()) {
                        ui.open_letter(id);
                    }
                    true
                }
                "KeyH" => {
                    ui.toggle(Panel::Help);
                    true
                }
                "KeyF" => {
                    ui.debug.update(|d| *d = !*d);
                    store::set_flag("fps", ui.debug.get_untracked());
                    true
                }
                "Escape" => {
                    let armed = engine::with(|g| g.power.take().is_some()).unwrap_or(false);
                    if !armed {
                        if ui.panel.get_untracked().is_some() {
                            ui.panel.set(None);
                        } else if engine::with(|g| g.pick.take().is_some()) != Some(true) {
                            ui.toggle(Panel::Settings);
                        }
                    }
                    true
                }
                _ => false,
            };
        if used || input::key(&e) {
            e.prevent_default();
        }
    });
    Effect::new(move |_| {
        if let Some(now) = ui.notice.get() {
            let long = 2600 + now.0.chars().count() as u64 * 45;
            set_timeout(
                move || {
                    if ui.notice.get_untracked().as_ref() == Some(&now) {
                        ui.notice.set(None);
                    }
                },
                std::time::Duration::from_millis(long),
            );
        }
    });

    view! {
        <canvas
            node_ref=canvas
            class:armed=move || ui.hud.with(|h| h.power.is_some())
            on:pointerdown=move |e| {
                if ui.playing.get_untracked() {
                    if let Some(c) = canvas.get_untracked() {
                        let _ = c.set_pointer_capture(e.pointer_id());
                    }
                    input::down(&e);
                }
            }
            on:pointermove=move |e| if ui.playing.get_untracked() { input::moved(&e) }
            on:pointerup=move |e| input::up(&e, false)
            on:pointercancel=move |e| input::up(&e, true)
            on:pointerleave=move |_| { engine::with(|g| g.hover(None)); }
            on:contextmenu=move |e| e.prevent_default()
            on:wheel=move |e| {
                e.prevent_default();
                if ui.playing.get_untracked() {
                    let lines = if e.delta_mode() == 1 { 33.0 } else { 1.0 };
                    let step = (e.delta_y() as f32 * lines).clamp(-240.0, 240.0);
                    engine::with(|g| g.zoom(Some((e.client_x() as f32, e.client_y() as f32)), (-step * 0.0016).exp()));
                }
            }
        ></canvas>
        <Show when=move || failed.with(|f| f.is_some())>
            <main class="fail"><h1>"เปิดเกมไม่ได้"</h1><p>{move || failed.get()}</p></main>
        </Show>
        <Show when=move || ui.playing.get() fallback=|| view! { <Menu /> }>
            <TopBar />
            <Chips />
            <News />
            <OwlTalk />
            <Detail />
            <Tray />
            <Side />
            <StoryModal />
        </Show>
        <div
            class="notice"
            role="status"
            class:on=move || ui.notice.with(|n| n.is_some())
            class:good=move || ui.notice.with(|n| n.as_ref().is_some_and(|n| n.1))
        >
            {move || ui.notice.get().map(|n| n.0)}
        </div>
        <Intro />
    }
}

#[component]
fn Menu() -> impl IntoView {
    let ui = expect_context::<Ui>();
    let seed = RwSignal::new(String::new());
    let doomed = RwSignal::new(None::<usize>);
    let planet = RwSignal::new(Planet::Green);
    // เปิดให้เลือกดาวหลังส่งยานขึ้นฟ้าสำเร็จครั้งแรก
    let traveller = store::flag("stars", false);
    let create = move |slot: usize| {
        let typed = seed.with_untracked(|s| s.trim().parse::<u64>().ok());
        let number = typed.unwrap_or_else(|| (js_sys::Math::random() * 1e6) as u64);
        ui.enter(slot, World::on(number, planet.get_untracked()), true);
    };
    view! {
        <main class="menu">
            <header>
                <h1>"ปฐมกาล"</h1>
                <p>"สร้างโลก เฝ้าดูมนุษย์จากกองไฟกองแรกไปจนถึงดวงดาว แล้วเลือกว่าจะเมตตาหรือลงทัณฑ์"</p>
            </header>
            <ol class="slots">
                {move || {
                    ui.slots
                        .get()
                        .into_iter()
                        .enumerate()
                        .map(|(k, about)| match about {
                            Some(about) => {
                                view! {
                                    <li>
                                        <button
                                            class="world"
                                            on:click=move |_| match store::load(k) {
                                                Ok(w) => ui.enter(k, w, false),
                                                Err(e) => ui.say(e.to_string(), false),
                                            }
                                        >
                                            <b>{format!("เล่นต่อ โลกที่ {}", k + 1)}</b>
                                            <span>{about}</span>
                                        </button>
                                        <button
                                            class="quiet"
                                            class:danger=move || doomed.get() == Some(k)
                                            on:click=move |_| {
                                                if doomed.get_untracked() == Some(k) {
                                                    store::delete(k);
                                                    doomed.set(None);
                                                    ui.refresh_slots();
                                                } else {
                                                    doomed.set(Some(k));
                                                }
                                            }
                                        >
                                            {move || if doomed.get() == Some(k) { "ยืนยันลบโลกนี้" } else { "ลบ" }}
                                        </button>
                                    </li>
                                }
                                    .into_any()
                            }
                            None => {
                                view! {
                                    <li>
                                        <button class="world new" on:click=move |_| create(k)>
                                            <b>"สร้างโลกใหม่"</b>
                                            <span>{format!("ช่องที่ {} ยังว่าง", k + 1)}</span>
                                        </button>
                                    </li>
                                }
                                    .into_any()
                            }
                        })
                        .collect_view()
                }}
            </ol>
            {traveller
                .then(|| {
                    view! {
                        <div class="orbit" role="group" aria-label="ดาวของโลกใหม่">
                            {Planet::ALL
                                .into_iter()
                                .map(|p| {
                                    view! {
                                        <button
                                            class:on=move || planet.get() == p
                                            aria-pressed=move || (planet.get() == p).to_string()
                                            title=p.gist()
                                            on:click=move |_| planet.set(p)
                                        >
                                            {planet_icon(p)}
                                            <span>{p.name()}</span>
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>
                    }
                })}
            <label class="seed">
                "เลขโลก"
                <input
                    type="text"
                    inputmode="numeric"
                    maxlength="12"
                    placeholder="สุ่ม"
                    prop:value=move || seed.get()
                    on:input=move |e| seed.set(event_target_value(&e))
                />
                <small>"เลขเดียวกันได้แผนที่เดียวกัน"</small>
            </label>
            <Replay />
        </main>
    }
}

#[component]
fn TopBar() -> impl IntoView {
    let ui = expect_context::<Ui>();
    let names = ["หยุด", "1×", "3×", "10×", "30×"];
    let tab = move |p: Panel, text: &'static str, key: &'static str| {
        view! {
            <button class="tab" title=format!("{text} ({key})") class:on=move || ui.panel.get() == Some(p) on:click=move |_| ui.toggle(p)>
                {text}
            </button>
        }
    };
    view! {
        <header class="top">
            <div class="when">
                <strong>"ปีที่ " {move || ui.hud.with(|h| h.year)}</strong>
                <span>{move || ui.hud.with(|h| h.age)}</span>
                <span class="folk">{move || ui.hud.with(|h| h.people.clone())} " คน"</span>
            </div>
            <div class="speed" role="group" aria-label="ความเร็วเวลา">
                {(0..SPEEDS.len())
                    .map(|k| {
                        view! {
                            <button
                                class:on=move || ui.hud.with(|h| h.speed == k)
                                aria-pressed=move || ui.hud.with(|h| h.speed == k).to_string()
                                on:click=move |_| {
                                    engine::with(|g| if k == 0 { g.toggle_pause() } else { g.speed = k });
                                }
                            >
                                {names[k]}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
            <nav>
                {tab(Panel::Nations, "อาณาจักร", "N")} {tab(Panel::Chronicle, "พงศาวดาร", "C")}
                {tab(Panel::Help, "วิธีเล่น", "H")} {tab(Panel::Settings, "เมนู", "Esc")}
            </nav>
            <Show when=move || ui.debug.get()>
                <output class="fps">{move || ui.hud.with(|h| format!("{} FPS · {} ภาพ", h.fps, h.drawn))}</output>
            </Show>
        </header>
    }
}

#[component]
fn News() -> impl IntoView {
    let ui = expect_context::<Ui>();
    view! {
        <ol class="news" aria-label="ข่าวล่าสุด">
            <For each=move || ui.news.get() key=|e| e.serial let:e>
                <li class:great=e.weight == 3>
                    <button on:click=move |_| ui.go(e.x, e.y)>
                        <time>{e.year}</time>
                        <span>{e.text.clone()}</span>
                    </button>
                </li>
            </For>
        </ol>
    }
}

#[component]
fn Tray() -> impl IntoView {
    let ui = expect_context::<Ui>();
    let shown = RwSignal::new(None::<Power>);
    let group = Memo::new(move |_| ui.hud.with(|h| h.group));
    // เปลี่ยนหมวดแล้วปุ่มใต้เมาส์ถูกถอดออกโดยไม่มีเหตุการณ์บอก
    Effect::new(move |_| {
        group.track();
        shown.set(None);
    });
    let about = move || shown.get().or_else(|| ui.hud.with(|h| h.power));
    view! {
        <section class="tray" aria-label="พลังพระเจ้า">
            <p class="gist">
                {move || match about() {
                    Some(p) => {
                        view! {
                            <b>{p.name()}</b>
                            <i>{format!("ใช้ศรัทธา {:.0}", p.cost())}</i>
                            <span>{p.gist()}</span>
                        }
                            .into_any()
                    }
                    None => ().into_any(),
                }}
            </p>
            <div class="devotion" role="meter" aria-label="ศรัทธา" aria-valuenow=move || ui.hud.with(|h| h.devotion)>
                <span>"ศรัทธา"</span>
                <div class="bar">
                    <div style:width=move || {
                        ui.hud.with(|h| format!("{:.1}%", 100.0 * h.devotion as f32 / h.cap.max(1) as f32))
                    }></div>
                </div>
                <output>{move || ui.hud.with(|h| format!("{} / {}", h.devotion, h.cap))}</output>
            </div>
            <div class="groups" role="tablist" aria-label="หมวดพลัง">
                {Power::GROUPS
                    .iter()
                    .enumerate()
                    .map(|(k, (name, list))| {
                        view! {
                            <button
                                role="tab"
                                class:on=move || group.get() == k
                                class:armed=move || ui.hud.with(|h| h.power.is_some_and(|p| list.contains(&p)))
                                aria-selected=move || (group.get() == k).to_string()
                                on:click=move |_| {
                                    engine::with(|g| g.open_group(k));
                                    ui.hud.update(|h| h.group = k);
                                }
                            >
                                {*name}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
            <div class="powers" role="tabpanel">
                {move || {
                    Power::GROUPS[group.get()]
                        .1
                        .into_iter()
                        .enumerate()
                        .map(|(k, p)| {
                            view! {
                                <button
                                    class:on=move || ui.hud.with(|h| h.power == Some(p))
                                    class:poor=move || ui.hud.with(|h| (h.devotion as f32) < p.cost())
                                    aria-pressed=move || ui.hud.with(|h| h.power == Some(p)).to_string()
                                    aria-label=format!("{} ใช้ศรัทธา {:.0}", p.name(), p.cost())
                                    on:click=move |_| {
                                        engine::with(|g| g.choose(k));
                                    }
                                    on:pointerenter=move |e| if e.pointer_type() == "mouse" { shown.set(Some(p)) }
                                    on:pointerleave=move |_| shown.set(None)
                                    on:focus=move |_| shown.set(None)
                                >
                                    {power_icon(p)}
                                    <span>{p.name()}</span>
                                    <kbd>{k + 1}</kbd>
                                </button>
                            }
                        })
                        .collect_view()
                }}
            </div>
        </section>
    }
}

fn bar(label: &'static str, value: i32, class: &'static str) -> impl IntoView {
    view! {
        <div class=format!("meter {class}")>
            <span>{label}</span>
            <div class="bar"><div style:width=format!("{}%", value.clamp(0, 100))></div></div>
            <output>{value}"%"</output>
        </div>
    }
}

fn ties(ui: Ui, label: &'static str, list: Vec<Tie>) -> impl IntoView {
    (!list.is_empty()).then(|| {
        view! {
            <dt>{label}</dt>
            <dd class="ties">
                {list
                    .into_iter()
                    .map(|t| view! { <button class="link" on:click=move |_| ui.choose(t.id)>{t.name}</button> })
                    .collect_view()}
            </dd>
        }
    })
}

#[component]
fn Detail() -> impl IntoView {
    let ui = expect_context::<Ui>();
    let close = move |_| {
        engine::with(|g| g.pick = None);
        ui.card.set(None);
    };
    view! {
        <Show when=move || ui.card.with(|c| c.is_some()) && ui.panel.get().is_none()>
            <aside class="card">
                <button class="close" aria-label="ปิด" on:click=close>"×"</button>
                {move || match ui.card.get() {
                    Some(Card::Person(p)) => person_card(p).into_any(),
                    Some(Card::City(c)) => city_card(ui, c).into_any(),
                    Some(Card::Nation(n)) => nation_card(ui, *n).into_any(),
                    None => ().into_any(),
                }}
            </aside>
        </Show>
    }
}

fn city_card(ui: Ui, c: CityCard) -> impl IntoView {
    let nation = c.nation.id;
    let (x, y) = c.at;
    view! {
        <h2 style:border-color=c.color>
            <button on:click=move |_| { engine::with(|g| g.fly_to(x, y)); }>"เมือง" {c.name}</button>
        </h2>
        <p class="sub">
            {if c.capital { "เมืองหลวงของ" } else { "เมืองของ" }}
            <button class="link" on:click=move |_| ui.choose(nation)>{c.nation.name}</button>
        </p>
        {c.plea.map(|p| view! { <p class="plea">"ชาวเมืองกำลังอธิษฐาน" {p}</p> })}
        <dl>
            <dt>"ประชากร"</dt>
            <dd>{c.people} " คน " <small>{format!("{}% ของที่ดินเลี้ยงได้", c.fill)}</small></dd>
            <dt>"ก่อตั้ง"</dt>
            <dd>{format!("ปีที่ {} บน{}", c.born, c.land)}</dd>
            {c
                .founder
                .map(|f| {
                    view! {
                        <dt>"ผู้ก่อตั้ง"</dt>
                        <dd><button class="link" on:click=move |_| ui.choose(f.id)>{f.name}</button></dd>
                    }
                })}
            <dt>"ศาสนา"</dt>
            <dd>{c.faith.unwrap_or_else(|| "ยังไม่มี".into())}</dd>
            {(!c.troubles.is_empty()).then(|| view! { <dt>"สภาพ"</dt> <dd>{c.troubles.join(" · ")}</dd> })}
        </dl>
        {bar("รักคุณ", c.love, "love")}
        {bar("กลัวคุณ", c.fear, "fear")}
    }
}

fn nation_card(ui: Ui, n: NationCard) -> impl IntoView {
    let fallen = n.fall.is_some();
    view! {
        <h2 style:border-color=n.color.clone()>{n.title}</h2>
        <p class="sub">
            {match &n.fall {
                Some((year, _)) => format!("ปีที่ {}–{year} · {}", n.born, n.age),
                None => format!("ตั้งแต่ปีที่ {} · {}", n.born, n.age),
            }}
        </p>
        {n.fall.map(|(_, why)| view! { <p class="plea">"ล่มสลาย " {why}</p> })}
        {chart(&n.history, &n.color, &n.peak)}
        <dl>
            {(!fallen)
                .then(|| {
                    view! {
                        <dt>"ประชากร"</dt>
                        <dd>{n.people} " คน ใน " {n.cities} " เมือง"</dd>
                    }
                })}
            {n
                .capital
                .map(|(name, (x, y))| {
                    view! {
                        <dt>"เมืองหลวง"</dt>
                        <dd>
                            <button class="link" on:click=move |_| { engine::with(|g| g.fly_to(x, y)); }>{name}</button>
                        </dd>
                    }
                })}
            {n
                .parent
                .map(|p| {
                    view! {
                        <dt>"แยกมาจาก"</dt>
                        <dd><button class="link" on:click=move |_| ui.choose(p.id)>{p.name}</button></dd>
                    }
                })}
            {n.faith.map(|(name, creed)| view! { <dt>"ศาสนา"</dt> <dd>{name} <small>{creed}</small></dd> })}
            {ties(ui, "ทำสงครามกับ", n.wars)}
            {ties(ui, "พันธมิตร", n.allies)}
        </dl>
        {(!fallen)
            .then(|| {
                view! {
                    {n
                        .focus
                        .map(|(name, done, gist)| {
                            view! {
                                <div class="focus">
                                    <p>"กำลังคิดค้น" <b>{name}</b> <small>{gist}</small></p>
                                    <div class="bar"><div style:width=format!("{done}%")></div></div>
                                </div>
                            }
                        })}
                    <p class="steps">
                        {n
                            .known
                            .into_iter()
                            .map(|(name, known)| view! { <span class:known=known>{name}</span> })
                            .collect_view()}
                    </p>
                    <div class="meter calm">
                        <span>"บ้านเมือง"</span>
                        <div class="bar"><div style:width=format!("{}%", n.stability)></div></div>
                        <output>{n.mood}</output>
                    </div>
                    {bar("รักคุณ", n.love, "love")}
                    {bar("กลัวคุณ", n.fear, "fear")}
                }
            })}
        <details>
            <summary>"นิสัยของผู้คน"</summary>
            {n.traits.into_iter().map(|(t, v)| bar(t, v, "")).collect_view()}
        </details>
        <h3>"เรื่องราว"</h3>
        {tales(ui, n.tale)}
    }
}

/// กราฟประชากรเส้นเดียว จุดสูงสุดบอกเป็นข้อความ
fn chart(history: &[(i32, f32)], color: &str, peak: &(i32, String)) -> Option<impl IntoView + use<>> {
    let (first, last) = (history.first()?.0, history.last()?.0);
    if history.len() < 3 || last <= first {
        return None;
    }
    let top = history.iter().map(|h| h.1).fold(1.0, f32::max);
    let point = |h: &(i32, f32)| {
        format!("{:.1} {:.1}", 280.0 * (h.0 - first) as f32 / (last - first) as f32, 54.0 - 50.0 * h.1 / top)
    };
    let line = history.iter().map(point).collect::<Vec<_>>().join(" L");
    let label = format!("มากที่สุด {} คน ในปีที่ {}", peak.1, peak.0);
    Some(view! {
        <figure>
            <svg viewBox="0 0 280 56" preserveAspectRatio="none" role="img" aria-label=format!("ประชากร {label}")>
                <path d=format!("M0 56 L{line} L280 56 Z") fill=color.to_string() opacity="0.28" />
                <path d=format!("M{line}") fill="none" stroke=color.to_string() stroke-width="2" vector-effect="non-scaling-stroke" />
            </svg>
            <figcaption><span>{format!("ปีที่ {first}")}</span><span>{label}</span></figcaption>
        </figure>
    })
}

fn tales(ui: Ui, list: Vec<Event>) -> impl IntoView {
    if list.is_empty() {
        return view! { <p class="none">"ยังไม่มีเรื่องให้บันทึก"</p> }.into_any();
    }
    view! {
        <ol class="tales">
            {list
                .into_iter()
                .map(|e| {
                    view! {
                        <li class:great=e.weight == 3>
                            <button on:click=move |_| ui.go(e.x, e.y)>
                                <time>{e.year}</time>
                                <span>{e.text}</span>
                            </button>
                        </li>
                    }
                })
                .collect_view()}
        </ol>
    }
    .into_any()
}

#[component]
fn Side() -> impl IntoView {
    let ui = expect_context::<Ui>();
    view! {
        <Show when=move || ui.panel.get().is_some()>
            <aside class="card side">
                <button class="close" aria-label="ปิด" on:click=move |_| ui.panel.set(None)>"×"</button>
                {move || match ui.panel.get() {
                    Some(Panel::Nations) => view! { <Nations /> }.into_any(),
                    Some(Panel::Chronicle) => view! { <Chronicle /> }.into_any(),
                    Some(Panel::Help) => view! { <Help /> }.into_any(),
                    Some(Panel::Settings) => view! { <Settings /> }.into_any(),
                    None => ().into_any(),
                }}
            </aside>
        </Show>
    }
}

fn switch(ui: Ui, signal: RwSignal<bool>, off: &'static str, on: &'static str) -> impl IntoView {
    let one = move |value: bool, text: &'static str| {
        view! {
            <button
                class:on=move || signal.get() == value
                aria-pressed=move || (signal.get() == value).to_string()
                on:click=move |_| {
                    signal.set(value);
                    ui.refresh_panel();
                }
            >
                {text}
            </button>
        }
    };
    view! { <div class="switch" role="group">{one(false, off)} {one(true, on)}</div> }
}

#[component]
fn Nations() -> impl IntoView {
    let ui = expect_context::<Ui>();
    view! {
        <h2>"อาณาจักร"</h2>
        {switch(ui, ui.fallen, "ยังอยู่", "ล่มสลายแล้ว")}
        <Show when=move || ui.rows.with(|r| r.is_empty())>
            <p class="none">"ยังไม่มีอาณาจักรใดล่มสลาย"</p>
        </Show>
        <ol class="rows">
            <For each=move || ui.rows.get() key=|r| (r.id, r.people.clone(), r.cities, r.age, r.share) let:r>
                <li>
                    <button on:click=move |_| {
                        ui.panel.set(None);
                        ui.choose(r.id);
                        let to = engine::with(|g| {
                            let c = g.world.nation(r.id).filter(|n| n.fall.is_none())?.capital;
                            g.world.city(c).map(|c| (c.x, c.y))
                        });
                        if let Some(Some((x, y))) = to {
                            ui.go(x, y);
                        }
                    }>
                        <i style:background=r.color.clone()></i>
                        <b>{r.title.clone()}</b>
                        <output>{r.people.clone()}</output>
                        <small>
                            {match &r.note {
                                Some(n) => n.clone(),
                                None => format!("{} · {} เมือง", r.age, r.cities),
                            }}
                        </small>
                        {r.note.is_none().then(|| view! { <em style:width=format!("{}%", r.share) style:background=r.color.clone()></em> })}
                    </button>
                </li>
            </For>
        </ol>
    }
}

#[component]
fn Chronicle() -> impl IntoView {
    let ui = expect_context::<Ui>();
    view! {
        <h2>"พงศาวดาร"</h2>
        {switch(ui, ui.all_tales, "เรื่องใหญ่ของโลก", "ทุกเรื่อง")}
        {move || tales(ui, ui.tale.get())}
    }
}

#[component]
fn Help() -> impl IntoView {
    view! {
        <h2>"วิธีเล่น"</h2>
        <p>"ผู้คนตัดสินใจเองทั้งหมด คุณสั่งเขาไม่ได้ แต่เปลี่ยนโลกรอบตัวเขาได้"</p>
        <p>
            "พลังทุกอย่างใช้ศรัทธา ศรัทธามาจากคนที่รักหรือกลัวคุณ ความรักทำให้บ้านเมืองมั่นคง ความกลัวให้ศรัทธาเร็วกว่าแต่ทำให้แตกแยก"
        </p>
        <h3>"ป้ายที่ลอยเหนือเมือง"</h3>
        <ul class="pleas">
            <li><b>"หยดน้ำ"</b>" แล้งหรือหิว ให้ฝนหรืออาหารทิพย์"</li>
            <li><b>"กากบาทแดง"</b>" โรคระบาด ให้พรหรือน้ำอมฤต"</li>
            <li><b>"โล่"</b>" ถูกล้อมหรือมีสัตว์ร้าย ใช้ฟ้าผ่าหรือเกราะสวรรค์"</li>
            <li><b>"ซองจดหมาย"</b>" มีคนเขียนถึงคุณ แตะเพื่ออ่านและเลือกคำตอบ"</li>
            <li><b>"ม้วนกระดาษ"</b>" คุณสัญญาอะไรไว้ที่นี่ ทำให้ทันก่อนหมดเวลา"</li>
        </ul>
        <h3>"คนตัวเล็กๆ"</h3>
        <p>"ซูมเข้าไปในเมืองแล้วแตะคนที่เดินอยู่เพื่ออ่านความคิดเขา กดค้างเพื่อหยิบ แล้วลากไปวางที่ไหนก็ได้ ปล่อยตอนกำลังลากเร็วๆ คือเหวี่ยง ฝูงหมาป่าก็หยิบได้"</p>
        <h3>"เมื่อโลกตอบโต้"</h3>
        <ul class="pleas">
            <li><b>"เหมันต์ยาว"</b>" อาหารน้อยลงหลายปี ไออุ่นทำให้จบเร็วขึ้น"</li>
            <li><b>"โลกร้อน"</b>" เมืองอุตสาหกรรมปล่อยควัน ทะเลจะหนุน ปลูกป่าและลมหนาวช่วยได้"</li>
            <li><b>"หมาป่า หนวดยักษ์ จานบิน"</b>" ฟ้าผ่าปราบได้ทุกตัว"</li>
        </ul>
        <p>"เมื่อมนุษย์ส่งยานลำแรกออกไป คุณจะได้เลือกตอนจบ และเดินทางไปดาวดวงใหม่ได้"</p>
        <h3>"การควบคุม"</h3>
        <dl class="keys touch">
            <dt>"ลากหนึ่งนิ้ว"</dt><dd>"เลื่อนแผนที่"</dd>
            <dt>"หุบ กางสองนิ้ว"</dt><dd>"ซูม และเลื่อนไปพร้อมกัน"</dd>
            <dt>"บิดสองนิ้ว"</dt><dd>"หมุนกล้อง"</dd>
            <dt>"แตะ"</dt><dd>"ดูเมือง ดูคน หรือใช้พลังที่เลือกไว้"</dd>
            <dt>"แตะค้าง"</dt><dd>"หยิบคนขึ้นมา"</dd>
            <dt>"แตะพลังเดิมซ้ำ"</dt><dd>"เลิกใช้พลัง"</dd>
            <dt>"ลากค้าง"</dt><dd>"ปั้นแผ่นดิน ปลูกป่า ลมหนาว ไออุ่น ต่อเนื่อง ใช้สองนิ้วถ้าจะเลื่อนแผนที่"</dd>
        </dl>
        <dl class="keys desk">
            <dt>"ลาก, W A S D"</dt><dd>"เลื่อนแผนที่"</dd>
            <dt>"ล้อเมาส์, + −"</dt><dd>"ซูม"</dd>
            <dt>"คลิกขวาค้างแล้วลาก"</dt><dd>"หมุนและเอียงกล้อง"</dd>
            <dt>"Z X, Home"</dt><dd>"หมุนกล้อง, กลับมุมเดิม"</dd>
            <dt>"คลิก"</dt><dd>"ดูเมือง อาณาจักร หรือคน"</dd>
            <dt>"คลิกค้าง"</dt><dd>"หยิบคนขึ้นมา"</dd>
            <dt>"Q E"</dt><dd>"เปลี่ยนหมวดพลัง"</dd>
            <dt>"1 ถึง 8"</dt><dd>"เลือกพลังในหมวด แล้วคลิกบนแผนที่"</dd>
            <dt>"กดค้างแล้วลาก"</dt><dd>"ปั้นแผ่นดิน ปลูกป่า ลมหนาว ไออุ่น"</dd>
            <dt>"คลิกขวา, Esc"</dt><dd>"เลิกใช้พลัง"</dd>
            <dt>"Space"</dt><dd>"หยุดหรือเดินเวลา"</dd>
            <dt>"[ ]"</dt><dd>"ช้าลง เร็วขึ้น"</dd>
            <dt>"N C H F"</dt><dd>"อาณาจักร พงศาวดาร วิธีเล่น อัตราภาพ"</dd>
            <dt>"L"</dt><dd>"อ่านจดหมาย"</dd>
            <dt>"M"</dt><dd>"ปิดหรือเปิดเสียง"</dd>
        </dl>
    }
}

#[component]
fn Settings() -> impl IntoView {
    let ui = expect_context::<Ui>();
    let borders = RwSignal::new(store::flag("borders", true));
    let volume = RwSignal::new(if sound::muted() { 0 } else { (sound::volume() * 100.0).round() as i32 });
    let band = RwSignal::new(if sound::muted() { 0 } else { (sound::music() * 100.0).round() as i32 });
    let owl = RwSignal::new(store::flag("owl", true));
    let number = engine::with(|g| g.world.seed).unwrap_or(0);
    let level = RwSignal::new(engine::with(|g| g.level).unwrap_or(0));
    view! {
        <h2>"เมนู"</h2>
        <fieldset class="levels">
            <legend>"คุณภาพภาพ"</legend>
            {engine::LEVELS
                .into_iter()
                .enumerate()
                .map(|(k, name)| {
                    let k = k as u8;
                    view! {
                        <label class:on=move || level.get() == k>
                            <input
                                type="radio"
                                name="level"
                                prop:checked=move || level.get() == k
                                on:change=move |_| {
                                    level.set(k);
                                    sound::cue(sound::Cue::Select);
                                    engine::with(|g| g.set_level(k));
                                }
                            />
                            {name}
                        </label>
                    }
                })
                .collect_view()}
            <p>
                {move || {
                    [
                        "ปรับความคมให้ลื่นเสมอ",
                        "เบาที่สุด สำหรับมือถือและเครื่องเก่า",
                        "ผิวนูน เงานุ่ม เงาตามซอก",
                        "วาดละเอียดกว่าจอและเห็นรายละเอียดไกลขึ้น เหมาะกับการ์ดจอแยก",
                    ][level.get() as usize]
                }}
            </p>
        </fieldset>
        <label class="volume">
            "เสียงเอฟเฟกต์"
            <input
                type="range"
                min="0"
                max="100"
                step="5"
                prop:value=move || volume.get().to_string()
                on:input=move |e| {
                    let v = event_target_value(&e).parse::<i32>().unwrap_or(0);
                    volume.set(v);
                    sound::set_volume(v as f32 / 100.0);
                }
                on:change=move |_| sound::cue(sound::Cue::Select)
            />
            <output>{move || if volume.get() == 0 { "ปิด".into() } else { format!("{}%", volume.get()) }}</output>
        </label>
        <label class="volume">
            "ดนตรี"
            <input
                type="range"
                min="0"
                max="100"
                step="5"
                prop:value=move || band.get().to_string()
                on:input=move |e| {
                    let v = event_target_value(&e).parse::<i32>().unwrap_or(0);
                    band.set(v);
                    sound::set_music(v as f32 / 100.0);
                }
            />
            <output>{move || if band.get() == 0 { "ปิด".into() } else { format!("{}%", band.get()) }}</output>
        </label>
        <label class="check">
            <input
                type="checkbox"
                prop:checked=move || owl.get()
                on:change=move |e| {
                    let on = event_target_checked(&e);
                    owl.set(on);
                    store::set_flag("owl", on);
                    engine::with(|g| {
                        g.owl.on = on;
                        g.owl.hush();
                    });
                }
            />
            "อาลักษณ์นกฮูกคอยแซว"
        </label>
        <label class="check">
            <input
                type="checkbox"
                prop:checked=move || borders.get()
                on:change=move |e| {
                    let on = event_target_checked(&e);
                    borders.set(on);
                    store::set_flag("borders", on);
                    engine::with(|g| g.borders = on);
                }
            />
            "แสดงเขตแดน"
        </label>
        <label class="check">
            <input
                type="checkbox"
                prop:checked=move || ui.debug.get()
                on:change=move |e| {
                    ui.debug.set(event_target_checked(&e));
                    store::set_flag("fps", ui.debug.get_untracked());
                }
            />
            "แสดงอัตราภาพ"
        </label>
        <p class="none">{format!("เลขโลกนี้คือ {number} เกมบันทึกให้เองทุกนาที")}</p>
        {document()
            .fullscreen_enabled()
            .then(|| {
                view! {
                    <button class="big plain" on:click=move |_| {
                        let page = document();
                        if page.fullscreen_element().is_some() {
                            page.exit_fullscreen();
                        } else if let Some(root) = page.document_element() {
                            let _ = root.request_fullscreen();
                        }
                    }>"เต็มจอ"</button>
                }
            })}
        <button class="big" on:click=move |_| ui.leave()>"บันทึกแล้วกลับหน้าแรก"</button>
    }
}
