//! Clinician mode, finger pressure, and what to do instead where current must
//! not go. Numbers here are our own caution unless a source is named.
use crate::{
    atlas::{is_urgent, points, roles, Closed, Point, Rule},
    viewer::{Pick, Scene},
    App, Both, Fold,
};
use bioreso_core::{Size, State};
use leptos::prelude::*;

pub const CUH: (&str, &str) = ("Cambridge University Hospitals", "https://cuh.nhs.uk/patient-information/advice-on-using-a-transcutaneous-electrical-nerve-stimulation-tens-machine");
const RNOH: (&str, &str) = ("RNOH, NHS", "https://www.rnoh.nhs.uk/patients-and-visitors/patient-information-guides/patient-guide-transcutaneous-electrical-nerve-stimulation-tens");
const IOWA: (&str, &str) = ("University of Iowa, 2018", "https://www.healthcare.uiowa.edu/marcom/uihc/pain_medicine/contraindication_precautions_best062018.pdf");
const NECK: (&str, &str) = ("Cochrane, CD011927", "https://www.cochrane.org/evidence/CD011927_transcutaneous-electrical-nerve-stimulation-tens-chronic-neck-pain");
const CRAMPS: (&str, &str) = ("Cochrane, 2024", "https://pubmed.ncbi.nlm.nih.gov/39037764/");
const EAR: (&str, &str) = ("Scientific Reports, 2022", "https://pmc.ncbi.nlm.nih.gov/articles/PMC9772204");
const STROKE: (&str, &str) = ("Journal of Medical Case Reports, 2021", "https://pmc.ncbi.nlm.nih.gov/articles/PMC7901106/");
const CLOT: (&str, &str) = ("PubMed 21150153", "https://pubmed.ncbi.nlm.nih.gov/21150153/");
const KNEE: (&str, &str) = ("JAMA Network Open, 2024", "https://pmc.ncbi.nlm.nih.gov/articles/PMC11031685");

type Sources = &'static [(&'static str, &'static str)];

/// A place that opens only in clinician mode.
pub struct Care {
    /// One of the ceilings that the firmware knows.
    pub ma: u8,
    /// Nerves and vessels nearby.
    pub near: Both,
    pub risk: Both,
    pub how: Both,
    pub sources: Sources,
}

