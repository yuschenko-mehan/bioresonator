//! Start page: what this is, how the loop works, and what is not done yet.
use crate::{device::Device, App, Doors, Fold, View};
use bioreso_core::sim::Skin;
use leptos::prelude::*;

/// Current above, skin voltage below, for one phase pair of 5 mA × 100 µs.
fn traces(skin: &Skin) -> (String, f32, f32) {
    const MA: f32 = 5.0;
    const X0: f32 = 40.0;
    const PX_US: f32 = 1.9;
    const ZERO: f32 = 250.0;
    const PX_V: f32 = 3.4;
    let (rs, rp, c) = skin.model();
    let tau = rp * c * 1e6;
    let mut d = format!("M8 {ZERO}H{X0}");
    let mut cap = 0.0f32; // voltage on the outer skin layer
    let mut z_end = 0.0;
    for us in 0..=270 {
        let i = match us { 0..=99 => MA, 110..=209 => -MA, _ => 0.0 } / 1e3;
        cap += (i * rp - cap) * (1.0 - (-1.0 / tau).exp());
        let v = i * rs + cap;
        if us == 99 {
            z_end = v / (MA / 1e3);
        }
        d += &format!("L{:.1} {:.1}", X0 + us as f32 * PX_US, ZERO - v * PX_V);
    }
    (d, rs, z_end)
}

fn kohm(z: f32) -> String {
    format!("{:.1}", z / 1e3)
}

