//! "What troubles you?": which places of the map were tried for a complaint,
//! what came of it, and what to check before any current.
//!
//! A place is offered only where the map allows current. An answer of "it did
//! not help" is shown as plainly as one of "it did".
use crate::{
    atlas::index,
    care::{Hand, BACK_HAND, KNEE_HAND},
    viewer::{Pick, Scene},
    App, Both, Fold,
};
use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Answer {
    /// Current through the skin beat sham, though the trials are weak.
    Some,
    /// Current has not been tried, or not for this and not here.
    Unclear,
    /// Current did no better than sham or usual care.
    No,
}

/// One placement of the pair of electrodes, in the order to try them.
pub struct Stop {
    pub codes: &'static [&'static str],
    pub how: Both,
    pub why: Both,
}

pub struct Need {
    pub name: Both,
    pub answer: Answer,
    pub found: Both,
    pub sources: &'static [(&'static str, &'static str)],
    /// Codes of the points, the first to try in front.
    pub places: &'static [&'static str],
    pub stops: &'static [Stop],
    pub put: Both,
    /// Asked on top of `ALWAYS`. Everything must be ticked before sending.
    pub checks: &'static [Both],
    pub doctor: Both,
    pub width_us: u16,
    pub hz: u16,
    pub minutes: u8,
    pub basis: Both,
    /// Finger pressure, where it has trials of its own.
    pub hand: Option<&'static Hand>,
}

/// The places in plain words: a code says nothing to a newcomer.
const PLAIN: [(&str, Both); 16] = [
    ("GB34", ("Під коліном ззовні", "Below the knee, outside")),
    ("ST36", ("Гомілка спереду", "Front of the shin")),
    ("SP6", ("Над кісточкою зсередини", "Above the ankle, inside")),
    ("KI3", ("За кісточкою зсередини", "Behind the ankle, inside")),
    ("GB30", ("Сідниця", "Buttock")),
    ("BL57", ("Литка", "Calf")),
    ("BL23", ("Поперек вище", "Lower back, upper")),
    ("BL25", ("Поперек нижче", "Lower back, lower")),
    ("ST34", ("Над коліном ззовні", "Above the knee, outside")),
    ("SP10", ("Над коліном зсередини", "Above the knee, inside")),
    ("SP9", ("Під коліном зсередини", "Below the knee, inside")),
    ("LI11", ("Згин ліктя ззовні", "Elbow crease, outside")),
    ("LI10", ("Нижче ліктя ззовні", "Below the elbow, outside")),
    ("BL60", ("За кісточкою ззовні", "Behind the ankle, outside")),
    ("PC6", ("Над зап'ястям, з боку долоні", "Above the wrist, palm side")),
    ("HT7", ("Зап'ястя з боку мізинця", "Wrist, little finger side")),
];

fn plain(code: &str) -> Both {
    PLAIN.iter().find(|p| p.0 == code).map_or(("", ""), |p| p.1)
}

/// For every complaint.
const ALWAYS: [Both; 2] = [
    ("Легкий дотик у місцях електродів відчуваю так само, як на здоровій шкірі.", "I feel a light touch where the electrodes go as well as on healthy skin."),
    ("Немає кардіостимулятора чи іншого імпланта, вагітності, епілепсії, тромбу чи підозри на нього, пухлини або рани в цьому місці.", "No pacemaker or other implant, pregnancy, epilepsy, known or suspected clot, and no tumour or wound at this place."),
];

const OURS: Both = ("Це наші обережні стартові налаштування.", "These are our cautious starting settings.");