const BACK: Care = Care {
    ma: 10,
    near: ("Міжреброві нерви й судини, задні гілки спинних нервів, м'язи лопатки. Глибше легеня, а зліва серце.", "Intercostal nerves and vessels, dorsal branches of the spinal nerves, muscles of the shoulder blade. Deeper lies the lung, and on the left the heart."),
    risk: ("Якщо другий електрод опиниться на грудях, животі чи іншому боці спини, струм піде крізь грудну клітку й може порушити ритм серця. Не вмикайте при хворобах серця.", "If the other electrode ends up on the chest, the belly or the other side of the back, the current crosses the chest and may disturb the rhythm of the heart. Not with heart disease."),
    how: ("Обидва електроди на спині, з одного боку від хребта, на відстані 5–10 см. Ніколи один спереду, а другий ззаду.", "Both electrodes on the back, on one side of the spine, 5–10 cm apart. Never one in front and one behind."),
    sources: &[RNOH, IOWA],
};
const SPINE: Care = Care {
    ma: 10,
    near: ("Спинний мозок (приблизно до першого-другого поперекового хребця), нижче корінці нервів, з боків м'язи спини.", "The spinal cord (down to about the first or second lumbar vertebra), nerve roots below it, back muscles at the sides."),
    risk: ("Лікарня в Кембриджі радить не класти електроди над спинним мозком. Не вмикайте при стимуляторі чи металі в хребті, після операції на ньому, при новому онімінні, слабкості ніг або порушенні сечовипускання.", "A Cambridge hospital advises against pads over the spinal cord. Not with a stimulator or metal in the spine, after spinal surgery, or with new numbness, weak legs or bladder trouble."),
    how: ("Краще покладіть обидва електроди поруч із хребтом, з одного боку, на висоті цієї точки. Другий на 5–10 см нижче.", "Better place both electrodes beside the spine, on one side, level with this point. The other 5–10 cm lower."),
    sources: &[CUH, IOWA],
};
const SHOULDER_TOP: Care = Care {
    ma: 10,
    near: ("Додатковий нерв, надключичні нерви, трапецієподібний м'яз. Глибше верхівка легені, спереду сонна артерія.", "The accessory nerve, supraclavicular nerves, the trapezius muscle. Deeper is the top of the lung, in front the carotid artery."),
    risk: ("Електроди на двох плечах пустять струм через груди. Не зсувайте електрод на бік чи перед шиї. При епілепсії не можна. Чи допомагає струм при болю в шиї, не доведено.", "Electrodes on both shoulders send current across the chest. Do not let a pad slide to the side or front of the neck. Not with epilepsy. Whether current helps neck pain is unproven."),
    how: ("Обидва електроди на одному плечі, на м'язі, ззаду від його верхнього краю, на відстані 5–10 см.", "Both electrodes on one shoulder, on the muscle, behind its upper edge, 5–10 cm apart."),
    sources: &[NECK, RNOH, IOWA],
};
const ARMPIT: Care = Care {
    ma: 5,
    near: ("Плечове сплетення, серединний і ліктьовий нерви, пахвова й плечова артерії.", "The brachial plexus, the median and ulnar nerves, the axillary and brachial arteries."),
    risk: ("Нерви лежать неглибоко: рука може різко смикнутися. Груди поруч. Не вмикайте після видалення лімфовузлів, при набряку руки чи тромбі.", "The nerves lie shallow: the arm may jerk. The chest is close. Not after removal of lymph nodes, with a swollen arm or a clot."),
    how: ("Обидва електроди на внутрішньому боці тієї самої руки, другий ближче до ліктя. Не на пульсі й не на грудній стінці.", "Both electrodes on the inner side of the same arm, the other nearer the elbow. Not on the pulse and not on the chest wall."),
    sources: &[IOWA],
};
const BELLY: Care = Care {
    ma: 10,
    near: ("Нижні міжреброві нерви в м'язах живота. Глибше кишківник, матка й сечовий міхур, посередині аорта.", "Lower intercostal nerves in the belly muscles. Deeper the bowel, womb and bladder, in the middle the aorta."),
    risk: ("Не можна під час вагітності й коли вона можлива: дія на матку до кінця не відома. Не вмикайте при килі, аневризмі аорти, свіжому рубці або гострому болю в животі: такий біль спершу оглядає лікар.", "Never in pregnancy or when it is possible: the effect on the womb is not fully known. Not with a hernia, an aortic aneurysm, a fresh scar or sudden belly pain: a doctor must look at that first."),
    how: ("Обидва електроди на животі, з одного боку, на відстані 5–10 см, нижче ребер. Ніколи один на животі, а другий на спині чи грудях.", "Both electrodes on the belly, on one side, 5–10 cm apart, below the ribs. Never one on the belly and one on the back or chest."),
    sources: &[CRAMPS, IOWA],
};
const GROIN: Care = Care {
    ma: 5,
    near: ("Стегнові артерія, вена й нерв, статево-стегновий нерв, лімфовузли. Біля куприка нерви промежини.", "The femoral artery, vein and nerve, the genitofemoral nerve, lymph nodes. Near the tailbone the nerves of the perineum."),
    risk: ("Шкіра тонка й волога, електрод прилягає нерівно й може обпекти. Не ставте на статеві органи та на пульс. Не можна під час вагітності, при килі, тромбі або збільшених лімфовузлах.", "The skin is thin and moist, the pad sits unevenly and may burn. Not on the genitals or the pulse. Not in pregnancy, with a hernia, a clot or swollen lymph nodes."),
    how: ("Обидва електроди на одному боці, другий на стегні або сідниці на відстані 5–10 см. Увесь електрод має щільно лежати на шкірі.", "Both electrodes on one side, the other on the thigh or buttock 5–10 cm away. The whole pad must lie flat on the skin."),
    sources: &[IOWA, RNOH],
};
const FINGER: Care = Care {
    ma: 5,
    near: ("Нерви й дрібні артерії пальця йдуть обома його боками під тонкою шкірою.", "The nerves and small arteries of the finger or toe run along both its sides under thin skin."),
    risk: ("Малий електрод зосереджує струм: можливий опік. Не вмикайте при діабетичному онімінні, поганому кровообігу або хворобі Рейно.", "A small electrode concentrates the current: it may burn. Not with diabetic numbness, poor circulation or Raynaud's."),
    how: ("Круглий електрод 1 см на точку, другий на ту саму кисть або стопу. Виберіть нижче «круглі 1 см»: без цього налаштування не передаються.", "A round 1 cm electrode on the point, the other on the same hand or foot. Choose “round 1 cm” below: nothing is sent without it."),
    sources: &[IOWA],
};

