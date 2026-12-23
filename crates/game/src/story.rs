//! หน้าต่างเรื่องราว: จดหมาย ตอนจบ แผนที่ดาว ป้ายเตือน และอาลักษณ์

use crate::cards::{self, EndCard, LetterCard, PersonCard, Star};
use crate::engine::{self, Pick};
use crate::icons::{Mark, mark, owl_icon, planet_icon, portrait};
use crate::ui::{Ui, put};
use crate::{sound, store};
use gw_view::narrator::Topic;
use gw_world::{End, FoeKind, Planet, SeasonKind, Tone};
use leptos::html;
use leptos::prelude::*;
use std::time::Duration;

#[derive(Clone, PartialEq)]
pub enum Story {
    Letter(LetterCard),
    /// คำตอบกลับ และความรู้สึก
    Reply(String, Tone),
    /// ยานลำแรกถามว่าจะเอาอย่างไรต่อ
    Farewell(String, String, i32),
    Ending(Box<EndCard>),
    Stars,
}

impl Ui {
    fn show(self, s: Story) {
        engine::with(|g| {
            g.still = true;
            g.power = None;
        });
        self.panel.set(None);
        self.story.set(Some(s));
    }

    pub fn open_letter(self, id: u32) {
        if let Some(Some(l)) = engine::with(|g| cards::letter(&g.world, id)) {
            sound::cue(sound::Cue::Letter);
            self.show(Story::Letter(l));
        }
    }

    pub fn open_farewell(self) {
        let ask = engine::with(|g| {
            // ถามเองครั้งเดียว หลังจากนั้นรอให้แตะป้าย
            g.launched = f32::NEG_INFINITY;
            cards::farewell(&g.world).map(|f| (f.0, f.1, g.world.year))
        });
        if let Some(Some((crew, from, year))) = ask {
            self.show(Story::Farewell(crew, from, year));
        }
    }

    fn open_ending(self) {
        if let Some(Some(e)) = engine::with(|g| cards::ending(&g.world)) {
            self.show(Story::Ending(Box::new(e)));
        }
    }

    pub fn close_story(self) {
        self.story.set(None);
        engine::with(|g| g.resume_story());
    }

    pub fn answer(self, choice: usize) {
        let Some(Story::Letter(l)) = self.story.get_untracked() else { return };
        if choice >= l.options.len() {
            return;
        }
        match engine::with(|g| g.answer(l.id, choice)) {
            Some(Ok(r)) => self.story.set(Some(Story::Reply(r.text, r.tone))),
            Some(Err(e)) => {
                self.say(e, false);
                if engine::with(|g| g.world.letter(l.id).is_none()) == Some(true) {
                    self.close_story();
                }
            }
            None => {}
        }
    }

    fn decide(self, end: End) {
        engine::with(|g| g.finish(end));
        match end {
            End::Recall => self.close_story(),
            _ => {
                store::set_flag("stars", true);
                self.open_ending();
            }
        }
    }

    /// ออกเดินทาง โลกเดิมถูกบันทึกไว้ก่อนเสมอ
    fn depart(self, planet: Planet, slot: usize) {
        self.warp.set(true);
        sound::cue(sound::Cue::Star);
        set_timeout(
            move || {
                engine::with(|g| {
                    g.save();
                    let seed = (js_sys::Math::random() * 1e6) as u64;
                    let w = g.world.voyage(seed, planet);
                    g.enter(w, Some(slot));
                    g.save();
                    g.speak(Topic::Arrive(planet));
                });
                self.story.set(None);
                self.card.set(None);
                self.news.set(vec![]);
            },
            Duration::from_millis(1100),
        );
        set_timeout(move || self.warp.set(false), Duration::from_millis(2600));
    }
}

fn price(cost: i32) -> String {
    if cost == 0 { String::new() } else { format!("ใช้ศรัทธา {cost}") }
}

