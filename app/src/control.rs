//! Controls: the same screen for the demo and for a real device.
use crate::{device::Device, App, Both, Fold, Link, Point};
use bioreso_core::{limits::*, sim::Stage, protocol::{Command, Ma}, Button, Group, Lang, Mode, Size, State, Status, Volume, Why};
use leptos::prelude::*;

/// One small chart. `y` returns nothing where there was no reading, and the
/// line breaks there instead of inventing values.
fn line(h: &[Point], top: f64, height: f64, max: f64, y: impl Fn(&Point) -> Option<f64>) -> String {
    let end = h.last().map_or(0.0, |p| p.t);
    let mut d = String::new();
    let mut pen = false;
    for p in h {
        let x = 600.0 - (end - p.t) * 5.0;
        match y(p) {
            Some(v) if x >= 0.0 => {
                d += &format!("{}{x:.1} {:.1}", if pen { 'L' } else { 'M' }, top + height - v.min(max) / max * height);
                pen = true;
            }
            _ => pen = false,
        }
    }
    d
}

fn csv(h: &[Point]) -> String {
    h.iter().fold("second,z_ohm,current_ma\n".to_string(), |s, p| {
        s + &format!("{:.1},{},{}\n", p.t, p.z.map_or(String::new(), |z| z.to_string()), Ma(p.ua))
    })
}

