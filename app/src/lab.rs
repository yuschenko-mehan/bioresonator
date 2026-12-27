//! Mini lab: a personal journal that compares modes, one body zone at a time.
//!
//! It is built to resist wishful thinking. Every zone has a "no current"
//! option to compare against, the next mode is suggested by how rarely it was
//! tried, and no mode is called better until a permutation test agrees.
use crate::{App, View, STATUS_GAP_S};
use bioreso_core::{protocol::{Command, Ma}, Lang, Mode, State, Status};
use leptos::prelude::*;

macro_rules! named {
    ($name:ident { $($v:ident = $code:literal, $uk:literal, $en:literal);+ $(;)? }) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum $name { $($v),+ }
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$v),+];
            pub const fn code(self) -> &'static str { match self { $($name::$v => $code),+ } }
            pub const fn title(self, l: Lang) -> &'static str { match self { $($name::$v => l.pick($uk, $en)),+ } }
            pub fn parse(s: &str) -> Option<Self> { Self::ALL.iter().copied().find(|v| v.code() == s) }
        }
    };
}

// Head, neck, chest and abdomen are absent on purpose.
named!(Zone {
    Shoulder = "shoulder", "Плече", "Shoulder";
    Forearm = "forearm", "Передпліччя", "Forearm";
    LowerBack = "lower_back", "Поперек", "Lower back";
    Thigh = "thigh", "Стегно", "Thigh";
    Knee = "knee", "Коліно", "Knee";
    Calf = "calf", "Литка", "Calf";
    Foot = "foot", "Стопа", "Foot";
});

// All of them: 0 is none, 10 is the worst imaginable.
named!(Measure {
    Pain = "pain", "Біль", "Pain";
    Tension = "tension", "Напруга м'язів", "Muscle tension";
    Fatigue = "fatigue", "Втома", "Fatigue";
});

/// A mode, or a session with the electrodes on and the current at zero.
pub type Arm = Option<Mode>;
pub const ARMS: [Arm; 5] = [None, Some(Mode::S1), Some(Mode::M1), Some(Mode::M2), Some(Mode::M3)];

pub fn arm_code(a: Arm) -> &'static str { a.map_or("none", Mode::code) }
fn arm_title(a: Arm, l: Lang) -> &'static str { a.map_or(l.pick("Без струму", "No current"), Mode::code) }
fn arm_parse(s: &str) -> Option<Arm> { ARMS.into_iter().find(|a| arm_code(*a) == s) }

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Trial {
    /// Milliseconds since 1970.
    pub at: f64,
    pub zone: Zone,
    pub measure: Measure,
    pub arm: Arm,
    pub width_us: u16,
    pub hz: u16,
    pub peak_ua: u32,
    pub seconds: u32,
    pub z_first: u32,
    pub z_last: u32,
    pub before: u8,
    pub after: u8,
}

pub const HEADER: &str = "time_ms,zone,measure,mode,width_us,hz,peak_ma,seconds,z_first_ohm,z_last_ohm,before,after";

impl Trial {
    /// Positive means it got better.
    pub fn gain(&self) -> f64 { self.before as f64 - self.after as f64 }

    pub fn row(&self) -> String {
        format!("{},{},{},{},{},{},{},{},{},{},{},{}", self.at as u64, self.zone.code(), self.measure.code(), arm_code(self.arm),
            self.width_us, self.hz, Ma(self.peak_ua), self.seconds, self.z_first, self.z_last, self.before, self.after)
    }

    pub fn from_row(row: &str) -> Option<Trial> {
        let f: Vec<&str> = row.trim().split(',').collect();
        let score = |s: &str| s.parse::<u8>().ok().filter(|v| *v <= 10);
        (f.len() == 12).then_some(())?;
        Some(Trial {
            at: f[0].parse::<u64>().ok()? as f64,
            zone: Zone::parse(f[1])?,
            measure: Measure::parse(f[2])?,
            arm: arm_parse(f[3])?,
            width_us: f[4].parse().ok()?,
            hz: f[5].parse().ok()?,
            peak_ua: (f[6].parse::<f64>().ok()? * 1e3).round() as u32,
            seconds: f[7].parse().ok()?,
            z_first: f[8].parse().ok()?,
            z_last: f[9].parse().ok()?,
            before: score(f[10])?,
            after: score(f[11])?,
        })
    }
}

