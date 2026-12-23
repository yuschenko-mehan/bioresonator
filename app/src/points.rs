//! Point map: where a point lies, what tradition says of it, what trials
//! found, and how to stimulate it.
//!
//! Tradition and evidence are always shown apart. Points on the head, neck,
//! chest and abdomen are absent on purpose. Locations follow the WHO standard,
//! with cun turned into finger widths of the person's own hand.
use crate::{lab::{Zone, SHAPES}, App, View};
use bioreso_core::{protocol::Command, Mode, State};
use leptos::prelude::*;

type Both = (&'static str, &'static str);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part { Wrist, Hand, Elbow, Leg, Ankle, Back }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Proof {
    /// Current through the skin beat sham or no current at this very point.
    Current,
    /// Only needles or finger pressure were tried here.
    Other,
    /// Trials disagree, or the difference is too small to matter.
    Weak,
}

pub struct Spot {
    pub code: &'static str,
    pub name: Both,
    pub part: Part,
    /// In the close-up.
    pub at: (i32, i32),
    /// On the figure; `true` is the view from behind.
    pub body: (bool, i32, i32),
    pub zone: Zone,
    pub place: Both,
    pub tradition: Both,
    pub proof: Proof,
    pub found: Both,
    pub source: &'static str,
    pub url: &'static str,
    pub how: Both,
    pub width_us: u16,
    pub hz: u16,
    pub minutes: u8,
    /// Where the settings come from.
    pub basis: Both,
}

const OURS: Both = ("Це наші обережні стартові налаштування, а не числа з дослідження.", "These are our cautious starting settings, not numbers from a trial.");

