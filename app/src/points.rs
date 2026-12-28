//! Point map: all standard points and the centres of tradition on a turning
//! body, what is known about each, and how to stimulate it or why not to.
use crate::{
    atlas::{index, is_urgent, points, roles, Closed, Point, Rule, CENTRES, MERIDIANS},
    body::{Sex, WHOLE},
    care::{self, care, Care},
    needs::{self, Aim, Checks, Need, Needs, Places},
    studied::{studied, Close, Proof, Spot, OURS},
    viewer::{Pick, Scene, Viewer},
    App, Both, Fold, View,
};
use bioreso_core::{protocol::Command, Mode, State};
use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Filter { All, Allowed, Closed, Studied, Source, Centres }

const FILTERS: [(Filter, &str, &str); 6] = [
    (Filter::Allowed, "Де можна струмом: 137", "Current allowed: 137"),
    (Filter::All, "Усі точки: 361", "All points: 361"),
    (Filter::Closed, "Не можна", "Not allowed"),
    (Filter::Studied, "З дослідженнями", "With trials"),
    (Filter::Source, "Точки джерела ці", "Source points of qi"),
    (Filter::Centres, "Енергетичні центри", "Energy centres"),
];

impl Filter {
    fn keeps(self, p: &Point) -> bool {
        match self {
            Filter::All => true,
            Filter::Allowed => matches!(p.rule, Rule::Allowed(_)),
            Filter::Closed => !matches!(p.rule, Rule::Allowed(_)),
            Filter::Studied => studied(p.code).is_some(),
            Filter::Source => p.is_source(),
            Filter::Centres => false,
        }
    }

    fn list(self, meridian: Option<usize>, query: &str) -> Vec<Pick> {
        if self == Filter::Centres {
            return (0..CENTRES.len()).map(Pick::Centre).collect();
        }
        points().iter().enumerate()
            .filter(|(_, p)| self.keeps(p) && meridian.is_none_or(|m| m == p.meridian) && p.matches(query))
            .map(|(i, _)| Pick::Point(i)).collect()
    }
}

const IOWA: &str = "https://www.healthcare.uiowa.edu/marcom/uihc/pain_medicine/contraindication_precautions_best062018.pdf";
const WHO: &str = "https://www.who.int/publications/i/item/9290611057";

#[component]
fn Source(app: App, url: &'static str, uk: &'static str, en: &'static str) -> impl IntoView {
    view! { <a href=url target="_blank" rel="noopener">{move || app.t(uk, en)}</a> }
}

/// Search and filters. Codes are listed only once they are few enough to read.
#[component]
fn Finder(app: App, scene: Scene, filter: RwSignal<Filter>, meridian: RwSignal<Option<usize>>, query: RwSignal<String>) -> impl IntoView {
    const FEW: usize = 70;
    let off = move || filter.get() == Filter::Centres;
    let few = Memo::new(move |_| scene.shown.with(|s| s.len() <= FEW));
    view! {
        <div class="seek">
            <input type="search" prop:value=query disabled=off placeholder=move || app.t("Код або назва: PC6, Хегу", "Code or name: PC6, Hegu")
                aria-label=move || app.t("Пошук точки", "Find a point") on:input=move |e| query.set(event_target_value(&e))/>
            <select class="filter" aria-label=move || app.t("Які точки показати", "Which points to show")
                on:change=move |e| { if let Some(f) = event_target_value(&e).parse::<usize>().ok().and_then(|i| FILTERS.get(i)) { filter.set(f.0) } }>
                {FILTERS.iter().enumerate().map(|(i, (f, uk, en))| view! { <option value=i selected=move || filter.get() == *f>{move || app.t(uk, en)}</option> }).collect_view()}
            </select>
            <select class="meridian" disabled=off aria-label=move || app.t("Меридіан", "Meridian") on:change=move |e| meridian.set(event_target_value(&e).parse().ok())>
                <option value="">{move || app.t("Усі меридіани", "All meridians")}</option>
                {MERIDIANS.iter().enumerate().map(|(i, m)| view! { <option value=i>{m.code}" "{move || app.say(m.name)}</option> }).collect_view()}
            </select>
        </div>
        <Show when=move || few.get()>
            <div class="codes">
                <For each=move || scene.shown.get() key=|p| *p let(p)>
                    <button aria-pressed=move || (scene.pick.get() == p).to_string() on:click=move |_| scene.focus(p)
                        class:shut=move || matches!(p, Pick::Point(i) if matches!(points()[i].rule, Rule::Closed(_)) && !(app.clinician.get() && care(&points()[i]).is_some()))>{move || p.code(app.english())}</button>
                </For>
                {move || scene.shown.with(Vec::is_empty).then(|| view! { <p>{app.t("Такої точки немає. Спробуйте код, наприклад ST36.", "No such point. Try a code, such as ST36.")}</p> })}
            </div>
        </Show>
    }
}

