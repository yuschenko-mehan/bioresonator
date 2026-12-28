//! A timer for slow breathing, about six breaths a minute. No current, no device.
use crate::{App, Both, Fold};
use leptos::prelude::*;
use std::time::Duration;

const IN_S: u32 = 4;
const OUT_S: u32 = 6;

/// What to do in this second, and how many seconds of it are left.
fn phase(second: u32) -> (bool, u32) {
    let t = second % (IN_S + OUT_S);
    if t < IN_S { (true, IN_S - t) } else { (false, IN_S + OUT_S - t) }
}

#[component]
pub fn Breath(app: App) -> impl IntoView {
    let minutes = RwSignal::new(3u32);
    // Seconds since the start, while it runs.
    let at = RwSignal::new(None::<u32>);
    let done = RwSignal::new(false);
    let timer = set_interval_with_handle(move || {
        let Some(t) = at.get_untracked() else { return };
        if t + 1 >= minutes.get_untracked() * 60 {
            at.set(None);
            done.set(true);
        } else {
            at.set(Some(t + 1));
        }
    }, Duration::from_secs(1));
    on_cleanup(move || if let Ok(t) = timer { t.clear() });
    let running = Memo::new(move |_| at.get().is_some());
    let inward = Memo::new(move |_| at.get().is_some_and(|t| phase(t).0));
    let word = move || -> Both {
        match at.get() {
            Some(t) if phase(t).0 => ("Вдих", "In"),
            Some(_) => ("Видих", "Out"),
            None if done.get() => ("Готово", "Done"),
            None => ("6 вдихів за хвилину", "6 breaths a minute"),
        }
    };
    view! {
        <section class="page breath">
            <h1>{move || app.t("Повільне дихання", "Slow breathing")}</h1>
            <p>{move || app.t("Вдих носом 4 секунди, видих 6. Дихайте м'яко, не глибше, ніж зручно, і не затримуйте подих.", "Breathe in through the nose for 4 seconds, out for 6. Breathe softly, no deeper than is comfortable, and do not hold your breath.")}</p>
            <div class="lung" class:in=inward class:on=running><i aria-hidden="true"/><p><strong>{move || app.say(word())}</strong><span>{move || at.get().map(|t| phase(t).1)}</span></p></div>
            <p class="left">{move || { let s = minutes.get() * 60 - at.get().unwrap_or(0); format!("{}:{:02}", s / 60, s % 60) }}</p>
            <div class="pick">{[1u32, 3, 5, 10].map(|m| view! {
                <button aria-pressed=move || (minutes.get() == m).to_string() disabled=running on:click=move |_| { minutes.set(m); done.set(false) }>{m}" "{move || app.t("хв", "min")}</button>
            })}</div>
            <button class="wide" on:click=move |_| { done.set(false); at.update(|a| *a = if a.is_some() { None } else { Some(0) }) }>
                {move || if running.get() { app.t("Зупинити дихання", "Stop breathing exercise") } else { app.t("Почати дихати", "Start breathing") }}</button>
            <p class="stopped">{move || app.t("Запаморочилось, поколює в пальцях або бракує повітря: зупиніться й дихайте як звичайно. Не робіть цього за кермом чи у воді. При хворобі легень або серця спершу спитайте лікаря.", "Dizzy, tingling fingers or short of air: stop and breathe as usual. Not while driving or in water. With lung or heart disease ask a doctor first.")}</p>
            <Fold app title=("Чи це діє", "Does it work")>
                <p>{move || app.t(
                    "Огляд 31 дослідження, 1133 здорові дорослі: повільне дихання трохи знижувало верхній тиск і підвищувало варіабельність пульсу. Нижній тиск не змінився, а зменшення стресу було на межі випадкового. Чи лікує воно якусь хворобу, цей огляд не показує. Ліків від тиску дихання не замінює.",
                    "A review of 31 studies in 1,133 healthy adults: slow breathing lowered the upper blood pressure a little and raised heart rate variability. The lower pressure did not change, and the drop in stress was borderline. The review does not show that it treats any illness. It does not replace blood pressure medicine.")}" "
                    <a href="https://link.springer.com/article/10.1007/s12671-023-02294-2" target="_blank" rel="noopener">"Mindfulness"</a></p>
                <p>{move || app.t("Розподіл 4 і 6 секунд вибрали ми. Прилад у цьому не бере участі й пульсу не міряє.", "The split of 4 and 6 seconds is our choice. The device takes no part and does not measure the pulse.")}</p>
            </Fold>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_breaths_a_minute_counting_down() {
        assert_eq!([0, 3, 4, 9, 10].map(phase), [(true, 4), (true, 1), (false, 6), (false, 1), (true, 4)]);
        assert_eq!((1..60).filter(|s| phase(*s).0 && !phase(s - 1).0).count() + 1, 6);
    }
}
