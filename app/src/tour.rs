//! The guided demo: the app walks through a whole cycle by itself, on the
//! virtual device and in a temporary profile. It presses the same buttons a
//! person presses, so every step runs the real handlers; it only finds them,
//! lights them up and clicks them. When it ends, everything it made is gone.
use crate::{App, Both, Link, View};
use leptos::prelude::*;
use std::time::Duration;
use wasm_bindgen::JsCast;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// Only light it up and explain.
    Look,
    Click,
    /// Open a fold by clicking its title, unless it is already open.
    Open,
    /// Type into a field, as fingers would.
    Type(Both),
}

#[derive(Clone, Copy, Debug)]
pub struct Step {
    pub say: Both,
    /// A CSS selector. Empty: nothing on the page, only words.
    pub at: &'static str,
    /// With it, the first match whose text holds either language's words.
    pub text: Option<Both>,
    pub act: Act,
    /// Extra beats of looking before acting.
    pub dwell: u8,
}

const fn step(say: Both, at: &'static str, text: Option<Both>, act: Act, dwell: u8) -> Step {
    Step { say, at, text, act, dwell }
}

const NAV: &str = "nav button";
const FOLD: &str = "details.fold > summary";

pub const STEPS: [Step; 26] = [
    step(("Це демо. Застосунок сам пройде повний цикл на уявному приладі. Ваші записи він не чіпає.", "This is the demo. The app walks through a whole cycle on an imaginary device. It does not touch your records."), ".hero h1", None, Act::Look, 1),
    step(("Підключення: відкриваємо сторінку приладу.", "Connecting: opening the device page."), NAV, Some(("Прилад", "Device")), Act::Click, 0),
    step(("У демо замість Bluetooth під'єднано уявний прилад з уявною шкірою. Струму немає.", "In the demo an imaginary device with imaginary skin stands in for Bluetooth. There is no current."), ".bar > p", None, Act::Look, 1),
    step(("Старт сеансу. Струм починається з нуля.", "Starting a session. The current begins at zero."), "button.go", Some(("Старт", "Start")), Act::Click, 0),
    step(("Калібрування: прилад перевірив себе й контакт зі шкірою. Тепер старт дозволяє ручка; у демо — ця кнопка.", "Calibration: the device tested itself and the contact with the skin. Now the knob allows the start; in the demo, this button."), "button.go", Some(("Дозволити старт", "Allow the start")), Act::Click, 1),
    step(("Вимір точок: відкриваємо порівняння точок.", "Measuring spots: opening the spot comparison."), FOLD, Some(("Порівняння точок", "Compare spots")), Act::Open, 0),
    step(("Струм на нулі, прилад міряє опір шкіри. Записуємо першу точку.", "The current is at zero and the device measures skin resistance. Recording the first spot."), "button", Some(("Записати замір", "Record a reading")), Act::Click, 1),
    step(("Друга точка: інша ділянка шкіри. Відкриваємо уявні руки й шкіру.", "Second spot: another patch of skin. Opening the imaginary hands and skin."), FOLD, Some(("Спробуйте завадити приладу", "Try to upset the device")), Act::Open, 0),
    step(("Ця ділянка вологіша, тож опір інший.", "This patch is moister, so the resistance differs."), ".hands .pick button", Some(("Волога", "Moist")), Act::Click, 0),
    step(("Записуємо другу точку, щойно опір устоявся.", "Recording the second spot once the resistance has settled."), "button", Some(("Записати замір", "Record a reading")), Act::Click, 2),
    step(("Результат: порівняння опору. Це підказка, а не діагноз.", "Result: the resistance compared. This is a hint, not a diagnosis."), ".spots ol", None, Act::Look, 2),
    step(("Зупиняємо сеанс.", "Stopping the session."), "button.stop", Some(("Стоп", "Stop")), Act::Click, 0),
    step(("Пояснення точок: переходимо до точок.", "Points explained: going to the points."), NAV, Some(("Точки", "Points")), Act::Click, 0),
    step(("Вибираємо, що турбує. Застосунок покаже, куди ставити електроди.", "Choosing what troubles you. The app shows where to put the electrodes."), ".needs .list button", None, Act::Click, 1),
    step(("Вибираємо точку зі списку.", "Choosing a point from the list."), ".aims button", None, Act::Click, 0),
    step(("Кожна точка має пояснення: де шукати, що кажуть підручники і що відомо насправді.", "Every point is explained: where to find it, what textbooks say and what is actually known."), ".card", None, Act::Look, 2),
    step(("Натиск пальцем: як і скільки тримати, і коли не можна.", "Finger pressure: how and how long to hold, and when not to."), FOLD, Some(("пальцем", "finger")), Act::Open, 2),
    step(("Відкриваємо замітку до цієї точки.", "Opening the note on this point."), FOLD, Some(("Моя замітка до цієї точки", "My note on this point")), Act::Open, 0),
    step(("Пишемо замітку.", "Writing a note."), "#note", None, Act::Type(("Демо: пробна замітка, її буде стерто.", "Demo: a trial note, it will be wiped.")), 1),
    step(("Зберігаємо. У демо замітка йде в тимчасове сховище, не у ваш щоденник.", "Saving. In the demo the note goes to temporary storage, not to your diary."), "button.main", Some(("Зберегти замітку", "Save the note")), Act::Click, 1),
    step(("Повільне дихання: відкриваємо розділ «Ще».", "Slow breathing: opening More."), NAV, Some(("Ще", "More")), Act::Click, 0),
    step(("Таймер повільного дихання, без струму.", "The slow breathing timer, no current."), ".doors button", Some(("Повільне дихання", "Slow breathing")), Act::Click, 0),
    step(("Вибираємо одну хвилину.", "Choosing one minute."), ".pick button", Some(("1 хв", "1 min")), Act::Click, 0),
    step(("Починаємо: вдих 4 секунди, видих 6.", "Starting: in for 4 seconds, out for 6."), "button.wide", Some(("Почати дихати", "Start breathing")), Act::Click, 4),
    step(("Зупиняємо дихання.", "Stopping the breathing."), "button.wide", Some(("Зупинити дихання", "Stop breathing exercise")), Act::Click, 0),
    step(("Прибирання: демо стирає все, що створило, і повертає застосунок як було.", "Cleaning up: the demo wipes all it made and puts the app back as it was."), "", None, Act::Look, 1),
];

