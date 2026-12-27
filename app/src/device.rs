//! The device on the page: its real screen, buttons and knob, and the warnings
//! shown before a real one is connected.
use crate::{world, App, Link};
use bioreso_core::{Button, State};
use leptos::{html::Canvas, prelude::*};
use std::time::Duration;

#[component]
pub fn Device(app: App) -> impl IntoView {
    let canvas = NodeRef::<Canvas>::new();
    canvas.on_load(|_| world(|w| w.mirror.refresh()));
    let timer = set_interval_with_handle(move || app.frame(canvas), Duration::from_millis(33));
    on_cleanup(move || if let Ok(t) = timer { t.clear() });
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