#[component]
pub fn Control(app: App) -> impl IntoView {
    let status = move || app.status.get();
    let get = move |f: fn(&Status) -> u32| Memo::new(move |_| app.status.with(|s| s.as_ref().map_or(0, f)));
    let amp = get(|s| s.amp_ua);
    let goal = get(|s| s.goal_ua);
    let ceiling = get(|s| s.max_ua);
    let left = get(|s| s.left_s as u32);
    let width = get(|s| s.width_us as u32);
    let hz = get(|s| s.hz as u32);
    let minutes = get(|s| s.minutes as u32);
    let mode = Memo::new(move |_| app.mode());
    let open = Memo::new(move |_| !app.hidden());
    let running = Memo::new(move |_| app.is(State::Running));
    let idle = Memo::new(move |_| app.is(State::Idle));
    let active = Memo::new(move |_| app.is(State::Running) || app.is(State::Checking) || app.is(State::Probing) || app.is(State::Confirm) || app.is(State::Listening));
    let number = move |s: String| if app.lang.get() == Lang::Uk { s.replace('.', ",") } else { s };
    let peak = Memo::new(move |_| {
        let most = app.history.with(|h| h.iter().filter_map(|p| p.z).max().unwrap_or(0));
        most.div_ceil(2_000).max(1) * 2_000
    });
    let copied = RwSignal::new(false);
    let slider = move |id: &'static str, uk: &'static str, en: &'static str, unit: (&'static str, &'static str), lo: u32, hi: u32, step: u32, value: Memo<u32>, off: Signal<bool>, make: fn(u32) -> Command| view! {
        <label for=id>{move || app.t(uk, en)}<output>{move || value.get()}" "{move || app.say(unit)}</output></label>
        <input id=id type="range" min=lo max=hi step=step prop:value=move || value.get() disabled=move || off.get()
            on:change:target=move |e| if let Ok(v) = e.target().value().parse() { app.send(make(v)) }/>
    };
    let busy = Signal::derive(move || !idle.get());

    view! {
        <section class="bar">
            <h1>{move || app.t("Прилад", "Device")}</h1>
            <p>{move || match app.link.get() {
                Link::Demo => app.t("Демо: шкіра уявна, струму немає", "Demo: imaginary skin, no current"),
                Link::Connecting => app.t("З'єднуюся…", "Connecting…"),
                Link::Device => app.t("Прилад під'єднано", "Device connected"),
            }}</p>
            <Show when=move || app.link.get() == Link::Demo fallback=move || view! {
                <button on:click=move |_| app.leave()>{move || app.t("Від'єднати", "Disconnect")}</button>
            }>
                <button aria-pressed=move || app.audible.get().to_string() on:click=move |_| app.audible.update(|a| *a = !*a)>{move || app.t("Звук імпульсів", "Pulse sound")}</button>
                <button on:click=move |_| app.connect()>{move || app.t("Під'єднати прилад", "Connect a device")}</button>
            </Show>
        </section>

        {move || app.active.get().filter(|a| !a.finished).map(|a| view! {
            <p class="trial"><strong>{app.t("Дослід", "Trial")}": "{a.trial.zone.title(app.lang.get())}</strong>" "
                {if a.trial.arm.is_none() {
                    app.t("Запустіть сеанс і залиште струм на нулі.", "Start the session and leave the current at zero.")
                } else {
                    app.t("Запустіть сеанс і підніміть струм до виразного, але не болісного відчуття.", "Start the session and raise the current to a clear but painless sensation.")
                }}</p>
        })}

        <section class="desk">
            <div class="col">
                <div class="now" class:on=move || running.get() class:bad=move || app.is(State::Fault)>
                    <p class="state" role="status">
                        <strong>{move || status().map(|s| app.lang.get().state(s.state))}</strong>
                        <span>{move || status().map(|s| app.lang.get().why(s.why))}</span>
                    </p>
                    <div class="amp">
                        <button aria-label=move || app.t("Зменшити струм", "Lower the current")
                            disabled=move || !running.get() || amp.get() == 0
                            on:click=move |_| app.send(Command::SetAmp(amp.get().saturating_sub(STEP_UA)))>"−"</button>
                        <p><b>{move || number(Ma(amp.get()).to_string())}</b>" "{move || app.t("мА", "mA")}
                            // The limit depends on the program and would give it away.
                            <Show when=move || { goal.get() > amp.get() }><small>{move || app.t("ваш рівень", "your level")}" "{move || number(Ma(goal.get()).to_string())}</small></Show>
                            <Show when=move || open.get()><small>{move || app.t("межа", "limit")}" "{move || number(Ma(ceiling.get()).to_string())}</small></Show></p>
                        <button aria-label=move || app.t("Збільшити струм", "Raise the current")
                            disabled=move || { !running.get() || amp.get() >= ceiling.get() }
                            on:click=move |_| app.send(Command::SetAmp((amp.get() + STEP_UA).min(ceiling.get())))>"+"</button>
                    </div>
                    {move || if active.get() {
                        view! { <button class="stop" on:click=move |_| app.send(Command::Stop)>{move || app.t("Стоп", "Stop")}</button> }.into_any()
                    } else {
                        view! { <button class="go" disabled=move || !idle.get() on:click=move |_| app.send(Command::Start)>{move || app.t("Старт", "Start")}</button> }.into_any()
                    }}
                    <p class="hint">{move || status().map(|s| match s.state {
                        State::Confirm => app.t("Тепер натисніть ручку на приладі, щоб дозволити старт.", "Now press the knob on the device to allow the start."),
                        State::Running if s.amp_ua == 0 => app.t("Контакт є. Піднімайте струм кнопкою «+».", "Contact is good. Raise the current with “+”."),
                        State::Running if s.goal_ua > s.amp_ua => app.t("Шкіра підсохла, і струм зменшився. Прилад сам поверне його до вашого рівня, повільно, по 0,5 мА.", "The skin has dried and the current went down. The device brings it back to your level by itself, slowly, 0.5 mA at a time."),
                        State::Running if s.rest => app.t("Пауза, м'яз відпочиває. Додати струм можна під час скорочення.", "Rest. The current can be raised during a contraction."),
                        State::Checking => app.t("Прилад перевіряє сам себе, електроди від'єднано.", "The device is testing itself with the electrodes disconnected."),
                        State::Running if s.inner => app.t("Імітація тіла: струм іде в резистор усередині приладу.", "Mock body: the current goes into a resistor inside the device."),
                        State::Probing => app.t("Іде перевірка контакту слабкими імпульсами.", "Checking contact with weak pulses."),
                        State::Fault if s.why == Why::HardwareTrip => app.t("Вийміть батарею та перевірте плату.", "Remove the battery and check the board."),
                        State::Fault => app.t("Усуньте причину й натисніть «Назад» на приладі.", "Fix the cause and press Back on the device."),
                        State::Listening => app.t("Прилад слухає м'яз, струму немає. Показ на сторінці «М'язи».", "The device is reading a muscle, there is no current. See the Muscles page."),
                        State::Idle if s.why == Why::Range => app.t("Перемикач стоїть на 100 мА. Це лише для м'язів: виберіть режим м'язів або поверніть перемикач на 30 мА.", "The switch stands at 100 mA. That is for muscles only: choose a muscle mode or set the switch back to 30 mA."),
                        State::Idle => app.t("Натисніть «Старт». Струм почнеться з нуля.", "Press Start. The current begins at zero."),
                        _ => "",
                    })}</p>
                    <Show when=move || app.is(State::Confirm) && app.link.get() == Link::Demo>
                        <button class="go" on:click=move |_| app.press(Button::Ok)>{move || app.t("Дозволити старт", "Allow the start")}</button>
                        <p class="hint">{move || app.t("У демо ця кнопка замінює ручку приладу.", "In the demo this button stands in for the knob.")}</p>
                    </Show>
                    <p class="hint"><strong>{move || mode.get().map_or("?", |m| m.code())}</strong>" "{move || mode.get().map_or(app.t("Сліпе порівняння: назву режиму приховано", "Blind comparison: the mode is hidden"), |m| app.lang.get().mode(m))}</p>
                </div>

                <dl class="facts">
                    <div><dt>{move || app.t("Залишилось", "Time left")}</dt><dd>{move || format!("{}:{:02}", left.get() / 60, left.get() % 60)}</dd></div>
                    <div><dt>{move || app.t("Опір", "Resistance")}</dt><dd>{move || match status().and_then(|s| s.z_ohm) {
                        Some(z) => format!("{} {}", number(format!("{:.1}", z as f32 / 1e3)), app.t("кОм", "kΩ")),
                        None => "—".into(),
                    }}</dd></div>
                    <div><dt>{move || app.t("Контакт", "Contact")}</dt><dd>{move || match status().and_then(|s| s.z_ohm).map_or(0, contact_bars) {
                        4 => app.t("добрий", "good"),
                        3 => app.t("достатній", "fair"),
                        1 | 2 => app.t("слабкий", "weak"),
                        _ => "—",
                    }}</dd></div>
                    <div><dt>{move || app.t("Заряд фази", "Phase charge")}</dt><dd>{move || if app.hidden() { "?".into() } else { format!("{} {}", number(format!("{:.2}", amp.get() as f32 * width.get() as f32 / 1e6)), app.t("мкКл", "µC")) }}</dd></div>
                    <div><dt>{move || app.t("Батарея", "Battery")}</dt><dd>{move || status().map(|s| format!("{} %", s.battery))}</dd></div>
                </dl>

            </div>

            <div class="col">
                <Device app/>
                <Show when=move || app.link.get() == Link::Demo>
                    <Fold app title=("Спробуйте завадити приладу", "Try to upset the device")><Hands app/></Fold>
                </Show>
            </div>

            <div class="col">
                <Show when=move || busy.get()><p class="hint">{move || app.t("Налаштування змінюються, коли сеанс зупинено.", "Settings change only while the session is stopped.")}</p></Show>
                <Show when=move || open.get()>
                <Fold app title=("Режим і налаштування", "Mode and settings")>
                <fieldset disabled=move || busy.get()>
                    <Electrodes app/>
                    {move || app.status.with(|s| s.and_then(|s| s.care)).map(|ma| view! {
                        <p class="stopped">{move || app.t("Увімкнено межу для обережного місця: ", "The limit for a delicate place is on: ")}{ma}{move || app.t(" мА.", " mA.")}</p>
                        <button on:click=move |_| app.send(Command::SetCare(None))>{move || app.t("Зняти: електроди на руці, нозі чи попереку", "Lift it: electrodes are on an arm, leg or lower back")}</button>
                    })}
                    {[Group::Points, Group::Muscles].map(|g| view! {
                        <h3>{move || app.lang.get().group(g)}</h3>
                        <div class="modes">{Mode::ALL.into_iter().filter(|m| m.group() == g).map(|m| view! {
                            <button aria-pressed=move || (mode.get() == Some(m)).to_string() on:click=move |_| app.send(Command::SetMode(m))>
                                <b>{m.code()}</b><span>{move || app.lang.get().mode(m)}</span>
                            </button>
                        }).collect_view()}</div>
                    })}
                    {slider("width", "Довжина фази", "Phase width", ("мкс", "µs"), MIN_WIDTH_US as u32, MAX_WIDTH_US as u32, 10, width, busy, |v| Command::SetWidth(v as u16))}
                    <Show when=move || !mode.get().is_some_and(Mode::rate_is_fixed) fallback=move || view! { <p class="hint">{move || match mode.get() {
                        Some(Mode::M3) => app.t("Частота сама змінюється від 30 до 120 Гц.", "The frequency sweeps from 30 to 120 Hz."),
                        Some(Mode::P1) => app.t("Частота сама змінюється: 3 с 2 Гц, 3 с 100 Гц.", "The frequency alternates: 3 s at 2 Hz, 3 s at 100 Hz."),
                        _ => app.t("Частота завжди 1 Гц.", "The frequency is always 1 Hz."),
                    }}</p> }>
                        {slider("hz", "Частота", "Frequency", ("Гц", "Hz"), MIN_HZ as u32, MAX_HZ as u32, 5, hz, busy, |v| Command::SetFreq(v as u16))}
                    </Show>
                    {slider("minutes", "Час сеансу", "Session time", ("хв", "min"), MIN_MINUTES as u32, MAX_MINUTES as u32, 1, minutes, busy, |v| Command::SetTime(v as u8))}
                    <div class="slots">{[1u8, 2, 3].map(|n| view! {
                        <div><span>{move || app.t("Профіль", "Profile")}" "{n}</span>
                            <button on:click=move |_| app.send(Command::LoadProfile(n))>{move || app.t("Взяти", "Load")}</button>
                            <button on:click=move |_| app.send(Command::SaveProfile(n))>{move || app.t("Записати", "Save")}</button></div>
                    })}</div>
                </fieldset>
                </Fold>
                </Show>
                <Fold app title=("Однакова дія на різній шкірі", "Same effect on different skin")>
                    <p>{move || app.t(
                        "Ви вибираєте рівень за відчуттям, а прилад тримає саме цей струм. Коли опір шкіри змінюється, він сам додає або знімає напругу.",
                        "You choose a level by feel, and the device keeps exactly that current. When the skin's resistance changes, it raises or lowers the voltage by itself.")}</p>
                    <p>{move || app.t(
                        "Якщо шкіра надто суха, напруги не вистачає і струм падає. Коли шкіра знову проводить, струм повертається по 0,5 мА кожні 2 секунди, але не вище рівня, який ви вже відчули. Натиснете «−», і новий рівень стане нижчим.",
                        "If the skin is too dry, the voltage runs out and the current falls. Once the skin conducts again, the current returns by 0.5 mA every 2 seconds, but never above a level you have already felt. Press “−” and your level becomes lower.")}</p>
                    <p>{move || app.t(
                        "Якщо електрод зсунувся чи відпав, прилад починає з нуля, і рівень знову вибираєте ви.",
                        "If an electrode shifts or falls off, the device starts from zero and you choose the level again.")}</p>
                    <p>{move || app.t(
                        "Глибину прилад не вимірює. На неї впливають також розмір електродів, відстань між ними, довжина фази й жир під шкірою: ",
                        "The device does not measure depth. Electrode size, the distance between electrodes, phase width and fat under the skin matter too: ")}
                        <a href="https://pmc.ncbi.nlm.nih.gov/articles/PMC4668340/" target="_blank" rel="noopener">{move || app.t("з товщою складкою шкіри потрібен був більший струм", "a thicker skinfold needed more current")}</a>
                        {move || app.t(". Щоб дія була схожою щоразу, ставте ті самі електроди на те саме місце й не змінюйте довжину фази.", ". For a similar effect each time, put the same electrodes on the same place and keep the phase width.")}</p>
                </Fold>
                <Fold app title=("Імітація тіла", "Mock body")>
                    <p>{move || app.t(
                        "Прилад вимикає електроди й пускає струм у власний резистор. Так можна побачити всю роботу, не торкаючись нікого.",
                        "The device disconnects the electrodes and sends the current into its own resistor. You can watch it work without touching anyone.")}</p>
                    <button aria-pressed=move || status().is_some_and(|s| s.inner).to_string() disabled=move || busy.get()
                        on:click=move |_| app.send(Command::SetInner(!status().is_some_and(|s| s.inner)))>{move || app.t("Струм лише всередині приладу", "Current only inside the device")}</button>
                </Fold>
                <Fold app title=("Звук приладу", "Device sound")>
                    <div class="pick volume">{Volume::ALL.map(|v| view! {
                        <button aria-pressed=move || status().is_some_and(|s| s.sound == v).to_string()
                            on:click=move |_| app.send(Command::SetSound(v))>{move || app.lang.get().volume(v)}</button>
                    })}</div>
                </Fold>
                <Fold app title=("Графік", "Chart")>
                <figure>
                    <figcaption><span>{move || app.t("Останні дві хвилини", "Last two minutes")}</span>
                        <button on:click=move |_| {
                            let text = app.history.with_untracked(|h| csv(h));
                            let promise = window().navigator().clipboard().write_text(&text);
                            leptos::task::spawn_local(async move {
                                copied.set(wasm_bindgen_futures::JsFuture::from(promise).await.is_ok());
                            });
                        }>{move || if copied.get() { app.t("Скопійовано", "Copied") } else { app.t("Копіювати CSV", "Copy CSV") }}</button>
                    </figcaption>
                    <svg viewBox="0 0 640 250" role="img" aria-label=move || app.t("Графіки опору та струму", "Resistance and current charts")>
                        <text x="0" y="16">{move || app.t("Опір, кОм", "Resistance, kΩ")}</text>
                        <path class="grid" d="M0 30H600M0 80H600M0 130H600"/>
                        <text x="606" y="35">{move || peak.get() / 1_000}</text><text x="606" y="85">{move || peak.get() / 2_000}</text><text x="606" y="135">"0"</text>
                        <path class="z" d=move || app.history.with(|h| line(h, 30.0, 100.0, peak.get() as f64, |p| p.z.map(f64::from)))/>
                        <text x="0" y="168">{move || app.t("Струм, мА", "Current, mA")}</text>
                        <path class="grid" d="M0 180H600M0 240H600"/>
                        <text x="606" y="185">{move || ceiling.get() / 1_000}</text><text x="606" y="245">"0"</text>
                        <path class="a" d=move || app.history.with(|h| line(h, 180.0, 60.0, ceiling.get().max(1) as f64, |p| Some(p.ua as f64)))/>
                    </svg>
                </figure>
                </Fold>
                <Fold app title=("Порівняння точок", "Compare spots")><Spots app/></Fold>
                <Fold app title=("Журнал", "Log")>
                <ol class="log">{move || app.events.with(|v| v.iter().rev().take(12).map(|e| view! {
                    <li><time>{format!("{}:{:02}", e.second / 60, e.second % 60)}</time>
                        <span>{app.lang.get().state(e.state)}{(e.why != Why::Nothing).then(|| format!(": {}", app.lang.get().why(e.why).to_lowercase()))}</span></li>
                }).collect_view())}</ol>
                </Fold>
            </div>
        </section>
    }
}

