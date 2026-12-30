//! Bioresonator app: the shared state, the link to the device or to the demo,
//! and the frame around the views.
mod atlas;
mod base;
mod blind;
mod breath;
mod care;
mod body;
mod canvas;
mod control;
mod demo;
mod device;
mod lab;
mod listen;
mod muscles;
mod needs;
mod points;
mod sound;
mod start;
mod notes;
mod record;
mod studied;
mod tour;
mod viewer;

use bioreso_core::{
    pairing::{Key, Signer},
    protocol::{parse_reading, Command, CommandError, LineReader},
    screen::Page,
    Button, Lang, Mode, Sound, State, Status, Why,
};
use demo::Demo;
use leptos::{html::Canvas, prelude::*};
use std::cell::RefCell;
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
    Breath,
    More,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Link {
    Demo,
    Connecting,
    Device,
}

/// How far the phone and the device got with the code on its screen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pair {
    /// Waiting for the device to make a code.
    Asking,
    Enter,
    /// The answer has been sent.
    Checking,
    Wrong,
    /// A session is running: no codes then.
    Busy,
    /// Too many wrong answers.
    Wait,
    /// Firmware from before the codes.
    Old,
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

/// The same text in Ukrainian and in English.
pub type Both = (&'static str, &'static str);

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
    pub notice: RwSignal<Option<Both>>,
    pub audible: RwSignal<bool>,
    pub gate: RwSignal<bool>,
    /// Nothing once the device obeys this phone.
    pub pair: RwSignal<Option<Pair>>,
    /// The person's own records.
    pub trials: RwSignal<Vec<lab::Trial>>,
    pub active: RwSignal<Option<lab::Active>>,
    pub notes: RwSignal<Vec<notes::Note>>,
    pub diary: RwSignal<lab::Diary>,
    /// Two modes under comparison, with their names kept secret.
    pub blind: RwSignal<Option<blind::Blind>>,
    /// The muscle page shows the reading rather than the programs.
    pub reading: RwSignal<bool>,
    /// Body zone chosen in the lab, or handed to it by the point map.
    pub zone: RwSignal<lab::Zone>,
    /// Opens more places for current. Off after every reload.
    pub clinician: RwSignal<bool>,
    /// The guided demo, while it runs.
    pub tour: RwSignal<Option<tour::Run>>,
}