/// What a clinician may open; nothing for places that stay shut.
pub fn care(p: &Point) -> Option<&'static Care> {
    match p.rule {
        Rule::Allowed(_) => None,
        Rule::TooSmall => Some(&FINGER),
        Rule::Closed(c) => match c {
            Closed::Back => Some(&BACK),
            Closed::Spine => Some(&SPINE),
            Closed::ShoulderTop => Some(&SHOULDER_TOP),
            Closed::Armpit => Some(&ARMPIT),
            Closed::Belly => Some(&BELLY),
            Closed::Groin => Some(&GROIN),
            Closed::Head | Closed::Eye | Closed::Throat | Closed::SkullBase | Closed::Chest | Closed::HighBelly | Closed::Perineum => None,
        },
    }
}

/// Another road to the same goal, for places that stay shut.
fn instead(c: Closed) -> Option<(Both, Sources)> {
    Some(match c {
        Closed::Head | Closed::Eye => (("При мігрені лікар може призначити готовий сертифікований прилад для чола. Цей прототип його не замінює.", "For migraine a doctor may prescribe a ready certified device for the forehead. This prototype does not replace it."), &[]),
        Closed::Throat => (("Якщо мета блукаючий нерв, у дослідженнях до нього йдуть через вушну раковину: близько 25 Гц, 200–300 мкс, близько 0,5 мА або за відчуттям, вушним електродом. В огляді 177 досліджень важких наслідків від струму не знайшли, але часто болить вухо чи голова. Потрібен готовий прилад із вушним електродом і лікар: наші електроди у вухо не стають.", "If the aim is the vagus nerve, trials reach it through the ear: about 25 Hz, 200–300 µs, about 0.5 mA or by feel, with an ear electrode. A review of 177 studies found no serious harm caused by the current, but ear pain and headache are common. It takes a ready device with an ear electrode and a doctor: our pads do not fit the ear."), &[EAR]),
        Closed::SkullBase => (("При болю в шиї в режимі лікаря можна працювати нижче, на м'язі плеча: GB21, SI15. Чи допомагає струм при болю в шиї, не доведено.", "For neck pain, clinician mode allows work lower down, on the shoulder muscle: GB21, SI15. Whether current helps neck pain is unproven."), &[NECK]),
        Closed::Chest => (("При болю в м'язах між ребрами в режимі лікаря можна працювати на спині, обома електродами з одного боку від хребта. Біль або тиск у грудях спершу оглядає лікар.", "For pain in the muscles between the ribs, clinician mode allows work on the back, both electrodes on one side of the spine. A doctor must look at chest pain or tightness first."), &[RNOH]),
        Closed::HighBelly => (("У режимі лікаря відкрито точки живота нижче, наприклад CV12 і ST21.", "Clinician mode opens the points lower on the belly, such as CV12 and ST21."), &[]),
        Closed::Perineum => (("При частих позивах до сечі струм пробували на гомілці: SP6 і KI3, розділ «Що турбує?». Вправи для м'язів тазового дна покаже фізіотерапевт.", "For an overactive bladder current was tried on the lower leg: SP6 and KI3, see “What troubles you?”. A physiotherapist can teach pelvic floor exercises."), &[]),
        _ => return None,
    })
}

