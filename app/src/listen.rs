//! Seeing a muscle work: its electrical activity against the person's own rest
//! and strongest squeeze. Nothing flows into the body.
use crate::{App, Both, Link};
use bioreso_core::{muscle::Step, protocol::Command, Button, State};
use leptos::prelude::*;

/// Twenty seconds at ten readings a second.
const TRACE: usize = 200;

const PLACES: [(Both, Both); 3] = [
    (("Передпліччя", "Forearm"), ("Найтовща частина з внутрішнього боку. Стисніть кулак.", "The thickest part of the inner side. Make a fist.")),
    (("Стегно", "Thigh"), ("Середина передньої поверхні. Сидячи, випряміть коліно.", "The middle of the front. Sitting, straighten the knee.")),
    (("Литка", "Calf"), ("Найтовща частина. Підніміться навшпиньки.", "The thickest part. Rise onto your toes.")),
];

const FOUND: [(Both, Both, &str); 2] = [
    (("Після інсульту вправи з таким показом трохи покращили рух руки чи ноги (10 досліджень, 303 людини, ефект 0,44). Довший ефект не підтверджено, дослідження малі.",
      "After a stroke, exercise with such a display slightly improved limb movement (10 trials, 303 people, effect 0.44). A longer effect was not confirmed, and the trials are small."),
     ("Огляд, 2024", "Review, 2024"), "https://pmc.ncbi.nlm.nih.gov/articles/PMC10783731/"),
    (("При хворобах і травмах коліна результати розходяться: частина досліджень бачить більший приріст сили стегна, частина ні. Загального висновку автори не роблять.",
      "For knee conditions results disagree: some trials see a larger gain in thigh strength, some do not. The authors draw no general conclusion."),
     ("Огляд, 2024", "Review, 2024"), "https://www.explorationpub.com/Journals/emd/Article/100765"),
];