pub const SPOTS: [Spot; 10] = [
    Spot {
        code: "PC6", name: ("Нейгуань", "Neiguan"), part: Part::Wrist, at: (162, 200), body: (false, 38, 222), zone: Zone::Forearm,
        place: ("Внутрішній бік передпліччя, на три пальці вище складки зап'ястя, між двома сухожиллями.", "Inner forearm, three finger widths above the wrist crease, between the two tendons."),
        tradition: ("Нудота, заколисування, неспокій.", "Nausea, motion sickness, unease."),
        proof: Proof::Current,
        found: ("Огляд Cochrane, 59 досліджень, 7667 людей після операцій. Нудоти на 32 % менше, ніж з імітацією. Точку подразнювали по-різному, зокрема струмом. Якість доказів низька.", "Cochrane review, 59 trials, 7,667 people after surgery. 32% less nausea than with sham. Methods varied and included current. Evidence quality is low."),
        source: "Cochrane, 2015", url: "https://www.cochrane.org/CD003281",
        how: ("Один електрод на точку, другий поруч, ближче до ліктя. Пальці можуть злегка смикатися: тоді зменште струм.", "One electrode on the point, the other beside it towards the elbow. Fingers may twitch slightly: if so, lower the current."),
        width_us: 100, hz: 80, minutes: 15, basis: OURS,
    },
    Spot {
        code: "HT7", name: ("Шеньмень", "Shenmen"), part: Part::Wrist, at: (137, 152), body: (false, 50, 245), zone: Zone::Forearm,
        place: ("На складці зап'ястя з боку мізинця, у ямці біля сухожилля.", "On the wrist crease, little finger side, in the hollow beside the tendon."),
        tradition: ("Поганий сон, тривога.", "Poor sleep, anxiety."),
        proof: Proof::Other,
        found: ("50 людей із безсонням, 5 тижнів. Натискання пальцем покращило сон більше, ніж легкий дотик.", "50 people with insomnia, 5 weeks. Finger pressure improved sleep more than light touch."),
        source: "PubMed 20056221, 2010", url: "https://pubmed.ncbi.nlm.nih.gov/20056221/",
        how: ("Шкіра тонка, тож починайте з найменшого струму. Другий електрод вище на передпліччі з того самого боку.", "The skin is thin, so start with the smallest current. Place the second electrode higher on the forearm, same side."),
        width_us: 100, hz: 80, minutes: 10, basis: OURS,
    },
    Spot {
        code: "LI4", name: ("Хегу", "Hegu"), part: Part::Hand, at: (124, 176), body: (true, 29, 262), zone: Zone::Forearm,
        place: ("Тильний бік кисті, біля середини кістки, що веде до вказівного пальця, з боку великого.", "Back of the hand, beside the middle of the bone that leads to the index finger, on the thumb side."),
        tradition: ("Біль загалом, головний і зубний біль.", "Pain in general, headache and toothache."),
        proof: Proof::Current,
        found: ("Огляд 17 досліджень, 1375 людей після операцій. Струм через шкіру на LI4, PC6 і ST36 зменшував біль через добу після операції, але результати дуже різнились між дослідженнями.", "Review of 17 trials, 1,375 people after surgery. Current through the skin at LI4, PC6 and ST36 reduced pain at 24 hours, but results varied widely between trials."),
        source: "Pain Research and Management, 2022", url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC9023215",
        how: ("Другий електрод на тильному боці тієї самої кисті. Традиція забороняє цю точку під час вагітності; прилад вагітним теж не можна.", "Second electrode on the back of the same hand. Tradition forbids this point in pregnancy; the device is not for use in pregnancy either."),
        width_us: 100, hz: 100, minutes: 15, basis: OURS,
    },
    Spot {
        code: "LI11", name: ("Цюйчі", "Quchi"), part: Part::Elbow, at: (120, 184), body: (false, 34, 181), zone: Zone::Forearm,
        place: ("Зігніть лікоть. Точка між зовнішнім кінцем складки й кісточкою ліктя.", "Bend the elbow. The point lies between the outer end of the crease and the bony bump."),
        tradition: ("Біль у лікті й руці, свербіж шкіри.", "Elbow and arm pain, itchy skin."),
        proof: Proof::Other,
        found: ("96 людей із хронічним болем у лікті. Голки в LI10 і LI11 допомогли більше, ніж імітація лазером.", "96 people with chronic elbow pain. Needles at LI10 and LI11 helped more than sham laser."),
        source: "PubMed 32301166, 2020", url: "https://pubmed.ncbi.nlm.nih.gov/32301166/",
        how: ("Другий електрод на передпліччі, на три пальці нижче, з того самого зовнішнього боку.", "Second electrode on the forearm, three finger widths lower, on the same outer side."),
        width_us: 100, hz: 80, minutes: 15, basis: OURS,
    },
    Spot {
        code: "BL23", name: ("Шеньшу", "Shenshu"), part: Part::Back, at: (126, 140), body: (true, 107, 213), zone: Zone::LowerBack,
        place: ("Поперек, на рівні другого поперекового хребця, на два пальці вбік від хребта.", "Lower back, level with the second lumbar vertebra, two finger widths to the side of the spine."),
        tradition: ("Біль у попереку, втома. У традиції це точка нирок, але самі нирки вона не лікує.", "Lower back pain, fatigue. Tradition calls it the kidney point, but it does not treat the kidneys."),
        proof: Proof::Weak,
        found: ("Огляд Cochrane, 33 дослідження голок при хронічному болі в попереку. Порівняно з імітацією біль менший на 9 балів зі 100, а помітною вважають різницю від 15.", "Cochrane review, 33 trials of needles for chronic low back pain. Pain was 9 points out of 100 lower than with sham; 15 is the smallest difference that matters."),
        source: "Cochrane, 2020", url: "https://pubmed.ncbi.nlm.nih.gov/33306198/",
        how: ("Обидва електроди з одного боку, один над одним. На сам хребет не ставте. Потрібна допомога іншої людини.", "Both electrodes on one side, one above the other. Never on the spine itself. Ask someone to help."),
        width_us: 150, hz: 80, minutes: 20, basis: OURS,
    },
    Spot {
        code: "SP10", name: ("Сюехай", "Xuehai"), part: Part::Leg, at: (187, 22), body: (false, 106, 328), zone: Zone::Thigh,
        place: ("На три пальці вище внутрішнього верхнього краю колінної чашечки, на випуклості м'яза.", "Three finger widths above the inner upper edge of the kneecap, on the bulge of the muscle."),
        tradition: ("Біль у коліні, болісні місячні.", "Knee pain, period pain."),
        proof: Proof::Weak,
        found: ("32 людини з артрозом коліна. Значуще полегшення дало лише поєднання голок і струму. Групи з імітацією не було.", "32 people with knee arthritis. Only needles and current together gave significant relief. There was no sham group."),
        source: "Chinese Medicine, 2008", url: "https://link.springer.com/doi/10.1186/1749-8546-3-2",
        how: ("Другий електрод поруч, вище на стегні. М'яз може скорочуватись, це звичайно.", "Second electrode beside it, higher on the thigh. The muscle may contract, which is normal."),
        width_us: 200, hz: 80, minutes: 15, basis: OURS,
    },
    Spot {
        code: "GB34", name: ("Янлінцюань", "Yanglingquan"), part: Part::Leg, at: (128, 151), body: (false, 78, 373), zone: Zone::Calf,
        place: ("Зовнішній бік гомілки, у ямці трохи попереду й нижче круглої кісточки під коліном.", "Outer lower leg, in the hollow just in front of and below the round bone under the knee."),
        tradition: ("Напружені м'язи, біль у коліні й збоку ноги.", "Tight muscles, pain in the knee and side of the leg."),
        proof: Proof::Weak,
        found: ("Те саме мале дослідження коліна, що й для SP10: 32 людини, без групи з імітацією.", "The same small knee trial as for SP10: 32 people, no sham group."),
        source: "Chinese Medicine, 2008", url: "https://link.springer.com/doi/10.1186/1749-8546-3-2",
        how: ("Поруч проходить нерв, що піднімає стопу. Якщо стопа смикається, зменште струм або зсуньте електрод уперед.", "The nerve that lifts the foot runs close by. If the foot twitches, lower the current or move the electrode forward."),
        width_us: 100, hz: 80, minutes: 15, basis: OURS,
    },
    Spot {
        code: "ST36", name: ("Цзусаньлі", "Zusanli"), part: Part::Leg, at: (141, 186), body: (false, 93, 393), zone: Zone::Calf,
        place: ("На чотири пальці нижче зовнішньої ямки коліна й на палець назовні від гребеня гомілки.", "Four finger widths below the outer hollow of the knee, one finger outwards from the shin ridge."),
        tradition: ("Травлення, загальна слабкість.", "Digestion, general weakness."),
        proof: Proof::Current,
        found: ("132 жінки після кесаревого розтину. Зі струмом на ST36 і SP6 кишківник запрацював за 19,3 год, зі струмом поруч із точками за 26,4 год. На здорових людей це не переноситься.", "132 women after a caesarean. With current at ST36 and SP6 the bowel recovered in 19.3 h, against 26.4 h with current beside the points. This does not carry over to healthy people."),
        source: "PMC6257894", url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC6257894",
        how: ("Другий електрод на два пальці нижче по тому самому м'язу. У дослідженні струм був 7–11 мА.", "Second electrode two finger widths lower on the same muscle. The trial used 7–11 mA."),
        width_us: 200, hz: 10, minutes: 20,
        basis: ("Частота близька до дослідження (2 і 10 Гц поперемінно, 30 хв). Довжину фази там не вказано, тож вона наша.", "The rate is close to the trial's (2 and 10 Hz in turn, 30 min). It gave no phase width, so that is ours."),
    },
    Spot {
        code: "SP6", name: ("Саньїньцзяо", "Sanyinjiao"), part: Part::Ankle, at: (212, 100), body: (false, 105, 426), zone: Zone::Calf,
        place: ("На чотири пальці вище внутрішньої кісточки, одразу за краєм кістки.", "Four finger widths above the inner ankle bone, just behind the edge of the shin bone."),
        tradition: ("Болісні місячні, поганий сон.", "Period pain, poor sleep."),
        proof: Proof::Weak,
        found: ("Огляд Cochrane, 42 дослідження акупунктури й натискання при болісних місячних. Доказів замало, щоб сказати, чи це діє.", "Cochrane review, 42 trials of acupuncture and pressure for period pain. There is not enough evidence to say whether it works."),
        source: "Cochrane, 2016", url: "https://www.cochrane.org/CD007854/MENSTR_acupuncture-period-pain",
        how: ("Другий електрод вище на гомілці з того самого боку. Під час вагітності не можна.", "Second electrode higher on the same side of the leg. Not in pregnancy."),
        width_us: 100, hz: 80, minutes: 15, basis: OURS,
    },
    Spot {
        code: "KI3", name: ("Тайсі", "Taixi"), part: Part::Ankle, at: (223, 178), body: (false, 105, 453), zone: Zone::Foot,
        place: ("Ямка між внутрішньою кісточкою й ахілловим сухожиллям.", "The hollow between the inner ankle bone and the Achilles tendon."),
        tradition: ("Втома, біль у п'яті, сечовипускання.", "Fatigue, heel pain, urination."),
        proof: Proof::Current,
        found: ("137 жінок із гіперактивним міхуром. Струм уздовж нерва біля цього місця зменшив нагальні позиви. Дослідники цілилися в нерв, а не в точку.", "137 women with an overactive bladder. Current along the nerve near this spot reduced urgency. The researchers aimed at the nerve, not the point."),
        source: "Clinics (São Paulo), 2021", url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC8341038",
        how: ("Другий електрод вище, уздовж того самого боку гомілки. Поколювання може йти в стопу.", "Second electrode higher along the same side of the leg. Tingling may run into the foot."),
        width_us: 200, hz: 10, minutes: 20,
        basis: ("Довжина фази й частота з дослідження. Там сеанс тривав 30 хв, прилад дозволяє 20.", "Phase width and rate come from the trial. Its sessions took 30 min; the device allows 20."),
    },
];

