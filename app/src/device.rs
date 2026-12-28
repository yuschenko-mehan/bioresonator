//! The device on the page: its real screen, buttons and knob, and the warnings
//! shown before a real one is connected.
use crate::{control::Strong, world, App, Link, Pair};
use bioreso_core::{Button, State};
use leptos::{html::Canvas, prelude::*};
use std::time::Duration;

/// Runs the demo, or stays in touch with the device, while a page is open.
pub fn keep_time(app: App, canvas: NodeRef<Canvas>) {
    let timer = set_interval_with_handle(move || app.frame(canvas), Duration::from_millis(33));
    on_cleanup(move || if let Ok(t) = timer { t.clear() });
}

#[component]
pub fn Device(app: App) -> impl IntoView {
    let canvas = NodeRef::<Canvas>::new();
    canvas.on_load(|_| world(|w| w.mirror.refresh()));
    keep_time(app, canvas);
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
            // Only board 0.4 has the switch and the input for a muscle.
            <Show when=move || app.status.with(|s| s.is_some_and(|s| s.can_listen))>
                <div class="switch"><span>{move || app.t("Плата 0.4. Струм", "Board 0.4. Current")}</span><Strong app/></div>
            </Show>
        </div>
    }
}

#[component]
pub fn Gate(app: App) -> impl IntoView {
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

/// Proof that the person with the phone is the person at the device.
#[component]
pub fn Code(app: App) -> impl IntoView {
    let typed = RwSignal::new(String::new());
    let code = Memo::new(move |_| typed.with(|t| (t.len() == 6).then(|| t.parse::<u32>().ok()).flatten()));
    let open = move || matches!(app.pair.get(), Some(Pair::Enter | Pair::Wrong));
    view! {
        <div class="veil" role="dialog" aria-modal="true" aria-labelledby="code-title">
            <form class="gate" on:submit=move |e| {
                e.prevent_default();
                if let (Some(c), true) = (code.get_untracked(), open()) {
                    typed.set(String::new());
                    app.answer(c);
                }
            }>
                <h2 id="code-title"><label for="code">{move || app.t("Введіть код з екрана приладу", "Enter the code on the device screen")}</label></h2>
                <p>{move || app.t("Код потрібен, щоб чужий телефон поруч не міг підняти струм.", "The code keeps a stranger's phone nearby from raising the current.")}</p>
                <input id="code" class="code" inputmode="numeric" autocomplete="off" maxlength="12" placeholder="000000" prop:value=typed
                    on:input=move |e| typed.set(event_target_value(&e).chars().filter(char::is_ascii_digit).take(6).collect())/>
                <p class:stopped=move || !matches!(app.pair.get(), Some(Pair::Asking | Pair::Enter | Pair::Checking)) role="status">{move || match app.pair.get() {
                    Some(Pair::Asking) => app.t("Чекаю на прилад…", "Waiting for the device…"),
                    Some(Pair::Checking) => app.t("Перевіряю…", "Checking…"),
                    Some(Pair::Wrong) => app.t("Код не збігся. Спробуйте ще раз або попросіть новий.", "The code did not match. Try again or ask for a new one."),
                    Some(Pair::Busy) => app.t("На приладі йде сеанс. Зупиніть його й попросіть новий код.", "A session is running. Stop it on the device and ask for a new code."),
                    Some(Pair::Wait) => app.t("Забагато помилок. Зачекайте хвилину й попросіть новий код.", "Too many wrong answers. Wait a minute and ask for a new code."),
                    Some(Pair::Old) => app.t("У приладі стара прошивка. Оновіть її, щоб керувати з телефона.", "The device has old firmware. Update it to control it from the phone."),
                    _ => app.t("Код видно півтори хвилини.", "The code is shown for a minute and a half."),
                }}</p>
                <div class="row">
                    <button class="main" type="submit" disabled=move || code.get().is_none() || !open()>{move || app.t("Підтвердити", "Confirm")}</button>
                    <button type="button" on:click=move |_| { typed.set(String::new()); app.hello() }>{move || app.t("Новий код", "New code")}</button>
                    <button type="button" on:click=move |_| app.leave()>{move || app.t("Від'єднати", "Disconnect")}</button>
                </div>
            </form>
        </div>
    }
}