/// Where the point is and what is known about it.
#[component]
fn Card(app: App, scene: Scene, p: &'static Point) -> impl IntoView {
    let spot = studied(p.code);
    let m = &MERIDIANS[p.meridian];
    let place = spot.map_or(p.place, |s| s.place);
    view! {
        <h2>{p.code}" "{move || app.say(p.name)}" "<small lang="zh">{p.chinese}</small></h2>
        <p class="small">{move || app.t("Меридіан: ", "Meridian: ")}{move || app.say(m.name)}{p.is_source().then_some(move || app.t(". Точка джерела ці", ". Source point of qi"))}</p>
        {spot.map(|s| view! { <Close app spot=s choose=move |code| if let Some(i) = index(code) { scene.choose(Pick::Point(i)) }/> })}
        <h3>{move || app.t("Де шукати", "Where to find it")}</h3>
        <p>{move || app.say(place)}</p>
        {spot.map(|s| view! {
            <p><strong>{move || app.t("Перевірте себе. ", "Check yourself. ")}</strong>{move || app.say(s.check)}</p>
        })}
        <Tradition app p/>
        <care::Press app p/>
        {index(p.code).map(|i| view! { <Fold app title=("Моя замітка до цієї точки", "My note on this point")><crate::notes::Write app place=Pick::Point(i)/></Fold> })}
        <Fold app title=("Що відомо про цю точку", "What is known about this point")>{match spot {
            Some(s) => view! {
                <p><strong class=if s.proof == Proof::Current { "yes" } else { "no" }>{move || match s.proof {
                    Proof::Current => app.t("Є дані про струм. ", "There are data on current. "),
                    Proof::Other => app.t("Струм не перевіряли. ", "Current not tested. "),
                    Proof::Weak => app.t("Переконливих доказів немає. ", "No convincing evidence. "),
                }}</strong>{move || app.say(s.found)}" "<a href=s.url target="_blank" rel="noopener">{s.source}</a></p>
            }.into_any(),
            None => view! { <p>{move || app.t("Для цієї точки ми досліджень струму через шкіру не добирали, тому жодної дії не обіцяємо.", "We have not collected trials of current through the skin for this point, so we promise no effect.")}</p> }.into_any(),
        }}</Fold>
    }
}

/// Every point has this one, so that nobody mistakes it for a finding.
#[component]
fn Tradition(app: App, p: &'static Point) -> impl IntoView {
    view! {
        <h3>{move || app.t("За що відповідає в традиції", "What tradition uses it for")}</h3>
        <p class="role">{move || {
            let all = roles(p.code).map(|(_, both)| app.say(both)).collect::<Vec<_>>().join(", ");
            let mut c = all.chars();
            c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect::<String>() + ".")
        }}</p>
        <p class="small">{move || app.t("Це звичай із китайських підручників, а не доведена дія.", "This is custom from Chinese textbooks, not a proven effect.")}
            {roles(p.code).any(|(k, _)| is_urgent(k)).then_some(move || app.t(
                " Біль у серці, задишка, судоми, непритомність, раптова слабкість чи кров: негайно до лікаря або швидка, а не точки.",
                " Heart pain, trouble breathing, fits, fainting, sudden weakness or blood: a doctor or an ambulance at once, not points."))}</p>
    }
}