impl Part {
    /// Outline, landmark lines, bony landmarks (x, y, radius).
    fn drawing(self) -> (&'static str, &'static str, &'static [(i32, i32, i32)]) {
        match self {
            Part::Wrist => ("M116 300L124 156Q98 122 98 74V0H216V62L250 22Q268 10 274 32L228 128Q208 146 200 158L208 300Z",
                "M126 152Q162 160 199 153M155 166V292M169 166V292M233 152H245M239 152V200M233 200H245", &[]),
            Part::Hand => ("M124 300L122 214L62 134Q48 112 64 102Q78 96 92 114L118 152V44Q118 30 132 30T146 44V120H149V30Q149 16 163 16T177 30V120H180V42Q180 28 193 28T206 42V124H209V66Q209 54 220 54T231 66V170Q230 200 206 230L204 300Z",
                "M134 132L145 222", &[]),
            Part::Elbow => ("M66 0H146V128Q150 158 182 164L320 176V238L120 252Q64 246 62 190Z", "M150 146L134 170", &[(103, 200, 11)]),
            Part::Leg => ("M106 0H218Q210 54 206 92Q212 130 210 178Q200 240 188 300H134Q112 236 108 180Q108 130 117 92Q112 50 106 0Z",
                "M164 134L162 300M66 118H78M72 118V186M66 186H78M236 22H248M242 22V66M236 66H248", &[(161, 90, 25), (143, 118, 5), (119, 132, 8)]),
            Part::Ankle => ("M166 0H250L240 160Q264 196 260 232Q256 252 232 252H42Q20 248 30 230Q60 206 110 192Q160 176 166 128Z",
                "M206 10L203 156M240 60V160M258 100H270M264 100V164M258 176H270M264 164V176", &[(196, 176, 14)]),
            Part::Back => ("M56 0Q70 90 80 134Q66 190 54 300H266Q254 190 240 134Q250 90 264 0Z",
                "M160 0V196M84 204Q122 184 160 204Q198 184 236 204M126 164V176M126 170H160M160 164V176", &[(160, 140, 6)]),
        }
    }