type OnText = Closure<dyn FnMut(String)>;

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
    /// Signs what goes to a real device. Kept over a lost connection.
    signer: Option<Signer>,
    nonce: u32,
    salt: u32,
    /// Kept alive for as long as the link may call them.
    _callbacks: Option<(OnText, OnText)>,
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
        signer: None,
        nonce: 0,
        salt: 0,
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
        let saved = own_storage().and_then(|s| s.get_item("lang").ok().flatten()).and_then(|l| Lang::parse(&l));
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
            pair: RwSignal::new(None),
            trials: RwSignal::new(lab::load()),
            active: RwSignal::new(None),
            notes: RwSignal::new(notes::load()),
            diary: RwSignal::new(lab::Diary::Trials),
            blind: RwSignal::new(blind::load()),
            reading: RwSignal::new(false),
            zone: RwSignal::new(lab::Zone::LowerBack),
            clinician: RwSignal::new(false),
            tour: RwSignal::new(None),
        }
    }

    pub fn t(self, uk: &'static str, en: &'static str) -> &'static str {
        self.lang.get().pick(uk, en)
    }

    pub fn say(self, (uk, en): Both) -> &'static str { self.t(uk, en) }

    /// The program, unless it is a secret for now.
    pub fn mode(self) -> Option<Mode> { self.status.with(|s| s.filter(|s| !s.hidden).map(|s| s.mode)) }

    pub fn hidden(self) -> bool { self.status.with(|s| s.is_some_and(|s| s.hidden)) }

    pub fn english(self) -> bool { self.lang.get() == Lang::En }

    pub fn is(self, state: State) -> bool {
        self.status.with(|s| s.is_some_and(|s| s.state == state))
    }

    pub fn set_lang(self, lang: Lang) {
        self.lang.set(lang);
        if let Some(s) = own_storage() {
            let _ = s.set_item("lang", lang.code());
        }
        if self.link.get_untracked() != Link::Connecting {
            self.send(Command::SetLang(lang));
        }
    }

    pub fn show(self, view: View) {
        // The session on the opening picture is only a picture. Left running,
        // it would keep every setting on the other pages locked.
        if self.view.get_untracked() == View::Start && view != View::Start && self.link.get_untracked() == Link::Demo
            && self.status.with_untracked(|s| s.is_some_and(|s| s.state != State::Idle)) {
            self.send(Command::Stop);
        }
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
            Link::Device => self.signed(&command.encode()),
            Link::Connecting => {}
        }
    }

    /// Until the phone is paired only its answer to the code may go out: each
    /// line signed wrongly counts as a guess. A stop needs no signature.
    fn signed(self, command: &str) {
        let line = match self.pair.get_untracked() {
            None => world(|w| w.signer.as_mut().map(|s| s.sign(command))),
            Some(_) => None,
        };
        match line {
            Some(l) => ble_write(&format!("{l}\n")),
            None if command == "STOP" => ble_write("STOP\n"),
            None => {}
        }
    }

    /// Asks the device to show a code.
    pub fn hello(self) {
        self.pair.set(Some(Pair::Asking));
        let nonce = world(|w| {
            w.nonce = (js_sys::Math::random() * 2f64.powi(32)) as u32;
            w.signer = None;
            w.nonce
        });
        ble_write(&format!("HELLO:{nonce:08x}\n"));
    }

    pub fn answer(self, code: u32) {
        let line = world(|w| {
            let mut signer = Signer::new(Key::new(code, w.nonce, w.salt));
            let line = signer.sign("GET_STATUS");
            w.signer = Some(signer);
            line
        });
        self.pair.set(Some(Pair::Checking));
        ble_write(&format!("{line}\n"));
    }

    /// What the device says before it obeys. True if the line was about that.
    fn pairing(self, line: &str) -> bool {
        if let Some(salt) = line.strip_prefix("CODE:").and_then(|s| u32::from_str_radix(s, 16).ok()) {
            world(|w| w.salt = salt);
            self.pair.set(Some(Pair::Enter));
            return true;
        }
        let error = line.strip_prefix("ERROR:").and_then(|c| CommandError::ALL.into_iter().find(|e| e.code() == c));
        let next = match (self.pair.get_untracked(), error) {
            // The device was switched off and on, and has forgotten this phone.
            (None, Some(CommandError::Locked)) if self.link.get_untracked() == Link::Device => {
                self.hello();
                return true;
            }
            (None, _) => return false,
            (_, None) => {
                // A status comes only to a phone that was believed.
                if self.pair.get_untracked() == Some(Pair::Checking) && Status::parse(line).is_some() {
                    self.pair.set(None);
                    self.send(Command::SetLang(self.lang.get_untracked()));
                }
                return false;
            }
            (Some(Pair::Asking), Some(CommandError::Bad)) => Pair::Old,
            (_, Some(CommandError::Busy)) => Pair::Busy,
            (_, Some(CommandError::TooFast)) => Pair::Wait,
            (Some(Pair::Checking), Some(CommandError::Locked)) => Pair::Wrong,
            (Some(p), _) => p,
        };
        self.pair.set(Some(next));
        true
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

    /// Moves the current switch of the demo device.
    pub fn switch(self, strong: bool) {
        self.touch(|d| d.switch(strong));
    }

    /// Replaces the demo device with one whose skin has just dried out.
    pub fn dry_out(self) {
        if self.link.get_untracked() == Link::Demo {
            self.history.update(Vec::clear);
            self.touch(|d| *d = demo::Demo::dried_out());
        }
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
        if self.pairing(line) {
            return;
        }
        if let Some(code) = line.strip_prefix("ERROR:") {
            if let Some(e) = CommandError::ALL.into_iter().find(|e| e.code() == code) {
                self.notice.set(Some(explain(e)));
            }
            return;
        }
        // Between statuses only the reading itself is sent.
        if let Some(r) = line.strip_prefix("EMG:").and_then(parse_reading) {
            self.status.update(|s| if let Some(s) = s { if s.state == State::Listening { s.muscle = Some(r) } });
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
                if world(|w| w.signer.is_some()) {
                    self.pair.set(None);
                    self.send(Command::GetStatus);
                } else {
                    self.hello();
                }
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
        self.pair.set(None);
        self.link.set(Link::Demo);
        world(|w| w.demo = Demo::in_session());
        self.touch(|_| {});
    }

    /// A new demo device, as on the first visit.
    fn fresh_demo(self) {
        self.forget();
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
                Link::Device => self.signed("PING"),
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

/// Where the person's records are kept: their own store, or the temporary
/// one while the guided demo runs.
fn storage() -> Option<web_sys::Storage> {
    if tour::TEMP.get() { window().session_storage().ok().flatten() } else { own_storage() }
}

fn own_storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

fn explain(e: CommandError) -> Both {
    match e {
        CommandError::Bad => ("Це значення поза дозволеними межами.", "This value is outside the limits."),
        CommandError::Busy => ("Спершу зупиніть сеанс.", "Stop the session first."),
        CommandError::NotReady => ("Спершу прочитайте застереження на екрані приладу.", "First read the warnings on the device screen."),
        CommandError::TooFast => ("Струм піднімається лише малими кроками.", "Current can only be raised in small steps."),
        CommandError::Resting => ("М'яз відпочиває. Додайте струм під час наступного скорочення.", "The muscle is resting. Raise the current during the next contraction."),
        CommandError::Blocked => ("Прилад заблокував вихід. Причину видно на його екрані.", "The device has blocked its output. Its screen shows why."),
        CommandError::Unsupported => ("Прилад цього не вміє.", "The device does not support this."),
        CommandError::Locked => ("Прилад не слухає цей телефон: потрібен код з його екрана.", "The device does not obey this phone: it needs the code on its screen."),
    }
}

/// The five places of the app, always at hand. The rest is under the last one.
const TABS: [(View, &str, Both); 5] = [
    (View::Start, "M4 11L12 4L20 11V20H4Z", ("Головна", "Home")),
    (View::Points, "M12 21C7 15 5 12 5 9.5A7 7 0 0 1 19 9.5C19 12 17 15 12 21ZM12 7V12M9.5 9.5H14.5", ("Точки", "Points")),
    (View::Muscles, "M3 12H7L10 5L14 19L17 12H21", ("М'язи", "Muscles")),
    (View::Control, "M7 3H17V21H7ZM9.5 6.5H14.5V11H9.5ZM12 15V17", ("Прилад", "Device")),
    (View::More, "M4 7H20M4 12H20M4 17H20", ("Ще", "More")),
];

impl View {
    /// Under which of the tabs the page is found.
    fn tab(self) -> View {
        match self { View::Base | View::Lab | View::Breath => View::More, v => v }
    }

    fn code(self) -> &'static str {
        match self {
            View::Start => "start", View::Points => "points", View::Muscles => "muscles", View::Control => "control",
            View::More => "more", View::Base => "base", View::Lab => "lab", View::Breath => "breath",
        }
    }
}

/// Details that a first-time visitor can leave closed.
#[component]
pub fn Fold(app: App, title: Both, children: Children) -> impl IntoView {
    view! { <details class="fold"><summary>{move || app.say(title)}</summary><div>{children()}</div></details> }
}

/// Big buttons that say where they lead.
#[component]
pub fn Doors<const N: usize>(app: App, doors: [(View, Both, Both); N]) -> impl IntoView {
    view! {
        <div class="doors">{doors.map(|(v, name, what)| view! {
            <button on:click=move |_| app.show(v)><strong>{move || app.say(name)}</strong><span>{move || app.say(what)}</span></button>
        })}</div>
    }
}

#[component]
fn More(app: App) -> impl IntoView {
    view! {
        <section class="page">
            <h1>{move || app.t("Ще", "More")}</h1>
            <Doors app doors=[
                (View::Lab, ("Щоденник", "Diary"), ("Замітки на точках тіла й порівняння самопочуття", "Notes on places of the body and how you feel after a session")),
                (View::Breath, ("Повільне дихання", "Slow breathing"), ("Таймер на 6 вдихів за хвилину, без струму", "A timer for 6 breaths a minute, no current")),
                (View::Base, ("Імпульси з досліджень", "Pulses from research"), ("Які струми пробували вчені, та імітація іншого приладу", "Which currents researchers tried, and imitating another device")),
            ]/>
            <button class="wide" on:click=move |_| app.start_tour(false)>{move || app.t("Демо: застосунок покаже себе сам", "Demo: the app shows itself")}</button>
            <p class="small">{move || app.t("Версія ", "Version ")}{env!("CARGO_PKG_VERSION")}</p>
        </section>
    }
}

#[component]
fn Root() -> impl IntoView {
    let app = App::new();
    app.set_lang(app.lang.get_untracked());
    // ?demo=1 starts the guided demo; ?demo=fast runs it quickly, for tests.
    let search = window().location().search().unwrap_or_default();
    if let Some(v) = search.trim_start_matches('?').split('&').find_map(|p| p.strip_prefix("demo=")) {
        let fast = v == "fast";
        set_timeout(move || app.start_tour(fast), std::time::Duration::from_millis(0));
    }
    Effect::new(move || {
        if let Some(e) = document().document_element() {
            let _ = e.set_attribute("lang", app.t("uk", "en"));
        }
    });
    view! {
        <header>
            <button class="name" on:click=move |_| app.show(View::Start)>{move || app.t("Біорезонатор", "Bioresonator")}</button>
            <div class="langs" role="group" aria-label="Мова / Language">
                {[(Lang::Uk, "Укр"), (Lang::En, "Eng")].map(|(l, name)| view! {
                    <button lang=l.pick("uk", "en") aria-pressed=move || (app.lang.get() == l).to_string() on:click=move |_| app.set_lang(l)>{name}</button>
                })}
            </div>
        </header>
        <Show when=move || app.notice.get().is_some()>
            <div class="notice" role="status">
                <span>{move || app.notice.get().map(|n| app.say(n))}</span>
                <button on:click=move |_| app.notice.set(None)>{move || app.t("Закрити", "Close")}</button>
            </div>
        </Show>
        <nav>
            {TABS.map(|(v, icon, name)| view! {
                <button aria-current=move || (app.view.get().tab() == v).then_some("page") on:click=move |_| app.show(v)>
                    <svg viewBox="0 0 24 24" aria-hidden="true"><path d=icon/></svg><span>{move || app.say(name)}</span></button>
            })}
        </nav>
        <main data-view=move || app.view.get().code()>
            {move || match app.view.get() {
                View::Start => view! { <start::Start app/> }.into_any(),
                View::Base => view! { <base::Base app/> }.into_any(),
                View::Points => view! { <points::Points app/> }.into_any(),
                View::Muscles => view! { <muscles::Muscles app/> }.into_any(),
                View::Lab => view! { <lab::Lab app/> }.into_any(),
                View::Breath => view! { <breath::Breath app/> }.into_any(),
                View::Control => view! { <control::Control app/> }.into_any(),
                View::More => view! { <More app/> }.into_any(),
            }}
        </main>
        <Show when=move || app.gate.get()><device::Gate app/></Show>
        <Show when=move || app.pair.get().is_some()><device::Code app/></Show>
        <Show when=move || app.tour.with(Option::is_some)><tour::Panel app/></Show>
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