/// Open points that tradition uses for the same things, the closest first.
fn akin(p: &Point) -> Vec<(usize, Vec<Both>)> {
    let own: Vec<&str> = roles(p.code).map(|r| r.0).filter(|k| !is_urgent(k) && *k != "mark").collect();
    let mut all: Vec<_> = points().iter().enumerate()
        .filter(|(_, q)| matches!(q.rule, Rule::Allowed(_)))
        .map(|(i, q)| (i, roles(q.code).filter(|r| own.contains(&r.0)).map(|r| r.1).collect::<Vec<_>>()))
        .filter(|(_, same)| !same.is_empty()).collect();
    all.sort_by_key(|(_, same)| std::cmp::Reverse(same.len()));
    all.truncate(3);
    all
}

#[component]
fn Links(sources: Sources) -> impl IntoView {
    view! { {sources.iter().enumerate().map(|(i, (name, url))| view! { {(i > 0).then_some(", ")}<a href=*url target="_blank" rel="noopener">{*name}</a> }).collect_view()} }
}

/// Below "no current here": why not, and what else there is.
#[component]
pub fn Instead(app: App, scene: Scene, p: &'static Point) -> impl IntoView {
    let shut = match p.rule { Rule::Closed(c) => instead(c), _ => None };
    let others = akin(p);
    view! {
        <h3>{move || app.t("Що можна натомість", "What you can do instead")}</h3>
        {care(p).map(|_| view! { <p>{move || app.t("Лікар може відкрити цю точку в режимі лікаря, він над картою.", "A clinician can open this point in clinician mode, above the map.")}</p> })}
        {shut.map(|(text, sources)| view! { <p>{move || app.say(text)}" "<Links sources/></p> })}
        {(!others.is_empty()).then(|| view! {
            <p>{move || app.t("Відкриті точки, які традиція радить для того самого. Дослідження цього не підтверджували:", "Open points that tradition uses for the same thing. No research has confirmed this:")}</p>
            <div class="aims">{others.into_iter().map(|(i, same)| view! {
                <button on:click=move |_| scene.focus(Pick::Point(i))>
                    {let same = same.clone(); move || same.iter().map(|b| app.say(*b)).collect::<Vec<_>>().join(", ")}" "<b>{points()[i].code}</b></button>
            }).collect_view()}</div>
        })}
    }
}

/// Whether, and how, a finger may press here.
fn press(p: &Point) -> (bool, Both, Sources) {
    let Rule::Closed(c) = p.rule else {
        return (true, ("Натискайте подушечкою великого пальця рівно, до помірного тиску без болю.", "Press with the pad of the thumb, evenly, to a moderate pressure without pain."), &[]);
    };
    match c {
        Closed::Throat => (false, ("Не натискайте. Тут сонна артерія й датчики тиску крові. Описано чоловіка, у якого після сильного масажу шиї серце зупинилося на 4 секунди, а потім стався інсульт.", "Do not press. The carotid artery and pressure sensors are here. In one report a man's heart paused for 4 seconds after he massaged his neck hard, and a stroke followed."), &[STROKE]),
        Closed::Perineum => (false, ("Не радимо: слизова й нерви промежини, легко травмувати або занести інфекцію.", "We advise against it: mucosa and nerves of the perineum are easy to injure or infect."), &[]),
        Closed::Eye => (true, ("Лише по кістковому краю очниці, дуже легко. Ніколи не натискайте на саме око. Не можна після операції чи травми ока.", "Only on the bony rim of the eye socket, very lightly. Never press the eye itself. Not after eye surgery or injury."), &[]),
        Closed::Head => (true, ("Легко, подушечкою пальця. Не можна після травми голови, над раною чи висипом.", "Lightly, with the pad of a finger. Not after a head injury, over a wound or a rash."), &[]),
        Closed::SkullBase => (true, ("Легко, на м'яз під черепом. Не крутіть і не смикайте шию, не заходьте на її бік чи перед. Зупиніться, якщо запаморочилось.", "Lightly, on the muscle under the skull. Do not twist or jerk the neck, and keep off its side and front. Stop if you feel dizzy."), &[STROKE]),
        Closed::ShoulderTop => (true, ("На м'яз плеча, помірно. Не заходьте на бік чи перед шиї.", "On the shoulder muscle, moderately. Keep off the side and front of the neck."), &[]),
        Closed::Chest | Closed::Back => (true, ("Легко, без ваги тіла: ребра можуть тріснути, особливо при остеопорозі. Не натискайте на груди жінки, на ущільнення й на сам хребет.", "Lightly, without body weight: ribs can crack, above all with osteoporosis. Not on breast tissue, a lump or the spine itself."), &[]),
        Closed::Armpit => (true, ("Дуже легко й коротко, не на пульс. Якщо рука німіє, зупиніться.", "Very lightly and briefly, not on the pulse. Stop if the arm goes numb."), &[]),
        Closed::Belly | Closed::HighBelly => (true, ("Легко, лежачи, не одразу після їжі. Не можна під час вагітності, при аневризмі аорти, килі чи гострому болю в животі.", "Lightly, lying down, not right after a meal. Not in pregnancy, with an aortic aneurysm, a hernia or sudden belly pain."), &[]),
        Closed::Groin => (true, ("Легко, не на пульс і не на лімфовузли. Не можна при килі або тромбі.", "Lightly, not on the pulse or lymph nodes. Not with a hernia or a clot."), &[]),
        Closed::Spine => (true, ("Не на хребці, а на м'яз поруч.", "Not on the vertebrae but on the muscle beside them."), &[]),
    }
}