    /// Words beside the landmarks: x, y, anchor.
    fn words(self) -> &'static [(i32, i32, &'static str, Both)] {
        match self {
            Part::Wrist => &[(250, 181, "start", ("3 пальці", "3 fingers")), (112, 150, "end", ("складка", "crease"))],
            Part::Hand => &[(110, 60, "end", ("вказівний", "index")), (54, 96, "middle", ("великий", "thumb"))],
            Part::Elbow => &[(160, 140, "start", ("складка", "crease")), (103, 232, "middle", ("кісточка", "bony bump"))],
            Part::Leg => &[(62, 157, "end", ("4", "4")), (62, 175, "end", ("пальці", "fingers")), (252, 49, "start", ("3 пальці", "3 fingers")), (161, 95, "middle", ("чашечка", "kneecap")), (10, 292, "start", ("зовні", "outer side")), (310, 292, "end", ("всередині", "inner side"))],
            Part::Ankle => &[(272, 134, "start", ("4", "4")), (272, 152, "start", ("пальці", "fingers")), (150, 160, "end", ("кісточка", "ankle bone")), (60, 280, "start", ("внутрішній бік стопи", "inner side of the foot"))],
            Part::Back => &[(166, 172, "start", ("2 пальці", "2 fingers")), (160, 226, "middle", ("край таза", "top of the pelvis")), (166, 24, "start", ("хребет", "spine"))],
        }
    }
}

