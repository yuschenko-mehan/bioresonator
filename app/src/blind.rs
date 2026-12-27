//! Blind comparison: two modes in a random order, with their names hidden on
//! the phone and on the device until every session has been rated.
//!
//! It takes away the expectation that one *name* is better. It cannot hide how
//! a mode feels, and it says nothing about current against no current.
use crate::{lab::*, App, View};
use bioreso_core::{protocol::Command, Mode, State};
use leptos::prelude::*;

const ROUNDS: usize = 2 * NEEDED;
const MODES: [Mode; 4] = [Mode::S1, Mode::M1, Mode::M2, Mode::M3];
/// Only one pair is compared, so nothing to divide by.
const LIMIT: f64 = 0.05;

#[derive(Clone, PartialEq, Debug)]
pub struct Blind {
    pub zone: Zone,
    pub measure: Measure,
    pub pair: [Mode; 2],
    /// Which of the pair comes when.
    order: Vec<usize>,
    pub done: Vec<Trial>,
}

fn shuffle(v: &mut [usize], seed: u32) {
    let mut seed = seed.max(1);
    // The first numbers after a small seed are small too.
    (0..8).for_each(|_| { random(&mut seed); });
    for i in (1..v.len()).rev() {
        v.swap(i, random(&mut seed) as usize % (i + 1));
    }
}

impl Blind {
    pub fn new(zone: Zone, measure: Measure, pair: [Mode; 2], seed: u32) -> Blind {
        let mut order: Vec<usize> = (0..ROUNDS).map(|i| i % 2).collect();
        shuffle(&mut order, seed);
        Blind { zone, measure, pair, order, done: vec![] }
    }

    pub fn next(&self) -> Option<Mode> { self.order.get(self.done.len()).map(|i| self.pair[*i]) }

    /// The person has seen the coming mode, so the rest is drawn again.
    pub fn redraw(&mut self, seed: u32) { shuffle(&mut self.order[self.done.len()..], seed); }

    fn gains(&self, m: Mode) -> Vec<f64> { self.done.iter().filter(|t| t.arm == Some(m)).map(Trial::gain).collect() }

    /// About the first mode against the second.
    pub fn verdict(&self) -> Verdict { verdict(&self.gains(self.pair[0]), &self.gains(self.pair[1]), LIMIT) }

    fn text(&self) -> String {
        let order: String = self.order.iter().map(|i| if *i == 0 { '0' } else { '1' }).collect();
        let head = format!("{},{},{},{},{order}", self.zone.code(), self.measure.code(), self.pair[0].code(), self.pair[1].code());
        self.done.iter().fold(head, |s, t| s + "\n" + &t.row())
    }

    /// `None` if anything is damaged: half an order would no longer be random.
    fn parse(text: &str) -> Option<Blind> {
        let mut lines = text.lines();
        let f: Vec<&str> = lines.next()?.split(',').collect();
        let [zone, measure, a, b, order] = f[..] else { return None };
        let order: Vec<usize> = order.chars().map(|c| match c { '0' => Some(0), '1' => Some(1), _ => None }).collect::<Option<_>>()?;
        let done: Vec<Trial> = lines.map(Trial::from_row).collect::<Option<_>>()?;
        (order.len() == ROUNDS && done.len() <= ROUNDS).then_some(())?;
        Some(Blind { zone: Zone::parse(zone)?, measure: Measure::parse(measure)?, pair: [Mode::parse(a)?, Mode::parse(b)?], order, done })
    }
}

pub fn load() -> Option<Blind> {
    Blind::parse(&crate::storage()?.get_item("blind").ok()??)
}

fn keep(b: Option<&Blind>) -> bool {
    crate::storage().is_some_and(|s| match b {
        Some(b) => s.set_item("blind", &b.text()).is_ok(),
        None => s.remove_item("blind").is_ok(),
    })
}

/// Invented, and labelled as such on the screen.
fn example() -> Blind {
    let mut b = Blind::new(Zone::Calf, Measure::Tension, [Mode::S1, Mode::M2], 1);
    let base = crate::lab::example()[0];
    let (mut a, mut c) = ([4, 3, 4, 3, 4].into_iter(), [1, 2, 1, 0, 2].into_iter());
    while let Some(m) = b.next() {
        let gain = if m == b.pair[0] { a.next() } else { c.next() }.unwrap_or(0);
        b.done.push(Trial { arm: Some(m), zone: b.zone, measure: b.measure, before: 6, after: 6 - gain, ..base });
    }
    b
}

fn seed() -> u32 { (js_sys::Math::random() * 2f64.powi(32)) as u32 }