/// Every point has this one.
#[component]
pub fn Press(app: App, p: &'static Point) -> impl IntoView {
    let (may, how, sources) = press(p);
    view! {
        <Fold app title=if may { ("Натиснути пальцем", "Press with a finger") } else { ("Пальцем не натискати", "Do not press here") }>
            <p class:stopped=!may>{move || app.say(how)}" "<Links sources/></p>
            {may.then(|| view! {
                <p>{move || app.t(
                    "Тримайте 1–2 хвилини, дихайте рівно, до двох разів на день. Це наш обережний час, а не доведена доза. Має бути тиск, а не біль.",
                    "Hold for 1–2 minutes, breathing evenly, up to twice a day. This time is our own caution, not a proven dose. It should feel like pressure, not pain.")}</p>
                <p>{move || app.t(
                    "Не можна: на рану, синець, варикозну вену, пухлину, при тромбі чи підозрі на нього, якщо легко виникають синці або ви п'єте ліки проти згортання крові. Відомо про тромб після сильного масажу. У дослідженні натискання 13 зі 100 людей мали легкі наслідки: біль у точках чи пальцях, синці.",
                    "Not on a wound, bruise, varicose vein or tumour, with a known or suspected clot, if you bruise easily or take blood thinners. A clot after hard massage has been reported. In a trial of pressing, 13 in 100 people had mild effects: sore points or fingers, bruises.")}" "<Links sources=&[CLOT, KNEE]/></p>
                {p.is_labour().then(|| view! { <p class="stopped">{move || app.t("Під час вагітності цю точку не натискайте без дозволу лікаря чи акушерки.", "In pregnancy do not press this point unless a doctor or midwife agrees.")}</p> })}
            })}
        </Fold>
    }
}