impl Active {
    pub fn new(trial: Trial, blind: bool) -> Active { Active { trial, finished: false, blind, shown: false, last_t: 0.0 } }
}

/// A trial that has been set up and is waiting for, or in, its session.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Active {
    pub trial: Trial,
    pub finished: bool,
    /// Only the app knows the mode. Turned off when the device has shown it.
    pub blind: bool,
    pub shown: bool,
    last_t: f64,
}

impl Active {
    /// Follows the session through the same status lines the screen shows.
    pub fn watch(&mut self, t: f64, s: &Status) {
        if self.finished {
            return;
        }
        self.shown |= self.blind && !s.hidden;
        match s.state {
            State::Running => {
                let dt = t - self.last_t;
                if self.last_t > 0.0 && dt > 0.0 && dt < STATUS_GAP_S {
                    self.trial.seconds += (dt * 1_000.0) as u32; // milliseconds until saved
                }
                self.last_t = t;
                self.trial.peak_ua = self.trial.peak_ua.max(s.amp_ua);
                (self.trial.width_us, self.trial.hz) = (s.width_us, s.hz);
                if let Some(z) = s.z_ohm {
                    if self.trial.z_first == 0 {
                        self.trial.z_first = z;
                    }
                    self.trial.z_last = z;
                }
            }
            State::Idle | State::Fault if self.last_t > 0.0 => self.finished = true,
            _ => self.last_t = if self.last_t > 0.0 { t } else { 0.0 },
        }
    }

    pub fn save(mut self, after: u8) -> Trial {
        self.trial.seconds /= 1_000;
        self.trial.after = after;
        self.trial
    }

    /// A "no current" session with current, or the reverse, proves nothing.
    pub fn is_valid(&self) -> bool {
        self.trial.seconds >= 60_000 && (self.trial.arm.is_none() == (self.trial.peak_ua == 0))
    }
}

pub const NEEDED: usize = 5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Verdict {
    TooFew,
    NoDifference,
    Better,
    Worse,
}

pub fn mean(v: &[f64]) -> f64 {
    if v.is_empty() { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 }
}

pub fn random(seed: &mut u32) -> u32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    *seed
}

/// Four modes are compared with one control.
const ONE_OF_FOUR: f64 = 0.05 / 4.0;

/// Two-sided permutation test: how often would shuffled labels give a gap this
/// large? `limit` is the chance of a false alarm that is accepted.
pub fn verdict(arm: &[f64], control: &[f64], limit: f64) -> Verdict {
    if arm.len() < NEEDED || control.len() < NEEDED {
        return Verdict::TooFew;
    }
    let gap = mean(arm) - mean(control);
    let mut all: Vec<f64> = arm.iter().chain(control).copied().collect();
    let (mut seed, rounds) = (0x9E37_79B9u32, 8_000);
    let mut as_large = 1;
    for _ in 0..rounds {
        for i in (1..all.len()).rev() {
            all.swap(i, random(&mut seed) as usize % (i + 1));
        }
        let (a, b) = all.split_at(arm.len());
        as_large += ((mean(a) - mean(b)).abs() >= gap.abs() - 1e-9) as u32;
    }
    if as_large as f64 / (rounds + 1) as f64 >= limit {
        Verdict::NoDifference
    } else if gap > 0.0 {
        Verdict::Better
    } else {
        Verdict::Worse
    }
}

fn gains(all: &[Trial], zone: Zone, measure: Measure, arm: Arm) -> Vec<f64> {
    all.iter().filter(|t| (t.zone, t.measure, t.arm) == (zone, measure, arm)).map(Trial::gain).collect()
}

/// The least-tried option; ties are broken by chance, not by preference.
pub fn suggest(all: &[Trial], zone: Zone, measure: Measure, mut seed: u32) -> Arm {
    let count = |a| gains(all, zone, measure, a).len();
    let least = ARMS.into_iter().map(count).min().unwrap_or(0);
    let open: Vec<Arm> = ARMS.into_iter().filter(|a| count(*a) == least).collect();
    seed = seed.max(1);
    random(&mut seed);
    open[random(&mut seed) as usize % open.len()]
}

