//! Pulses described in open publications, and a generator to send one of them,
//! or one's own, to the device.
//!
//! Numbers are copied from the linked papers. Where a paper left a parameter
//! out, it is left out here too, and the pulse is not offered as reproducible.
use crate::{Both, App, View};
use bioreso_core::{limits::*, protocol::{Command, Ma}, Lang, Mode, State};
use leptos::prelude::*;


#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Better,
    Same,
    Uncompared,
}

pub struct Study {
    pub name: Both,
    pub place: Both,
    /// µs, lowest and highest reported.
    pub width: Option<(u16, u16)>,
    pub hz: Option<(u16, u16)>,
    /// Mean current in µA, if reported.
    pub ua: Option<u32>,
    pub minutes: Option<u8>,
    pub outcome: Outcome,
    pub result: Both,
    pub source: &'static str,
    pub url: &'static str,
    /// Closest program on the device, or why there is none.
    pub mode: Result<Mode, Both>,
}

pub const STUDIES: [Study; 10] = [
    Study {
        name: ("Фіброміалгія, біль під час руху", "Fibromyalgia, pain on movement"),
        place: ("поперек і основа шиї ззаду; з цим приладом лише поперек", "lower back and base of the neck; with this device the lower back only"),
        width: Some((200, 200)), hz: Some((2, 125)), ua: Some(38_800), minutes: Some(30),
        outcome: Outcome::Better,
        result: ("301 жінка, 4 тижні. Біль на 1,0 бала з 10 менший, ніж із плацебо.", "301 women, 4 weeks. Pain 1.0 point out of 10 lower than with placebo."),
        source: "Arthritis & Rheumatology, 2020", url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC7188591",
        mode: Ok(Mode::M3),
    },
    Study {
        name: ("Артроз коліна, висока частота", "Knee osteoarthritis, high frequency"),
        place: ("навколо коліна", "around the knee"),
        width: Some((100, 100)), hz: Some((100, 100)), ua: Some(27_400), minutes: Some(40),
        outcome: Outcome::Same,
        result: ("75 людей, один сеанс. Чутливість до тиску зменшилась, але біль спав так само, як із плацебо.", "75 people, one session. Pressure sensitivity fell, but pain eased no more than with placebo."),
        source: "Physical Therapy, 2012", url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC3386514",
        mode: Ok(Mode::S1),
    },
    Study {
        name: ("Артроз коліна, низька частота", "Knee osteoarthritis, low frequency"),
        place: ("навколо коліна", "around the knee"),
        width: Some((100, 100)), hz: Some((4, 4)), ua: Some(24_100), minutes: Some(40),
        outcome: Outcome::Same,
        result: ("Те саме дослідження. Різниці з плацебо в болю немає.", "The same trial. No difference from placebo in pain."),
        source: "Physical Therapy, 2012", url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC3386514",
        mode: Err(("частоти 4 Гц серед режимів приладу немає", "none of the device's modes runs at 4 Hz")),
    },
    Study {
        name: ("Гіперактивний сечовий міхур, 10 Гц", "Overactive bladder, 10 Hz"),
        place: ("уздовж нерва над внутрішньою кісточкою", "along the nerve above the inner ankle"),
        width: Some((200, 200)), hz: Some((10, 10)), ua: None, minutes: Some(30),
        outcome: Outcome::Better,
        result: ("137 жінок, 12 сеансів. Менше нагальних позивів, ніж із вимкненим приладом; якість життя не відрізнялась.", "137 women, 12 sessions. Less urgency than with the device off; quality of life did not differ."),
        source: "Clinics (São Paulo), 2021", url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC8341038",
        mode: Ok(Mode::S1),
    },
    Study {
        name: ("Гіперактивний сечовий міхур, 20 Гц", "Overactive bladder, 20 Hz"),
        place: ("гомілка біля внутрішньої кісточки", "lower leg near the inner ankle"),
        width: Some((200, 200)), hz: Some((20, 20)), ua: Some(9_000), minutes: Some(30),
        outcome: Outcome::Uncompared,
        result: ("44 людини, струм 0,5–9 мА. Електрод на шкірі не поступився голці, але групи без струму не було.", "44 people, 0.5–9 mA. A skin electrode did as well as a needle, but there was no group without current."),
        source: "Basic and Clinical Neuroscience, 2024", url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC11565666",
        mode: Ok(Mode::S1),
    },
    Study {
        name: ("Сила стегна після операції на коліні", "Thigh strength after knee surgery"),
        place: ("передня поверхня стегна, великі електроди", "front of the thigh, large electrodes"),
        width: Some((250, 1_000)), hz: Some((50, 50)), ua: None, minutes: Some(15),
        outcome: Outcome::Better,
        result: ("Огляд 8 досліджень. Сила відновлюється краще, ніж лише зі звичайною реабілітацією (g = 0,55); якість даних невисока.", "Review of 8 trials. Strength recovers better than with standard care alone (g = 0.55); evidence quality is modest."),
        source: "Sports Health, 2021", url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC8167342",
        mode: Ok(Mode::E3),
    },
    Study {
        name: ("Біль у ногах у літніх людей", "Leg symptoms in older adults"),
        place: ("підошви обох стоп", "soles of both feet"),
        width: Some((450, 970)), hz: Some((20, 44)), ua: Some(15_000), minutes: Some(30),
        outcome: Outcome::Better,
        result: ("129 людей, 8 тижнів. Покращення у 60 % проти 21 % з імітацією.", "129 people, 8 weeks. 60% improved against 21% with sham."),
        source: "BMC Geriatrics, 2024", url: "https://bmcgeriatr.biomedcentral.com/counter/pdf/10.1186/s12877-024-05271-z.pdf",
        mode: Err(("потрібна фаза понад 300 мкс", "it needs a phase over 300 µs")),
    },
    Study {
        name: ("Болісні місячні", "Period pain"),
        place: ("низ живота або грудний відділ спини", "lower abdomen or upper back"),
        width: Some((100, 100)), hz: Some((50, 120)), ua: None, minutes: Some(20),
        outcome: Outcome::Better,
        result: ("Огляд. Висока частота допомагала краще за плацебо, низька ні. Методи досліджень мали вади.", "Review. High frequency beat placebo, low frequency did not. The trials had flaws."),
        source: "Int. Journal of Women's Health, 2020", url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC6955615",
        mode: Err(("для цього прототипу тулуб спереду й груди закриті", "this prototype must not be used on the front of the torso or the chest")),
    },
    Study {
        name: ("Плече після інсульту", "Shoulder after a stroke"),
        place: ("м'язи плеча, під наглядом терапевта", "shoulder muscles, with a therapist"),
        width: Some((250, 350)), hz: Some((30, 35)), ua: None, minutes: None,
        outcome: Outcome::Uncompared,
        result: ("Клінічні рекомендації. Скорочення тривають 10–30 с, загалом 2–4 години на день.", "Clinical guidance. Contractions last 10–30 s, 2–4 hours a day in total."),
        source: "Physiotherapy Canada, 2017", url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC5683854",
        mode: Err(("потрібні довші скорочення й нагляд", "it needs longer contractions and supervision")),
    },
    Study {
        name: ("SCENAR, біль у спині та шиї", "SCENAR, back and neck pain"),
        place: ("болюча ділянка", "painful area"),
        width: None, hz: Some((90, 90)), ua: None, minutes: Some(20),
        outcome: Outcome::Same,
        result: ("60 людей, один сеанс. Не краще за вимкнений прилад (p = 0,22).", "60 people, one session. No better than the device switched off (p = 0.22)."),
        source: "Journal of Clinical Medicine, 2021", url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC8658569",
        mode: Err(("форму й тривалість імпульсу не опубліковано", "pulse shape and width were not published")),
    },
];