/// Leaves the device in an ordinary mode, so that lifting the cover shows
/// nothing about the session that has just ended.
fn uncover(app: App) {
    app.active.set(None);
    app.send(Command::SetMode(Mode::S1));
    app.send(Command::SetHidden(false));
}

#[component]
pub fn Compare(app: App) -> impl IntoView {
    let measure = RwSignal::new(Measure::Tension);
    let pair = RwSignal::new([Mode::S1, Mode::M2]);
    let (before, after) = (RwSignal::new(5u8), RwSignal::new(5u8));
    let sample = RwSignal::new(false);
    let sure = RwSignal::new(false);
    let active = Memo::new(move |_| app.active.get().filter(|a| a.blind));

    let begin = move |_| {
        let Some((mode, zone, measure)) = app.blind.with_untracked(|b| b.as_ref().and_then(|b| b.next().map(|m| (m, b.zone, b.measure)))) else { return };
        let (width_us, hz) = mode.preset();
        // Covered first: the name must not flash on the device.
        app.send(Command::SetHidden(true));
        app.send(Command::SetMode(mode));
        app.active.set(Some(Active::new(Trial {
            at: js_sys::Date::now(), zone, measure, arm: Some(mode), width_us, hz,
            peak_ua: 0, seconds: 0, z_first: 0, z_last: 0, before: before.get_untracked(), after: 0,
        }, true)));
        after.set(before.get_untracked());
        app.diary.set(Diary::Blind);
        app.show(View::Control);
    };
    let save = move |a: Active| {
        uncover(app);
        if app.link.get_untracked() == crate::Link::Demo {
            app.notice.set(Some(("Це було демо, тому сеанс не зараховано.", "That was the demo, so the session was not counted.")));
            return;
        }
        app.blind.update(|b| if let Some(b) = b { b.done.push(a.save(after.get_untracked())) });
        if !app.blind.with_untracked(|b| keep(b.as_ref())) {
            app.notice.set(Some(("Телефон не зберіг порівняння. Не закривайте застосунок до кінця.", "The phone did not keep the comparison. Do not close the app until the end.")));
        }
    };
    // A session that does not count is repeated; if its mode was seen, later.
    let drop = move |a: Active| {
        uncover(app);
        if a.shown {
            app.blind.update(|b| if let Some(b) = b { b.redraw(seed()) });
            app.blind.with_untracked(|b| keep(b.as_ref()));
        }
    };
    // The sessions join the ordinary diary only once the names are out.
    let close = move |_| {
        app.blind.with_untracked(|b| if let Some(b) = b { app.trials.update(|t| t.extend(b.done.iter().copied())) });
        app.trials.with_untracked(|t| store(t));
        app.blind.set(None);
        keep(None);
        sure.set(false);
    };

    view! {
        <section class="lab">
            <div class="who">
                <h1>{move || app.t("Сліпе порівняння", "Blind comparison")}</h1>
                <p>{move || app.t(
                    "Виберіть два режими. Застосунок сам вирішить, який коли вмикати, і сховає назву на телефоні й на приладі. Після десяти оцінених сеансів покаже, де був який.",
                    "Pick two modes. The app decides which one comes when and hides its name on the phone and on the device. After ten rated sessions it shows which was which.")}</p>
                <p class="small">{move || app.t(
                    "Так на оцінку не впливає очікування від назви. Але режими відчуваються по-різному, тож здогадатися можна. Чи допомагає струм узагалі, це не покаже: для того є «Без струму» на сусідній вкладці.",
                    "This way the name cannot sway your rating. But modes feel different, so you may guess. It does not show whether current helps at all: “No current” on the next tab is for that.")}</p>
                <p class="small">{move || app.t(
                    "Застереження, струм і кнопка «Стоп» видно завжди. Струм піднімаєте самі, від нуля.",
                    "Warnings, the current and Stop are always visible. You raise the current yourself, from zero.")}</p>
            </div>
            <div class="setup">{move || {
                let blind = app.blind.get();
                match (active.get(), blind) {
                    (Some(a), _) if !a.finished => view! {
                        <h2>{app.t("Сеанс триває", "Session in progress")}</h2>
                        <p>{app.t("Запустіть сеанс і доведіть його до кінця, потім оцініть самопочуття.", "Start the session and let it finish, then rate how you feel.")}</p>
                        <button class="main" on:click=move |_| app.show(View::Control)>{app.t("До приладу", "Go to the device")}</button>
                        <button on:click=move |_| { app.send(Command::Stop); drop(a) }>{app.t("Скасувати сеанс", "Cancel the session")}</button>
                    }.into_any(),
                    (Some(a), Some(_)) if a.is_valid() && !a.shown => view! {
                        <h2><label for="after">{app.t("Як тепер?", "How is it now?")}" "{a.trial.measure.title(app.lang.get())}<output>{move || after.get()}</output></label></h2>
                        <Score app id="after" value=after/>
                        <p>{app.t("До сеансу було", "Before the session it was")}" "{a.trial.before}"."</p>
                        <button class="main" on:click=move |_| save(a)>{app.t("Записати", "Save")}</button>
                        <button on:click=move |_| drop(a)>{app.t("Не записувати", "Discard")}</button>
                    }.into_any(),
                    (Some(a), _) => view! {
                        <p>{if a.shown {
                            app.t("Назву режиму відкрили на приладі, тож цей сеанс не рахується. Порядок решти перемішано знову.", "The mode was uncovered on the device, so this session does not count. The rest will be shuffled again.")
                        } else {
                            app.t("Цей сеанс не рахується: він тривав менше хвилини або струм не піднімали. Його можна повторити.", "This session does not count: it was under a minute or the current was never raised. You can repeat it.")
                        }}</p>
                        <button class="main" on:click=move |_| drop(a)>{app.t("Зрозуміло", "Got it")}</button>
                    }.into_any(),
                    (None, Some(b)) if b.next().is_none() => view! {
                        <Outcome app b/>
                        <button class="main" on:click=close>{app.t("Перенести в щоденник і почати нове", "Move to the diary and start anew")}</button>
                    }.into_any(),
                    (None, Some(b)) => view! {
                        <h2>{format!("{} {} {} {ROUNDS}", app.t("Сеанс", "Session"), b.done.len() + 1, app.t("із", "of"))}</h2>
                        <p>{b.zone.title(app.lang.get())}", "{b.measure.title(app.lang.get()).to_lowercase()}": "{b.pair[0].code()}" "{app.t("проти", "against")}" "{b.pair[1].code()}</p>
                        <h3><label for="before">{app.t("Зараз", "Right now")}<output>{move || before.get()}</output></label></h3>
                        <Score app id="before" value=before/>
                        <button class="main" disabled=move || !app.is(State::Idle) on:click=begin>{app.t("Почати сеанс", "Begin the session")}</button>
                        <Show when=move || !app.is(State::Idle)>
                            <p class="sent">{app.t("Прилад зараз зайнятий.", "The device is busy.")}" "
                                <button on:click=move |_| app.send(Command::Stop)>{app.t("Зупинити сеанс", "Stop the session")}</button></p>
                        </Show>
                        <p class="small">{app.t("Краще один сеанс на день, в один і той самий час, щоб попередній не змішувався з наступним.", "One session a day at the same hour is best, so that one does not blend into the next.")}</p>
                        {move || if sure.get() { view! {
                            <p>{app.t("Висновку не буде: сеансів замало. Записи перейдуть у звичайний щоденник із назвами.", "There will be no conclusion: too few sessions. The records will move to the ordinary diary with their names.")}</p>
                            <button on:click=close>{app.t("Так, закінчити", "Yes, end it")}</button>
                            <button on:click=move |_| sure.set(false)>{app.t("Ні, продовжити", "No, go on")}</button>
                        }.into_any() } else { view! {
                            <button on:click=move |_| sure.set(true)>{app.t("Закінчити достроково", "End early")}</button>
                        }.into_any() }}
                    }.into_any(),
                    (None, None) => view! {
                        <h2>{app.t("Нове порівняння", "New comparison")}</h2>
                        <h3>{app.t("Зона", "Zone")}</h3>
                        <div class="pick">{Zone::ALL.iter().map(|z| view! {
                            <button aria-pressed=move || (app.zone.get() == *z).to_string() on:click=move |_| app.zone.set(*z)>{z.title(app.lang.get())}</button>
                        }).collect_view()}</div>
                        <h3>{app.t("Що відстежувати", "What to track")}</h3>
                        <div class="pick">{Measure::ALL.iter().map(|m| view! {
                            <button aria-pressed=move || (measure.get() == *m).to_string() on:click=move |_| measure.set(*m)>{m.title(app.lang.get())}</button>
                        }).collect_view()}</div>
                        {[(0, ("Перший режим", "First mode")), (1, ("Другий режим", "Second mode"))].map(|(i, name)| view! {
                            <h3>{app.say(name)}</h3>
                            <div class="pick" role="group" aria-label=app.say(name)>{MODES.map(|m| view! {
                                <button aria-pressed=move || (pair.get()[i] == m).to_string() disabled=move || pair.get()[1 - i] == m
                                    on:click=move |_| pair.update(|p| p[i] = m)>{m.code()}" "{app.lang.get().mode(m)}</button>
                            })}</div>
                        })}
                        <button class="main" on:click=move |_| {
                            app.blind.set(Some(Blind::new(app.zone.get_untracked(), measure.get_untracked(), pair.get_untracked(), seed())));
                            app.blind.with_untracked(|b| keep(b.as_ref()));
                        }>{app.t("Почати порівняння", "Begin the comparison")}</button>
                    }.into_any(),
                }
            }}</div>
            <div class="found">
                <button aria-pressed=move || sample.get().to_string() on:click=move |_| sample.update(|s| *s = !*s)>{move || app.t("Показати приклад результату", "Show an example result")}</button>
                <Show when=move || sample.get()>
                    <p class="sample">{move || app.t("Приклад із вигаданими числами.", "Example with invented numbers.")}</p>
                    <Outcome app b=example()/>
                </Show>
            </div>
        </section>
    }
}

