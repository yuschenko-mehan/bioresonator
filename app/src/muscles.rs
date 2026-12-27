//! Myostimulation: its programs with their evidence, what became of the
//! "waves of a healthy cell", and the sounds of the device.
use crate::{Both, Fold, App, View};
use bioreso_core::{protocol::{Command, Ma}, Board, Lang, Mode, Size, Sound, State};
use leptos::prelude::*;


struct Program {
    mode: Mode,
    purpose: Both,
    /// What was found, and how this device differs.
    evidence: Both,
    source: Both,
    url: &'static str,
}

const PROGRAMS: [Program; 7] = [
    Program {
        mode: Mode::M1,
        purpose: ("Знайти рухову точку: місце, де м'яз сіпається від найменшого струму.", "Finding the motor point: the spot where the smallest current makes the muscle twitch."),
        evidence: ("Режим наш. Струм збуджує нерв, а вже нерв скорочує м'яз.", "Our own mode. Current excites the nerve, and the nerve contracts the muscle."),
        source: ("Огляд, 2014", "Review, 2014"), url: "https://link.springer.com/content/pdf/10.1186/1743-0003-11-17.pdf",
    },
    Program {
        mode: Mode::E1,
        purpose: ("Поодинокі легкі поштовхи, щоб м'яз ритмічно працював у спокої.", "Single light twitches that keep a muscle moving at rest."),
        evidence: (
            "Китайські прилади для литки дають 1 Гц, до 27 мА. Автори огляду називають докази слабкими, а найкращі налаштування невідомими. Якщо тромб уже є або підозрюється, не вмикайте.",
            "Chinese calf devices use 1 Hz at up to 27 mA. The review calls the evidence weak and the best settings unknown. Never use it with a known or suspected clot."),
        source: ("Китай, огляд, 2025", "China, review, 2025"), url: "https://cjournal.hep.com.cn/2096-0328/CN/1217460188232880703",
    },
    Program {
        mode: Mode::E2,
        purpose: ("Довга легка робота з частотою, яку нерви використовують самі.", "Long light work at a rate that nerves use themselves."),
        evidence: (
            "12 здорових чоловіків, 8 тижнів, 20 Гц, у середньому 11 мА: сила коліна зросла з 54 до 60 % ваги тіла, м'язова маса не змінилась. Групи порівняння не було, а електродами були широкі пояси.",
            "12 healthy men, 8 weeks, 20 Hz, 11 mA on average: knee strength rose from 54 to 60% of body weight, muscle mass did not change. There was no comparison group, and the electrodes were wide belts."),
        source: ("Японія, 2026", "Japan, 2026"), url: "https://www.jstage.jst.go.jp/article/rigaku/53/3/53_25-12655/_html/-char/ja",
    },
    Program {
        mode: Mode::M2,
        purpose: ("Середня робота: коротке скорочення й удвічі довший відпочинок.", "Medium work: a short contraction and twice as much rest."),
        evidence: (
            "Ритм наш. Із 20, 40, 60 і 80 Гц у мишей литковий м'яз найкраще зберігся за 40 Гц. На людей це прямо не переноситься.",
            "Our own rhythm. Of 20, 40, 60 and 80 Hz, 40 Hz preserved the calf muscle of mice best. This does not carry over directly to people."),
        source: ("Китай, миші, 2022", "China, mice, 2022"), url: "https://zhfbjbzz.cma-cmc.com.cn/CN/10.3877/cma.j.issn.1674-6902.2022.02.008",
    },
    Program {
        mode: Mode::E3,
        purpose: ("Сила: сильне скорочення з плавним початком і довгим відпочинком.", "Strength: a strong contraction with a soft start and a long rest."),
        evidence: (
            "Огляд 8 досліджень після операції на коліні радить 50 Гц і більше, фазу від 250 мкс, відпочинок удвічі-втричі довший. Там був струм на межі терпіння й великі електроди, тут струм обмежено.",
            "A review of 8 trials after knee surgery advises 50 Hz or more, a phase from 250 µs, and rest two to three times as long. Those trials used the highest tolerable current and large electrodes; here the current is limited."),
        source: ("Огляд, 2021", "Review, 2021"), url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC8167342",
    },
    Program {
        mode: Mode::E4,
        purpose: ("Сила з повним відпочинком: 10 таких скорочень за сеанс.", "Strength with full rest: ten contractions a session."),
        evidence: (
            "Ритм радянського фізіолога Якова Коца. Він повідомляв про приріст сили на 30–56 %, але в молодих спортсменів і без плацебо. Його «російський струм» 2,5 кГц прилад не дає: тут лише ритм.",
            "The rhythm of the Soviet physiologist Yakov Kots. He reported 30–56% more strength, but in young athletes and without a placebo. The device cannot give his 2.5 kHz “Russian current”: only the rhythm is here."),
        source: ("Огляд методу", "Review of the method"), url: "https://www.electrotherapy.org/russian-and-bmac",
    },
    Program {
        mode: Mode::E5,
        purpose: ("Перенавчання руху: почули сигнал і самі напружуєте м'яз разом зі струмом.", "Relearning a movement: hear the cue and tense the muscle yourself, together with the current."),
        evidence: (
            "Після інсульту стимуляція близько 30 Гц допомагала в щоденних справах (10 досліджень, ефект 0,41), але самі рухи загалом надійно не покращила. Поєднання сигналу з власним зусиллям саме в такому вигляді не перевірено. Після інсульту лише з лікарем.",
            "After a stroke, stimulation near 30 Hz helped with daily activities (10 trials, effect 0.41), but did not reliably improve movement overall. A cue plus one's own effort in exactly this form is untested. After a stroke, only with a doctor."),
        source: ("Огляд, 2021", "Review, 2021"), url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC8904887",
    },
];

