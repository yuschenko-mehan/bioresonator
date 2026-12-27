//! Imitating another device: reads an oscilloscope recording of its output and
//! finds the width, rate and rhythm that this device can repeat.
//!
//! The shape itself is not replayed. The output stage makes flat, balanced
//! phases only, and a foreign shape would escape the limits built around them.
use crate::{App, View};
use bioreso_core::{limits::*, protocol::Command, Lang, Mode, State};
use leptos::prelude::*;
use wasm_bindgen::JsCast;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Reading {
    pub width_us: f64,
    /// Absent if the recording holds a single pulse.
    pub hz: Option<f64>,
    pub peak_ma: f64,
    /// Work and rest in seconds, if the device works in bursts.
    pub burst: Option<(f64, f64)>,
    /// Second phase of the opposite sign.
    pub two_phases: bool,
    /// Net charge of a pulse as a share of the charge of its first phase.
    pub unbalanced: f64,
    pub flat: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trouble { Format, Silent, Coarse }

/// Largest gap between two phases of one pulse.
const WITHIN_PULSE_US: f64 = 400.0;
/// A longer silence than this many periods is a rest.
const REST_PERIODS: f64 = 4.0;

struct Phase { from: f64, to: f64, charge: f64, top: f64 }

pub fn read(text: &str) -> Result<Reading, Trouble> {
    let rows: Vec<(f64, f64)> = text.lines().filter_map(|l| {
        let (t, i) = l.trim().split_once([',', ';', '\t'])?;
        let (t, i) = (t.trim().parse::<f64>().ok()?, i.trim().parse::<f64>().ok()?);
        (t.is_finite() && i.is_finite()).then_some((t, i))
    }).collect();
    if rows.len() < 8 || rows.windows(2).any(|w| w[1].0 <= w[0].0) {
        return Err(Trouble::Format);
    }
    let peak = rows.iter().map(|r| r.1.abs()).fold(0.0, f64::max);
    if peak < 0.05 {
        return Err(Trouble::Silent);
    }
    // Half of the peak marks the edges, as on an oscilloscope.
    let sign = |i: f64| if i.abs() < peak / 2.0 { 0 } else if i > 0.0 { 1 } else { -1 };
    let mut phases: Vec<Phase> = vec![];
    let mut before = 0;
    for w in rows.windows(2) {
        let ((t, i), next) = (w[0], w[1].0);
        let now = sign(i);
        if now != 0 {
            if now != before {
                phases.push(Phase { from: t, to: t, charge: 0.0, top: 0.0 });
            }
            if let Some(p) = phases.last_mut() {
                // A gap in the samples must not count as current.
                let dt = (next - t).min(1_000.0);
                p.to = t + dt;
                p.charge += i * dt;
                p.top = p.top.max(i.abs());
            }
        }
        before = now;
    }
    let mut pulses: Vec<Vec<Phase>> = vec![];
    for p in phases {
        match pulses.last_mut() {
            Some(last) if p.from - last[last.len() - 1].to < WITHIN_PULSE_US && last.len() < 2 && last[0].charge * p.charge < 0.0 => last.push(p),
            _ => pulses.push(vec![p]),
        }
    }
    let first = pulses.first().ok_or(Trouble::Silent)?;
    let (width, samples) = (first[0].to - first[0].from, rows.iter().filter(|r| r.0 >= first[0].from && r.0 < first[0].to).count());
    if samples < 4 {
        return Err(Trouble::Coarse);
    }
    let steps: Vec<f64> = pulses.windows(2).map(|p| p[1][0].from - p[0][0].from).collect();
    let mut sorted = steps.clone();
    sorted.sort_by(f64::total_cmp);
    let period = sorted.get(sorted.len() / 2).copied();
    let burst = period.and_then(|period| {
        let rests: Vec<usize> = steps.iter().enumerate().filter(|(_, s)| **s > period * REST_PERIODS).map(|(i, _)| i).collect();
        // Only a stretch of work between two rests has a known length.
        let [a, b, ..] = rests[..] else { return None };
        Some(((pulses[b][0].from - pulses[a + 1][0].from + period) / 1e6, steps[a].min(steps[b]) / 1e6))
    });
    let net: f64 = first.iter().map(|p| p.charge).sum();
    Ok(Reading {
        width_us: width,
        hz: period.map(|p| 1e6 / p),
        peak_ma: peak,
        burst,
        two_phases: first.len() == 2,
        unbalanced: (net / first[0].charge).abs(),
        flat: first[0].charge.abs() / width / first[0].top > 0.9,
    })
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Copy { pub mode: Mode, pub width_us: u16, pub hz: u16, pub exact: bool }

impl Reading {
    /// The closest that this device may do. The current is never copied.
    pub fn copy(&self) -> Copy {
        let mode = match self.burst {
            None => Mode::S1,
            Some((on, off)) => {
                let far = |m: &Mode| m.burst().map_or(f64::MAX, |b| (b.on_ms as f64 / 1e3 / on).ln().abs() + (b.off_ms as f64 / 1e3 / off).ln().abs());
                Mode::ALL.into_iter().min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(Mode::S1)
            }
        };
        let width = self.width_us.clamp(MIN_WIDTH_US as f64, MAX_WIDTH_US as f64);
        let hz = self.hz.unwrap_or(mode.preset().1 as f64);
        let kept = hz.clamp(MIN_HZ as f64, MAX_HZ as f64);
        Copy {
            mode,
            width_us: (width / 10.0).round() as u16 * 10,
            hz: kept.round() as u16,
            exact: (width - self.width_us).abs() < 5.0 && (kept - hz).abs() < 0.5,
        }
    }
}

/// An invented recording: spikes that die away, 200 µs wide, 100 a second.
pub fn example() -> String {
    let mut s = String::from("time_us,current_ma\n");
    for pulse in 0..12 {
        for k in 0..48 {
            let t = k as f64 * 10.0;
            let i = match k { 0..20 => 14.0 * (-t / 400.0).exp(), 20..40 => -14.0 * (-(t - 200.0) / 400.0).exp(), _ => 0.0 };
            s += &format!("{},{i:.2}\n", pulse * 10_000 + k * 10);
        }
    }
    s
}

#[component]
pub fn Record(app: App) -> impl IntoView {
    let text = RwSignal::new(String::new());
    let sent = RwSignal::new(false);
    let result = Memo::new(move |_| text.with(|t| (!t.trim().is_empty()).then(|| read(t))));
    let number = move |v: f64, digits: usize| { let s = format!("{v:.digits$}"); if app.lang.get() == Lang::Uk { s.replace('.', ",") } else { s } };
    let idle = Memo::new(move |_| app.is(State::Idle));
    let put = move |s: String| { sent.set(false); text.set(s) };
    let open = move |e: leptos::ev::Event| {
        let file = e.target().and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok()).and_then(|i| i.files()).and_then(|f| f.get(0));
        if let Some(f) = file {
            leptos::task::spawn_local(async move {
                match wasm_bindgen_futures::JsFuture::from(f.text()).await.ok().and_then(|t| t.as_string()) {
                    Some(t) => put(t),
                    None => app.notice.set(Some(("Файл не вдалося прочитати.", "The file could not be read."))),
                }
            });
        }
    };
    let send = move |c: Copy| {
        // The mode first: choosing one resets width and rate.
        app.send(Command::SetMode(c.mode));
        app.send(Command::SetWidth(c.width_us));
        app.send(Command::SetFreq(c.hz));
        sent.set(true);
    };
    view! {
        <div class="record">
            <h2>{move || app.t("Імітувати інший прилад", "Imitate another device")}</h2>
            <p>{move || app.t(
                "Запишіть вихід іншого приладу осцилографом на резисторі 1 кОм, ніколи не на тілі. Застосунок знайде в записі довжину, частоту й ритм імпульсів.",
                "Record the output of the other device with an oscilloscope on a 1 kΩ resistor, never on a body. The app finds the width, rate and rhythm of the pulses.")}</p>
            <div class="row">
                <label class="file">{move || app.t("Відкрити файл CSV", "Open a CSV file")}<input type="file" accept=".csv,.txt,text/csv,text/plain" on:change=open/></label>
                <button on:click=move |_| put(example())>{move || app.t("Показати на прикладі", "Show an example")}</button>
            </div>
            <label for="csv">{move || app.t("Або вставте рядки: час у мкс, струм у мА", "Or paste rows: time in µs, current in mA")}</label>
            <textarea id="csv" rows="4" spellcheck="false" prop:value=text on:input=move |e| put(event_target_value(&e)) placeholder="time_us,current_ma"></textarea>
            {move || result.get().map(|r| match r {
                Err(t) => view! { <p class="stopped" role="status">{match t {
                    Trouble::Format => app.t("Не бачу двох стовпців чисел із часом, що зростає.", "I cannot find two columns of numbers with growing time."),
                    Trouble::Silent => app.t("У записі немає імпульсів.", "There are no pulses in the recording."),
                    Trouble::Coarse => app.t("Запис надто грубий: треба щонайменше 4 точки на одну фазу.", "The recording is too coarse: it needs at least 4 samples in a phase."),
                }}</p> }.into_any(),
                Ok(r) => {
                    let c = r.copy();
                    view! {
                        <h3>{app.t("Що в записі", "What the recording shows")}</h3>
                        <p class="read">{format!("{} {}, {}{} {} {}", number(r.width_us, 0), app.t("мкс", "µs"),
                            r.hz.map_or(String::new(), |hz| format!("{} {}, ", number(hz, 0), app.t("Гц", "Hz"))),
                            app.t("до", "up to"), number(r.peak_ma, 1), app.t("мА", "mA"))}
                            {r.burst.map(|(on, off)| format!(", {} {} {} {} {}", number(on, 1), app.t("с роботи,", "s on,"), number(off, 1), app.t("с паузи", "s off"), ""))}</p>
                        {(!r.two_phases || r.unbalanced > 0.1).then(|| view! { <p class="stopped">{app.t(
                            "Заряд фаз у цього приладу не зрівноважений. Довго такий струм може подразнити шкіру. Наш прилад цього не повторює: його фази завжди рівні.",
                            "The phases of that device are not balanced. Over time such current can irritate the skin. Our device does not repeat this: its phases are always equal.")}</p> })}
                        {(!r.flat).then(|| view! { <p>{app.t(
                            "Форма не прямокутна. Її наш вихід повторити не може, тож відчуття будуть інші.",
                            "The shape is not rectangular. Our output cannot repeat it, so it will feel different.")}</p> })}
                        <h3>{app.t("Що зробить наш прилад", "What our device will do")}</h3>
                        <p class="copy">{format!("{}, {} {}, {} {}", c.mode.code(), c.width_us, app.t("мкс", "µs"), c.hz, app.t("Гц", "Hz"))}
                            {(!c.exact).then(|| app.t(". Це найближче з дозволеного.", ". This is the closest allowed."))}</p>
                        <p class="small">{format!("{} {} {}. {}", app.t("Струм у записі:", "Current in the recording:"), number(r.peak_ma, 1), app.t("мА", "mA"),
                            app.t("Його не копіюємо: ви самі піднімаєте струм від нуля в межах для вашого електрода.", "It is not copied: you raise the current from zero yourself, within the limit for your electrode."))}</p>
                        <button class="main" disabled=move || !idle.get() on:click=move |_| send(c)>{app.t("Передати імітацію на прилад", "Send the imitation to the device")}</button>
                        {move || (sent.get() && app.notice.get().is_none()).then(|| view! { <p class="sent">{app.t("Передано. Перевірте на екрані приладу.", "Sent. Check the device screen.")}" "
                            <button on:click=move |_| app.show(View::Control)>{app.t("До приладу", "Go to the device")}</button></p> })}
                        {move || (!idle.get()).then(|| view! { <p class="sent">{app.t("Прилад зараз зайнятий.", "The device is busy.")}" "
                            <button on:click=move |_| app.send(Command::Stop)>{app.t("Зупинити сеанс", "Stop the session")}</button></p> })}
                    }.into_any()
                }
            })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Flat phases sampled every 5 µs.
    fn wave(width: f64, hz: f64, on: f64, off: f64, seconds: f64, second_phase: f64) -> String {
        let (mut s, period) = (String::new(), 1e6 / hz);
        let mut start = 0.0;
        while start < seconds * 1e6 {
            if off == 0.0 || start % ((on + off) * 1e6) < on * 1e6 {
                s += &format!("{},0\n", start - 5.0);
                let mut t = 0.0;
                while t <= 2.0 * width + 30.0 {
                    let i = if t < width { 8.0 } else if t >= width + 10.0 && t < 2.0 * width + 10.0 { -8.0 * second_phase } else { 0.0 };
                    s += &format!("{},{i}\n", start + t);
                    t += 5.0;
                }
            }
            start += period;
        }
        s
    }

    #[test]
    fn a_plain_tens_device_is_copied() {
        let r = read(&wave(200.0, 100.0, 1.0, 0.0, 0.2, 1.0)).unwrap();
        assert!((r.width_us - 200.0).abs() < 6.0 && (r.hz.unwrap() - 100.0).abs() < 0.5, "{r:?}");
        assert!(r.flat && r.two_phases && r.unbalanced < 0.05 && r.burst.is_none(), "{r:?}");
        assert_eq!(r.copy(), Copy { mode: Mode::S1, width_us: 200, hz: 100, exact: true });
    }

    #[test]
    fn bursts_choose_the_closest_program() {
        let r = read(&wave(250.0, 50.0, 10.0, 20.0, 75.0, 1.0)).unwrap();
        let (on, off) = r.burst.unwrap();
        assert!((on - 10.0).abs() < 0.2 && (off - 20.0).abs() < 0.2, "{on} {off}");
        assert_eq!(r.copy().mode, Mode::E3);
    }

    #[test]
    fn what_is_out_of_bounds_is_brought_back_and_reported() {
        let c = read(&wave(500.0, 200.0, 1.0, 0.0, 0.1, 1.0)).unwrap().copy();
        assert_eq!((c.width_us, c.hz, c.exact), (MAX_WIDTH_US, MAX_HZ, false));
        assert!(read(&wave(200.0, 100.0, 1.0, 0.0, 0.1, 0.0)).unwrap().unbalanced > 0.9);
        let e = read(&example()).unwrap();
        assert!(!e.flat && e.unbalanced < 0.05, "{e:?}");
        let single = read(&wave(100.0, 100.0, 1.0, 0.0, 0.005, 1.0)).unwrap();
        assert_eq!((single.hz, single.two_phases), (None, true));
    }

    #[test]
    fn nonsense_is_refused() {
        assert_eq!(read("hello\n1,2"), Err(Trouble::Format));
        assert_eq!(read(&(0..50).map(|t| format!("{t},0\n")).collect::<String>()), Err(Trouble::Silent));
        assert_eq!(read(&(0..50).map(|t| format!("{},{}\n", t * 100, if t % 10 == 1 { 5 } else { 0 })).collect::<String>()), Err(Trouble::Coarse));
    }
}