pub static NEEDS: [Need; 10] = [
    Need {
        name: ("Поліневропатія ніг", "Neuropathy in the legs"),
        answer: Answer::Some,
        found: (
            "Може зменшити біль і печіння на кілька тижнів. Огляд із Бразилії: у 5 дослідженнях діабетичної поліневропатії (132 людини) біль зменшився трохи більше, ніж з імітацією, а через 12 тижнів різниці вже не було. Огляд Cochrane не береться впевнено сказати, чи це діє. Оніміння й самі нерви струм, за цими даними, не відновлює. Після хіміотерапії (142 людини) надійної різниці з імітацією не знайшли.",
            "It may ease pain and burning for some weeks. A review from Brazil: in 5 trials of diabetic neuropathy (132 people) pain fell a little more than with sham, but at 12 weeks there was no difference. The Cochrane review cannot say with confidence whether it works. These data do not show that current restores feeling or the nerves. After chemotherapy (142 people) no reliable difference from sham was found."),
        sources: &[
            ("SciELO, 2013", "https://scielo.br/j/rbfis/a/xd9dmWWJy479NzHpdmTtXbJ/?lang=en"),
            ("Cochrane, 2017", "https://pubmed.ncbi.nlm.nih.gov/28905362/"),
            ("University of Iowa", "https://iro.uiowa.edu/esploro/outputs/journalArticle/Wireless-transcutaneous-electric-nerve-stimulation-TENS/9984516956702771"),
        ],
        places: &["GB34", "ST36", "SP6", "KI3"],
        stops: &[
            Stop {
                codes: &["GB34", "ST36"],
                how: ("Один електрод на GB34, другий на ST36, на одній нозі.", "One electrode on GB34, the other on ST36, on the same leg."),
                why: ("Збоку під коліном неглибоко лежить малогомілковий нерв. Він несе відчуття від зовнішнього боку гомілки й верху стопи.", "The peroneal nerve lies shallow at the side below the knee. It carries feeling from the outer shin and the top of the foot."),
            },
            Stop {
                codes: &["SP6", "KI3"],
                how: ("На тій самій нозі: один електрод на SP6, другий на KI3.", "On the same leg: one electrode on SP6, the other on KI3."),
                why: ("За внутрішньою кісточкою проходить великогомілковий нерв. Він несе відчуття від підошви й п'яти, де печіння буває найсильнішим.", "The tibial nerve runs behind the inner ankle bone. It carries feeling from the sole and heel, where burning is often worst."),
            },
        ],
        put: (
            "Кожну ногу окремо: спершу місце 1, потім місце 2, далі інша нога. Разом чотири сеанси по 10 хвилин. На саму стопу електроди не ставте, навіть якщо болить там: онімілу шкіру легко обпекти, а нерв доступний і вище.",
            "One leg at a time: place 1, then place 2, then the other leg. Four sessions of 10 minutes in all. Do not put electrodes on the foot itself, even if that is where it hurts: numb skin burns easily, and the nerve can be reached higher up."),
        checks: &[
            ("Перевірка пальців: із заплющеними очима відчуваю легкий дотик щонайменше до 5 із 6 пальців ніг (великий, середній і малий на кожній нозі).", "Toe test: with eyes closed I feel a light touch on at least 5 of 6 toes (big, middle and little on each foot)."),
            ("На стопах і гомілках немає виразок, тріщин, почервоніння чи набряку.", "No ulcers, cracks, redness or swelling on the feet and lower legs."),
        ],
        doctor: (
            "Спершу до лікаря, щоб знайти причину: діабет, нестача вітаміну B12, алкоголь, ліки. Якщо пальці не відчувають дотику, струм може обпекти непомітно, і потрібен огляд стопи. Терміново до лікаря, якщо слабкість у ногах швидко наростає, з'явилася рана на стопі або порушилося сечовипускання.",
            "See a doctor first to find the cause: diabetes, lack of vitamin B12, alcohol, medicines. If the toes do not feel touch, current can burn unnoticed and the foot needs an examination. Urgently, if weakness in the legs grows fast, a wound appears on the foot or passing urine becomes difficult."),
        width_us: 100, hz: 100, minutes: 10,
        basis: (
            "100 Гц, 100 мкс, 5–20 мА до безболісного поколювання: так робили в російському дослідженні 75 людей із діабетом, по 5 хв на нерв. Групи з імітацією там не було.",
            "100 Hz, 100 µs, 5–20 mA up to a painless tingle: as in a Russian trial of 75 people with diabetes, 5 min per nerve. It had no sham group."),
        hand: None,
    },
    Need {
        name: ("Ішіас", "Sciatica"),
        answer: Answer::Some,
        found: (
            "64 людини з грижею диска, 3 тижні. Біль зменшився на 23 % зі струмом через шкіру і на 8 % з імітацією. Це одне невелике дослідження.",
            "64 people with a slipped disc, 3 weeks. Pain fell by 23% with current through the skin and by 8% with sham. This is one small trial."),
        sources: &[("PubMed 10534590, 1999", "https://pubmed.ncbi.nlm.nih.gov/10534590/")],
        places: &["GB30", "BL57"],
        stops: &[
            Stop {
                codes: &["GB30"],
                how: ("Обидва електроди на сідниці хворого боку, на відстані 5–10 см.", "Both electrodes on the buttock of the painful side, 5–10 cm apart."),
                why: ("Тут глибоко під м'язом із таза виходить сідничний нерв, уздовж якого й болить.", "The sciatic nerve, along which it hurts, leaves the pelvis here, deep under the muscle."),
            },
            Stop {
                codes: &["BL57"],
                how: ("Якщо болить нижче коліна: обидва електроди на литці тієї самої ноги.", "If it hurts below the knee: both electrodes on the calf of the same leg."),
                why: ("Литкою проходить великогомілковий нерв, продовження сідничного.", "The tibial nerve, a continuation of the sciatic, runs through the calf."),
            },
        ],
        put: ("Обидва електроди на хворій нозі: або на сідниці, або на литці. Місця вздовж нерва вибрали ми, у короткому описі дослідження їх не вказано.", "Both electrodes on the painful side: either on the buttock or on the calf. We chose places along the nerve; the trial's summary does not name its own."),
        checks: &[],
        doctor: ("Терміново до лікаря, якщо німіє промежина, слабне стопа або не втримується сеча.", "Urgently to a doctor if the crotch goes numb, the foot weakens or urine leaks."),
        width_us: 200, hz: 10, minutes: 20,
        basis: ("У дослідженні було 4 Гц і 30 хв. Найближче, що дозволяє прилад у цьому режимі: 10 Гц і 20 хв.", "The trial used 4 Hz for 30 min. The closest the device allows in this mode is 10 Hz for 20 min."),
        hand: None,
    },
    Need {
        name: ("Поперек", "Lower back"),
        answer: Answer::No,
        found: ("Американська академія неврології: при хронічному болі в попереку струм через шкіру не ефективний. У двох найкращих дослідженнях (245 людей) він не випередив імітацію.", "American Academy of Neurology: current through the skin is ineffective for chronic low back pain. In the two best trials (245 people) it did not beat sham."),
        sources: &[("AAN / AFP, 2010", "https://www.aafp.org/pubs/afp/issues/2010/1015/p991.html")],
        places: &["BL23", "BL25"],
        stops: &[
            Stop {
                codes: &["BL23", "BL25"],
                how: ("Один електрод на BL23, другий на BL25, з одного боку від хребта. Потім так само з іншого боку.", "One electrode on BL23, the other on BL25, on one side of the spine. Then the same on the other side."),
                why: ("Під електродами м'язи вздовж хребта й шкірні гілки поперекових нервів. Струм може на час приглушити біль, але не усуває його причину.", "Under the electrodes are the muscles along the spine and skin branches of the lumbar nerves. Current may dull the pain for a while but does not remove its cause."),
            },
        ],
        put: ("Обидва електроди з одного боку від хребта, один над одним.", "Both electrodes on one side of the spine, one above the other."),
        checks: &[],
        doctor: ("Рух і вправи мають кращі докази. До лікаря, якщо біль після травми, з гарячкою, вночі не минає або йде в ногу зі слабкістю.", "Movement and exercise have better evidence. See a doctor if the pain follows an injury, comes with fever, does not ease at night or runs into a weak leg."),
        width_us: 150, hz: 80, minutes: 20, basis: OURS,
        hand: Some(&BACK_HAND),
    },
    Need {
        name: ("Коліно, артроз", "Knee arthritis"),
        answer: Answer::No,
        found: ("Британський інститут NICE не радить електротерапію при артрозі: результати суперечливі й здебільшого показали малу користь.", "The British institute NICE does not recommend electrotherapy for arthritis: results were inconsistent and mostly showed little benefit."),
        sources: &[("NICE NG226", "https://nice.org.uk/guidance/ng226/chapter/Rationale-and-impact")],
        places: &["ST34", "SP10", "SP9"],
        stops: &[
            Stop {
                codes: &["ST34", "SP10"],
                how: ("Один електрод на ST34, другий на SP10, над чашечкою.", "One electrode on ST34, the other on SP10, above the kneecap."),
                why: ("Шкіру й суглоб спереду обслуговують гілки стегнового нерва.", "Branches of the femoral nerve serve the skin and the joint at the front."),
            },
            Stop {
                codes: &["SP9"],
                how: ("Якщо болить усередині коліна: обидва електроди на внутрішньому боці гомілки, під коліном.", "If the inner side hurts: both electrodes on the inner side of the lower leg, below the knee."),
                why: ("Тут проходить підшкірний нерв ноги, що несе відчуття від внутрішнього боку коліна.", "The saphenous nerve, which carries feeling from the inner side of the knee, runs here."),
            },
        ],
        put: ("Обидва електроди на одному стегні або на одній гомілці, не на самій чашечці.", "Both electrodes on one thigh or on one lower leg, not on the kneecap itself."),
        checks: &[],
        doctor: ("До лікаря, якщо коліно гаряче, раптово набрякло або не згинається.", "See a doctor if the knee is hot, suddenly swollen or will not bend."),
        width_us: 200, hz: 80, minutes: 15, basis: OURS,
        hand: Some(&KNEE_HAND),
    },
    Need {
        name: ("Тенісний лікоть", "Tennis elbow"),
        answer: Answer::No,
        found: ("241 людина в Британії. Струм через шкіру вдома не додав користі до звичайного лікування ні за 6 тижнів, ні за рік. Обом групам стало значно краще.", "241 people in Britain. Current through the skin at home added nothing to usual care, at 6 weeks or at a year. Both groups got much better."),
        sources: &[("BMJ, 2013", "https://pmc.ncbi.nlm.nih.gov/articles/PMC3759476")],
        places: &["LI11", "LI10"],
        stops: &[
            Stop {
                codes: &["LI11", "LI10"],
                how: ("Один електрод на LI11, другий на LI10.", "One electrode on LI11, the other on LI10."),
                why: ("Під електродами м'язи, що розгинають кисть. Їхній сухожилок і болить. Поруч гілки променевого нерва.", "Under the electrodes are the muscles that lift the wrist; it is their tendon that hurts. Branches of the radial nerve are close by."),
            },
        ],
        put: ("Обидва електроди на зовнішньому боці ліктя й передпліччя однієї руки.", "Both electrodes on the outer side of one elbow and forearm."),
        checks: &[],
        doctor: ("До лікаря, якщо лікоть набряк після травми або німіють пальці.", "See a doctor if the elbow swelled after an injury or the fingers go numb."),
        width_us: 200, hz: 110, minutes: 20,
        basis: ("Частота й довжина фази з дослідження. Там сеанс тривав 45 хв, прилад дозволяє 20.", "Rate and phase width come from the trial. Its sessions took 45 min; the device allows 20."),
        hand: None,
    },
    Need {
        name: ("Біль у п'яті", "Heel pain"),
        answer: Answer::No,
        found: ("26 людей із запаленням підошовної фасції. Розтяжка й устілки допомогли однаково, зі струмом і без нього.", "26 people with plantar fasciitis. Stretching and insoles helped equally, with current and without."),
        sources: &[("PubMed 19917733, 2009", "https://pubmed.ncbi.nlm.nih.gov/19917733/")],
        places: &["KI3", "BL60"],
        stops: &[
            Stop {
                codes: &["KI3"],
                how: ("Обидва електроди на внутрішньому боці гомілки, вище кісточки.", "Both electrodes on the inner side of the lower leg, above the ankle bone."),
                why: ("Великогомілковий нерв дає гілку до внутрішнього боку п'яти.", "The tibial nerve sends a branch to the inner side of the heel."),
            },
            Stop {
                codes: &["BL60"],
                how: ("Якщо болить зовнішній бік п'яти: обидва електроди ззовні, вище кісточки.", "If the outer side of the heel hurts: both electrodes on the outside, above the ankle bone."),
                why: ("Ззовні проходить литковий нерв, що несе відчуття від зовнішнього краю стопи.", "The sural nerve, which carries feeling from the outer edge of the foot, runs on the outside."),
            },
        ],
        put: ("Обидва електроди з одного боку гомілки, вище кісточки.", "Both electrodes on one side of the lower leg, above the ankle bone."),
        checks: &[],
        doctor: ("Почніть із розтяжки литки й підошви. До лікаря, якщо п'ята німіє або болить у спокої.", "Start with stretching the calf and sole. See a doctor if the heel goes numb or hurts at rest."),
        width_us: 100, hz: 80, minutes: 15, basis: OURS,
        hand: None,
    },
    Need {
        name: ("Часті позиви до сечі", "Overactive bladder"),
        answer: Answer::Some,
        found: ("137 жінок: струм уздовж нерва біля внутрішньої кісточки зменшив нагальні позиви. Найкращі порівняння з імітацією зроблено з голкою, а не з електродами на шкірі.", "137 women: current along the nerve near the inner ankle reduced urgency. The best comparisons with sham used a needle, not electrodes on the skin."),
        sources: &[
            ("Clinics, 2021", "https://pmc.ncbi.nlm.nih.gov/articles/PMC8341038"),
            ("Urogynecology Journal", "https://link.springer.com/article/10.1007/s00192-019-04186-3"),
        ],
        places: &["KI3", "SP6"],
        stops: &[
            Stop {
                codes: &["KI3", "SP6"],
                how: ("Один електрод на KI3, другий на SP6, на одній нозі.", "One electrode on KI3, the other on SP6, on one leg."),
                why: ("Великогомілковий нерв починається від тих самих крижових корінців, що й нерви міхура. Вважають, що сигнал звідси гальмує зайві позиви.", "The tibial nerve starts from the same sacral roots as the nerves of the bladder. The signal from here is thought to calm needless urges."),
            },
        ],
        put: ("Один електрод одразу за внутрішньою кісточкою й трохи вище, другий на 10 см вище на тій самій нозі.", "One electrode just behind and above the inner ankle bone, the other 10 cm higher on the same leg."),
        checks: &[],
        doctor: ("Спершу до лікаря: часті позиви бувають від інфекції або діабету. Терміново, якщо є кров у сечі або сеча не виходить.", "See a doctor first: an infection or diabetes can cause this. Urgently, if there is blood in the urine or it will not pass."),
        width_us: 200, hz: 10, minutes: 20,
        basis: ("10 Гц і 200 мкс із досліджень. Там сеанс тривав 30 хв, прилад дозволяє 20.", "10 Hz and 200 µs come from the trials. Their sessions took 30 min; the device allows 20."),
        hand: None,
    },
    Need {
        name: ("Нудота", "Nausea"),
        answer: Answer::Some,
        found: ("26 досліджень, 2064 людини після операцій: струм на точках, з голками або через шкіру, приблизно вдвічі зменшив частоту нудоти. Для заколисування чи нудоти з іншої причини це не доводить користі.", "26 trials, 2,064 people after surgery: current at points, through needles or through the skin, roughly halved nausea. This does not prove a benefit for motion sickness or nausea from other causes."),
        sources: &[("PMC10231798, 2023", "https://pmc.ncbi.nlm.nih.gov/articles/PMC10231798")],
        places: &["PC6"],
        stops: &[
            Stop {
                codes: &["PC6"],
                how: ("Один електрод на PC6, другий на 5 см ближче до ліктя.", "One electrode on PC6, the other 5 cm nearer to the elbow."),
                why: ("Під точкою лежить серединний нерв. Чому це зменшує нудоту, достеменно не відомо.", "The median nerve lies under the point. Why this reduces nausea is not known for certain."),
            },
        ],
        put: ("Обидва електроди на внутрішньому боці одного передпліччя.", "Both electrodes on the inner side of one forearm."),
        checks: &[],
        doctor: ("Терміново до лікаря, якщо нудота з болем у грудях, сильним болем голови чи живота або блюванням із кров'ю.", "Urgently to a doctor if nausea comes with chest pain, a severe headache or belly pain, or vomiting blood."),
        width_us: 100, hz: 80, minutes: 15, basis: OURS,
        hand: None,
    },
    Need {
        name: ("Болісні місячні", "Period pain"),
        answer: Answer::Unclear,
        found: ("Огляд Cochrane, 20 досліджень, 585 жінок: струм через шкіру може зменшити біль, певність низька. Але електроди там ставили туди, де болить, а живіт для цього приладу закрито. Для точки SP6 на нозі доказів замало.", "Cochrane review, 20 trials, 585 women: current through the skin may reduce pain, with low certainty. But the electrodes went where it hurts, and the abdomen is closed for this device. For the leg point SP6 there is too little evidence."),
        sources: &[
            ("Cochrane, 2024", "https://www.cochrane.org/evidence/CD013331_tens-electrical-nerve-stimulation-through-skin-effective-treatment-period-pain-and-does-it-cause"),
            ("Cochrane, 2016", "https://www.cochrane.org/CD007854/MENSTR_acupuncture-period-pain"),
        ],
        places: &["SP6"],
        stops: &[
            Stop {
                codes: &["SP6"],
                how: ("Обидва електроди на внутрішньому боці гомілки, на SP6 і вище.", "Both electrodes on the inner side of the lower leg, on SP6 and above."),
                why: ("Нерв тут має спільні крижові корінці з маткою. Чи досить цього, щоб зменшити біль, не доведено.", "The nerve here shares sacral roots with the womb. Whether that is enough to ease pain is unproven."),
            },
        ],
        put: ("Обидва електроди на внутрішньому боці однієї гомілки.", "Both electrodes on the inner side of one lower leg."),
        checks: &[],
        doctor: ("До лікаря, якщо біль новий, сильнішає з місяцями або є кровотеча між місячними. Якщо можлива вагітність, прилад не вмикайте.", "See a doctor if the pain is new, worsens over months or there is bleeding between periods. If pregnancy is possible, do not use the device."),
        width_us: 100, hz: 100, minutes: 15, basis: OURS,
        hand: None,
    },
    Need {
        name: ("Поганий сон", "Poor sleep"),
        answer: Answer::Unclear,
        found: ("50 людей із безсонням: натискання пальцем на HT7 покращило сон більше, ніж легкий дотик. Струм у цій точці для сну не перевіряли, тож натискання має більше підстав.", "50 people with insomnia: finger pressure at HT7 improved sleep more than light touch. Current at this point was not tested for sleep, so pressure has the better case."),
        sources: &[("PubMed 20056221, 2010", "https://pubmed.ncbi.nlm.nih.gov/20056221/")],
        places: &["HT7"],
        stops: &[
            Stop {
                codes: &["HT7"],
                how: ("Спершу натискайте пальцем. Якщо струмом, то обидва електроди на передпліччі з боку мізинця.", "Try finger pressure first. If current, both electrodes on the forearm, little finger side."),
                why: ("Місце взято з традиції. Поруч ліктьовий нерв, але як він міг би вплинути на сон, не відомо.", "The place comes from tradition. The ulnar nerve is close by, but how it could affect sleep is not known."),
            },
        ],
        put: ("Спробуйте спершу натискати пальцем. Якщо струмом, то обидва електроди на одному передпліччі.", "Try finger pressure first. If current, both electrodes on one forearm."),
        checks: &[],
        doctor: ("До лікаря, якщо не спите понад місяць, хропете із зупинками дихання або маєте пригнічений настрій.", "See a doctor if you have slept badly for over a month, snore with pauses in breathing or feel low."),
        width_us: 100, hz: 80, minutes: 10, basis: OURS,
        hand: None,
    },
];