/// Compares resistance between spots, as DiaDENS and PS 705 do, but shows how
/// far the readings scatter and names a difference only when it is larger.
#[component]
fn Spots(app: App) -> impl IntoView {
    const READINGS: usize = 5;
    let spots = RwSignal::new(Vec::<(f64, f64)>::new());
    // Resistance depends on the current, so only zero-current readings count.
    let ready = Memo::new(move |_| app.is(State::Running) && app.history.with(|h| {
        h.len() >= READINGS && h[h.len() - READINGS..].iter().all(|p| p.ua == 0 && p.z.is_some())
    }));
    let take = move |_| {
        let z: Vec<f64> = app.history.with_untracked(|h| h.iter().rev().take(READINGS).filter_map(|p| p.z).map(f64::from).collect());
        let mean = z.iter().sum::<f64>() / z.len().max(1) as f64;
        let spread = z.iter().fold(0.0f64, |m, v| m.max((v - mean).abs()));
        spots.update(|s| s.push((mean, spread)));
    };
    let number = move |v: f64| { let s = format!("{:.1}", v / 1e3); if app.lang.get() == Lang::Uk { s.replace('.', ",") } else { s } };
    view! {
        <div class="spots">
            <p class="small">{move || app.t(
                "Запустіть сеанс, лишіть струм на нулі, торкніться точки й запишіть замір. Різниця залежить від поту й притиску, тож це підказка, а не діагноз.",
                "Start a session, leave the current at zero, touch a spot and record it. Differences depend on sweat and pressure, so this is a hint, not a diagnosis.")}</p>
            <div class="row">
                <button disabled=move || !ready.get() on:click=take>{move || app.t("Записати замір", "Record a reading")}</button>
                <Show when=move || spots.with(|s| !s.is_empty())>
                    <button on:click=move |_| spots.set(vec![])>{move || app.t("Очистити", "Clear")}</button>
                </Show>
            </div>
            <ol>{move || spots.with(|s| {
                let max = s.iter().map(|p| p.0).fold(1.0, f64::max);
                let (first, noise) = s.first().copied().unwrap_or_default();
                s.iter().enumerate().map(|(i, (z, spread))| view! {
                    <li><b>{i + 1}</b><i><span style=format!("width:{:.0}%", z / max * 100.0)></span></i>
                        <span>{number(*z)}" "{app.t("кОм", "kΩ")}</span>
                        <small>{if i == 0 { app.t("точка для порівняння", "reference spot") }
                            // 10 %: ordinary drift of the same spot between touches.
                            else if (z - first).abs() <= (spread + noise).max(first * 0.1) { app.t("як перша", "same as the first") }
                            else if *z < first { app.t("нижчий опір", "lower resistance") }
                            else { app.t("вищий опір", "higher resistance") }}</small></li>
                }).collect_view()
            })}</ol>
        </div>
    }
}