/// How long a step may wait for its element before it is given up.
pub const PATIENCE_MS: u64 = 45_000;

/// What the next beat asks of the page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Do {
    Wait,
    Light,
    Act,
    /// Given up: the step never became possible.
    Skip,
    End,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Run {
    pub at: usize,
    pub paused: bool,
    /// Act now, without the looking beats.
    pub hurry: bool,
    pub fast: bool,
    beat: u8,
    waited: u16,
    pub skipped: u8,
}

impl Run {
    pub fn new(fast: bool) -> Run {
        Run { at: 0, paused: false, hurry: false, fast, beat: 0, waited: 0, skipped: 0 }
    }

    pub fn step(&self) -> Option<&'static Step> { STEPS.get(self.at) }

    pub fn beat_ms(&self) -> u64 { if self.fast { 150 } else { 1_200 } }

    pub fn patience(&self) -> u16 { (PATIENCE_MS / self.beat_ms()) as u16 }

    /// One beat. `ready`: the step's element is on the page and enabled.
    pub fn beat(&mut self, ready: bool) -> Do {
        let Some(s) = self.step() else { return Do::End };
        if self.paused && !self.hurry {
            return Do::Wait;
        }
        if !ready {
            self.waited += 1;
            if self.waited < self.patience() {
                return Do::Wait;
            }
            self.skipped = self.skipped.saturating_add(1);
            self.advance();
            return Do::Skip;
        }
        if self.hurry || self.beat > s.dwell {
            self.advance();
            return Do::Act;
        }
        self.beat += 1;
        if self.beat == 1 { Do::Light } else { Do::Wait }
    }

    fn advance(&mut self) {
        self.at += 1;
        self.beat = 0;
        self.waited = 0;
        self.hurry = false;
    }