impl Need {
    pub fn suits(&self, code: &str) -> bool { self.places.contains(&code) }

    pub fn asks(&self) -> impl Iterator<Item = Both> { self.checks.iter().chain(&ALWAYS).copied() }

    pub fn picks(&self) -> Vec<Pick> { self.places.iter().filter_map(|c| index(c)).map(Pick::Point).collect() }
}

/// The chosen complaint and the answers given for it.
#[derive(Clone, Copy)]
pub struct Aim {
    pub need: RwSignal<Option<&'static Need>>,
    ticked: RwSignal<Vec<bool>>,
}

impl Aim {
    pub fn new() -> Aim { Aim { need: RwSignal::new(None), ticked: RwSignal::new(vec![]) } }

    pub fn clear(self) {
        if self.need.with_untracked(Option::is_some) {
            self.need.set(None);
        }
    }

    pub fn choose(self, n: &'static Need) {
        // Old answers belong to the old complaint.
        self.ticked.set(vec![false; n.asks().count()]);
        self.need.set(Some(n));
    }

    /// Nothing is left to check before sending settings for this complaint.
    pub fn ready(self) -> bool { self.ticked.with(|t| t.iter().all(|t| *t)) }
}

/// The first screen: what troubles you?
#[component]
pub fn Needs(app: App, choose: Callback<&'static Need>, all: Callback<()>) -> impl IntoView {
    view! {
        <section class="page needs">
            <h1>{move || app.t("Що турбує?", "What troubles you?")}</h1>
            <p>{move || app.t("Виберіть, і застосунок покаже, куди ставити електроди. Це довідка, а не лікування.", "Choose, and the app shows where to put the electrodes. This is reference, not treatment.")}</p>
            <div class="list">{NEEDS.iter().map(|n| view! {
                <button on:click=move |_| choose.run(n)>{move || app.say(n.name)}</button>
            }).collect_view()}</div>
            <button class="wide" on:click=move |_| all.run(())>{move || app.t("Показати всі точки на тілі", "Show all points on the body")}</button>
            <p class="small">{move || app.t(
                "Для голови, шиї, серця й живота підказок немає. На карті всіх точок видно, чому струм там закрито й що можна натомість.",
                "There is no advice for the head, neck, heart or belly. The map of all points shows why current is closed there and what you can do instead.")}</p>
        </section>
    }
}