/// Invented records, always labelled as such on the screen.
pub fn example() -> Vec<Trial> {
    const DATA: [(Arm, &[(u8, u8)]); 5] = [
        (None, &[(6, 5), (5, 5), (7, 6), (6, 6), (5, 4), (6, 5)]),
        (Some(Mode::S1), &[(6, 3), (7, 3), (5, 2), (6, 2), (7, 4), (6, 3)]),
        (Some(Mode::M1), &[(6, 5), (5, 3), (7, 6), (6, 4), (5, 5)]),
        (Some(Mode::M2), &[(6, 4), (7, 6), (5, 4)]),
        (Some(Mode::M3), &[(6, 5), (5, 4)]),
    ];
    let mut out = vec![];
    for (arm, scores) in DATA {
        let (width_us, hz) = arm.unwrap_or(Mode::S1).preset();
        for (before, after) in scores {
            out.push(Trial {
                at: 0.0, zone: Zone::LowerBack, measure: Measure::Tension, arm, width_us, hz,
                peak_ua: if arm.is_some() { 6_000 } else { 0 }, seconds: 600, z_first: 4_200, z_last: 2_900, before: *before, after: *after,
            });
        }
    }
    out
}

pub fn load() -> Vec<Trial> {
    let text = crate::storage().and_then(|s| s.get_item("lab").ok().flatten()).unwrap_or_default();
    text.lines().filter_map(Trial::from_row).collect()
}

fn table(all: &[Trial]) -> String {
    all.iter().fold(HEADER.to_string(), |s, t| s + "\n" + &t.row())
}

/// False if the browser refused to keep the journal.
pub fn store(all: &[Trial]) -> bool {
    crate::storage().is_some_and(|s| s.set_item("lab", &table(all)).is_ok())
}

pub const SHAPES: [(Zone, &str); 13] = [
    (Zone::Shoulder, "M62 104q-22 2-26 26l-4 40h26l10-30z"),
    (Zone::Shoulder, "M178 104q22 2 26 26l4 40h-26l-10-30z"),
    (Zone::Forearm, "M31 176h26l-8 66h-22z"),
    (Zone::Forearm, "M209 176h-26l8 66h22z"),
    (Zone::LowerBack, "M76 196h88l6 48h-100z"),
    (Zone::Thigh, "M70 250h48l-4 84h-38z"),
    (Zone::Thigh, "M170 250h-48l4 84h38z"),
    (Zone::Knee, "M77 340h36l-1 30h-34z"),
    (Zone::Knee, "M163 340h-36l1 30h34z"),
    (Zone::Calf, "M77 376h35l-6 74h-22z"),
    (Zone::Calf, "M163 376h-35l6 74h22z"),
    (Zone::Foot, "M83 456h24l2 26h-34z"),
    (Zone::Foot, "M157 456h-24l-2 26h34z"),
];

/// A person seen from behind. Zones are buttons; the hatched parts are not.
#[component]
pub fn Body(app: App, zone: RwSignal<Zone>, off: Signal<bool>) -> impl IntoView {
    view! {
        <svg class="body" viewBox="0 0 240 490" role="img" aria-label=move || app.t("Зони тіла, вигляд ззаду", "Body zones, seen from behind")>
            <defs><pattern id="no" width="8" height="8" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><rect width="8" height="8" class="flesh"/><rect width="3" height="8" class="no"/></pattern></defs>
            <g fill="url(#no)">
                <ellipse cx="120" cy="42" rx="27" ry="34"/>
                <path d="M106 74h28v24h-28z"/>
                <path d="M68 102h104l-6 88h-92z"/>
            </g>
            <path class="flesh" d="M27 246h20l-2 28h-18zM213 246h-20l2 28h18z"/>
            {SHAPES.map(|(z, d)| view! {
                <path d=d class="zone" class:on=move || zone.get() == z on:click=move |_| if !off.get() { zone.set(z) }/>
            })}
        </svg>
    }
}