#[component]
fn Figure(app: App, back: bool, chosen: RwSignal<usize>) -> impl IntoView {
    view! {
        <figure>
            <svg class="body" viewBox="0 0 240 490" aria-hidden="true">
                <defs><pattern id=if back { "no-b" } else { "no-f" } width="8" height="8" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><rect width="8" height="8" class="flesh"/><rect width="3" height="8" class="no"/></pattern></defs>
                <g class=if back { "shut-b" } else { "shut-f" }>
                    <ellipse cx="120" cy="42" rx="27" ry="34"/>
                    <path d="M106 74h28v24h-28z"/>
                    <path d="M68 102h104l-6 88h-92z"/>
                    {(!back).then(|| view! { <path d="M76 196h88l6 48h-100z"/> })}
                </g>
                <path class="flesh" d="M27 246h20l-2 28h-18zM213 246h-20l2 28h18z"/>
                {SHAPES.into_iter().filter(|(z, _)| back || *z != Zone::LowerBack).map(|(_, d)| view! { <path class="flesh" d=d/> }).collect_view()}
                {SPOTS.iter().enumerate().filter(|(_, s)| s.body.0 == back).map(|(i, s)| {
                    let (_, x, y) = s.body;
                    view! {
                        <g class="spot" class:on=move || chosen.get() == i on:click=move |_| chosen.set(i)>
                            <circle class="twin" cx=240 - x cy=y r="4"/>
                            <circle class="tap" cx=x cy=y r="13"/>
                            <circle class="dot" cx=x cy=y r="8"/>
                        </g>
                    }
                }).collect_view()}
            </svg>
            <figcaption>{move || if back { app.t("Ззаду", "Back") } else { app.t("Спереду, долоні вперед", "Front, palms forward") }}</figcaption>
        </figure>
    }
}