/// The current is spread over the electrode, so its limit depends on the size.
#[component]
pub fn Electrodes(app: App, #[prop(default = None)] care: Option<u8>) -> impl IntoView {
    let place = care.map_or(u32::MAX, |ma| u32::from(ma) * 1000);
    let max = move || app.status.with(|s| s.map_or(String::new(), |s| Ma(s.max_ua.min(place)).to_string()));
    view! {
        <h3>{move || app.t("Розмір електрода", "Electrode size")}</h3>
        <div class="pick sizes">{Size::ALL.map(|z| view! {
            <button aria-pressed=move || app.status.with(|s| s.is_some_and(|s| s.size == z)).to_string() disabled=move || !app.is(State::Idle)
                on:click=move |_| app.send(Command::SetSize(z))>{move || z.name(app.lang.get())}</button>
        })}</div>
        <p class="hint">{move || app.t("Якщо електроди різні, виберіть менший. Межа струму ", "If they differ, choose the smaller one. The current limit is ")}
            {move || if app.english() { max() } else { max().replace('.', ",") }}" "{move || app.t("мА.", "mA.")}</p>
    }
}

/// The switch on the demo device. A real one can only be moved by hand.
#[component]
pub fn Strong(app: App) -> impl IntoView {
    let strong = Memo::new(move |_| app.status.with(|s| s.is_some_and(|s| s.strong)));
    view! {
        <div class="pick" role="group">{[(false, "до 30 мА", "up to 30 mA"), (true, "до 100 мА", "up to 100 mA")].map(|(on, uk, en)| view! {
            <button aria-pressed=move || (strong.get() == on).to_string() disabled=move || app.link.get() != Link::Demo on:click=move |_| app.switch(on)>{move || app.t(uk, en)}</button>
        })}</div>
    }
}