#[component]
pub fn Score(app: App, id: &'static str, value: RwSignal<u8>) -> impl IntoView {
    view! {
        <input id=id type="range" min="0" max="10" prop:value=move || value.get()
            on:input:target=move |e| value.set(e.target().value().parse().unwrap_or(5))/>
        <p class="ends"><span>{move || app.t("0, немає", "0, none")}</span><span>{move || app.t("10, найгірше", "10, the worst")}</span></p>
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Diary {
    Notes,
    Trials,
    Blind,
}

/// The diary: notes on places of the body, and trials that compare modes.
#[component]
pub fn Lab(app: App) -> impl IntoView {
    // The other pages must not name the mode of a blind session under way.
    let secret = Memo::new(move |_| app.active.with(|a| a.is_some_and(|a| a.blind)));
    let tab = Memo::new(move |_| if secret.get() { Diary::Blind } else { app.diary.get() });
    view! {
        <div class="pick tabs" role="group">{[
            (Diary::Notes, "Мої точки", "My points"), (Diary::Trials, "Порівняння режимів", "Compare modes"), (Diary::Blind, "Сліпе порівняння", "Blind comparison"),
        ].map(|(d, uk, en)| view! {
            <button aria-pressed=move || (tab.get() == d).to_string() disabled=move || secret.get() && d != Diary::Blind on:click=move |_| app.diary.set(d)>{move || app.t(uk, en)}</button>
        })}</div>
        {move || match tab.get() {
            Diary::Notes => view! { <crate::notes::Notes app/> }.into_any(),
            Diary::Trials => view! { <Trials app/> }.into_any(),
            Diary::Blind => view! { <crate::blind::Compare app/> }.into_any(),
        }}
    }
}

#[component]
fn Trials(app: App) -> impl IntoView {
    let zone = app.zone;
    let measure = RwSignal::new(Measure::Tension);
    let arm = RwSignal::new(None::<Arm>);
    let before = RwSignal::new(5u8);
    let after = RwSignal::new(5u8);
    let removed = RwSignal::new(None::<(usize, Trial)>);
    let copied = RwSignal::new(false);
    let sample = Memo::new(move |_| app.trials.with(|t| t.is_empty()));
    let shown = Memo::new(move |_| if sample.get() { example() } else { app.trials.get() });
    let active = Memo::new(move |_| app.active.with(|a| a.is_some_and(|a| !a.finished)));
    let done = Memo::new(move |_| app.active.with(|a| a.filter(|a| a.finished)));
    let off = Signal::derive(move || app.active.with(|a| a.is_some()));

    let begin = move |_| {
        let chosen = arm.get().unwrap_or_else(|| app.trials.with(|t| suggest(t, zone.get(), measure.get(), js_sys::Date::now() as u32)));
        let mode = chosen.unwrap_or(Mode::S1);
        let (width_us, hz) = mode.preset();
        app.send(Command::SetMode(mode));
        app.active.set(Some(Active::new(Trial {
                at: js_sys::Date::now(), zone: zone.get(), measure: measure.get(), arm: chosen, width_us, hz,
                peak_ua: 0, seconds: 0, z_first: 0, z_last: 0, before: before.get(), after: 0,
        }, false)));
        after.set(before.get());
        app.show(View::Control);
    };
    let finish = move |a: Active| {
        app.active.set(None);
        // Ratings of a simulated skin must never mix with a person's own.
        if app.link.get_untracked() == crate::Link::Demo {
            app.notice.set(Some(("Це було демо, тому запис не збережено.", "That was the demo, so nothing was saved.")));
            return;
        }
        app.trials.update(|t| t.push(a.save(after.get_untracked())));
        if !app.trials.with_untracked(|t| store(t)) {
            app.notice.set(Some(("Телефон не зберіг журнал. Скопіюйте його кнопкою «Копіювати CSV».", "The phone did not keep the journal. Copy it with “Copy CSV”.")));
        }
    };

    view! {
        <section class="lab">
            <div class="who">
                <h1>{move || app.t("Порівняння режимів", "Compare modes")}</h1>
                <p>{move || app.t(
                    "Порівнюйте режими на собі: оцініть самопочуття до й після сеансу, і журнал покаже різницю для кожної зони.",
                    "Compare modes on yourself: rate how you feel before and after a session, and the journal shows the difference for each zone.")}</p>
                <Body app zone off/>
                <p class="small">{move || app.t("Смугасте: сюди електроди ставити не можна.", "Striped: never place electrodes here.")}</p>
            </div>

            <div class="setup">
                {move || match (done.get(), active.get()) {
                    (Some(a), _) => view! {
                        <h2><label for="after">{move || app.t("Як тепер?", "How is it now?")}" "{move || a.trial.measure.title(app.lang.get())}<output>{move || after.get()}</output></label></h2>
                        <Score app id="after" value=after/>
                        <p>{move || app.t("До сеансу було", "Before the session it was")}" "{a.trial.before}"."</p>
                        {if a.is_valid() {
                            view! { <button class="main" on:click=move |_| finish(a)>{move || app.t("Записати", "Save")}</button> }.into_any()
                        } else {
                            view! { <p>{move || app.t(
                                "Цей сеанс не підходить для порівняння: він тривав менше хвилини або струм не відповідав вибору.",
                                "This session cannot be compared: it was under a minute, or the current did not match the choice.")}</p> }.into_any()
                        }}
                        <button on:click=move |_| app.active.set(None)>{move || app.t("Не записувати", "Discard")}</button>
                    }.into_any(),
                    (_, true) => view! {
                        <h2>{move || app.t("Дослід триває", "Trial in progress")}</h2>
                        <p>{move || app.t("Запустіть сеанс і доведіть його до кінця. Потім поверніться сюди й оцініть самопочуття.", "Start the session and let it finish. Then come back here and rate how you feel.")}</p>
                        <button class="main" on:click=move |_| app.show(View::Control)>{move || app.t("До приладу", "Go to the device")}</button>
                        <button on:click=move |_| app.active.set(None)>{move || app.t("Скасувати дослід", "Cancel the trial")}</button>
                    }.into_any(),
                    _ => view! {
                        <h2>{move || app.t("Новий дослід", "New trial")}</h2>
                        <h3>{move || app.t("Зона", "Zone")}</h3>
                        <div class="pick">{Zone::ALL.iter().map(|z| view! {
                            <button aria-pressed=move || (zone.get() == *z).to_string() on:click=move |_| zone.set(*z)>{move || z.title(app.lang.get())}</button>
                        }).collect_view()}</div>
                        <h3>{move || app.t("Що відстежувати", "What to track")}</h3>
                        <div class="pick">{Measure::ALL.iter().map(|m| view! {
                            <button aria-pressed=move || (measure.get() == *m).to_string() on:click=move |_| measure.set(*m)>{move || m.title(app.lang.get())}</button>
                        }).collect_view()}</div>
                        <h3>{move || app.t("Режим", "Mode")}</h3>
                        <div class="pick">
                            <button aria-pressed=move || arm.get().is_none().to_string() on:click=move |_| arm.set(None)>{move || app.t("Обрати за мене", "Choose for me")}</button>
                            {ARMS.map(|a| view! {
                                <button aria-pressed=move || (arm.get() == Some(a)).to_string() on:click=move |_| arm.set(Some(a))>{move || arm_title(a, app.lang.get())}</button>
                            })}
                        </div>
                        <h3><label for="before">{move || app.t("Зараз", "Right now")}<output>{move || before.get()}</output></label></h3>
                        <Score app id="before" value=before/>
                        // The mode can only be set while the device is idle, so a trial
                        // begun during a session would measure the wrong mode.
                        <button class="main" disabled=move || !app.is(State::Idle) on:click=begin>{move || app.t("Почати дослід", "Begin the trial")}</button>
                        <Show when=move || !app.is(State::Idle)>
                            <p class="sent">{move || app.t("Прилад зараз зайнятий.", "The device is busy.")}" "
                                <button on:click=move |_| app.send(Command::Stop)>{move || app.t("Зупинити сеанс", "Stop the session")}</button></p>
                        </Show>
                        <p class="small">{move || app.t(
                            "Обидва електроди ставте поруч в одній зоні, ніколи не з різних боків тіла. «Без струму» потрібен, щоб відрізнити дію приладу від звичайного відпочинку.",
                            "Place both electrodes side by side in one zone, never on opposite sides of the body. “No current” separates the device's effect from plain rest.")}</p>
                    }.into_any(),
                }}
            </div>

            <div class="found">
                <h2>{move || zone.get().title(app.lang.get())}": "{move || measure.get().title(app.lang.get()).to_lowercase()}</h2>
                <Show when=move || sample.get()><p class="sample">{move || app.t("Приклад із вигаданими числами. Зникне після вашого першого запису.", "Example with invented numbers. It goes away after your first record.")}</p></Show>
                <p>{move || app.t("На скільки балів стало легше після сеансу", "Points of relief after a session")}</p>
                <ul class="arms">{ARMS.map(|a| {
                    let g = Memo::new(move |_| shown.with(|t| gains(t, zone.get(), measure.get(), a)));
                    let v = Memo::new(move |_| (a.is_some()).then(|| verdict(&g.get(), &shown.with(|t| gains(t, zone.get(), measure.get(), None)), ONE_OF_FOUR)));
                    view! {
                        <li class:win=move || v.get() == Some(Verdict::Better)>
                            <b>{move || arm_title(a, app.lang.get())}</b>
                            <svg viewBox="0 0 300 34" aria-hidden="true">
                                <path class="grid" d="M100 0V34"/>
                                {move || { let g = g.get(); (!g.is_empty()).then(|| {
                                    let w = mean(&g) * 20.0;
                                    view! { <rect x=100.0 + w.min(0.0) y="9" width=w.abs().max(1.0) height="16"/> }
                                }) }}
                                {move || g.get().into_iter().enumerate().map(|(i, v)| view! { <circle cx=100.0 + v.clamp(-5.0, 10.0) * 20.0 cy=6 + (i % 4) * 7 r="2.5"/> }).collect_view()}
                            </svg>
                            <span>{move || { let g = g.get(); if g.is_empty() { "—".to_string() } else {
                                let s = format!("{:+.1}", mean(&g)).replace('-', "−");
                                if app.lang.get() == Lang::Uk { s.replace('.', ",") } else { s }
                            } }}</span>
                            <small>{move || {
                                let n = g.with(|g| g.len());
                                match v.get() {
                                    None => format!("{} {n}", app.t("сеансів:", "sessions:")),
                                    Some(Verdict::TooFew) => format!("{} {n} {} {NEEDED}", app.t("сеансів:", "sessions:"), app.t("із", "of")),
                                    Some(Verdict::NoDifference) => app.t("різниці з «без струму» не видно", "no visible difference from no current").into(),
                                    Some(Verdict::Better) => app.t("легше, ніж без струму", "more relief than no current").into(),
                                    Some(Verdict::Worse) => app.t("гірше, ніж без струму", "less relief than no current").into(),
                                }
                            }}</small>
                        </li>
                    }
                })}</ul>
                <p class="small">{move || app.t(
                    "Для висновку потрібно щонайменше 5 сеансів у режимі й 5 без струму. Це особисті спостереження: ви знаєте, коли струм є, тож очікування теж впливає. Вони не замінюють лікаря.",
                    "A conclusion needs at least 5 sessions in a mode and 5 with no current. These are personal observations: you know when the current is on, so expectation plays a part. They do not replace a doctor.")}</p>
                <Show when=move || !sample.get()>
                    <h3>{move || app.t("Записи", "Records")}</h3>
                    <ol class="log">{move || app.trials.with(|t| t.iter().enumerate().rev().take(30).map(|(i, r)| {
                        let r = *r;
                        let l = app.lang.get();
                        let d = js_sys::Date::new(&r.at.into());
                        view! {
                            <li><time>{format!("{:02}.{:02}", d.get_date(), d.get_month() + 1)}</time>
                                <span>{format!("{}, {}: {} → {}", r.zone.title(l), arm_title(r.arm, l), r.before, r.after)}</span>
                                <button on:click=move |_| {
                                    removed.set(Some((i, r)));
                                    app.trials.update(|t| { t.remove(i); });
                                    app.trials.with_untracked(|t| store(t));
                                }>{app.t("Видалити", "Delete")}</button></li>
                        }
                    }).collect_view())}</ol>
                    <button on:click=move |_| {
                        let promise = window().navigator().clipboard().write_text(&app.trials.with_untracked(|t| table(t)));
                        leptos::task::spawn_local(async move { copied.set(wasm_bindgen_futures::JsFuture::from(promise).await.is_ok()) });
                    }>{move || if copied.get() { app.t("Скопійовано", "Copied") } else { app.t("Копіювати CSV", "Copy CSV") }}</button>
                </Show>
                <Show when=move || removed.get().is_some()>
                    <button on:click=move |_| if let Some((i, r)) = removed.get() {
                        app.trials.update(|t| t.insert(i.min(t.len()), r));
                        app.trials.with_untracked(|t| store(t));
                        removed.set(None);
                    }>{move || app.t("Повернути видалене", "Undo delete")}</button>
                </Show>
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_round_trip_and_damage_is_skipped() {
        for t in example() {
            assert_eq!(Trial::from_row(&t.row()), Some(t));
        }
        assert_eq!(Trial::from_row(HEADER), None);
        assert_eq!(Trial::from_row("1,neck,pain,S1,100,80,5.0,600,1,1,5,3"), None);
        assert_eq!(Trial::from_row("1,knee,pain,S1,100,80,5.0,600,1,1,11,3"), None);
    }

    #[test]
    fn verdict_is_reluctant() {
        let none = [1.0, 0.0, 1.0, 0.0, 1.0, 1.0];
        assert_eq!(verdict(&[3.0, 4.0, 3.0, 4.0, 3.0, 3.0], &none, ONE_OF_FOUR), Verdict::Better);
        assert_eq!(verdict(&[-3.0, -4.0, -3.0, -4.0, -3.0, -3.0], &none, ONE_OF_FOUR), Verdict::Worse);
        assert_eq!(verdict(&[2.0, 0.0, 1.0, 2.0, 0.0], &none, ONE_OF_FOUR), Verdict::NoDifference);
        assert_eq!(verdict(&[9.0, 9.0, 9.0, 9.0], &none, ONE_OF_FOUR), Verdict::TooFew);
        assert_eq!(verdict(&[1.0; 6], &[1.0; 6], ONE_OF_FOUR), Verdict::NoDifference);
    }

    #[test]
    fn pure_chance_is_rarely_called_an_effect() {
        let mut seed = 7;
        let mut draw = || (random(&mut seed) >> 8) as f64 % 4.0;
        let wrong = (0..300)
            .filter(|_| {
                let (a, b): (Vec<_>, Vec<_>) = ((0..8).map(|_| draw()).collect(), (0..8).map(|_| draw()).collect());
                verdict(&a, &b, ONE_OF_FOUR) != Verdict::NoDifference
            })
            .count();
        assert!(wrong <= 9, "{wrong} false alarms in 300");
    }

    #[test]
    fn suggests_what_was_tried_least() {
        for seed in 1..50 {
            assert_eq!(suggest(&example(), Zone::LowerBack, Measure::Tension, seed), Some(Mode::M3));
        }
        let picks: Vec<Arm> = (1..200).map(|s| suggest(&[], Zone::Knee, Measure::Pain, s * 7919)).collect();
        assert!(ARMS.iter().all(|a| picks.contains(a)));
    }

    #[test]
    fn a_trial_follows_its_session() {
        let mut d = crate::demo::Demo::in_session();
        let trial = Trial { arm: Some(Mode::S1), peak_ua: 0, seconds: 0, z_first: 0, z_last: 0, ..example()[0] };
        let mut a = Active::new(trial, false);
        d.sent.clear();
        d.advance(90_000_000);
        d.press(bioreso_core::Button::Back);
        for (t, l) in &d.sent {
            a.watch(*t, &Status::parse(l).unwrap());
        }
        assert!(a.finished && a.is_valid());
        let t = a.save(2);
        assert!((85..=90).contains(&t.seconds), "{}", t.seconds);
        assert_eq!((t.peak_ua, t.after), (6_000, 2));
    }
}