#[component]
fn CentreCard(app: App, at: usize) -> impl IntoView {
    let c = &CENTRES[at];
    view! {
        <h2>{move || app.say(c.name)}</h2>
        <p class="small">{move || c.code(app.english())}</p>
        <h3>{move || app.t("Де його уявляють", "Where it is imagined")}</h3>
        <p>{move || app.say(c.place)}</p>
        <h3>{move || app.t("Що каже традиція", "What tradition says")}</h3>
        <p>{move || app.say(c.tradition)}</p>
        <h3>{move || app.t("Що показали дослідження", "What research found")}</h3>
        <p><strong class="no">{move || app.t("Такого органа чи енергії не виміряли. ", "No such organ or energy has been measured. ")}</strong>{move || app.t(
            "Це образ із китайської або індійської практики, а не місце в анатомії. Огляд вимірювань навіть для точок і меридіанів не довів, що вони електрично відрізняються від сусідньої шкіри.",
            "This is an image from Chinese or Indian practice, not a place in anatomy. Even for points and meridians, a review of measurements did not prove that they differ electrically from the skin around them.")}" "
            <a href="https://pubmed.ncbi.nlm.nih.gov/18240287/" target="_blank" rel="noopener">"Ahn, 2008"</a></p>
        <h3>{move || app.t("Що є в ДЭИР", "What DEIR has")}</h3>
        <p>{move || app.t(
            "Російська школа ДЭИР описує ті самі сім чакр і потоки енергії вздовж хребта. У переглянутому уривку її книги немає ні точок на ногах, ні поради для невропатії, ні досліджень, лише твердження автора. Тому підказок звідти ми не беремо.",
            "The Russian school DEIR describes the same seven chakras and flows of energy along the spine. The part of its book we read has no points on the legs, no advice for neuropathy and no studies, only the author's claims. So we take no suggestions from it.")}" "
            <a href="https://books.yandex.ru/books/DWqZUZqA/read-online" target="_blank" rel="noopener">{move || app.t("Книга ДЭИР", "DEIR book")}</a>", "
            <a href="https://lifehacker.ru/eniologiya/amp/" target="_blank" rel="noopener">{move || app.t("розбір", "a critical review")}</a></p>
    }
}