type Part = fn(&mut Stage) -> &mut bool;
const FAULTS: [(Both, Part); 3] = [
    (("Зламати транзистор", "Break a transistor"), |s| &mut s.weak),
    (("Замкнути ключ", "Short a switch"), |s| &mut s.shorted),
    (("Зіпсувати аварійне вимкнення", "Break the safety cut-off"), |s| &mut s.stuck),
];

/// What a person's hands would do to a real device.
#[component]
fn Hands(app: App) -> impl IntoView {
    let contact = RwSignal::new(80u32);
    let (short, usb) = (RwSignal::new(false), RwSignal::new(false));
    let drying = RwSignal::new(false);
    let answer = RwSignal::new(None::<String>);
    view! {
        <div class="hands">
            <label for="contact">{move || app.t("Притиск електродів", "Electrode pressure")}<output>{move || contact.get()}" %"</output></label>
            <input id="contact" type="range" min="0" max="100" prop:value=move || contact.get()
                on:input:target=move |e| {
                    contact.set(e.target().value().parse().unwrap_or(80));
                    app.touch(|d| d.skin.contact = contact.get_untracked() as f32 / 100.0);
                }/>
            <div class="row">
                <button on:click=move |_| { contact.set(0); app.touch(|d| d.skin.contact = 0.0) }>{move || app.t("Відірвати електрод", "Lift an electrode")}</button>
                <button on:click=move |_| { contact.set(80); app.touch(|d| d.skin.contact = 0.8) }>{move || app.t("Притиснути", "Press it back")}</button>
                <button aria-pressed=move || short.get().to_string() on:click=move |_| { short.update(|s| *s = !*s); app.touch(|d| d.skin.touching = short.get_untracked()) }>{move || app.t("Замкнути електроди", "Touch electrodes together")}</button>
                <button aria-pressed=move || usb.get().to_string() on:click=move |_| { usb.update(|s| *s = !*s); app.touch(|d| d.usb = usb.get_untracked()) }>{move || app.t("Увімкнути USB", "Plug in USB")}</button>
                {FAULTS.map(|((uk, en), part)| {
                    let on = RwSignal::new(false);
                    view! { <button aria-pressed=move || on.get().to_string() on:click=move |_| { on.update(|s| *s = !*s); app.touch(|d| *part(&mut d.stage) = on.get_untracked()) }>{move || app.t(uk, en)}</button> }
                })}
            </div>
            <h3>{move || app.t("Перемикач струму на новій платі", "Current switch of the new board")}</h3>
            <Strong app/>
            <h3>{move || app.t("Яка шкіра", "What kind of skin")}</h3>
            <div class="pick">{[(0.0, "Суха", "Dry"), (0.4, "Звичайна", "Ordinary"), (0.9, "Волога", "Moist")].map(|(wet, uk, en)| view! {
                <button on:click=move |_| { drying.set(false); app.touch(|d| (d.skin.moisture, d.skin.drying) = (wet, false)) }>{move || app.t(uk, en)}</button>
            })}
                <button aria-pressed=move || drying.get().to_string() on:click=move |_| { drying.update(|s| *s = !*s); app.touch(|d| d.skin.drying = drying.get_untracked()) }>{move || app.t("Повільно висихає", "Slowly drying")}</button></div>
            <p class="hint">{move || app.t("Підніміть струм до 30 мА і натисніть «Повільно висихає»: за пів хвилини струм почне падати. Натисніть ще раз, і він повільно повернеться.", "Raise the current to 30 mA and press “Slowly drying”: within half a minute the current starts to fall. Press again and it slowly returns.")}</p>
            <h3>{move || app.t("Чужий телефон поруч", "A stranger's phone nearby")}</h3>
            <button on:click=move |_| app.touch(|d| answer.set(d.stranger().map(|l| l.to_string())))>{move || app.t("Спробувати підняти струм до 9 мА", "Try to raise the current to 9 mA")}</button>
            {move || answer.get().map(|a| view! { <p class="sent" role="status">{app.t("Прилад відмовив: телефон не знає коду з екрана. Струм не змінився.", "The device refused: the phone does not know the code on the screen. The current did not change.")}" "<code>{a}</code></p> })}
        </div>
    }
}