#[component]
pub fn StoryModal() -> impl IntoView {
    let ui = expect_context::<Ui>();
    let open = Memo::new(move |_| ui.story.with(|s| s.is_some()));
    view! {
        <Show when=move || open.get()>
            <div class="veil" on:pointerdown=move |e| {
                // แตะนอกกระดาษเพื่อพักไว้ก่อน
                if e.target() == e.current_target() {
                    ui.close_story();
                }
            }>
                {move || {
                    let focus = NodeRef::<html::Section>::new();
                    Effect::new(move |_| {
                        if let Some(s) = focus.get() {
                            let _ = s.focus();
                        }
                    });
                    let (class, inner) = match ui.story.get()? {
                        Story::Letter(l) => ("paper", letter(ui, l).into_any()),
                        Story::Reply(text, tone) => ("paper", reply(ui, text, tone).into_any()),
                        Story::Farewell(crew, from, year) => ("paper", farewell(ui, crew, from, year).into_any()),
                        Story::Ending(e) => ("paper dark", ending(ui, *e).into_any()),
                        Story::Stars => ("paper dark", stars(ui).into_any()),
                    };
                    Some(
                        view! {
                            <section class=class node_ref=focus tabindex="-1" role="dialog" aria-modal="true">
                                {inner}
                            </section>
                        },
                    )
                }}
            </div>
        </Show>
        <div class="warp" class:on=move || ui.warp.get() aria-hidden="true">
            {(0..36)
                .map(|k| {
                    let h = |s: u64| gw_world::rng::hash2(8000 + s, k, 0);
                    view! {
                        <i style=format!(
                            "--a:{:.0}deg;--d:{:.2}s;--w:{:.0}px",
                            h(1) * 360.0,
                            h(2) * 0.7,
                            40.0 + h(3) * 120.0,
                        )></i>
                    }
                })
                .collect_view()}
        </div>
    }
}

fn letter(ui: Ui, l: LetterCard) -> impl IntoView {
    view! {
        <header>
            {portrait(l.looks, l.color, l.age)}
            <div>
                <h2>{l.title}</h2>
                <p>"จาก " {l.from}</p>
            </div>
        </header>
        <p class="body">{l.body}</p>
        <ol class="choices">
            {l
                .options
                .into_iter()
                .enumerate()
                .map(|(k, (label, cost, task, enough))| {
                    view! {
                        <li>
                            <button class:poor=!enough aria-disabled=(!enough).to_string() on:click=move |_| ui.answer(k)>
                                <kbd>{k + 1}</kbd>
                                <span>{label}</span>
                                {(cost > 0 || task.is_some())
                                    .then(|| {
                                        view! {
                                            <small>
                                                {price(cost)}
                                                {task.map(|t| view! { <em>"คำสัญญา " {t}</em> })}
                                            </small>
                                        }
                                    })}
                            </button>
                        </li>
                    }
                })
                .collect_view()}
        </ol>
        <button class="later" on:click=move |_| ui.close_story()>"ไว้ตอบทีหลัง"</button>
    }
}

fn reply(ui: Ui, text: String, tone: Tone) -> impl IntoView {
    let more = engine::with(|g| g.world.life.letters.first().map(|l| l.id)).flatten();
    let seal = match tone {
        Tone::Kind => "seal kind",
        Tone::Cruel => "seal cruel",
        Tone::Romance => "seal romance",
        Tone::Promise => "seal promise",
    };
    view! {
        <div class=seal aria-hidden="true">
            {match tone {
                Tone::Promise => mark(Mark::Promise).into_any(),
                Tone::Romance => mark(Mark::Flower).into_any(),
                Tone::Cruel => mark(Mark::Heat).into_any(),
                Tone::Kind => mark(Mark::Star).into_any(),
            }}
        </div>
        <p class="body">{text}</p>
        {(tone == Tone::Promise).then(|| view! { <p class="hint">"คำสัญญานี้จะรออยู่ที่ป้ายมุมจอ แตะป้ายเพื่อไปที่นั่น"</p> })}
        <div class="row">
            <button class="big" on:click=move |_| ui.close_story()>{if tone == Tone::Promise { "ไปกันเลย" } else { "ไปดูผล" }}</button>
            {more
                .map(|id| {
                    view! {
                        <button class="big plain" on:click=move |_| {
                            ui.close_story();
                            ui.open_letter(id);
                        }>"อ่านฉบับต่อไป"</button>
                    }
                })}
        </div>
    }
}