#[component]
fn Outcome(app: App, b: Blind) -> impl IntoView {
    let [first, second] = b.pair;
    let verdict = b.verdict();
    let means = b.pair.map(|m| mean(&b.gains(m)));
    let days: String = b.done.iter().map(|t| t.arm.map_or("", Mode::code)).collect::<Vec<_>>().join(", ");
    let number = move |v: f64| { let s = format!("{v:.1}").replace('-', "−"); if app.english() { s } else { s.replace('.', ",") } };
    view! {
        <div class="outcome">
            <h2>{move || match verdict {
                Verdict::Better => format!("{} {}", first.code(), app.t("допоміг більше", "helped more")),
                Verdict::Worse => format!("{} {}", second.code(), app.t("допоміг більше", "helped more")),
                _ => app.t("Різниці не видно", "No visible difference").to_string(),
            }}</h2>
            <ul>{[(first, means[0]), (second, means[1])].map(|(m, v)| view! {
                <li><b>{m.code()}</b>" "{move || app.lang.get().mode(m)}": "{move || app.t("легше в середньому на", "relief on average")}" "{move || number(v)}</li>
            })}</ul>
            <p class="small">{move || app.t("Порядок був такий: ", "The order was: ")}{days}</p>
            <p class="small">{move || app.t(
                "Це результат однієї людини на десяти сеансах, а не доказ для інших.",
                "This is one person's result over ten sessions, not evidence for others.")}</p>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_modes_come_equally_often_in_an_order_that_varies() {
        let orders: Vec<Vec<usize>> = (0..200).map(|s| Blind::new(Zone::Calf, Measure::Pain, [Mode::S1, Mode::M1], s).order).collect();
        assert!(orders.iter().all(|o| o.iter().sum::<usize>() == NEEDED));
        for i in 0..ROUNDS {
            let ones: usize = orders.iter().map(|o| o[i]).sum();
            assert!((70..=130).contains(&ones), "session {i}: {ones} of 200");
        }
    }

    #[test]
    fn it_survives_a_restart_and_refuses_damage() {
        let mut b = example();
        assert_eq!(Blind::parse(&b.text()), Some(b.clone()));
        b.done.truncate(3);
        assert_eq!(Blind::parse(&b.text()), Some(b.clone()));
        assert_eq!(Blind::parse(&b.text().replacen(",0", ",x", 1)), None);
        assert_eq!(Blind::parse(""), None);
    }

    #[test]
    fn a_mode_that_was_seen_is_drawn_again_without_upsetting_the_count() {
        let mut b = example();
        b.done.truncate(4);
        let past = b.order[..4].to_vec();
        b.redraw(77);
        assert_eq!((&b.order[..4], b.order.iter().sum::<usize>()), (&past[..], NEEDED));
    }

    #[test]
    fn the_verdict_names_the_right_mode() {
        let mut b = example();
        assert_eq!(b.verdict(), Verdict::Better);
        b.pair.swap(0, 1);
        assert_eq!(b.verdict(), Verdict::Worse);
        b.done.iter_mut().for_each(|t| t.after = t.before);
        assert_eq!(b.verdict(), Verdict::NoDifference);
    }

    #[test]
    fn a_mode_shown_on_the_device_spoils_the_session() {
        let mut d = crate::demo::Demo::in_session();
        d.receive("STOP");
        d.receive("SET_HIDDEN:1");
        let mut a = Active::new(crate::lab::example()[0], true);
        a.watch(d.seconds(), &d.status());
        assert!(!a.shown);
        d.turn(1);
        a.watch(d.seconds(), &d.status());
        assert!(a.shown);
    }
}