/// Settings for the device, and everything in which they differ from the paper.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Plan {
    pub mode: Mode,
    pub width_us: u16,
    pub hz: u16,
    pub minutes: u8,
    /// The paper's current is above what this device allows.
    pub weaker: bool,
    pub shorter: bool,
    pub narrower_sweep: bool,
}

impl Study {
    pub fn plan(&self) -> Option<Plan> {
        let mode = self.mode.ok()?;
        let (width, _) = self.width?;
        let (lo, hi) = self.hz?;
        let minutes = self.minutes.unwrap_or(10);
        let hz = if mode.rate_is_fixed() { mode.preset().1 } else { lo };
        let ok = (MIN_WIDTH_US..=MAX_WIDTH_US).contains(&width) && (MIN_HZ..=MAX_HZ).contains(&hz);
        ok.then_some(Plan {
            mode, width_us: width, hz,
            minutes: minutes.min(MAX_MINUTES),
            weaker: self.ua.is_some_and(|ua| ua > ceiling_ua(width)),
            shorter: minutes > MAX_MINUTES,
            narrower_sweep: mode.rate_is_fixed() && lo != hi,
        })
    }
}

fn range(v: Option<(u16, u16)>) -> String {
    match v {
        None => "?".into(),
        Some((a, b)) if a == b => a.to_string(),
        Some((a, b)) => format!("{a}–{b}"),
    }
}