fn farewell(ui: Ui, crew: String, from: String, year: i32) -> impl IntoView {
    let choice = move |end: End, label: &'static str, small: &'static str| {
        view! {
            <li>
                <button on:click=move |_| ui.decide(end)>
                    <span>{label}</span>
                    <small>{small}</small>
                </button>
            </li>
        }
    };
    view! {
        <header>
            {mark(Mark::Star)}
            <div>
                <h2>"จดหมายจากยานลำแรก"</h2>
                <p>{crew} " " {from}</p>
            </div>
        </header>
        <p class="body">"ถึงเทพผู้อยู่บนฟ้า ตอนนี้พวกเราก็อยู่บนฟ้าแล้วเหมือนกัน"</p>
        <p class="body">
            "ปู่ย่าของเราเคยนั่งรอบกองไฟแล้วเถียงกันว่าท่านอยู่ตรงไหน เรามองหาท่านนอกหน้าต่างทุกคืน ยังไม่เจอ แต่มีลูกเรือคนหนึ่งสาบานว่าเห็นนกฮูก"
        </p>
        <p class="body">
            {format!("ข้างหลังเราคือโลกที่ท่านดูแลมา {year} ปี ข้างหน้ามีดาวอีกนับไม่ถ้วน เราอยากถามแค่ข้อเดียว ท่านอยากให้เราทำอย่างไรต่อ")}
        </p>
        <ol class="choices">
            {choice(End::Free, "ไปเถอะ พวกเธอไม่ต้องมีฉันแล้ว", "ปล่อยมนุษย์เป็นอิสระ โลกนี้จะรักคุณมากขึ้น")}
            {choice(End::Follow, "ขยับที่นั่งหน่อย ฉันไปด้วย", "ตามไปดูแลบนดาวดวงใหม่")}
            {choice(End::Recall, "กลับลงมาเดี๋ยวนี้", "ดึงยานกลับ ทั้งโลกจะกลัวคุณและต้องสร้างยานใหม่")}
        </ol>
        <button class="later" on:click=move |_| ui.close_story()>"ขอคิดดูก่อน"</button>
    }
}

fn ending(ui: Ui, e: EndCard) -> impl IntoView {
    let (head, text) = match e.end {
        End::Free => {
            ("มนุษย์เป็นอิสระ", "คุณปล่อยมือ และไม่มีใครล้ม พวกเขายังเงยหน้าขึ้นฟ้าทุกเช้าเหมือนเดิม ต่างกันแค่คราวนี้ไม่ได้ขออะไร แค่ทักทาย")
        }
        _ => (
            "ที่นั่งริมหน้าต่าง",
            "คุณขึ้นยานไปกับพวกเขา ลูกเรือแกล้งทำเป็นไม่เห็นว่าที่นั่งว่างข้างหน้าต่างบุ๋มลงไป โลกใบเดิมเล็กลงเรื่อยๆ จนเหลือเท่าผลส้ม",
        ),
    };
    view! {
        <h2>{head}</h2>
        <p class="body">{text}</p>
        <p class="crown">"คนรุ่นหลังเรียกคุณว่า" <b>{e.title}</b></p>
        <dl class="facts">
            {e.facts.into_iter().map(|(k, v)| view! { <dt>{k}</dt> <dd>{v}</dd> }).collect_view()}
        </dl>
        {(!e.ages.is_empty())
            .then(|| {
                view! {
                    <ol class="path">
                        {e.ages.into_iter().map(|(y, t)| view! { <li><time>{y}</time> <span>{t}</span></li> }).collect_view()}
                    </ol>
                }
            })}
        {(!e.past.is_empty())
            .then(|| {
                view! {
                    <h3>"โลกที่จากมา"</h3>
                    <ul class="past">{e.past.into_iter().map(|p| view! { <li>{p}</li> }).collect_view()}</ul>
                }
            })}
        <div class="row">
            <button class="big" on:click=move |_| ui.show(Story::Stars)>"เลือกดาวดวงใหม่"</button>
            <button class="big plain" on:click=move |_| ui.close_story()>"อยู่ดูโลกนี้ต่อ"</button>
        </div>
    }
}