/// Did it help, in one line; the studies are one tap away.
#[component]
pub fn Verdict(app: App, n: &'static Need) -> impl IntoView {
    view! {
        <p class="verdict"><strong class=if n.answer == Answer::Some { "yes" } else { "no" }>{move || match n.answer {
            Answer::Some => app.t("Може допомогти, але докази слабкі.", "It may help, but the evidence is weak."),
            Answer::Unclear => app.t("Невідомо, чи допоможе струм.", "Unknown whether current helps."),
            Answer::No => app.t("У дослідженнях струм не допоміг краще за звичайне лікування чи імітацію.", "In trials current did no better than usual care or sham."),
        }}</strong></p>
        <Fold app title=("Що показали дослідження", "What research found")>
            <p>{move || app.say(n.found)}</p>
            <p>{n.sources.iter().map(|(name, url)| view! { <a href=*url target="_blank" rel="noopener">{*name}</a>" " }).collect_view()}</p>
        </Fold>
    }
}

const WHY: &str = "https://pmc.ncbi.nlm.nih.gov/articles/PMC4186747";
const NERVES: &str = "https://www.ncbi.nlm.nih.gov/books/NBK537292/";

/// What to do and why, one placement after another.
#[component]
pub fn Places(app: App, scene: Scene, n: &'static Need) -> impl IntoView {
    let many = n.stops.len() > 1;
    view! {
        <h2><i class="step">"1"</i>{move || app.t("Що робити і чому", "What to do and why")}</h2>
        <ol class="stops">{n.stops.iter().enumerate().map(|(i, stop)| view! {
            <li>
                {many.then(|| view! { <h3>{move || app.t("Місце ", "Place ")}{i + 1}</h3> })}
                <div class="aims">{stop.codes.iter().filter_map(|code| index(code).map(|i| (code, Pick::Point(i)))).map(|(code, p)| view! {
                    <button aria-pressed=move || (scene.pick.get() == p).to_string() on:click=move |_| scene.focus(p)>{move || app.say(plain(code))}" "<b>{*code}</b></button>
                }).collect_view()}</div>
                <p><strong>{move || app.t("Як. ", "How. ")}</strong>{move || app.say(stop.how)}</p>
                <p><strong>{move || app.t("Чому тут. ", "Why here. ")}</strong>{move || app.say(stop.why)}</p>
            </li>
        }).collect_view()}</ol>
        <Fold app title=("Як струм може зменшувати біль", "How current may ease pain")>
            <p>{move || app.t(
                "Легке поколювання збуджує чутливі нерви. У відповідь спинний і головний мозок слабше пропускають сигнал болю. Це приглушує біль на час, але не лікує нерв чи суглоб. Щоб це спрацювало, поколювання має бути виразним, але не болісним.",
                "A light tingle excites the sensory nerves. In response the spinal cord and brain let less of the pain signal through. This dulls pain for a while but does not heal a nerve or a joint. For it to work the tingle must be clear but not painful.")}</p>
            <p><a href=WHY target="_blank" rel="noopener">{move || app.t("Огляд механізмів", "Review of mechanisms")}</a>", "<a href=NERVES target="_blank" rel="noopener">{move || app.t("нерви стопи", "nerves of the foot")}</a></p>
        </Fold>
    }
}