/// The switch, with what it means. Never remembered: a reload shuts it.
#[component]
pub fn Mode(app: App) -> impl IntoView {
    let ticks = RwSignal::new([false; 2]);
    const ASKS: [Both; 2] = [
        ("Я лікар або фізіотерапевт і відповідаю за людину, на якій працюю.", "I am a doctor or physiotherapist and responsible for the person I treat."),
        ("Розумію, що прилад саморобний, на стенді ще не перевірений, і перші проби роблять лише на резисторах.", "I understand that the device is home-made, not yet bench-tested, and that first trials are on resistors only."),
    ];
    let count = points().iter().filter(|p| care(p).is_some()).count();
    let shut = points().len() - count - points().iter().filter(|p| matches!(p.rule, Rule::Allowed(_))).count();
    view! {
        <Fold app title=("Режим лікаря", "Clinician mode")>
            <p>{move || app.t("Відкриває для струму ще ", "Opens current at ")}{count}{move || app.t(" точок: спину, живіт, хребет, верх плечей, пахву, пах, пальці. Межа 5 або 10 мА, її тримає сам прилад.", " more points: back, belly, spine, top of the shoulders, armpit, groin, fingers and toes. The limit is 5 or 10 mA, held by the device itself.")}</p>
            <p>{move || app.t("Закритими лишаються ", "Still closed: ")}{shut}{move || app.t(": голова, очі, основа черепа, шия спереду й збоку, груди спереду, верх живота під серцем і промежина.", " points on the head, eyes, base of the skull, front and side of the neck, front of the chest, top of the belly under the heart, and perineum.")}</p>
            <Show when=move || !app.clinician.get() fallback=move || view! {
                <button class="wide" on:click=move |_| { app.clinician.set(false); ticks.set([false; 2]) }>{move || app.t("Вимкнути режим лікаря", "Turn clinician mode off")}</button>
            }>
                <div class="checks">{ASKS.into_iter().enumerate().map(|(i, ask)| view! {
                    <label><input type="checkbox" prop:checked=move || ticks.get()[i] on:change=move |e| { let on = event_target_checked(&e); ticks.update(|t| t[i] = on) }/>
                        <span>{move || app.say(ask)}</span></label>
                }).collect_view()}</div>
                <button class="wide" disabled=move || ticks.get() != [true; 2] on:click=move |_| app.clinician.set(true)>{move || app.t("Увімкнути режим лікаря", "Turn clinician mode on")}</button>
            </Show>
        </Fold>
    }
}

/// Answers for one point; another point asks again.
#[component]
pub fn Confirm(app: App, c: &'static Care, ticks: RwSignal<[bool; 3]>) -> impl IntoView {
    let asks: [Both; 3] = [
        ("Прочитав, які нерви й судини тут поруч і чим це загрожує.", "I have read which nerves and vessels are near and what can go wrong."),
        ("Обидва електроди стоять так, як написано вище.", "Both electrodes are placed as written above."),
        ("Немає кардіостимулятора чи іншого імпланта, хвороби серця, епілепсії, вагітності, тромбу, пухлини, рани чи оніміння в цьому місці.", "No pacemaker or other implant, heart disease, epilepsy, pregnancy, clot, tumour, wound or numbness at this place."),
    ];
    view! {
        <h3>{move || app.t("Що поруч", "What is near")}</h3><p>{move || app.say(c.near)}</p>
        <h3>{move || app.t("Ризики", "Risks")}</h3><p class="stopped">{move || app.say(c.risk)}</p>
        <h3>{move || app.t("Як ставити", "How to place")}</h3><p>{move || app.say(c.how)}</p>
        <p class="small">{move || app.t("Джерела: ", "Sources: ")}<Links sources=c.sources/>{move || app.t(". Межу ", ". The limit of ")}{c.ma}{move || app.t(" мА вибрали ми.", " mA is our choice.")}</p>
        <div class="checks">{asks.into_iter().enumerate().map(|(i, ask)| view! {
            <label><input type="checkbox" prop:checked=move || ticks.get()[i] on:change=move |e| { let on = event_target_checked(&e); ticks.update(|t| t[i] = on) }/>
                <span>{move || app.say(ask)}</span></label>
        }).collect_view()}</div>
    }
}

/// Everything that must hold before settings for such a point go out.
pub fn ready(app: App, p: &Point, ticks: RwSignal<[bool; 3]>) -> bool {
    let fits = p.rule != Rule::TooSmall || app.status.with(|s| s.is_some_and(|s| s.size == Size::Round10));
    app.clinician.get() && ticks.get() == [true; 3] && fits && app.is(State::Idle)
}

/// Finger pressure for a complaint that current did not help.
pub struct Hand {
    pub found: Both,
    pub how: Both,
    pub sources: Sources,
}