#[component]
fn Close(app: App, chosen: RwSignal<usize>) -> impl IntoView {
    move || {
        let part = SPOTS[chosen.get()].part;
        let (outline, lines, bones) = part.drawing();
        view! {
            <svg class="close" viewBox="0 0 320 300" role="img" aria-label=move || { let s = &SPOTS[chosen.get()]; app.t(s.place.0, s.place.1) }>
                <path class="flesh" d=outline/>
                {bones.iter().map(|(x, y, r)| view! { <circle class="bone" cx=*x cy=*y r=*r/> }).collect_view()}
                <path class="line" d=lines/>
                {part.words().iter().map(|(x, y, anchor, w)| view! { <text x=*x y=*y text-anchor=*anchor>{app.t(w.0, w.1)}</text> }).collect_view()}
                {SPOTS.iter().enumerate().filter(|(_, s)| s.part == part).map(|(i, s)| {
                    let mirrored = part == Part::Back;
                    view! {
                        <g class="spot" class:on=move || chosen.get() == i on:click=move |_| chosen.set(i)>
                            {mirrored.then(|| view! { <circle class="dot" cx=320 - s.at.0 cy=s.at.1 r="8"/> })}
                            <circle class="tap" cx=s.at.0 cy=s.at.1 r="20"/>
                            <circle class="dot" cx=s.at.0 cy=s.at.1 r="8"/>
                        </g>
                    }
                }).collect_view()}
            </svg>
        }
    }
}