    /// Back to the step before, which is done again.
    pub fn back(&mut self) {
        self.at = self.at.saturating_sub(1);
        self.beat = 0;
        self.waited = 0;
        self.hurry = false;
    }

    pub fn finished(&self) -> bool { self.at >= STEPS.len() }
}

/// Storage keys a temporary profile may fill; all are wiped at the end.
pub const KEYS: [&str; 3] = ["lab", "notes", "blind"];

thread_local! {
    /// While true, the person's records are read from and written to a
    /// temporary store instead of their own.
    pub static TEMP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static SAVED: std::cell::RefCell<Option<Saved>> = const { std::cell::RefCell::new(None) };
}

/// What the demo changes and puts back.
struct Saved {
    view: View,
    diary: crate::lab::Diary,
    zone: crate::lab::Zone,
    reading: bool,
    audible: bool,
    active: Option<crate::lab::Active>,
}

fn temp_store() -> Option<web_sys::Storage> { leptos::prelude::window().session_storage().ok().flatten() }

fn wipe_temp() {
    if let Some(s) = temp_store() {
        for k in KEYS {
            let _ = s.remove_item(k);
        }
    }
}

impl App {
    pub fn start_tour(self, fast: bool) {
        if self.tour.with_untracked(Option::is_some) {
            return;
        }
        if self.link.get_untracked() != Link::Demo {
            self.notice.set(Some(("Демо працює лише без під'єднаного приладу. Спершу від'єднайте прилад.", "The demo runs only with no device connected. Disconnect the device first.")));
            return;
        }
        SAVED.set(Some(Saved {
            view: self.view.get_untracked(),
            diary: self.diary.get_untracked(),
            zone: self.zone.get_untracked(),
            reading: self.reading.get_untracked(),
            audible: self.audible.get_untracked(),
            active: self.active.get_untracked(),
        }));
        wipe_temp();
        TEMP.set(true);
        self.reload_records();
        self.active.set(None);
        self.audible.set(false);
        self.gate.set(false);
        self.fresh_demo();
        self.show(View::Start);
        self.notice.set(None);
        self.tour.set(Some(Run::new(fast)));
    }

    /// Ends the demo, done or not, and wipes what it made.
    pub fn end_tour(self, done: bool) {
        if self.tour.with_untracked(Option::is_none) {
            return;
        }
        light(None);
        self.tour.set(None);
        TEMP.set(false);
        wipe_temp();
        self.reload_records();
        self.fresh_demo();
        if let Some(s) = SAVED.take() {
            self.diary.set(s.diary);
            self.zone.set(s.zone);
            self.reading.set(s.reading);
            self.audible.set(s.audible);
            self.active.set(s.active);
            self.show(s.view);
        }
        self.notice.set(Some(if done {
            ("Демо завершено. Усе, що воно створило, стерто.", "The demo is over. All it made has been wiped.")
        } else {
            ("Демо зупинено. Усе, що воно створило, стерто.", "The demo was stopped. All it made has been wiped.")
        }));
    }

    fn reload_records(self) {
        self.trials.set(crate::lab::load());
        self.notes.set(crate::notes::load());
        self.blind.set(crate::blind::load());
    }

    /// One beat of the demo.
    fn tour_beat(self) {
        let Some(mut run) = self.tour.get_untracked() else { return };
        let Some(s) = run.step() else { return self.end_tour(true) };
        let found = find(s);
        let ready = s.at.is_empty() || found.as_ref().is_some_and(|e| !e.has_attribute("disabled"));
        let what = run.beat(ready);
        self.tour.set(Some(run));
        match what {
            Do::Light => light(found.as_ref()),
            Do::Act => {
                light(found.as_ref());
                if let Some(e) = &found {
                    act(s.act, e, self);
                }
                if run.finished() {
                    self.end_tour(true);
                }
            }
            Do::Skip => light(None),
            Do::End => self.end_tour(true),
            Do::Wait => {}
        }
    }

    fn tour_next(self) {
        self.tour.update(|r| if let Some(r) = r { r.hurry = true });
        self.tour_beat();
    }

    fn tour_back(self) {
        light(None);
        self.tour.update(|r| if let Some(r) = r { r.back() });
    }
}

