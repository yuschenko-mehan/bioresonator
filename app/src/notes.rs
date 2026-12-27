//! The person's own notes on places of the body: a standard point, or any spot
//! they tap. Kept on this phone only.
use crate::{
    atlas::{index, points, Rule},
    body::{bodies, Sex, WHOLE},
    viewer::{closest, Pick, Scene, Viewer},
    App,
};
use leptos::prelude::*;

#[derive(Clone, PartialEq, Debug)]
pub struct Note {
    /// Milliseconds since 1970.
    pub at: f64,
    pub place: Pick,
    pub text: String,
}

const LONGEST: usize = 500;

/// `ST36`, or `@1234` for a vertex of the mesh. Both models share the mesh, so
/// a mark stays at the same place of the skin when the model changes.
fn place_code(p: Pick) -> String {
    match p {
        Pick::Own(i) => format!("@{i}"),
        p => p.code(true),
    }
}

fn place_parse(s: &str) -> Option<Pick> {
    match s.strip_prefix('@') {
        Some(n) => n.parse().ok().map(Pick::Own),
        None => index(s).map(Pick::Point),
    }
}

impl Note {
    fn row(&self) -> String {
        format!("{}\t{}\t{}", self.at as u64, place_code(self.place), self.text.replace('\\', "\\\\").replace('\n', "\\n").replace(['\t', '\r'], " "))
    }

    fn from_row(row: &str) -> Option<Note> {
        let mut f = row.splitn(3, '\t');
        let (at, place, raw) = (f.next()?.parse::<u64>().ok()? as f64, place_parse(f.next()?)?, f.next()?);
        let (mut text, mut escaped) = (String::new(), false);
        for c in raw.chars() {
            match (escaped, c) {
                (false, '\\') => { escaped = true; continue }
                (true, 'n') => text.push('\n'),
                _ => text.push(c),
            }
            escaped = false;
        }
        Some(Note { at, place, text })
    }
}

fn table(all: &[Note]) -> String { all.iter().map(Note::row).collect::<Vec<_>>().join("\n") }

pub fn load() -> Vec<Note> {
    let text = crate::storage().and_then(|s| s.get_item("notes").ok().flatten()).unwrap_or_default();
    text.lines().filter_map(Note::from_row).collect()
}

fn keep(app: App) {
    let kept = app.notes.with_untracked(|n| crate::storage().is_some_and(|s| s.set_item("notes", &table(n)).is_ok()));
    if !kept {
        app.notice.set(Some(("Телефон не зберіг замітку. Скопіюйте замітки кнопкою «Копіювати всі».", "The phone did not keep the note. Copy your notes with “Copy all”.")));
    }
}

fn day(at: f64) -> String {
    let d = js_sys::Date::new(&at.into());
    format!("{:02}.{:02}.{}", d.get_date(), d.get_month() + 1, d.get_full_year())
}

/// Where a place is, in words.
fn name(app: App, sex: Sex, p: Pick) -> String {
    match p {
        Pick::Own(_) => {
            let b = bodies().of(sex);
            let at = p.at(b);
            let (near, mm) = closest(b, at);
            let side = if at[0] > 8.0 { app.t("ліворуч", "left side") } else if at[0] < -8.0 { app.t("праворуч", "right side") } else { app.t("посередині", "middle") };
            format!("{}, {side}, {} {} {}", app.t("Своє місце", "Own place"), app.t("поруч з", "near"), points()[near].code,
                if mm < 5.0 { String::new() } else { format!("({:.0} {})", mm / 10.0, app.t("см", "cm")) }).trim().to_string()
        }
        Pick::Point(i) => format!("{} {}", points()[i].code, app.say(points()[i].name)),
        Pick::Centre(_) => p.code(app.english()),
    }
}

/// The notes of one place and a field for a new one.
#[component]
pub fn Write(app: App, place: Pick) -> impl IntoView {
    let text = RwSignal::new(String::new());
    let empty = move || text.with(|t| t.trim().is_empty());
    view! {
        <div class="write">
            <label for="note">{move || app.t("Моя замітка", "My note")}</label>
            <textarea id="note" rows="3" maxlength=LONGEST prop:value=text on:input=move |e| text.set(event_target_value(&e))
                placeholder=move || app.t("Наприклад: болить увечері, після сеансу легше", "For example: hurts in the evening, easier after a session")></textarea>
            <button class="main" disabled=empty on:click=move |_| {
                let note = Note { at: js_sys::Date::now(), place, text: text.get_untracked().trim().to_string() };
                app.notes.update(|n| n.push(note));
                keep(app);
                text.set(String::new());
            }>{move || app.t("Зберегти замітку", "Save the note")}</button>
            <ul class="notes">{move || app.notes.with(|n| n.iter().rev().filter(|n| n.place == place).map(|n| view! {
                <li><time>{day(n.at)}</time><p>{n.text.clone()}</p></li>
            }).collect_view())}</ul>
        </div>
    }
}