/// One pulse, a sample every microsecond, for comparison with an oscilloscope.
fn wave_csv(ua: u32, w: u16) -> String {
    let (w, gap) = (w as u32, GAP_US as u32);
    let sign = |t: u32| if t < w { "" } else if (w + gap..2 * w + gap).contains(&t) { "-" } else { "0" };
    (0..=2 * w + gap).fold("time_us,current_ma\n".into(), |s: String, t| match sign(t) {
        "0" => s + &format!("{t},0\n"),
        m => s + &format!("{t},{m}{}\n", Ma(ua)),
    })
}

#[component]
pub fn Base(app: App) -> impl IntoView {
    let mode = RwSignal::new(Mode::S1);
    let width = RwSignal::new(100u16);
    let hz = RwSignal::new(100u16);
    let minutes = RwSignal::new(20u8);
    let ua = RwSignal::new(6_000u32);
    let only = RwSignal::new(false);
    let sent = RwSignal::new(false);
    let copied = RwSignal::new(false);
    let top = Memo::new(move |_| ceiling_ua(width.get()));
    let shown = Memo::new(move |_| ua.get().min(top.get()));
    let number = move |s: String| if app.lang.get() == Lang::Uk { s.replace('.', ",") } else { s };
    let idle = Memo::new(move |_| app.is(State::Idle));
    let take = move |p: Plan| {
        mode.set(p.mode);
        width.set(p.width_us);
        hz.set(p.hz);
        minutes.set(p.minutes);
        sent.set(false);
        if let Some(e) = document().get_element_by_id("generator") {
            e.scroll_into_view();
        }
    };
    let send = move |_| {
        // The mode first: choosing one resets width and rate.
        app.send(Command::SetMode(mode.get()));
        app.send(Command::SetWidth(width.get()));
        if !mode.get().rate_is_fixed() {
            app.send(Command::SetFreq(hz.get()));
        }
        app.send(Command::SetTime(minutes.get()));
        sent.set(true);
    };
    // 700 µs across, so that widths can be compared by eye.
    let pulse = move || {
        let (w, h) = (width.get() as f32 * 0.8, shown.get() as f32 / 30_000.0 * 80.0);
        let gap = GAP_US as f32 * 0.8;
        format!("M0 100H30V{:.1}H{:.1}V100H{:.1}V{:.1}H{:.1}V100H560", 100.0 - h, 30.0 + w, 30.0 + w + gap, 100.0 + h, 30.0 + 2.0 * w + gap)
    };
    // Twelve seconds: one dash per tenth, as tall as the program asks.
    let train = move || {
        let m = mode.get();
        (0..240).fold(String::new(), |d, i| {
            let b = m.beat(hz.get(), i * 50);
            // Slow rates are drawn as they are, one dash per pulse.
            let every = if b.hz < 10 { 20 / b.hz.max(1) } else { (150 / b.hz).clamp(1, 8) } as u32;
            if i % every != 0 || b.envelope == 0 { return d; }
            let h = 40.0 * b.envelope as f32 / 100.0;
            d + &format!("M{:.1} {:.1}V{:.1}", i as f32 * 560.0 / 240.0, 260.0 - h, 260.0 + h)
        })
    };

    view! {
        <section class="base">
            <div class="gen" id="generator">
                <h1>{move || app.t("Імпульси з досліджень", "Pulses from research")}</h1>
                <svg viewBox="0 0 560 330" role="img" aria-label=move || app.t("Форма вибраного імпульсу", "Shape of the chosen pulse")>
                    <path class="grid" d="M0 100H560"/>
                    <path class="v" d=pulse/>
                    <text x="0" y="16">{move || app.t("Один імпульс", "One pulse")}</text>
                    <text x="560" y="16" text-anchor="end">{move || format!("±{} {}, {} {}", number(Ma(shown.get()).to_string()), app.t("мА", "mA"), width.get(), app.t("мкс", "µs"))}</text>
                    <path class="i train" d=train/>
                    <text x="0" y="325">{move || app.t("12 секунд роботи, умовно", "12 seconds of work, schematic")}</text>
                </svg>
                <div class="pick">{Mode::ALL.map(|m| view! {
                    <button aria-pressed=move || (mode.get() == m).to_string() on:click=move |_| {
                        mode.set(m); width.set(m.preset().0); hz.set(m.preset().1); sent.set(false);
                    }>{m.code()}</button>
                })}<span>{move || app.lang.get().mode(mode.get())}</span></div>
                <label for="g-width">{move || app.t("Довжина фази", "Phase width")}<output>{move || width.get()}" "{move || app.t("мкс", "µs")}</output></label>
                <input id="g-width" type="range" min=MIN_WIDTH_US max=MAX_WIDTH_US step="10" prop:value=move || width.get()
                    on:input:target=move |e| { width.set(e.target().value().parse().unwrap_or(100)); sent.set(false) }/>
                <Show when=move || !mode.get().rate_is_fixed()>
                    <label for="g-hz">{move || app.t("Частота", "Frequency")}<output>{move || hz.get()}" "{move || app.t("Гц", "Hz")}</output></label>
                    <input id="g-hz" type="range" min=MIN_HZ max=MAX_HZ step="5" prop:value=move || hz.get()
                        on:input:target=move |e| { hz.set(e.target().value().parse().unwrap_or(80)); sent.set(false) }/>
                </Show>
                <label for="g-ma">{move || app.t("Струм на малюнку", "Current in the drawing")}<output>{move || number(Ma(shown.get()).to_string())}" "{move || app.t("мА", "mA")}</output></label>
                <input id="g-ma" type="range" min=PROBE_UA max=move || top.get() step=STEP_UA prop:value=move || shown.get()
                    on:input:target=move |e| ua.set(e.target().value().parse().unwrap_or(6_000))/>
                <p class="small">{move || format!("{} {} {}. {}", app.t("За такої довжини прилад дозволяє до", "At this width the device allows up to"),
                    number(Ma(top.get()).to_string()), app.t("мА", "mA"),
                    app.t("Сам струм на прилад не передається: його завжди піднімає людина, починаючи з нуля.", "The current itself is not sent: a person always raises it, starting from zero."))}</p>
                <div class="row">
                    <button class="main" disabled=move || !idle.get() on:click=send>{move || app.t("Передати на прилад", "Send to the device")}</button>
                    <button on:click=move |_| {
                        let promise = window().navigator().clipboard().write_text(&wave_csv(shown.get(), width.get()));
                        leptos::task::spawn_local(async move { copied.set(wasm_bindgen_futures::JsFuture::from(promise).await.is_ok()) });
                    }>{move || if copied.get() { app.t("Скопійовано", "Copied") } else { app.t("Копіювати форму, CSV", "Copy the shape, CSV") }}</button>
                </div>
                {move || if sent.get() && app.notice.get().is_none() {
                    view! { <p class="sent">{app.t("Передано. Перевірте на екрані приладу.", "Sent. Check the device screen.")}" "
                        <button on:click=move |_| app.show(View::Control)>{app.t("До приладу", "Go to the device")}</button></p> }.into_any()
                } else if !idle.get() {
                    view! { <p class="sent">{app.t("Прилад зараз зайнятий.", "The device is busy.")}" "
                        <button on:click=move |_| app.send(Command::Stop)>{app.t("Зупинити сеанс", "Stop the session")}</button></p> }.into_any()
                } else {
                    ().into_any()
                }}
            </div>

            <div>
                <crate::record::Record app/>
                <h2>{move || app.t("Що пробували вчені", "What researchers tried")}</h2>
                <p class="lead">{move || app.t(
                    "Числа взято з відкритих публікацій. Це опис того, що робили дослідники, а не призначення: діагноз і лікування лишаються за лікарем.",
                    "The numbers come from open publications. They describe what researchers did and are not a prescription: diagnosis and treatment stay with a doctor.")}</p>
                <div class="pick">
                    <button aria-pressed=move || (!only.get()).to_string() on:click=move |_| only.set(false)>{move || app.t("Усі", "All")}</button>
                    <button aria-pressed=move || only.get().to_string() on:click=move |_| only.set(true)>{move || app.t("Прилад може відтворити", "The device can play")}</button>
                </div>
                <ul class="studies">{STUDIES.iter().map(|s| {
                    let plan = s.plan();
                    view! {
                        <li hidden=move || only.get() && plan.is_none()>
                            <details class="fold"><summary>{move || app.say(s.name)}</summary><div>
                            <p class="nums">{move || {
                                let mut t = format!("{} {}, {} {}", range(s.width), app.t("мкс", "µs"), range(s.hz), app.t("Гц", "Hz"));
                                if let Some(ua) = s.ua { t += &format!(", {} {}", number(Ma(ua).to_string()), app.t("мА", "mA")); }
                                if let Some(m) = s.minutes { t += &format!(", {m} {}", app.t("хв", "min")); }
                                t
                            }}</p>
                            <p class="small">{move || app.t("Де: ", "Where: ")}{move || app.say(s.place)}</p>
                            <p><strong class=match s.outcome { Outcome::Better => "yes", _ => "no" }>{move || match s.outcome {
                                Outcome::Better => app.t("Краще за порівняння. ", "Better than the comparison. "),
                                Outcome::Same => app.t("Не краще за плацебо. ", "No better than placebo. "),
                                Outcome::Uncompared => app.t("Без порівняння з плацебо. ", "Not compared with placebo. "),
                            }}</strong>{move || app.say(s.result)}</p>
                            {match (plan, s.mode) {
                                (Some(p), _) => view! {
                                    <p class="small">{move || {
                                        let mut d = vec![];
                                        if p.weaker { d.push(format!("{} {} {}", app.t("струм лише до", "current only up to"), number(Ma(ceiling_ua(p.width_us)).to_string()), app.t("мА", "mA"))); }
                                        if p.narrower_sweep { d.push(app.t("частота 30–120 Гц", "frequency 30–120 Hz").into()); }
                                        if p.shorter { d.push(format!("{} {MAX_MINUTES} {}", app.t("сеанс до", "session up to"), app.t("хв", "min"))); }
                                        if let Some(b) = p.mode.burst() { d.push(format!("{} {} {}, {} {}", b.on_ms / 1_000, app.t("с", "s"), app.t("роботи", "on"), b.off_ms / 1_000, app.t("с паузи", "s off"))); }
                                        if d.is_empty() { String::new() } else { format!("{} {}.", app.t("Відмінності на приладі:", "Differences on the device:"), d.join(", ")) }
                                    }}</p>
                                    <button on:click=move |_| take(p)>{move || app.t("Взяти в генератор", "Load into the generator")}</button>
                                }.into_any(),
                                (None, Err(why)) => view! { <p class="small">{move || app.t("Не відтворюється: ", "Cannot be played: ")}{move || app.say(why)}"."</p> }.into_any(),
                                _ => ().into_any(),
                            }}
                            <a href=s.url target="_blank" rel="noopener">{s.source}</a>
                            </div></details>
                        </li>
                    }
                }).collect_view()}</ul>
                <p class="small">{move || app.t("Для власних моделей є відкритий набір вимірювань на щурах: ", "For your own models there is an open set of measurements in rats: ")}
                    <a href="https://data.mendeley.com/datasets/9pnx7nj327/1" target="_blank" rel="noopener">"Mendeley Data, CC BY 4.0"</a>
                    {move || app.t(". У ньому форма кожного імпульсу і сила скорочення м'яза.", ". It lists the shape of every pulse and the force of the twitch.")}</p>
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_offered_plan_is_accepted_by_the_device() {
        let mut playable = 0;
        for s in &STUDIES {
            assert_eq!(s.plan().is_some(), s.mode.is_ok(), "{}", s.name.1);
            let Some(p) = s.plan() else { continue };
            playable += 1;
            for c in [Command::SetMode(p.mode), Command::SetWidth(p.width_us), Command::SetFreq(p.hz), Command::SetTime(p.minutes)] {
                assert_eq!(Command::parse(&c.encode()), Ok(c), "{}", s.name.1);
            }
        }
        assert_eq!(playable, 5);
    }

    #[test]
    fn exported_wave_carries_no_net_charge() {
        let sum: f64 = wave_csv(5_500, 200).lines().skip(1).map(|l| l.split_once(',').unwrap().1.parse::<f64>().unwrap()).sum();
        assert!(sum.abs() < 1e-6);
    }
}