fn find(s: &Step) -> Option<web_sys::HtmlElement> {
    if s.at.is_empty() {
        return None;
    }
    let list = document().query_selector_all(s.at).ok()?;
    (0..list.length()).filter_map(|i| list.item(i)?.dyn_into::<web_sys::HtmlElement>().ok()).find(|e| match s.text {
        None => true,
        Some((uk, en)) => e.text_content().is_some_and(|t| t.contains(uk) || t.contains(en)),
    })
}

const LIT: &str = "tour-hit";

fn light(e: Option<&web_sys::HtmlElement>) {
    if let Ok(old) = document().query_selector_all(&format!(".{LIT}")) {
        for i in 0..old.length() {
            if let Some(o) = old.item(i).and_then(|o| o.dyn_into::<web_sys::Element>().ok()) {
                let _ = o.class_list().remove_1(LIT);
            }
        }
    }
    if let Some(e) = e {
        let _ = e.class_list().add_1(LIT);
        // Not every browser engine has it.
        if js_sys::Reflect::has(e, &"scrollIntoView".into()).unwrap_or(false) {
            let o = web_sys::ScrollIntoViewOptions::new();
            o.set_behavior(web_sys::ScrollBehavior::Smooth);
            o.set_block(web_sys::ScrollLogicalPosition::Center);
            e.scroll_into_view_with_scroll_into_view_options(&o);
        }
    }
}

fn act(a: Act, e: &web_sys::HtmlElement, app: App) {
    match a {
        Act::Look => {}
        Act::Click => e.click(),
        Act::Open => if !e.parent_element().is_some_and(|d| d.has_attribute("open")) { e.click() },
        Act::Type(words) => {
            let _ = js_sys::Reflect::set(e, &"value".into(), &app.say(words).into());
            let init = web_sys::EventInit::new();
            init.set_bubbles(true);
            if let Ok(ev) = web_sys::Event::new_with_event_init_dict("input", &init) {
                let _ = e.dispatch_event(&ev);
            }
        }
    }
}