#[component]
pub fn Checks(app: App, aim: Aim, n: &'static Need) -> impl IntoView {
    view! {
        <div class="checks">
            <h2><i class="step">"3"</i>{move || app.t("Позначте все, що правда", "Tick all that is true")}</h2>
            {n.asks().enumerate().map(|(i, ask)| view! {
                <label><input type="checkbox" prop:checked=move || aim.ticked.with(|t| t.get(i).copied().unwrap_or(false))
                    on:change=move |e| { let on = event_target_checked(&e); aim.ticked.update(|t| if let Some(t) = t.get_mut(i) { *t = on }) }/>
                    <span>{move || app.say(ask)}</span></label>
            }).collect_view()}
            <p>{move || app.t("Якщо хоч щось неправда або ви не певні, струм не вмикайте.", "If anything is untrue or you are not sure, do not use current.")}</p>
            <p class="stopped">{move || app.say(n.doctor)}</p>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atlas::{points, Rule};
    use bioreso_core::{protocol::Command, Mode};

    #[test]
    fn places_are_allowed_settings_can_be_sent_and_answers_have_sources() {
        for n in &NEEDS {
            let told: Vec<&str> = n.stops.iter().flat_map(|s| s.codes).copied().collect();
            assert_eq!(told, n.places, "{}", n.name.1);
            assert!(!n.places.is_empty() && !n.sources.is_empty(), "{}", n.name.1);
            for code in n.places {
                assert!(!plain(code).0.is_empty(), "{code}");
                assert!(matches!(points()[index(code).unwrap()].rule, Rule::Allowed(_)), "{code}");
            }
            for c in [Command::SetMode(Mode::S1), Command::SetWidth(n.width_us), Command::SetFreq(n.hz), Command::SetTime(n.minutes)] {
                assert_eq!(Command::parse(&c.encode()), Ok(c), "{}", n.name.1);
            }
            assert!(n.sources.iter().all(|s| s.1.starts_with("https://")));
        }
    }

    #[test]
    fn numb_feet_are_asked_about_and_never_get_electrodes() {
        let n = &NEEDS[0];
        assert!(n.checks[0].1.contains("toes"));
        for code in n.places {
            assert!(!["LR3", "ST41", "BL62", "KI1", "KI2", "SP3", "SP4"].contains(code));
        }
    }
}