struct Idea {
    name: Both,
    /// Modes it became, or none.
    modes: &'static [Mode],
    text: Both,
    source: Both,
    url: &'static str,
}

const IDEAS: [Idea; 5] = [
    Idea {
        name: ("Темп здорового нерва", "The pace of a healthy nerve"), modes: &[Mode::E2, Mode::E5],
        text: (
            "Коли людина сама напружує м'яз, його нерви здебільшого дають 10–30 імпульсів за секунду. Режими E2 і E5 працюють у цьому діапазоні.",
            "When a person tenses a muscle, its nerves mostly fire 10–30 times a second. Modes E2 and E5 work within that range."),
        source: ("Огляд, 2017", "Review, 2017"), url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC5629984",
    },
    Idea {
        name: ("Китайська хвиля 2/100 Гц", "The Chinese 2/100 Hz wave"), modes: &[Mode::P1],
        text: (
            "Найуживаніша хвиля для точок: 2 і 100 Гц по черзі, у нас по 3 с. Єдиного стандарту немає, більшість досліджень малі.",
            "The most used wave for points: 2 and 100 Hz in turn, 3 s each here. There is no standard, and most trials are small."),
        source: ("Китай, огляд, 2026", "China, review, 2026"), url: "https://cjournal.hep.com.cn/2097-7174/CN/10.3969/j.issn.2097-7174.2026.02.011",
    },
    Idea {
        name: ("Мікрострум для ран", "Microcurrent for wounds"), modes: &[],
        text: (
            "У японському досліді 0,17 мА в один бік покращили загоєння пролежнів у 12 пацієнтів. Імпульс там у тисячу разів довший і несе близько 42 мкКл проти наших 3. Потрібен окремий прилад і лікар, бо електрод лежить на рані.",
            "In a Japanese trial 0.17 mA in one direction improved healing of pressure sores in 12 patients. That pulse is a thousand times longer and carries about 42 µC against our 3. It needs a separate device and a doctor, because the electrode lies on the wound."),
        source: ("Японія, 2022", "Japan, 2022"), url: "https://www.jstage.jst.go.jp/article/prm/7/0/7_20220045/_html/-char/ja",
    },
    Idea {
        name: ("Міліметрові хвилі (КВЧ)", "Millimetre waves (EHF)"), modes: &[],
        text: (
            "Радянська терапія використовувала хвилі 4,9, 5,6 і 7,1 мм. Це радіовипромінювання, а не струм, і випромінювача в приладі немає. Що якісніше дослідження, то менший у ньому ефект.",
            "Soviet therapy used waves of 4.9, 5.6 and 7.1 mm. That is radio emission, not current, and the device has no emitter. The better the study, the smaller the effect it found."),
        source: ("Аналіз досліджень, 2021", "Meta-analysis, 2021"), url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC7962924/",
    },
    Idea {
        name: ("Повернути клітині її напругу", "Giving a cell its voltage back"), modes: &[],
        text: (
            "Напруга здорової й хворої клітини справді різна: наприклад, близько −60 мВ у здорової клітини грудної залози й −13 мВ у ракової. У пробірці її змінюють речовинами. Досліджень, де це зробили б електродами на шкірі, ми не знайшли. На пухлину електроди ставити не можна.",
            "The voltage of healthy and sick cells does differ: about −60 mV in a healthy breast cell and −13 mV in a cancer cell, for example. In the laboratory substances change it. We found no study that did so with electrodes on the skin. Never place electrodes over a tumour."),
        source: ("Огляд, 2022", "Review, 2022"), url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC8964134",
    },
];

