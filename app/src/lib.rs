//! Bioresonator app. One page, two views: the start page and the controls.
mod base;
mod canvas;
mod control;
mod demo;
mod lab;
mod muscles;
mod points;
mod sound;
mod start;

use bioreso_core::{
    protocol::{Command, CommandError, LineReader},
    screen::Page,
    Button, Lang, Sound, State, Status, Why,
};
use demo::Demo;
use leptos::{html::Canvas, prelude::*};
use std::{cell::RefCell, time::Duration};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/src/ble.js")]
extern "C" {
    fn available() -> bool;
    #[wasm_bindgen(js_name = connect)]
    fn ble_connect(on_text: &Closure<dyn FnMut(String)>, on_state: &Closure<dyn FnMut(String)>) -> js_sys::Promise;
    #[wasm_bindgen(js_name = write)]
    fn ble_write(text: &str);
    #[wasm_bindgen(js_name = disconnect)]
    fn ble_disconnect();
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    Start,
    Control,
    Lab,
    Base,
    Points,
    Muscles,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Link {
    Demo,
    Connecting,
    Device,
}

/// One point of the charts: time in seconds, resistance, current.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Point {
    pub t: f64,
    pub z: Option<u32>,
    pub ua: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Event {
    pub second: u32,
    pub state: State,
    pub why: Why,
}

/// Statuses further apart than this do not count as one stretch of time.
pub const STATUS_GAP_S: f64 = 3.0;
/// Two minutes at two reports a second.
const HISTORY: usize = 240;

#[derive(Clone, Copy)]
pub struct App {
    pub lang: RwSignal<Lang>,
    pub view: RwSignal<View>,
    pub link: RwSignal<Link>,
    pub status: RwSignal<Option<Status>>,
    pub history: RwSignal<Vec<Point>>,
    pub events: RwSignal<Vec<Event>>,
    pub notice: RwSignal<Option<(&'static str, &'static str)>>,
    pub audible: RwSignal<bool>,
    pub gate: RwSignal<bool>,
    /// The person's own records.
    pub trials: RwSignal<Vec<lab::Trial>>,
    pub active: RwSignal<Option<lab::Active>>,
    /// Body zone chosen in the lab, or handed to it by the point map.
    pub zone: RwSignal<lab::Zone>,
}

struct World {
    demo: Demo,
    mirror: canvas::Mirror,
    speaker: Option<sound::Speaker>,
    /// For listening to one signal, apart from the running demo.
    preview: Option<sound::Speaker>,
    reader: LineReader,
    frame_ms: f64,
    pinged_ms: f64,
    connected_ms: f64,
    _callbacks: Option<(Closure<dyn FnMut(String)>, Closure<dyn FnMut(String)>)>,
}

thread_local! {
    static WORLD: RefCell<World> = RefCell::new(World {
        demo: Demo::in_session(),
        mirror: canvas::Mirror::new(),
        speaker: None,
        preview: None,
        reader: LineReader::new(),
        frame_ms: now_ms(),
        pinged_ms: 0.0,
        connected_ms: 0.0,
        _callbacks: None,
    });
}

fn now_ms() -> f64 {
    window().performance().map_or(0.0, |p| p.now())
}

fn world<R>(f: impl FnOnce(&mut World) -> R) -> R {
    WORLD.with_borrow_mut(f)
}

impl App {
    fn new() -> App {
        let saved = storage().and_then(|s| s.get_item("lang").ok().flatten()).and_then(|l| Lang::parse(&l));
        App {
            lang: RwSignal::new(saved.unwrap_or_default()),
            view: RwSignal::new(View::Start),
            link: RwSignal::new(Link::Demo),
            status: RwSignal::new(None),
            history: RwSignal::new(vec![]),
            events: RwSignal::new(vec![]),
            notice: RwSignal::new(None),
            audible: RwSignal::new(false),
            gate: RwSignal::new(false),
            trials: RwSignal::new(lab::load()),
            active: RwSignal::new(None),
            zone: RwSignal::new(lab::Zone::LowerBack),
        }
    }

    pub fn t(self, uk: &'static str, en: &'static str) -> &'static str {
        self.lang.get().pick(uk, en)
    }

    pub fn is(self, state: State) -> bool {
        self.status.with(|s| s.is_some_and(|s| s.state == state))
    }

    pub fn set_lang(self, lang: Lang) {
        self.lang.set(lang);
        if let Some(s) = storage() {
            let _ = s.set_item("lang", lang.code());
        }
        if self.link.get_untracked() != Link::Connecting {
            self.send(Command::SetLang(lang));
        }
    }

    pub fn show(self, view: View) {
        self.view.set(view);
        window().scroll_to_with_x_and_y(0.0, 0.0);
    }

    pub fn send(self, command: Command) {
        self.notice.set(None);
        match self.link.get_untracked() {
            Link::Demo => {
                world(|w| w.demo.receive(&command.encode()));
                self.collect();
            }
            Link::Device => ble_write(&format!("{}\n", command.encode())),
            Link::Connecting => {}
        }
    }

    /// Something done with the hands to the demo device or its skin.
    pub fn touch(self, f: impl FnOnce(&mut Demo)) {
        if self.link.get_untracked() == Link::Demo {
            world(|w| f(&mut w.demo));
            self.collect();
        }
    }

    /// Plays one signal of the device in the app.
    pub fn hear(self, s: Sound) {
        world(|w| {
            // A new one each time, so that two signals never overlap.
            w.preview = sound::Speaker::new();
            if let Some(p) = &w.preview {
                p.play(s, 0.0);
            }
        });
    }

    pub fn press(self, b: Button) {
        self.touch(|d| d.press(b));
    }

    fn collect(self) {
        let sent = world(|w| std::mem::take(&mut w.demo.sent));
        // One signal update for the lot; the opening demo sends hundreds.
        for (t, line) in sent {
            self.line(t, &line);
        }
    }

    fn line(self, t: f64, line: &str) {
        if let Some(code) = line.strip_prefix("ERROR:") {
            if let Some(e) = CommandError::ALL.into_iter().find(|e| e.code() == code) {
                self.notice.set(Some(explain(e)));
            }
            return;
        }
        let Some(s) = Status::parse(line) else { return };
        let before = self.status.get_untracked();
        if before.is_none_or(|b| (b.state, b.why) != (s.state, s.why)) {
            self.events.update(|v| {
                v.push(Event { second: t as u32, state: s.state, why: s.why });
                if v.len() > 200 {
                    v.remove(0);
                }
            });
        }
        if self.active.with_untracked(|a| a.is_some_and(|a| !a.finished)) {
            self.active.update(|a| if let Some(a) = a { a.watch(t, &s) });
            if self.active.with_untracked(|a| a.is_some_and(|a| a.finished)) {
                self.show(View::Lab);
            }
        }
        self.history.update(|h| {
            if h.last().is_none_or(|p| t - p.t > 0.4) {
                h.push(Point { t, z: s.z_ohm, ua: s.amp_ua });
                if h.len() > HISTORY {
                    h.remove(0);
                }
            }
        });
        if before != Some(s) {
            self.status.set(Some(s));
        }
    }

    pub fn connect(self) {
        if !available() {
            self.notice.set(Some((
                "На цій сторінці Bluetooth недоступний. Встановіть Android-застосунок; демо працює й тут.",
                "Bluetooth is not available on this page. Install the Android app; the demo works here too.",
            )));
            return;
        }
        self.gate.set(true);
    }

    pub fn connect_now(self) {
        self.gate.set(false);
        self.forget();
        self.link.set(Link::Connecting);
        self.show(View::Control);
        let text = Closure::new(move |s: String| {
            let t = (now_ms() - world(|w| w.connected_ms)) / 1e3;
            let lines: Vec<_> = world(|w| s.bytes().filter_map(|b| w.reader.push(b)).collect());
            for l in lines {
                self.line(t, &l);
            }
        });
        let state = Closure::new(move |s: String| match s.as_str() {
            "connected" => {
                world(|w| w.connected_ms = now_ms());
                self.link.set(Link::Device);
                self.send(Command::SetLang(self.lang.get_untracked()));
                self.send(Command::GetStatus);
            }
            other => {
                self.back_to_demo();
                self.notice.set(Some(if other == "closed" {
                    ("З'єднання закрито. Знову показую демо.", "Disconnected. Showing the demo again.")
                } else {
                    ("Не вдалося під'єднатися. Перевірте, чи прилад увімкнено.", "Could not connect. Check that the device is on.")
                }));
            }
        });
        let _ = ble_connect(&text, &state);
        world(|w| w._callbacks = Some((text, state)));
    }

    pub fn leave(self) {
        self.send(Command::Stop);
        ble_disconnect();
        self.back_to_demo();
    }

    fn back_to_demo(self) {
        self.forget();
        self.active.set(None);
        self.link.set(Link::Demo);
        world(|w| w.demo = Demo::in_session());
        self.touch(|_| {});
    }

    fn forget(self) {
        self.status.set(None);
        self.history.set(vec![]);
        self.events.set(vec![]);
        world(|w| {
            w.mirror = canvas::Mirror::new();
            w.reader = LineReader::new();
        });
    }

    /// 30 times a second.
    fn frame(self, canvas: NodeRef<Canvas>) {
        let link = self.link.get_untracked();
        let audible = self.audible.get_untracked();
        let ping = world(|w| {
            let now = now_ms();
            // A hidden tab is woken rarely; do not try to replay hours.
            let dt = (now - w.frame_ms).clamp(0.0, 1_100.0);
            w.frame_ms = now;
            if link == Link::Demo {
                let from = w.demo.now();
                w.demo.advance((dt * 1e3) as u64);
                if audible && w.speaker.is_none() {
                    w.speaker = sound::Speaker::new();
                } else if !audible {
                    w.speaker = None;
                }
                for (at, s) in w.demo.sounds.drain(..) {
                    if let (Some(sp), true) = (&w.speaker, dt < 200.0) {
                        sp.play(s, at.saturating_sub(from) as f64 / 1e3);
                    }
                }
            }
            let due = now - w.pinged_ms > 1_000.0;
            if due {
                w.pinged_ms = now;
            }
            due
        });
        if link == Link::Demo {
            self.collect();
        }
        if ping {
            match link {
                Link::Demo => world(|w| w.demo.receive("PING")),
                Link::Device => ble_write("PING\n"),
                Link::Connecting => {}
            }
        }
        // A last tick can come after the page was switched and the canvas is gone.
        if let Some(c) = canvas.try_get_untracked().flatten() {
            let status = self.status.get_untracked();
            world(|w| match link {
                Link::Demo => {
                    let (s, p, t) = (w.demo.status(), w.demo.page(), w.demo.now());
                    w.mirror.show(&c, p, &s, t);
                }
                // The device does not send its page, only its state.
                _ => if let Some(s) = status {
                    w.mirror.show(&c, Page::Main, &s, (now_ms() * 1e3) as u64);
                },
            });
        }
    }
}

fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

fn explain(e: CommandError) -> (&'static str, &'static str) {
    match e {
        CommandError::Bad => ("Це значення поза дозволеними межами.", "This value is outside the limits."),
        CommandError::Busy => ("Спершу зупиніть сеанс.", "Stop the session first."),
        CommandError::NotReady => ("Спершу прочитайте застереження на екрані приладу.", "First read the warnings on the device screen."),
        CommandError::TooFast => ("Струм піднімається лише малими кроками.", "Current can only be raised in small steps."),
        CommandError::Resting => ("М'яз відпочиває. Додайте струм під час наступного скорочення.", "The muscle is resting. Raise the current during the next contraction."),
        CommandError::Blocked => ("Прилад заблокував вихід. Причину видно на його екрані.", "The device has blocked its output. Its screen shows why."),
        CommandError::Unsupported => ("Прилад цього не вміє.", "The device does not support this."),
    }
}

/// The device itself: its real screen, its buttons and its knob.
#[component]
pub fn Device(app: App) -> impl IntoView {
    let canvas = NodeRef::<Canvas>::new();
    canvas.on_load(|_| world(|w| w.mirror.refresh()));
    let timer = set_interval_with_handle(move || app.frame(canvas), Duration::from_millis(33));
    on_cleanup(move || if let Ok(t) = timer { t.clear() });
    let still = move || app.link.get() != Link::Demo;
    view! {
        <div class="device" class:live=move || app.is(State::Running)>
            <canvas node_ref=canvas width="320" height="240" role="img"
                aria-label=move || app.t("Екран приладу", "Device screen")></canvas>
            <div class="keys" class:asked=move || app.is(State::Confirm)>
                <button on:click=move |_| app.press(Button::Menu) disabled=still>{move || app.t("Меню", "Menu")}</button>
                <button on:click=move |_| app.press(Button::Back) disabled=still>{move || app.t("Назад", "Back")}</button>
                <div class="knob">
                    <button class="turn" on:click=move |_| app.touch(|d| d.turn(-1)) disabled=still
                        aria-label=move || app.t("Повернути ручку ліворуч", "Turn the knob left")>"−"</button>
                    <button class="cap" on:click=move |_| app.press(Button::Ok) disabled=still
                        aria-label=move || app.t("Натиснути ручку", "Press the knob")></button>
                    <button class="turn" on:click=move |_| app.touch(|d| d.turn(1)) disabled=still
                        aria-label=move || app.t("Повернути ручку праворуч", "Turn the knob right")>"+"</button>
                </div>
            </div>
        </div>
    }
}