/// The body with everything the person has marked on it.
#[component]
pub fn Notes(app: App) -> impl IntoView {
    let every = RwSignal::new(false);
    let copied = RwSignal::new(false);
    let removed = RwSignal::new(None::<(usize, Note)>);
    let first = app.notes.with_untracked(|n| n.last().map(|n| n.place));
    let pick = RwSignal::new(first.or(index("ST36").map(Pick::Point)).unwrap_or(Pick::Point(0)));
    let scene = Scene {
        sex: RwSignal::new(Sex::Man),
        camera: RwSignal::new(WHOLE),
        pick,
        shown: Memo::new(move |_| {
            let mut all: Vec<Pick> = app.notes.with(|n| n.iter().map(|n| n.place).collect());
            if every.get() {
                all.extend((0..points().len()).map(Pick::Point));
            }
            let mut seen = std::collections::HashSet::new();
            all.retain(|p| seen.insert(*p));
            all
        }),
        free: true,
    };
    let rule = move || match pick.get() {
        Pick::Point(i) => points()[i].rule,
        p => { let b = bodies().of(scene.sex.get()); points()[closest(b, p.at(b)).0].rule }
    };
    view! {
        <section class="map">
            <div>
                <h1>{move || app.t("Мої точки", "My points")}</h1>
                <p>{move || app.t(
                    "Торкніться будь-якого місця на тілі й запишіть, що помітили. Повторний дотик уточнює місце.",
                    "Tap any place on the body and write down what you noticed. Another tap refines the place.")}</p>
                <Viewer app scene/>
                <div class="pick">
                    {[(Sex::Man, "Чоловік", "Man"), (Sex::Woman, "Жінка", "Woman")].map(|(s, uk, en)| view! {
                        <button aria-pressed=move || (scene.sex.get() == s).to_string() on:click=move |_| scene.sex.set(s)>{move || app.t(uk, en)}</button>
                    })}
                    <button aria-pressed=move || every.get().to_string() on:click=move |_| every.update(|e| *e = !*e)>{move || app.t("Показати стандартні точки", "Show the standard points")}</button>
                </div>
            </div>
            <div>
                <h2 class="place">{move || name(app, scene.sex.get(), pick.get())}</h2>
                {move || (!matches!(rule(), Rule::Allowed(_))).then(|| view! { <p class="stopped">{app.t("Нотувати тут можна, а пускати струм ні.", "You may take notes here, but no current.")}</p> })}
                {move || view! { <Write app place=pick.get()/> }}
            </div>
            <div>
                <h2>{move || app.t("Усі замітки", "All notes")}</h2>
                <Show when=move || app.notes.with(Vec::is_empty)><p>{move || app.t("Заміток ще немає.", "No notes yet.")}</p></Show>
                <ul class="notes">{move || app.notes.with(|n| n.iter().enumerate().rev().map(|(i, n)| {
                    let (note, place) = (n.clone(), n.place);
                    view! {
                        <li>
                            <button class="where" on:click=move |_| scene.focus(place)>{name(app, scene.sex.get(), place)}</button>
                            <time>{day(n.at)}</time><p>{n.text.clone()}</p>
                            <button on:click=move |_| {
                                removed.set(Some((i, note.clone())));
                                app.notes.update(|n| { n.remove(i); });
                                keep(app);
                            }>{app.t("Видалити", "Delete")}</button>
                        </li>
                    }
                }).collect_view())}</ul>
                <div class="row">
                    <Show when=move || removed.with(Option::is_some)>
                        <button on:click=move |_| if let Some((i, note)) = removed.get_untracked() {
                            app.notes.update(|n| n.insert(i.min(n.len()), note));
                            keep(app);
                            removed.set(None);
                        }>{move || app.t("Повернути видалене", "Undo delete")}</button>
                    </Show>
                    <Show when=move || !app.notes.with(Vec::is_empty)>
                        <button on:click=move |_| {
                            let all = app.notes.with_untracked(|n| n.iter().map(|n| format!("{}\t{}\t{}", day(n.at), name(app, scene.sex.get_untracked(), n.place), n.text)).collect::<Vec<_>>().join("\n"));
                            let promise = window().navigator().clipboard().write_text(&all);
                            leptos::task::spawn_local(async move { copied.set(wasm_bindgen_futures::JsFuture::from(promise).await.is_ok()) });
                        }>{move || if copied.get() { app.t("Скопійовано", "Copied") } else { app.t("Копіювати всі", "Copy all") }}</button>
                    </Show>
                </div>
                <p class="small">{move || app.t(
                    "Замітки лежать лише на цьому телефоні. Це ваші спостереження, а не діагноз.",
                    "The notes stay on this phone only. They are your observations, not a diagnosis.")}</p>
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_survive_storage() {
        for (place, text) in [(Pick::Own(1234), "болить\nзранку \\ вночі"), (Pick::Point(index("ST36").unwrap()), "a\\nb")] {
            let n = Note { at: 1_798_000_000_000.0, place, text: text.into() };
            assert_eq!(Note::from_row(&n.row()), Some(n));
        }
        assert_eq!(Note::from_row("1\tXX9\ttext"), None);
        assert_eq!(Note::from_row("junk"), None);
    }

    #[test]
    fn an_own_place_knows_its_neighbour() {
        let b = bodies().of(Sex::Man);
        let st36 = index("ST36").unwrap();
        assert_eq!(closest(b, b.points[st36]), (st36, 0.0));
        assert_eq!(closest(b, crate::body::mirrored(b.points[st36])).0, st36);
    }
}