fn stars(ui: Ui) -> impl IntoView {
    ui.refresh_slots();
    let planet = RwSignal::new(None::<Planet>);
    let free = ui.slots.with_untracked(|s| s.iter().position(Option::is_none));
    let slot = RwSignal::new(free);
    view! {
        <h2>"แผนที่ดาว"</h2>
        <p class="body">"ลูกเรือพร้อมออกเดินทาง ยานจะลงจอดแรงไปหน่อยเหมือนเคย พวกเขาจึงต้องเริ่มใหม่เกือบทั้งหมด"</p>
        <ul class="planets">
            {Planet::ALL
                .into_iter()
                .map(|p| {
                    view! {
                        <li>
                            <button
                                class:on=move || planet.get() == Some(p)
                                aria-pressed=move || (planet.get() == Some(p)).to_string()
                                on:click=move |_| planet.set(Some(p))
                            >
                                {planet_icon(p)}
                                <b>{p.name()}</b>
                                <span>{p.gist()}</span>
                            </button>
                        </li>
                    }
                })
                .collect_view()}
        </ul>
        {free
            .is_none()
            .then(|| {
                view! {
                    <h3>"ช่องบันทึกเต็มแล้ว เลือกโลกที่จะถูกแทนที่"</h3>
                    <ul class="swap">
                        {ui
                            .slots
                            .get_untracked()
                            .into_iter()
                            .enumerate()
                            .map(|(k, about)| {
                                view! {
                                    <li>
                                        <button
                                            class:on=move || slot.get() == Some(k)
                                            aria-pressed=move || (slot.get() == Some(k)).to_string()
                                            on:click=move |_| slot.set(Some(k))
                                        >
                                            <b>{format!("โลกที่ {}", k + 1)}</b>
                                            <span>{about.unwrap_or_default()}</span>
                                        </button>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                }
            })}
        <div class="row">
            <button
                class="big"
                class:danger=move || free.is_none() && slot.get().is_some()
                disabled=move || planet.get().is_none() || slot.get().is_none() || ui.warp.get()
                on:click=move |_| {
                    if let (Some(p), Some(s)) = (planet.get_untracked(), slot.get_untracked()) {
                        ui.depart(p, s);
                    }
                }
            >
                {move || match (planet.get(), slot.get()) {
                    (None, _) => "เลือกดาวก่อน".to_string(),
                    (Some(p), Some(s)) if free.is_none() => format!("ลบโลกที่ {} แล้วไป{}", s + 1, p.name()),
                    (Some(_), None) => "เลือกโลกที่จะถูกแทนที่".to_string(),
                    (Some(p), _) => format!("ออกเดินทางไป{}", p.name()),
                }}
            </button>
            <button class="big plain" on:click=move |_| ui.close_story()>"ยังไม่ไป"</button>
        </div>
        {free.map(|k| view! { <p class="hint">{format!("โลกเดิมยังอยู่ที่เดิม โลกใหม่จะอยู่ในช่องที่ {}", k + 1)}</p> })}
    }
}

/// ป้ายเรื่องที่รอผู้เล่นและสภาพของโลก
#[component]
pub fn Chips() -> impl IntoView {
    let ui = expect_context::<Ui>();
    let letters = Memo::new(move |_| ui.hud.with(|h| h.letters.clone()));
    let chores = Memo::new(move |_| ui.hud.with(|h| h.chores.clone()));
    let foes = Memo::new(move |_| ui.hud.with(|h| h.foes.clone()));
    let season = Memo::new(move |_| ui.hud.with(|h| h.season));
    let heat = Memo::new(move |_| ui.hud.with(|h| h.heat));
    let star = Memo::new(move |_| ui.hud.with(|h| h.star));
    let planet = Memo::new(move |_| ui.hud.with(|h| h.planet));
    let foe_mark = |k: FoeKind| match k {
        FoeKind::Wolves => Mark::Wolves,
        FoeKind::Vine => Mark::Vine,
        FoeKind::Saucer => Mark::Saucer,
    };
    view! {
        <div class="chips">
            {move || {
                letters
                    .with(|l| l.first().map(|id| (*id, l.len())))
                    .map(|(id, n)| {
                        view! {
                            <button class="chip hot" on:click=move |_| ui.open_letter(id)>
                                {mark(Mark::Letter)}
                                <span>"จดหมาย " {n}</span>
                            </button>
                        }
                    })
            }}
            {move || match star.get() {
                Star::None => None,
                Star::Ask => {
                    Some(
                        view! {
                            <button class="chip hot" on:click=move |_| ui.open_farewell()>
                                {mark(Mark::Star)}
                                <span>"ยานลำแรกรอคำตอบ"</span>
                            </button>
                        }
                            .into_any(),
                    )
                }
                Star::Done => {
                    Some(
                        view! {
                            <button class="chip" on:click=move |_| ui.open_ending()>
                                {mark(Mark::Star)}
                                <span>"แผนที่ดาว"</span>
                            </button>
                        }
                            .into_any(),
                    )
                }
            }}
            {move || {
                chores
                    .get()
                    .into_iter()
                    .map(|c| {
                        let id = c.id;
                        view! {
                            <button
                                class="chip"
                                class:late=c.left <= 6
                                title="ไปที่นั่น"
                                on:click=move |_| {
                                    engine::with(|g| g.attend(id));
                                }
                            >
                                {mark(if c.child { Mark::Child } else { Mark::Promise })}
                                <span>{c.text} <small>{format!("อีก {} ปี", c.left)}</small></span>
                            </button>
                        }
                    })
                    .collect_view()
            }}
            {move || {
                foes.get()
                    .into_iter()
                    .map(|(id, kind)| {
                        view! {
                            <button
                                class="chip bad"
                                title="ไปที่นั่น"
                                on:click=move |_| {
                                    engine::with(|g| {
                                        if let Some((x, y)) = g.world.foe(id).map(|f| (f.x, f.y)) {
                                            g.fly_to(x, y);
                                        }
                                    });
                                }
                            >
                                {mark(foe_mark(kind))}
                                <span>{kind.name()}</span>
                            </button>
                        }
                    })
                    .collect_view()
            }}
            {move || {
                season
                    .get()
                    .map(|(kind, left)| {
                        let (m, name, why) = match kind {
                            SeasonKind::Winter => {
                                (Mark::Snow, "เหมันต์ยาว", "เหมันต์ยาว อาหารน้อยลงทั้งโลก ใช้ไออุ่นไล่ให้จบเร็วขึ้นได้")
                            }
                            SeasonKind::Bloom => (Mark::Flower, "วสันต์ทอง", "วสันต์ทอง พืชผลดีทั้งโลก ลมหนาวจะทำให้จบเร็ว"),
                        };
                        view! {
                            <button class="chip" on:click=move |_| ui.say(why.into(), true)>
                                {mark(m)}
                                <span>{name} " " <small>{format!("อีก {left} ปี")}</small></span>
                            </button>
                        }
                    })
            }}
            {move || {
                (heat.get() >= 12)
                    .then(|| {
                        let why = if planet.get() == Planet::Ice {
                            "ดาวน้ำแข็งอุ่นขึ้น น้ำแข็งละลายเป็นที่ดินใหม่"
                        } else {
                            "ควันจากเมืองทำให้โลกร้อน ทะเลจะหนุนขึ้นเรื่อยๆ ปลูกป่าหรือใช้ลมหนาวช่วยได้"
                        };
                        view! {
                            <button class="chip" class:bad=move || { heat.get() >= 40 && planet.get() != Planet::Ice } on:click=move |_| ui.say(why.into(), true)>
                                {mark(Mark::Heat)}
                                <span>"โลกร้อน " {heat.get()} "%"</span>
                            </button>
                        }
                    })
            }}
        </div>
    }
}

#[component]
pub fn OwlTalk() -> impl IntoView {
    let ui = expect_context::<Ui>();
    view! {
        <aside class="owl" class:on=move || ui.owl.with(|o| o.is_some()) aria-live="polite">
            {move || {
                ui.owl
                    .get()
                    .map(|(_, text)| {
                        view! {
                            <button
                                aria-label="อาลักษณ์นกฮูก"
                                on:click=move |_| {
                                    engine::with(|g| {
                                        g.speak(Topic::Poke);
                                        put(ui.owl, g.owl.line.clone());
                                    });
                                }
                            >
                                {owl_icon()}
                                <p>{text}</p>
                            </button>
                        }
                    })
            }}
        </aside>
    }
}

pub fn person_card(c: PersonCard) -> impl IntoView {
    let (city, nation, on) = (c.city.id, c.nation.id, c.follow);
    let p = c.person;
    view! {
        <div class="who">
            {portrait(p.looks, c.color, c.age)}
            <div>
                <h2>{p.name}</h2>
                <p class="sub">{p.job} {format!(" อายุ {} ปี", p.years)}</p>
            </div>
        </div>
        <blockquote>{p.thought}</blockquote>
        <p class="sub">
            "อยู่เมือง"
            <button class="link" on:click=move |_| { engine::with(|g| g.pick = Some(Pick::City(city))); }>{c.city.name}</button>
            " ของ" <button class="link" on:click=move |_| { engine::with(|g| g.pick = Some(Pick::Nation(nation))); }>{c.nation.name}</button>
        </p>
        <button class="big plain" on:click=move |_| { engine::with(|g| g.follow = !g.follow); }>
            {if on { "เลิกตามไปดู" } else { "ตามไปดู" }}
        </button>
    }
}