/// The bar with the words of each step and its buttons.
#[component]
pub fn Panel(app: App) -> impl IntoView {
    let ms = app.tour.with_untracked(|r| r.map_or(1_200, |r| r.beat_ms()));
    let timer = set_interval_with_handle(move || app.tour_beat(), Duration::from_millis(ms));
    on_cleanup(move || if let Ok(t) = timer { t.clear() });
    let run = move || app.tour.get();
    let at = move || run().map_or(0, |r| r.at);
    let paused = move || run().is_some_and(|r| r.paused);
    view! {
        <aside class="tour" role="status" aria-live="polite" data-step=move || at() data-skipped=move || run().map_or(0, |r| r.skipped)>
            <p class="small">{move || app.t("Демо · крок ", "Demo · step ")}{move || (at() + 1).min(STEPS.len())}{move || app.t(" з ", " of ")}{STEPS.len()}</p>
            <p><strong>{move || run().and_then(|r| r.step()).map(|s| app.say(s.say))}</strong></p>
            <div class="row">
                <button disabled=move || at() == 0 on:click=move |_| app.tour_back()>{move || app.t("Крок назад", "Step back")}</button>
                <button aria-pressed=move || paused().to_string() on:click=move |_| app.tour.update(|r| if let Some(r) = r { r.paused = !r.paused })>
                    {move || if paused() { app.t("Продовжити", "Resume") } else { app.t("Пауза", "Pause") }}</button>
                <button on:click=move |_| app.tour_next()>{move || app.t("Далі", "Next")}</button>
                <button class="main" on:click=move |_| app.end_tour(false)>{move || app.t("Вийти з демо", "Leave the demo")}</button>
            </div>
        </aside>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A page where every element is there from the start.
    fn walk(run: &mut Run) -> Vec<Do> {
        let mut seen = vec![];
        for _ in 0..1_000 {
            let d = run.beat(true);
            seen.push(d);
            if d == Do::End {
                break;
            }
        }
        seen
    }

    #[test]
    fn every_step_is_done_once_in_order() {
        let mut r = Run::new(true);
        let seen = walk(&mut r);
        assert_eq!(seen.iter().filter(|d| **d == Do::Act).count(), STEPS.len());
        assert_eq!(seen.iter().filter(|d| **d == Do::Light).count(), STEPS.len());
        assert_eq!(r.skipped, 0);
        assert!(r.finished());
        // Every act is lit up first.
        for (i, d) in seen.iter().enumerate() {
            if *d == Do::Act {
                assert!(seen[..i].iter().rev().take_while(|d| **d != Do::Act).any(|d| *d == Do::Light), "act {i} not lit");
            }
        }
    }

    #[test]
    fn looking_takes_the_dwell_beats() {
        let mut r = Run::new(false);
        let d = STEPS[0].dwell as usize;
        let beats: Vec<_> = (0..d + 2).map(|_| r.beat(true)).collect();
        assert_eq!(beats[0], Do::Light);
        assert!(beats[1..=d].iter().all(|b| *b == Do::Wait));
        assert_eq!(beats[d + 1], Do::Act);
        assert_eq!(r.at, 1);
    }

    #[test]
    fn waits_for_its_element_then_gives_up() {
        let mut r = Run::new(true);
        for _ in 1..r.patience() {
            assert_eq!(r.beat(false), Do::Wait);
        }
        assert_eq!(r.beat(false), Do::Skip);
        assert_eq!((r.at, r.skipped), (1, 1));
        // An element that shows up in time is used.
        for _ in 0..5 {
            r.beat(false);
        }
        assert_eq!(r.beat(true), Do::Light);
    }

    #[test]
    fn pause_next_and_back() {
        let mut r = Run::new(false);
        r.paused = true;
        assert!((0..10).all(|_| r.beat(true) == Do::Wait));
        assert_eq!(r.at, 0);
        // Next while paused: one step at once, then still paused.
        r.hurry = true;
        assert_eq!(r.beat(true), Do::Act);
        assert_eq!(r.at, 1);
        assert_eq!(r.beat(true), Do::Wait);
        r.back();
        assert_eq!(r.at, 0);
        r.back();
        assert_eq!(r.at, 0);
        r.paused = false;
        assert_eq!(r.beat(true), Do::Light);
    }

    #[test]
    fn the_steps_make_a_whole_cycle() {
        let words: Vec<&str> = STEPS.iter().map(|s| s.say.0).collect();
        for (i, s) in STEPS.iter().enumerate() {
            assert!(!s.say.0.is_empty() && !s.say.1.is_empty(), "step {i} has no words");
            assert!(s.at.is_empty() == (i == STEPS.len() - 1), "only the last step has no element");
            if let Some((uk, en)) = s.text {
                assert!(!uk.is_empty() && !en.is_empty());
            }
        }
        // In this order: connect, calibrate, measure, explain, save, breathe, clean up.
        let order = ["Підключення", "Калібрування", "Вимір точок", "Результат", "Пояснення точок", "Натиск пальцем", "Зберігаємо", "Повільне дихання", "Прибирання"];
        let place: Vec<usize> = order.iter().map(|o| words.iter().position(|w| w.starts_with(o)).unwrap_or_else(|| panic!("no step {o}"))).collect();
        assert!(place.windows(2).all(|w| w[0] < w[1]), "{place:?}");
        // The demo never ticks a declaration or switches on the clinician mode.
        assert!(STEPS.iter().all(|s| !s.at.contains("checkbox") && s.text.is_none_or(|t| !t.0.contains("лікар"))));
    }

    #[test]
    fn the_temporary_profile_covers_every_record() {
        for f in ["lab.rs", "notes.rs", "blind.rs"] {
            let src = std::fs::read_to_string(format!("{}/src/{f}", env!("CARGO_MANIFEST_DIR"))).unwrap();
            for call in ["get_item(\"", "set_item(\"", "remove_item(\""] {
                for part in src.split(call).skip(1) {
                    let key = part.split('"').next().unwrap();
                    assert!(KEYS.contains(&key), "{f} keeps {key:?} outside the temporary profile");
                }
            }
        }
    }
}