#[component]
fn Gate(app: App) -> impl IntoView {
    view! {
        <div class="veil" role="dialog" aria-modal="true" aria-labelledby="gate-title">
            <div class="gate">
                <h2 id="gate-title">{move || app.t("Прилад не можна застосовувати, якщо є хоч щось із цього", "Do not use the device if any of these apply")}</h2>
                <ul>{move || app.lang.get().warnings().into_iter().map(|w| view! { <li>{w}</li> }).collect_view()}</ul>
                <p>{move || app.t(
                    "Вихідний каскад ще не перевірено на справжній платі. Спершу під'єднайте резистор 1 кОм, а не тіло.",
                    "The output stage has not been checked on a real board yet. Connect a 1 kΩ resistor first, not a body.")}</p>
                <div class="row">
                    <button class="main" on:click=move |_| app.connect_now()>{move || app.t("Нічого з цього, під'єднати", "None apply, connect")}</button>
                    <button on:click=move |_| app.gate.set(false)>{move || app.t("Скасувати", "Cancel")}</button>
                </div>
            </div>
        </div>
    }
}

#[component]
fn Root() -> impl IntoView {
    let app = App::new();
    app.set_lang(app.lang.get_untracked());
    Effect::new(move || {
        if let Some(e) = document().document_element() {
            let _ = e.set_attribute("lang", app.t("uk", "en"));
        }
    });
    view! {
        <header>
            <button class="name" on:click=move |_| app.show(View::Start)>{move || app.t("Біорезонатор", "Bioresonator")}</button>
            <nav>
                {[(View::Control, "Керування", "Controls"), (View::Muscles, "М'язи", "Muscles"), (View::Points, "Точки", "Points"), (View::Base, "Імпульси", "Pulses"), (View::Lab, "Лабораторія", "Lab")].map(|(v, uk, en)| view! {
                    <button aria-current=move || (app.view.get() == v).then_some("page") on:click=move |_| app.show(v)>{move || app.t(uk, en)}</button>
                })}
            </nav>
            <div class="langs" role="group" aria-label="Мова / Language">
                {[(Lang::Uk, "Укр"), (Lang::En, "Eng")].map(|(l, name)| view! {
                    <button lang=l.pick("uk", "en") aria-pressed=move || (app.lang.get() == l).to_string() on:click=move |_| app.set_lang(l)>{name}</button>
                })}
            </div>
        </header>
        <Show when=move || app.notice.get().is_some()>
            <div class="notice" role="status">
                <span>{move || app.notice.get().map(|(uk, en)| app.t(uk, en))}</span>
                <button on:click=move |_| app.notice.set(None)>{move || app.t("Закрити", "Close")}</button>
            </div>
        </Show>
        <main>
            {move || match app.view.get() {
                View::Start => view! { <start::Start app/> }.into_any(),
                View::Base => view! { <base::Base app/> }.into_any(),
                View::Points => view! { <points::Points app/> }.into_any(),
                View::Muscles => view! { <muscles::Muscles app/> }.into_any(),
                View::Lab => view! { <lab::Lab app/> }.into_any(),
                View::Control => view! { <control::Control app/> }.into_any(),
            }}
        </main>
        <Show when=move || app.gate.get()><Gate app/></Show>
    }
}

#[wasm_bindgen(start)]
pub fn run() {
    console_error_panic_hook::set_once();
    if let Some(e) = document().get_element_by_id("wait") {
        e.remove();
    }
    leptos::mount::mount_to_body(Root);
}