pub const KNEE_HAND: Hand = Hand {
    found: ("Докази скромні. 314 людей, 12 тижнів: біль зменшився на 0,54 бала з 10 більше, ніж після самого навчання. В іншому дослідженні (150 людей) натискання на довільні місця допомогло так само, як на справжні точки, тож точне місце, мабуть, не головне.", "The evidence is modest. 314 people, 12 weeks: pain fell by 0.54 points out of 10 more than after education alone. In another trial (150 people) pressing arbitrary places helped as much as the real points, so the exact place is probably not what matters."),
    how: ("Сидячи, натискайте по черзі ST34, SP10 і SP9 обох ніг по 1–2 хвилини, до двох разів на день. Не натискайте на саму чашечку, під коліном і на гарячий чи набряклий суглоб.", "Sitting down, press ST34, SP10 and SP9 on both legs in turn, 1–2 minutes each, up to twice a day. Not on the kneecap itself, behind the knee, or on a hot or swollen joint."),
    sources: &[KNEE, ("Healio, 2017", "https://www.healio.com/news/rheumatology/20170428/acupressure-no-different-than-sham-counterpart-but-still-led-to-improvements-for-knee-oa")],
};
pub const BACK_HAND: Hand = Hand {
    found: ("Докази слабкі. Мале дослідження, 67 людей, 6 тижнів: біль зменшився приблизно на 35 % порівняно зі звичайним лікуванням. Порівняння з імітацією не було, тож частина ефекту може бути від очікування.", "The evidence is weak. A small trial, 67 people, 6 weeks: pain fell by about 35% against usual care. There was no sham group, so part of the effect may be expectation."),
    how: ("Лежачи або стоячи біля стіни, натискайте на м'язи поруч із хребтом біля BL23 і BL25 по 1–2 хвилини, до двох разів на день. Не на сам хребет і не на нирки кулаком. Місця взято з традиції, у дослідженні набір точок був свій.", "Lying down or standing against a wall, press the muscles beside the spine near BL23 and BL25, 1–2 minutes each, up to twice a day. Not on the spine itself, and no fist on the kidneys. These places come from tradition; the trial used its own set."),
    sources: &[("PubMed 31237610, 2019", "https://pubmed.ncbi.nlm.nih.gov/31237610/")],
};

#[component]
pub fn ByHand(app: App, h: &'static Hand) -> impl IntoView {
    view! {
        <div class="hand">
            <h2>{move || app.t("Спробуйте пальцем", "Try a finger")}</h2>
            <p>{move || app.say(h.how)}</p>
            <p>{move || app.say(h.found)}" "<Links sources=h.sources/></p>
            <p class="small">{move || app.t("Не можна при тромбі чи підозрі на нього, на рану, синець або варикозну вену.", "Not with a known or suspected clot, or on a wound, bruise or varicose vein.")}</p>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atlas::index;
    use bioreso_core::limits::CARE_MA;

    /// Whoever changes this must change it knowingly.
    #[test]
    fn the_places_that_never_open() {
        let shut: Vec<_> = points().iter().filter(|p| !matches!(p.rule, Rule::Allowed(_)) && care(p).is_none()).map(|p| p.code).collect();
        assert_eq!(shut.len(), 111);
        for code in ["ST9", "ST10", "LI18", "CV22", "SI17", "BL1", "ST1", "GV20", "GB20", "GV16", "CV17", "ST17", "PC1", "CV14", "CV1", "KI27", "LU1"] {
            assert!(shut.contains(&code), "{code}");
        }
        assert_eq!(points().iter().filter(|p| care(p).is_some()).count(), 113);
    }

    #[test]
    fn the_firmware_knows_every_ceiling() {
        assert!(points().iter().filter_map(care).all(|c| CARE_MA.contains(&c.ma)));
    }

    #[test]
    fn every_shut_place_has_another_way_and_none_leads_to_a_shut_one() {
        for p in points().iter().filter(|p| !matches!(p.rule, Rule::Allowed(_))) {
            let other = matches!(p.rule, Rule::Closed(c) if instead(c).is_some());
            assert!(other || care(p).is_some(), "{}", p.code);
            assert!(akin(p).iter().all(|(i, _)| matches!(points()[*i].rule, Rule::Allowed(_))));
        }
        for code in ["GB21", "SI15", "CV12", "ST21"] {
            assert!(care(&points()[index(code).unwrap()]).is_some(), "{code}");
        }
    }

    #[test]
    fn the_carotid_is_never_pressed() {
        for code in ["ST9", "ST10", "ST11", "LI18", "SI16", "SI17", "TE16", "CV22", "CV23"] {
            assert!(!press(&points()[index(code).unwrap()]).0, "{code}");
        }
    }
}