/// Settings and steps for a point where current is allowed.
#[component]
fn Send(app: App, p: &'static Point, zone: Option<crate::lab::Zone>, careful: Option<&'static Care>, mode: RwSignal<Mode>, sent: RwSignal<Option<&'static str>>, aim: Aim, need: Option<&'static Need>) -> impl IntoView {
    let spot: Option<&Spot> = studied(p.code);
    // Settings tried for the chosen complaint come before those of the point.
    let (width_us, hz, minutes, basis) = match (need, spot) {
        (Some(n), _) => (n.width_us, n.hz, n.minutes, n.basis),
        (None, Some(s)) => (s.width_us, s.hz, s.minutes, s.basis),
        (None, None) => (100, 80, 15, OURS),
    };
    let ticks = RwSignal::new([false; 3]);
    let checked = move || match careful {
        Some(_) => care::ready(app, p, ticks),
        None => need.is_none() || aim.ready(),
    };
    let how = spot.map_or(("Один електрод на точку, другий на відстані 5–10 см на тій самій руці, нозі або тому самому боці попереку.", "One electrode on the point, the other 5–10 cm away on the same arm, leg or side of the lower back."), |s| s.how);
    let idle = Memo::new(move |_| app.is(State::Idle));
    let send = move |_| {
        // An ordinary place lifts the lower ceiling of a delicate one.
        app.send(Command::SetCare(careful.map(|c| c.ma)));
        // The mode first: choosing one resets width and rate.
        app.send(Command::SetMode(mode.get()));
        app.send(Command::SetWidth(width_us));
        if !mode.get().rate_is_fixed() {
            app.send(Command::SetFreq(hz));
        }
        app.send(Command::SetTime(minutes));
        sent.set(Some(p.code));
    };
    view! {
        <h2>{need.map(|_| view! { <i class="step">"4"</i> })}{move || app.t("Передайте налаштування", "Send the settings")}</h2>
        {(need.is_none() && careful.is_none()).then(|| view! { <p>{move || app.say(how)}</p> })}
        {careful.map(|c| view! { <care::Confirm app c ticks/> })}
        {p.cautions().map(|c| view! { <p class="stopped">{move || app.say(c)}</p> }).collect_view()}
        <crate::control::Electrodes app care=careful.map(|c| c.ma)/>
        <p class="nums">{move || {
            let m = mode.get();
            let hz = match m.rates(hz) { (lo, hi) if lo == hi => lo.to_string(), (lo, hi) => format!("{lo}/{hi}") };
            format!("{}, {width_us} {}, {hz} {}, {minutes} {}", m.code(), app.t("мкс", "µs"), app.t("Гц", "Hz"), app.t("хв", "min"))
        }}</p>
        <div class="row">
            <button class="main" disabled=move || !idle.get() || !checked() on:click=send>{move || app.t("Передати на прилад", "Send to the device")}</button>
            {zone.map(|zone| view! { <button on:click=move |_| { app.zone.set(zone); app.show(View::Lab) }>{move || app.t("Вести щоденник", "Keep a diary")}</button> })}
        </div>
        {move || (!checked()).then(|| view! { <p class="stopped">{if careful.is_some() { app.t("Спершу позначте все вище.", "First tick everything above.") } else { app.t("Спершу позначте всі умови в кроці 3.", "First tick every condition in step 3.") }}</p> })}
        {move || if sent.get() == Some(p.code) && app.notice.get().is_none() {
            view! { <p class="sent">{app.t("Передано. Перевірте на екрані приладу.", "Sent. Check the device screen.")}" "
                <button class="main" on:click=move |_| app.show(View::Control)>{app.t("До приладу", "Go to the device")}</button></p> }.into_any()
        } else if !idle.get() {
            view! { <p class="sent">{app.t("Прилад зараз зайнятий.", "The device is busy.")}" "
                <button on:click=move |_| app.send(Command::Stop)>{app.t("Зупинити сеанс", "Stop the session")}</button></p> }.into_any()
        } else {
            ().into_any()
        }}
        <Fold app title=("Змінити режим", "Change the mode")>
        <div class="pick">{[(Mode::P1, "P1: голка без проколу", "P1: needle-free"), (Mode::S1, "S1: рівний ритм", "S1: steady rhythm")].map(|(m, uk, en)| view! {
            <button aria-pressed=move || (mode.get() == m).to_string() on:click=move |_| { mode.set(m); sent.set(None) }>{move || app.t(uk, en)}</button>
        })}</div>
        <p class="small">{move || if mode.get() == Mode::P1 {
            app.t("Хвиля з китайських досліджень стимуляції точок через шкіру: 3 с по 2 Гц, 3 с по 100 Гц. Прилад не проколює шкіру, і чи діє він як голка, не доведено.",
                "The wave of Chinese studies that stimulate points through the skin: 3 s at 2 Hz, 3 s at 100 Hz. Nothing pierces the skin, and whether it acts like a needle is unproven.")
        } else { app.say(basis) }}" "
            <Show when=move || mode.get() == Mode::P1><Source app url="https://cjournal.hep.com.cn/2097-7174/CN/10.3969/j.issn.2097-7174.2026.02.011" uk="Китай, огляд, 2026" en="China, review, 2026"/></Show></p>
        </Fold>
        <Fold app title=("Як проводити сеанс", "How to run a session")>
        <ol class="steps">
            <li>{move || app.t("Очистіть шкіру. Подразнену чи пошкоджену шкіру не чіпайте.", "Clean the skin. Leave irritated or broken skin alone.")}</li>
            <li>{move || app.t("Торкніться шкіри легенько. Якщо дотик відчувається слабше, ніж деінде, струм сюди не можна: опік буде непомітним.", "Touch the skin lightly. If it feels duller than elsewhere, no current here: a burn would go unnoticed.")}</li>
            <li>{move || app.t("Поставте обидва електроди на одну руку, ногу або один бік попереку. Ніколи не ставте по одному на різні руки: струм піде через груди.", "Put both electrodes on one arm, one leg or one side of the lower back. Never one on each arm: the current would cross the chest.")}</li>
            <li>{move || app.t("Піднімайте струм від нуля до виразного, але приємного поколювання. Болю бути не повинно.", "Raise the current from zero to a clear but comfortable tingle. It must not hurt.")}</li>
            <li>{move || app.t("Після сеансу огляньте шкіру. Якщо почервоніння не минає, зробіть перерву.", "Check the skin afterwards. If redness does not fade, take a break.")}</li>
        </ol>
        </Fold>
        <p class="small">{move || app.t(
            "Це довідка, а не призначення. Прототип ще не перевірено на стенді, тому поки що лише резистори, не шкіра.",
            "This is reference, not a prescription. The prototype has not been bench-tested, so for now use resistors only, not skin.")}</p>
    }
}