/// One minute of a program, 10 units a second.
fn minute(m: Mode) -> String {
    let hz = m.preset().1;
    if m.burst().is_none() && hz < 10 {
        return (0..60).fold(String::new(), |d, s| d + &format!("M{} 44V6h3V44z", s * 10));
    }
    let top = (0..=600).fold(String::from("M0 44"), |d, i| {
        d + &format!("L{i} {:.0}", 44.0 - m.beat(hz, i * 100).envelope as f32 * 0.38)
    });
    top + "L600 44z"
}

#[component]
pub fn Muscles(app: App) -> impl IntoView {
    view! {
        <div class="pick tabs" role="group">{[(false, "Тренувати", "Train"), (true, "Побачити роботу м'яза", "See a muscle work")].map(|(on, uk, en)| view! {
            <button aria-pressed=move || (app.reading.get() == on).to_string() on:click=move |_| app.reading.set(on)>{move || app.t(uk, en)}</button>
        })}</div>
        <Show when=move || app.reading.get() fallback=move || view! { <Programs app/> }><crate::listen::Listen app/></Show>
    }
}

#[component]
fn Programs(app: App) -> impl IntoView {
    let idle = Memo::new(move |_| app.is(State::Idle));
    let mode = Memo::new(move |_| app.mode());
    // With the electrodes and the switch of the device as they are now.
    let top = move |m: Mode| {
        let (width, hz) = m.preset();
        let (size, strong) = app.status.with(|s| s.map_or((Size::default(), false), |s| (s.size, s.strong)));
        size.ceiling_ua(width, hz, Board::V04.range(strong, m.group(), hz))
    };
    let number = move |s: String| if app.lang.get() == Lang::Uk { s.replace('.', ",") } else { s };
    view! {
        <section class="muscles">
            <h1>{move || app.t("Тренувати м'язи", "Train muscles")}</h1>
            <p>{move || app.t(
                "Відкрийте режим, прочитайте, для чого він, і натисніть «Вибрати». Далі струм піднімаєте самі, від нуля до скорочення без болю.",
                "Open a program, read what it is for and press Choose. Then raise the current yourself, from zero to a contraction without pain.")}</p>
            <p class="stopped">{move || app.t(
                "Не на грудях, шиї, голові й животі; не з кардіостимулятором чи іншим імплантом; не під час вагітності, при епілепсії, на свіжих травмах. Болить або зводить м'яз: зупиніть.",
                "Not on the chest, neck, head or abdomen; not with a pacemaker or other implant; not during pregnancy, with epilepsy or on fresh injuries. If it hurts or cramps, stop.")}</p>
            <Show when=move || !idle.get()>
                <p class="sent">{move || app.t("Щоб вибрати режим, зупиніть сеанс.", "Stop the session to choose a mode.")}" "
                    <button on:click=move |_| app.send(Command::Stop)>{move || app.t("Зупинити сеанс", "Stop the session")}</button></p>
            </Show>
            <ul class="programs">{PROGRAMS.iter().map(|p| {
                let (width, hz) = p.mode.preset();
                let chosen = move || mode.get() == Some(p.mode);
                view! {
                    <li class:on=chosen><details class="fold">
                        <summary><span>{move || app.lang.get().mode(p.mode)}</span>" "<small>{p.mode.code()}</small></summary>
                        <div>
                        <p>{move || app.say(p.purpose)}</p>
                        <svg viewBox="0 0 600 50" preserveAspectRatio="none" role="img" aria-label=move || app.t("Одна хвилина роботи", "One minute of work")>
                            <path class="work" d=minute(p.mode)/><path class="grid" d="M0 45H600"/>
                        </svg>
                        <p class="nums">{move || format!("{hz} {}, {width} {}, {} {} {}", app.t("Гц", "Hz"), app.t("мкс", "µs"),
                            app.t("до", "up to"), number(Ma(top(p.mode)).to_string()), app.t("мА", "mA"))}</p>
                        <p class="small">{move || app.say(p.evidence)}" "
                            <a href=p.url target="_blank" rel="noopener">{move || app.say(p.source)}</a></p>
                        <button aria-pressed=move || chosen().to_string() disabled=move || !idle.get()
                            on:click=move |_| { app.send(Command::SetMode(p.mode)); app.show(View::Control) }>
                            {move || app.t("Вибрати", "Choose")}" "{p.mode.code()}</button>
                        </div></details>
                    </li>
                }
            }).collect_view()}</ul>
            <h2>{move || app.t("Скільки струму треба", "How much current it takes")}</h2>
            <p>{move || app.t(
                "Для стегна в дослідженні потрібно було близько 56 мА. Діапазон 30 мА підійде радше малим м'язам, як-от кисті й передпліччя. Нова плата за розрахунком дає до 100 мА, на опорі 1 кОм близько 62 мА.",
                "A study needed about 56 mA for the thigh. The 30 mA range suits small muscles at best, such as the hand and forearm. By calculation the new board gives up to 100 mA, and about 62 mA into 1 kΩ.")}" "
                <a href="https://pmc.ncbi.nlm.nih.gov/articles/PMC2554670" target="_blank" rel="noopener">{move || app.t("Дослідження", "The study")}</a></p>
            <p class="stopped">{move || app.t(
                "Діапазон 100 мА існує лише в розрахунках. У справжній прошивці його замкнено, доки захист не пройде перевірку на стенді. Для нього потрібні великі електроди, від 5 x 5 см.",
                "The 100 mA range exists only in calculations. Real firmware keeps it locked until the protection has passed a bench test. It needs large electrodes, 5 x 5 cm or more.")}</p>
            <Show when=move || app.link.get() == crate::Link::Demo>
                <p>{move || app.t("Перемикач уявного приладу:", "Switch of the imaginary device:")}</p>
                <crate::control::Strong app/>
            </Show>
        </section>

        <section class="page">
        <Fold app title=("Чи є хвиля здорової клітини?", "Is there a wave of a healthy cell?")>
        <div class="ideas">
            <p>{move || app.t(
                "Однієї довжини чи сили хвилі для здорових клітин у дослідженнях не знайдено. Те, що можна тренувати струмом через шкіру, це зв'язок нерва з м'язом. Ось п'ять варіантів і що з ними зроблено.",
                "We found no single wavelength or strength for healthy cells in the research. What current through the skin can train is the link between nerve and muscle. Here are five options and what became of them.")}</p>
            <ul>{IDEAS.iter().map(|i| view! {
                <li>
                    <h3>{move || app.say(i.name)}</h3>
                    <div><p><strong class=if i.modes.is_empty() { "no" } else { "yes" }>{move || if i.modes.is_empty() {
                        app.t("Не вбудовано. ", "Not built in. ").to_string()
                    } else {
                        format!("{} {}. ", app.t("Вбудовано:", "Built in:"), i.modes.iter().map(|m| m.code()).collect::<Vec<_>>().join(", "))
                    }}</strong>{move || app.say(i.text)}</p>
                    <a href=i.url target="_blank" rel="noopener">{move || app.say(i.source)}</a></div>
                </li>
            }).collect_view()}</ul>
        </div>
        </Fold>
        <Fold app title=("Послухати звуки приладу", "Hear the sounds of the device")>
        <div class="sounds">
            <p>{move || app.t(
                "Натисніть, щоб почути. Які звуки лишити, вибирають на сторінці «Прилад» або в меню приладу. Тривогу й втрату контакту чутно завжди.",
                "Press to listen. Choose which sounds you want on the Device page or in the device menu. Alarms and contact loss always sound.")}</p>
            <ul>{Sound::SIGNALS.map(|s| view! {
                <li><button on:click=move |_| app.hear(s)>{move || app.lang.get().sound(s)}</button></li>
            })}</ul>
        </div>
        </Fold>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bioreso_core::Group;

    #[test]
    fn every_muscle_mode_is_explained_once() {
        for m in Mode::ALL {
            let times = PROGRAMS.iter().filter(|p| p.mode == m).count();
            assert_eq!(times, (m.group() == Group::Muscles) as usize, "{m:?}");
        }
        for (url, both) in PROGRAMS.iter().map(|p| (p.url, p.evidence)).chain(IDEAS.iter().map(|i| (i.url, i.text))) {
            assert!(url.starts_with("https://") && !both.0.is_empty() && !both.1.is_empty());
        }
    }
}