#[component]
pub fn Listen(app: App) -> impl IntoView {
    // This page has no picture of the device's screen.
    crate::device::keep_time(app, NodeRef::new());
    let reading = Memo::new(move |_| app.status.with(|s| s.and_then(|s| s.muscle)));
    let on = Memo::new(move |_| app.is(State::Listening));
    let can = Memo::new(move |_| app.status.with(|s| s.is_some_and(|s| s.can_listen)));
    let demo = Memo::new(move |_| app.link.get() == Link::Demo);
    let step = Memo::new(move |_| reading.get().map(|r| r.step));
    let trace = RwSignal::new(Vec::<u16>::new());
    Effect::new(move || match reading.get() {
        Some(r) => trace.update(|t| {
            t.push(r.uv);
            if t.len() > TRACE {
                t.remove(0);
            }
        }),
        None => trace.set(vec![]),
    });
    // Before there is a scale of one's own, a full bar is a usual strong squeeze.
    let share = move || reading.get().map_or(0, |r| r.percent().map_or((r.uv as u32 * 100 / 300).min(100), u32::from));
    let line = move || trace.with(|t| {
        let top = t.iter().copied().max().unwrap_or(0).max(50) as f64;
        t.iter().enumerate().fold(String::new(), |d, (i, v)| d + &format!("{}{} {:.1}", if i == 0 { 'M' } else { 'L' }, i * 3, 100.0 - *v as f64 / top * 95.0))
    });
    let effort = RwSignal::new(0u32);
    let loose = RwSignal::new(false);
    let start = move |_| {
        effort.set(0);
        loose.set(false);
        app.touch(|d| d.muscle = Default::default());
        app.send(Command::Listen);
    };
    view! {
        <section class="muscles listen">
            <h1>{move || app.t("Побачити роботу м'яза", "See a muscle work")}</h1>
            <p>{move || app.t(
                "Прилад слухає слабкі електричні сигнали м'яза й показує, наскільки ви його напружуєте. Струму при цьому немає.",
                "The device listens to the faint electrical signals of a muscle and shows how hard you tense it. No current flows.")}</p>
            <p class="stopped">{move || if demo.get() {
                app.t("Демо: сигнал вигаданий. Справжньому приладу потрібна нова плата з підсилювачем, її ще не зібрано.", "Demo: the signal is invented. A real device needs the new board with an amplifier, which has not been built yet.")
            } else if can.get() {
                app.t("Лише від батареї: від'єднайте USB. Не на грудях, шиї й голові.", "On battery only: disconnect USB. Not on the chest, neck or head.")
            } else {
                app.t("Цей прилад не має входу для сигналів м'яза.", "This device has no input for muscle signals.")
            }}</p>
            {move || if on.get() { view! {
                <div class="now effort">
                    <p class="state" role="status"><strong>{move || step.get().map(|s| app.lang.get().step(s))}</strong>
                        <span>{move || match step.get() {
                            Some(Step::Rest) => app.t("Три секунди спокою", "Three seconds of rest"),
                            Some(Step::Squeeze) => app.t("Чотири секунди, але без болю", "Four seconds, but without pain"),
                            Some(Step::Unclear) => app.t("Перевірте електроди й почніть знову", "Check the electrodes and start again"),
                            Some(Step::Loose) => app.t("Притисніть його, вимір почнеться знову", "Press it back, the reading starts again"),
                            _ => "",
                        }}</span></p>
                    <p class="big"><b>{move || reading.get().map(|r| match r.percent() {
                        Some(p) => format!("{p} %"),
                        None => format!("{} {}", r.uv, app.t("мкВ", "µV")),
                    })}</b></p>
                    <div class="bar-of" role="img" aria-label=move || app.t("Зусилля", "Effort")><span style=move || format!("width:{}%", share())></span></div>
                    <svg viewBox="0 0 600 102" preserveAspectRatio="none" role="img" aria-label=move || app.t("Останні 20 секунд", "Last 20 seconds")><path class="a" d=line/></svg>
                    <button class="stop" on:click=move |_| app.send(Command::Stop)>{move || app.t("Закінчити", "Finish")}</button>
                    <Show when=move || matches!(step.get(), Some(Step::Show | Step::Unclear))>
                        <button on:click=move |_| { app.send(Command::Stop); start(()) }>{move || app.t("Виміряти знову", "Measure again")}</button>
                    </Show>
                </div>
                <Show when=move || demo.get()>
                    <div class="hands">
                        <h3><label for="effort">{move || app.t("Напружте уявний м'яз", "Tense the imaginary muscle")}<output>{move || effort.get()}" %"</output></label></h3>
                        <input id="effort" type="range" min="0" max="100" prop:value=move || effort.get()
                            on:input:target=move |e| {
                                effort.set(e.target().value().parse().unwrap_or(0));
                                app.touch(|d| d.muscle.effort = effort.get_untracked() as f32 / 100.0);
                            }/>
                        <button aria-pressed=move || loose.get().to_string() on:click=move |_| { loose.update(|l| *l = !*l); app.touch(|d| d.muscle.loose = loose.get_untracked()) }>{move || app.t("Відірвати електрод", "Lift an electrode")}</button>
                    </div>
                </Show>
            }.into_any() } else { view! {
                <button class="go" disabled=move || !can.get() || !app.is(State::Idle) on:click=move |_| start(())>{move || app.t("Почати вимір", "Start reading")}</button>
                <Show when=move || !app.is(State::Idle) && app.status.with(|s| s.is_some())>
                    <p class="sent">{move || app.t("Прилад зараз зайнятий.", "The device is busy.")}" "
                        <button on:click=move |_| if app.is(State::Fault) { app.press(Button::Back) } else { app.send(Command::Stop) }>{move || app.t("Зупинити сеанс", "Stop the session")}</button></p>
                </Show>
            }.into_any() }}
            <h2>{move || app.t("Куди ставити", "Where to put them")}</h2>
            <p>{move || app.t(
                "Два електроди поруч уздовж м'яза, між центрами близько 2 см. Третій на кістку неподалік, наприклад на зап'ясток чи кісточку.",
                "Two electrodes side by side along the muscle, about 2 cm between their centres. The third on a bone nearby, such as the wrist or ankle.")}</p>
            <ul class="spots-of">{PLACES.map(|(name, what)| view! { <li><strong>{move || app.say(name)}</strong><span>{move || app.say(what)}</span></li> })}</ul>
            <crate::Fold app title=("Що означає число", "What the number means")>
                <p>{move || app.t(
                    "100 % означає ваше найсильніше стискання на початку виміру. Число показує активність м'яза, а не силу в кілограмах. Порівнювати різні дні чи людей не можна: усе залежить від місця електродів і шкіри. Діагнозу воно не ставить.",
                    "100% is your own strongest squeeze at the start. The number shows the activity of the muscle, not force in kilograms. Days and people cannot be compared: it all depends on where the electrodes sit and on the skin. It is not a diagnosis.")}</p>
            </crate::Fold>
            <crate::Fold app title=("Чи це допомагає", "Does it help")>
                {FOUND.map(|(what, source, url)| view! { <p>{move || app.say(what)}" "<a href=url target="_blank" rel="noopener">{move || app.say(source)}</a></p> })}
            </crate::Fold>
            <crate::Fold app title=("А серце чи чужий прилад?", "What about the heart or another device?")>
                <p>{move || app.t(
                    "Сигнал серця прилад не показує: електроди на грудях для нього заборонено, а фільтр налаштовано на м'язи. Чужий стимулятор через тіло читати не можна: його імпульси в тисячі разів сильніші за сигнал м'яза й можуть зіпсувати вхід. Запис чужого приладу роблять осцилографом на резисторі.",
                    "The device does not show the heart: electrodes on the chest are forbidden, and the filter is tuned to muscles. Never read another stimulator through the body: its pulses are thousands of times stronger than a muscle signal and may damage the input. Record another device with an oscilloscope on a resistor.")}</p>
            </crate::Fold>
        </section>
    }
}