#[component]
fn Refuse(app: App, why: Both, sourced: bool) -> impl IntoView {
    view! {
        <h2>{move || app.t("Струм сюди не можна", "No current here")}</h2>
        <p class="stopped" role="status">{move || app.say(why)}</p>
        {sourced.then(|| view! { <p class="small"><Source app url=IOWA uk="Протипоказання, University of Iowa, 2018" en="Contraindications, University of Iowa, 2018"/></p> })}
    }
}

/// One screen at a time: complaints first, then either the steps for one of
/// them or the whole map.
#[component]
pub fn Points(app: App) -> impl IntoView {
    let filter = RwSignal::new(Filter::Allowed);
    let meridian = RwSignal::new(None);
    let query = RwSignal::new(String::new());
    let aim = Aim::new();
    let map = RwSignal::new(false);
    let scene = Scene {
        sex: RwSignal::new(Sex::Man),
        camera: RwSignal::new(WHOLE),
        pick: RwSignal::new(Pick::Point(index("PC6").unwrap_or(0))),
        shown: Memo::new(move |_| match aim.need.get() {
            Some(n) => n.picks(),
            None => filter.get().list(meridian.get(), &query.get()),
        }),
        free: false,
    };
    let mode = RwSignal::new(Mode::P1);
    let sent = RwSignal::new(None);
    let top = || window().scroll_to_with_x_and_y(0.0, 0.0);
    let choose = Callback::new(move |n: &'static Need| {
        aim.choose(n);
        mode.set(Mode::S1);
        sent.set(None);
        if let Some(p) = n.picks().first() {
            scene.focus(*p);
        }
        top();
    });
    let all = Callback::new(move |()| {
        mode.set(Mode::P1);
        scene.camera.set(WHOLE);
        map.set(true);
        top();
    });
    let back = move |_| {
        aim.clear();
        map.set(false);
        sent.set(None);
        top();
    };
    view! {
        <Show when=move || aim.need.get().is_some() || map.get() fallback=move || view! { <Needs app choose all/> }>
            <section class="map">
                <div>
                    <button class="back" on:click=back>{move || app.t("← Що турбує?", "← What troubles you?")}</button>
                    {move || match aim.need.get() {
                        Some(n) => view! {
                            <h1>{move || app.say(n.name)}</h1>
                            <needs::Verdict app n/>
                            <Places app scene n/>
                            {n.hand.map(|h| view! { <care::ByHand app h/> })}
                        }.into_any(),
                        None => view! {
                            <h1>{move || app.t("Усі точки", "All points")}</h1>
                            <Finder app scene filter meridian query/>
                            <care::Mode app/>
                        }.into_any(),
                    }}
                    <Viewer app scene/>
                    <div class="pick">{[(Sex::Man, "Чоловік", "Man"), (Sex::Woman, "Жінка", "Woman")].map(|(s, uk, en)| view! {
                        <button aria-pressed=move || (scene.sex.get() == s).to_string() on:click=move |_| { scene.sex.set(s); if scene.camera.with_untracked(|c| c.scale > WHOLE.scale) { scene.look() } }>{move || app.t(uk, en)}</button>
                    })}</div>
                    <Show when=move || aim.need.get().is_none()>
                        <ul class="legend small">
                            <li><i class="may"/>{move || app.t("можна струмом", "current allowed")}</li>
                            {move || app.clinician.get().then(|| view! { <li><i class="some"/>{app.t("режим лікаря: до 5 або 10 мА", "clinician mode: up to 5 or 10 mA")}</li> })}
                            <li><i class="shut">"×"</i>{move || app.t("не можна", "not allowed")}</li>
                            <li><i class="tiny"/>{move || app.t("замале місце для електрода", "too small for an electrode")}</li>
                        </ul>
                    </Show>
                </div>
                <div>
                    {move || aim.need.get().map(|n| view! {
                        <h2><i class="step">"2"</i>{move || app.t("Поставте електроди", "Place the electrodes")}</h2>
                        <p>{move || app.say(n.put)}</p>
                    })}
                    <div class="card">{move || match scene.pick.get() {
                        Pick::Point(i) => view! { <Card app scene p=&points()[i]/> }.into_any(),
                        Pick::Centre(i) => view! { <CentreCard app at=i/> }.into_any(),
                        Pick::Own(_) => ().into_any(),
                    }}</div>
                </div>
                <div>
                    {move || aim.need.get().map(|n| view! { <Checks app aim n/> })}
                    {move || match scene.pick.get() {
                        Pick::Own(_) => ().into_any(),
                        Pick::Centre(_) => view! { <Refuse app why=("Усі ці місця лежать на голові, шиї, грудях, животі або хребті, де прилад не застосовують.", "All of these places lie on the head, neck, chest, abdomen or spine, where the device is not used.") sourced=true/> }.into_any(),
                        Pick::Point(i) => { let p = &points()[i]; match p.rule {
                            Rule::Allowed(zone) => {
                                let need = aim.need.get().filter(|n| n.suits(p.code));
                                view! { <Send app p zone=Some(zone) careful=None mode sent aim need/> }.into_any()
                            }
                            _ if app.clinician.get() && care(p).is_some() => view! { <Send app p zone=None careful=care(p) mode sent aim need=None/> }.into_any(),
                            Rule::Closed(c) => view! { <Refuse app why=c.why() sourced=matches!(c, Closed::Head | Closed::Eye | Closed::Throat | Closed::Chest | Closed::Belly)/><care::Instead app scene p/> }.into_any(),
                            Rule::TooSmall => view! { <Refuse app why=("Точка на пальці, а електрод ширший за нього. Менший електрод зосередив би струм і міг би обпекти.", "The point is on a finger or toe, and an electrode is wider than that. A smaller one would concentrate the current and could burn.") sourced=false/><care::Instead app scene p/> }.into_any(),
                        } },
                    }}
                    <Fold app title=("Як міряти пальцями", "Measuring with fingers")>
                <p>{move || app.t(
                    "Беріть пальці тієї людини, на якій шукаєте. Ширина великого пальця це 1 цунь, чотири складені пальці це 3 цуні. На довгих ділянках точніше ділити відстань: від зап'ястя до ліктя 12 цунів, від верху чашечки до лобка 18, від коліна до кісточки 16.",
                    "Use the fingers of the person you are measuring. The width of the thumb is 1 cun, four fingers held together are 3 cun. Over long stretches it is more exact to divide the distance: wrist to elbow is 12 cun, top of the kneecap to pubic bone 18, knee to ankle 16.")}</p>
                    </Fold>
                    <Fold app title=("Чоловік і жінка, точність моделі", "Man and woman, how exact the model is")>
                <p>{move || app.t(
                    "Стандарт ВООЗ має той самий набір точок для всіх. Різниться лише опис кількох місць: ST17, ST18 і CV1. Решта зсувається разом із пропорціями тіла, тому на моделях точки лежать на різній висоті.",
                    "The WHO standard has one set of points for everyone. Only a few places are described differently: ST17, ST18 and CV1. The rest shift with the proportions of the body, so they sit at different heights on the two models.")}" "<Source app url=WHO uk="Стандарт ВООЗ" en="WHO standard"/></p>
                <p class="small">{move || app.t(
                    "Модель показує середнє тіло, а не ваше. Навіть досвідчені лікарі ставлять ту саму точку в помітно різних місцях, а за опором шкіри її надійно не знайти. У великому огляді (39 досліджень, 20 827 людей) різниця між справжньою голкою та імітацією була малою. ",
                    "The model shows an average body, not yours. Even trained doctors mark the same point in clearly different places, and skin resistance does not find it reliably. In a large review (39 trials, 20,827 people) the gap between real and sham needling was small. ")}
                    <a href="https://pmc.ncbi.nlm.nih.gov/articles/PMC5927830" target="_blank" rel="noopener">"Journal of Pain, 2018"</a>", "<Source app url="https://opus.lib.uts.edu.au/handle/10453/134832" uk="огляд точності" en="review of precision"/></p>
            <p class="small">{move || app.t("Модель і місця точок: ", "Model and point places: ")}
                <a href="https://github.com/Elwyn921/Acu361" target="_blank" rel="noopener">"Acu361"</a>", Z-Anatomy, BodyParts3D (CC BY-SA), MakeHuman (CC0). "{move || app.t("На жіночу модель точки перенесли ми, і фахівець їх не перевіряв. Для 148 точок ми виміряли частку шляху за стандартом ВООЗ: середня похибка близько 3 мм. На грудях і верхівці голови деякі точки розходяться з лінійкою на 2–7 см, бо їх поставлено за кістками; струм там заборонено. Решту 213 точок лінійкою не перевірити, їх звірено лише за описом.", "We carried the points over to the woman's model, and no specialist has checked them. For 148 points we measured the share of the way given by the WHO standard: the typical error is about 3 mm. On the chest and the top of the head some points differ from the ruler by 2–7 cm because they were placed by the bones; current is not allowed there. The other 213 cannot be checked with a ruler; only their descriptions were compared.")}" "<a href="https://github.com/Honglouqaz/tcm-meridian-3d" target="_blank" rel="noopener">{move || app.t("Набір для звірки, CC BY 4.0", "Set used for comparison, CC BY 4.0")}</a>"."</p>
                    </Fold>
                    <Fold app title=("Куди струм не можна", "Where current must not go")>
                    <div class="bans">
            <p>{move || app.t(
                "Голка в цих точках і струм через шкіру не те саме: струм розтікається ширше й глибше. Тому навіть відомі точки тут закрито. Частину місць може відкрити лікар у режимі лікаря.",
                "A needle at these points and current through the skin are not the same: current spreads wider and deeper. So even well-known points are closed here. A clinician can open some of the places in clinician mode.")}" "<Source app url=IOWA uk="Протипоказання, University of Iowa, 2018" en="Contraindications, University of Iowa, 2018"/></p>
            <ul>{Closed::ALL.map(|c| {
                let own: Vec<&str> = points().iter().filter(|p| p.rule == Rule::Closed(c)).map(|p| p.code).collect();
                view! { <li><h3>{move || app.say(c.place())}</h3><div><p>{move || app.say(c.why())}</p><p class="small">{own.join(", ")}</p></div></li> }
            })}</ul>
            <p>{move || app.t(
                "Також ніде: на ранах і подразненій шкірі, над тромбом, пухлиною чи імплантом, при інфекції, після недавньої кровотечі чи опромінення цього місця. Якщо причину болю не з'ясовано, спершу до лікаря.",
                "Also nowhere: on wounds or irritated skin, over a clot, tumour or implant, with an infection, or where there was recent bleeding or radiotherapy. If the cause of the pain is unknown, see a doctor first.")}</p>
                    </div>
                    </Fold>
                </div>
            </section>
        </Show>
    }
}