#[component]
pub fn Points(app: App) -> impl IntoView {
    let chosen = RwSignal::new(0usize);
    let sent = RwSignal::new(None::<usize>);
    let idle = Memo::new(move |_| app.is(State::Idle));
    let send = move |_| {
        let i = chosen.get();
        let s = &SPOTS[i];
        // The mode first: choosing one resets width and rate.
        for c in [Command::SetMode(Mode::S1), Command::SetWidth(s.width_us), Command::SetFreq(s.hz), Command::SetTime(s.minutes)] {
            app.send(c);
        }
        sent.set(Some(i));
    };
    let say = move |pick: fn(&Spot) -> Both| { let (uk, en) = pick(&SPOTS[chosen.get()]); app.t(uk, en) };
    view! {
        <section class="map">
            <div>
                <h1>{move || app.t("Карта точок", "Point map")}</h1>
                <p>{move || app.t(
                    "Торкніться точки на тілі або виберіть її код. Традиція й дослідження показані окремо, бо вони часто не збігаються.",
                    "Tap a point on the body or choose its code. Tradition and research are shown apart, because they often disagree.")}</p>
                <div class="pair"><Figure app back=false chosen/><Figure app back=true chosen/></div>
                <div class="pick">{SPOTS.iter().enumerate().map(|(i, s)| view! {
                    <button aria-pressed=move || (chosen.get() == i).to_string() on:click=move |_| chosen.set(i)>{s.code}</button>
                }).collect_view()}</div>
                <p class="small">{move || app.t(
                    "На заштрихованих ділянках прилад не застосовують. Точки на вусі, голові, шиї, грудях і животі сюди свідомо не внесено.",
                    "The device is not used on hatched areas. Points on the ear, head, neck, chest and abdomen are left out on purpose.")}</p>
            </div>
            <div class="card">
                <h2>{move || SPOTS[chosen.get()].code}" "{move || say(|s| s.name)}</h2>
                <Close app chosen/>
                <h3>{move || app.t("Де шукати", "Where to find it")}</h3>
                <p>{move || say(|s| s.place)}</p>
                <h3>{move || app.t("Що каже традиція", "What tradition says")}</h3>
                <p>{move || say(|s| s.tradition)}</p>
                <h3>{move || app.t("Що показали дослідження", "What research found")}</h3>
                <p><strong class=move || if SPOTS[chosen.get()].proof == Proof::Current { "yes" } else { "no" }>{move || match SPOTS[chosen.get()].proof {
                    Proof::Current => app.t("Є дані про струм. ", "There are data on current. "),
                    Proof::Other => app.t("Струм не перевіряли. ", "Current not tested. "),
                    Proof::Weak => app.t("Переконливих доказів немає. ", "No convincing evidence. "),
                }}</strong>{move || say(|s| s.found)}" "
                    <a href=move || SPOTS[chosen.get()].url target="_blank" rel="noopener">{move || SPOTS[chosen.get()].source}</a></p>
            </div>
            <div>
                <h2>{move || app.t("Як стимулювати", "How to stimulate")}</h2>
                <p>{move || say(|s| s.how)}</p>
                <p class="nums">{move || { let s = &SPOTS[chosen.get()]; format!("S1, {} {}, {} {}, {} {}", s.width_us, app.t("мкс", "µs"), s.hz, app.t("Гц", "Hz"), s.minutes, app.t("хв", "min")) }}</p>
                <p class="small">{move || say(|s| s.basis)}</p>
                <div class="row">
                    <button class="main" disabled=move || !idle.get() on:click=send>{move || app.t("Передати на прилад", "Send to the device")}</button>
                    <button on:click=move |_| { app.zone.set(SPOTS[chosen.get()].zone); app.show(View::Lab) }>{move || app.t("Перевірити в лабораторії", "Test in the lab")}</button>
                </div>
                {move || if sent.get() == Some(chosen.get()) && app.notice.get().is_none() {
                    view! { <p class="sent">{app.t("Передано. Перевірте на екрані приладу.", "Sent. Check the device screen.")}" "
                        <button on:click=move |_| app.show(View::Control)>{app.t("До керування", "Go to controls")}</button></p> }.into_any()
                } else if !idle.get() {
                    view! { <p class="sent">{app.t("Прилад зараз зайнятий.", "The device is busy.")}" "
                        <button on:click=move |_| app.send(Command::Stop)>{app.t("Зупинити сеанс", "Stop the session")}</button></p> }.into_any()
                } else {
                    ().into_any()
                }}
                <h3>{move || app.t("Для кожної точки", "For every point")}</h3>
                <ol class="steps">
                    <li>{move || app.t("Очистіть шкіру. Подразнену чи пошкоджену шкіру не чіпайте.", "Clean the skin. Leave irritated or broken skin alone.")}</li>
                    <li>{move || app.t("Поставте обидва електроди на одну руку, ногу або один бік попереку. Ніколи не ставте по одному на різні руки: струм піде через груди.", "Put both electrodes on one arm, one leg or one side of the lower back. Never one on each arm: the current would cross the chest.")}</li>
                    <li>{move || app.t("Піднімайте струм від нуля до виразного, але приємного поколювання. Болю бути не повинно.", "Raise the current from zero to a clear but comfortable tingle. It must not hurt.")}</li>
                    <li>{move || app.t("Після сеансу огляньте шкіру. Якщо почервоніння не минає, зробіть перерву.", "Check the skin afterwards. If redness does not fade, take a break.")}</li>
                </ol>
                <p class="small">{move || app.t(
                    "Точність місця важить менше, ніж здається. У великому огляді (39 досліджень, 20 827 людей) різниця між справжньою голкою та імітацією була малою. ",
                    "The exact spot matters less than it seems. In a large review (39 trials, 20,827 people) the gap between real and sham needling was small. ")}
                    <a href="https://pmc.ncbi.nlm.nih.gov/articles/PMC5927830" target="_blank" rel="noopener">"Journal of Pain, 2018"</a></p>
                <p class="small">{move || app.t(
                    "Це довідка, а не призначення. Прототип ще не перевірено на стенді, тому поки що лише резистори, не шкіра.",
                    "This is reference, not a prescription. The prototype has not been bench-tested, so for now use resistors only, not skin.")}</p>
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_point_can_be_sent_and_has_a_source() {
        for s in &SPOTS {
            for c in [Command::SetWidth(s.width_us), Command::SetFreq(s.hz), Command::SetTime(s.minutes)] {
                assert_eq!(Command::parse(&c.encode()), Ok(c), "{}", s.code);
            }
            assert!(s.url.starts_with("https://"), "{}", s.code);
        }
    }
}