#[component]
pub fn Start(app: App) -> impl IntoView {
    let moisture = RwSignal::new(30.0f32);
    let press = RwSignal::new(70.0f32);
    let skin = move || Skin::with(press.get() / 100.0, moisture.get() / 100.0);
    let comma = move |s: String| if app.lang.get() == bioreso_core::Lang::Uk { s.replace('.', ",") } else { s };
    let rules: [[&str; 4]; 4] = [
        ["Контакт зник", "Струм падає до нуля. Далі йдуть лише слабкі пробні імпульси.", "Contact is lost", "Current drops to zero. Only weak test pulses follow."],
        ["Опір різко змінився", "Струм падає до нуля, контакт перевіряється знову.", "Resistance jumps", "Current drops to zero and contact is checked again."],
        ["Опір стабільний", "Струм лишається таким, як задала людина.", "Resistance is steady", "Current stays where the person set it."],
        ["Опір змінився й вирівнявся", "Прилад подає звук. Це ознака, що відповідь тіла змінилася, а не доказ лікування.", "Resistance shifts, then levels off", "The device beeps. It is a sign that the body's response changed, not proof of treatment."],
    ];
    let limits: [[&str; 4]; 5] = [
        ["30 мА", "найбільший струм, і лише за фази до 100 мкс", "30 mA", "highest current, and only for phases up to 100 µs"],
        ["100 мА", "лише режими м'язів на новій платі, і лише після перевірки на стенді", "100 mA", "muscle modes on the new board only, and only after a bench test"],
        ["3 мкКл", "найбільший заряд однієї фази, у сильному діапазоні 30", "3 µC", "largest charge in one phase, 30 in the strong range"],
        ["0,5 мА", "один крок угору, і лише рукою людини", "0.5 mA", "one step up, and only by a person"],
        ["10 мс", "до перезапуску, якщо прошивка зависла", "10 ms", "until restart if the firmware hangs"],
    ];
    view! {
        <section class="hero">
            <div>
                <p class="small">{move || app.t("Версія ", "Version ")}{env!("CARGO_PKG_VERSION")}</p>
                <h1>{move || app.t("Стимулятор, який слухає тіло", "A stimulator that listens to the body")}</h1>
                <p>{move || app.t(
                    "Це демо: прилад не під'єднано, струму немає. Подивіться, як усе працюватиме.",
                    "This is a demo: no device is connected and there is no current. See how it will work.")}</p>
                <Doors app doors=[
                    (View::Points, ("Що турбує?", "What troubles you?"), ("Покаже, куди ставити електроди", "Shows where to put the electrodes")),
                    (View::Muscles, ("Тренувати м'язи", "Train muscles"), ("Сім режимів скорочення", "Seven ways to contract")),
                    (View::Control, ("Спробувати прилад", "Try the device"), ("Запуск і струм на уявній шкірі", "Start it on simulated skin")),
                ]/>
                <p class="small">{move || app.t(
                    "Дослідний прототип, а не медичний виріб. На тілі ще не перевірено, хвороб він не лікує.",
                    "A research prototype, not a medical device. Not yet tested on a body, and it does not treat disease.")}</p>
                <div class="row">
                    <button on:click=move |_| app.connect()>{move || app.t("Під'єднати прилад", "Connect a device")}</button>
                    <button class="tour-go" on:click=move |_| app.start_tour(false)>{move || app.t("Демо: покажи все сам", "Demo: show me everything")}</button>
                </div>
            </div>
            <Device app/>
        </section>

        <section class="page">
            <h2>{move || app.t("Нове у версії ", "New in version ")}{env!("CARGO_PKG_VERSION")}</h2>
            <div class="doors">
                <button on:click=move |_| app.show(View::Points)>
                    <strong>{move || app.t("Усі точки з поясненням", "Every point explained")}</strong>
                    <span>{move || app.t("Чому струм закрито, що можна натомість, як натиснути пальцем і режим лікаря", "Why current is closed, what to do instead, how to press, and clinician mode")}</span></button>
                <button on:click=move |_| app.show(View::Breath)>
                    <strong>{move || app.t("Повільне дихання", "Slow breathing")}</strong>
                    <span>{move || app.t("Таймер на 6 вдихів за хвилину, без струму", "A timer for 6 breaths a minute, no current")}</span></button>
                <button on:click=move |_| { app.show(View::Control); app.dry_out(); }>
                    <strong>{move || app.t("Струм сам повертається", "The current returns by itself")}</strong>
                    <span>{move || app.t("Шкіра підсохла, струм упав. Подивіться, як він підніметься", "The skin dried and the current fell. Watch it rise again")}</span></button>
            </div>
        </section>

        <section class="page">
        <h2>{move || app.t("Докладніше", "Learn more")}</h2>
        <Fold app title=("Навіщо цей прилад", "What the device is for")>
            <p>{move || app.t(
                "За задумом він діє на точки тіла, як голка в акупунктурі, але струмом і без проколу, а також на м'язи. На кожному імпульсі він вимірює, як тіло відповідає. Рівень струму вибирає лише людина. Сам прилад може зменшити струм, вимкнути його або повільно повернути до вибраного рівня.",
                "The idea is to act on points of the body like an acupuncture needle, but with current and without piercing, and on muscles. On every pulse it measures how the body responds. Only a person chooses the level of the current. By itself the device can lower it, cut it, or slowly bring it back to the chosen level.")}</p>
        </Fold>
        <Fold app title=("Чому волога шкіра краще проводить струм", "Why moist skin conducts better")>
        <div class="skin">
            <div>
                <p>{move || app.t(
                    "Прилад задає струм, а тіло між електродами відповідає напругою. Стрибок на початку показує переважно тканини під шкірою, плавне зростання показує верхній шар шкіри. Найбільше на число впливає саме шкіра. Порухайте повзунки.",
                    "The device sets the current and the body between the electrodes answers with voltage. The jump at the start mostly shows the tissue under the skin, the slow rise shows the outer skin. Skin affects the number most. Move the sliders.")}</p>
                <label for="moisture">{move || app.t("Вологість шкіри", "Skin moisture")}<output>{move || format!("{:.0} %", moisture.get())}</output></label>
                <input id="moisture" type="range" min="0" max="100" prop:value=move || moisture.get()
                    on:input:target=move |e| moisture.set(e.target().value().parse().unwrap_or(30.0))/>
                <label for="press">{move || app.t("Притиск електродів", "Electrode pressure")}<output>{move || format!("{:.0} %", press.get())}</output></label>
                <input id="press" type="range" min="10" max="100" prop:value=move || press.get()
                    on:input:target=move |e| press.set(e.target().value().parse().unwrap_or(70.0))/>
                <dl>
                    <div><dt>{move || app.t("Опір", "Resistance")}</dt><dd>{move || comma(kohm(traces(&skin()).2))}" "{move || app.t("кОм", "kΩ")}</dd></div>
                    <div><dt>{move || app.t("Провідність", "Conductance")}</dt><dd>{move || format!("{:.0}", 1e6 / traces(&skin()).2)}" "{move || app.t("мкСм", "µS")}</dd></div>
                </dl>
            </div>
            <svg viewBox="0 0 580 380" role="img" aria-label=move || app.t("Імпульс струму та напруга між електродами", "Current pulse and voltage between the electrodes")>
                <text x="8" y="24">{move || app.t("Струм, 5 мА", "Current, 5 mA")}</text>
                <path class="i" d="M8 84H40V44H230V84H249V124H439V84H560"/>
                <text x="8" y="166">{move || app.t("Напруга між електродами", "Voltage between electrodes")}</text>
                <path class="v" d=move || traces(&skin()).0/>
                <text class="mark" x="135" y="70" text-anchor="middle">{move || app.t("100 мкс", "100 µs")}</text>
                <text class="mark" x="344" y="108" text-anchor="middle">{move || app.t("100 мкс", "100 µs")}</text>
            </svg>
        </div>
        </Fold>

        <Fold app title=("Як прилад захищає", "How the device protects you")>
        <div class="rules">
            <h3>{move || app.t("Що прошивка робить сама", "What the firmware does by itself")}</h3>
            <ul>{rules.map(|r| view! {
                <li><strong>{move || app.t(r[0], r[2])}</strong><span>{move || app.t(r[1], r[3])}</span></li>
            })}</ul>
            <h3>{move || app.t("Межі, які не можна обійти з телефона", "Limits the phone cannot override")}</h3>
            <dl class="limits">{limits.map(|r| view! {
                <div><dd>{move || app.t(r[0], r[2])}</dd><dt>{move || app.t(r[1], r[3])}</dt></div>
            })}</dl>
        </div>
        </Fold>

        <Fold app title=("Що вже є, а чого ще немає", "What exists and what does not yet")>
            <div class="two">
                <div>
                    <h3>{move || app.t("Готово", "Done")}</h3>
                    <ul>
                        <li>{move || app.t("Одна програма на Rust для приладу й застосунку", "One Rust program for the device and the app")}</li>
                        <li>{move || app.t("Правила безпеки перевірено автоматичними тестами на комп'ютері", "Safety rules checked by automated tests on a computer")}</li>
                        <li>{move || app.t("Прошивка збирається для плати WeAct STM32G431CBU6", "Firmware builds for the WeAct STM32G431CBU6 board")}</li>
                    </ul>
                </div>
                <div>
                    <h3>{move || app.t("Попереду", "Ahead")}</h3>
                    <ul>
                        <li>{move || app.t("Перший запуск на справжній платі", "First run on a real board")}</li>
                        <li>{move || app.t("Вимірювання осцилографом на резисторах 500 Ом і 1 кОм", "Oscilloscope measurements on 500 Ω and 1 kΩ resistors")}</li>
                        <li>{move || app.t("Перевірка схеми інженером з медичної електроніки", "Review of the circuit by a medical electronics engineer")}</li>
                    </ul>
                </div>
            </div>
            <p>{move || app.t(
                "Це дослідний прототип, а не медичний виріб. Він нічого не діагностує і не лікує. Чи діє він так само, як голка, не доведено. Режими M1–M3 власні: параметри PS 705 не опубліковані.",
                "This is a research prototype, not a medical device. It does not diagnose or treat anything. Whether it acts as a needle does is unproven. Modes M1–M3 are our own: the PS 705 parameters are unpublished.")}</p>
        </Fold>
        </section>
    }
}
