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
pub enum Part { Wrist, WristBack, Hand, Elbow, Leg, Calf, Ankle, AnkleOut, Foot, Back }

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
    /// A second way to find it, to compare with the first.
    pub check: Both,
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

pub const SPOTS: [Spot; 18] = [
    Spot {
        code: "PC6", name: ("Нейгуань", "Neiguan"), part: Part::Wrist, at: (162, 200), body: (false, 38, 222), zone: Zone::Forearm,
        place: ("Внутрішній бік передпліччя, на три пальці вище складки зап'ястя, між двома сухожиллями.", "Inner forearm, three finger widths above the wrist crease, between the two tendons."),
        check: ("Одна шоста відстані від складки зап'ястя до складки ліктя (2 цуні з 12). Зігніть кисть, і сухожилля стануть помітні.", "One sixth of the way from the wrist crease to the elbow crease (2 cun of 12). Bend the wrist and the tendons stand out."),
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
        check: ("Поруч горохоподібна кістка: тверда кулька біля основи долоні. Точка з боку великого пальця від сухожилля, що йде до неї.", "Beside it is the pisiform bone, a hard bead at the base of the palm. The point is on the thumb side of the tendon that runs to it."),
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
        check: ("Проведіть пальцем уздовж кістки вказівного пальця від суглоба до зап'ястя: точка на половині шляху.", "Run a finger along the index finger's hand bone from knuckle to wrist: the point is halfway."),
        tradition: ("Біль загалом, головний і зубний біль.", "Pain in general, headache and toothache."),
        proof: Proof::Current,
        found: ("Огляд 17 досліджень, 1375 людей після операцій. Струм через шкіру на LI4, PC6 і ST36 зменшував біль через добу після операції, але результати дуже різнились між дослідженнями.", "Review of 17 trials, 1,375 people after surgery. Current through the skin at LI4, PC6 and ST36 reduced pain at 24 hours, but results varied widely between trials."),
        source: "Pain Research and Management, 2022", url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC9023215",
        how: ("Другий електрод на тильному боці тієї самої кисті. Традиція забороняє цю точку під час вагітності; прилад вагітним теж не можна.", "Second electrode on the back of the same hand. Tradition forbids this point in pregnancy; the device is not for use in pregnancy either."),
        width_us: 100, hz: 100, minutes: 15, basis: OURS,
    },
    Spot {
        code: "LI11", name: ("Цюйчі", "Quchi"), part: Part::Elbow, at: (120, 184), body: (false, 34, 181), zone: Zone::Forearm,
        place: ("Зігніть лікоть. Точка на зовнішньому кінці складки, перед кісточкою ліктя.", "Bend the elbow. The point is at the outer end of the crease, in front of the bony bump."),
        check: ("Зігніть лікоть до кінця: точка в ямці, де закінчується складка.", "Bend the elbow fully: the point is in the dip where the crease ends."),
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
        check: ("Верх тазових кісток лежить на рівні четвертого поперекового хребця. Другий на два хребці вище. Від середини хребта 1,5 цуня.", "The top of the pelvis is level with the fourth lumbar vertebra. The second is two vertebrae higher. 1.5 cun from the midline."),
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
        check: ("Напружте стегно: точка на вершині м'яза, що випинається. За стандартом 2 цуні від верху чашечки.", "Tense the thigh: the point is on top of the muscle that bulges. By the standard, 2 cun from the top of the kneecap."),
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
        check: ("Намацайте круглу голівку малої гомілкової кістки збоку під коліном. Точка в м'якій ямці, а не на кістці.", "Feel for the round head of the fibula at the side below the knee. The point is in the soft hollow, not on the bone."),
        tradition: ("Напружені м'язи, біль у коліні й збоку ноги.", "Tight muscles, pain in the knee and side of the leg."),
        proof: Proof::Current,
        found: ("109 людей після інсульту, 4 тижні. Струм на ST36, LR3, GB34 і BL60 разом із вправами покращив ходьбу більше, ніж вправи з вимкненим приладом. На здорових це не переноситься.", "109 people after a stroke, 4 weeks. Current at ST36, LR3, GB34 and BL60 plus exercise improved walking more than exercise with the device off. This does not carry over to healthy people."),
        source: "Hong Kong Medical Journal, 2009", url: "https://www.hkmj.org/system/files/hkm0906sp4p42.pdf",
        how: ("Поруч проходить нерв, що піднімає стопу. Якщо стопа смикається, зменште струм або зсуньте електрод уперед.", "The nerve that lifts the foot runs close by. If the foot twitches, lower the current or move the electrode forward."),
        width_us: 100, hz: 80, minutes: 15, basis: OURS,
    },
    Spot {
        code: "ST36", name: ("Цзусаньлі", "Zusanli"), part: Part::Leg, at: (141, 186), body: (false, 93, 393), zone: Zone::Calf,
        place: ("На чотири пальці нижче зовнішньої ямки коліна й на палець назовні від гребеня гомілки.", "Four finger widths below the outer hollow of the knee, one finger outwards from the shin ridge."),
        check: ("Три цуні з 16 між коліном і кісточкою, тобто трохи менше п'ятої частини. Підніміть носок: під пальцем напружиться м'яз.", "Three cun of the 16 between knee and ankle, a little under one fifth. Lift the toes: a muscle tenses under your finger."),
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
        check: ("П'ята частина відстані від кінчика внутрішньої кісточки до нижнього краю чашечки (3 цуні з 15).", "One fifth of the way from the tip of the inner ankle bone to the lower edge of the kneecap (3 cun of 15)."),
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
        check: ("На рівні кінчика кісточки, посередині між ним і сухожиллям. Навпроти, зовні, лежить BL60.", "Level with the tip of the ankle bone, halfway between it and the tendon. BL60 lies opposite, on the outside."),
        tradition: ("Втома, біль у п'яті, сечовипускання.", "Fatigue, heel pain, urination."),
        proof: Proof::Current,
        found: ("137 жінок із гіперактивним міхуром. Струм уздовж нерва біля цього місця зменшив нагальні позиви. Дослідники цілилися в нерв, а не в точку.", "137 women with an overactive bladder. Current along the nerve near this spot reduced urgency. The researchers aimed at the nerve, not the point."),
        source: "Clinics (São Paulo), 2021", url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC8341038",
        how: ("Другий електрод вище, уздовж того самого боку гомілки. Поколювання може йти в стопу.", "Second electrode higher along the same side of the leg. Tingling may run into the foot."),
        width_us: 200, hz: 10, minutes: 20,
        basis: ("Довжина фази й частота з дослідження. Там сеанс тривав 30 хв, прилад дозволяє 20.", "Phase width and rate come from the trial. Its sessions took 30 min; the device allows 20."),
    },
    Spot {
        code: "TE5", name: ("Вайгуань", "Waiguan"), part: Part::WristBack, at: (162, 200), body: (true, 38, 222), zone: Zone::Forearm,
        place: ("Тильний бік передпліччя, на три пальці вище складки зап'ястя, посередині між двома кістками.", "Back of the forearm, three finger widths above the wrist crease, midway between the two bones."),
        check: ("Точно навпроти PC6. Одна шоста відстані від зап'ястя до ліктя (2 цуні з 12).", "Exactly opposite PC6. One sixth of the way from wrist to elbow (2 cun of 12)."),
        tradition: ("Біль у зап'ясті й руці, головний біль.", "Wrist and arm pain, headache."),
        proof: Proof::Current,
        found: ("48 людей. Струм на TE5 і PC6 відсунув поріг болю від холоду порівняно з імітацією. Групи складали не жеребкуванням.", "48 people. Current at TE5 and PC6 raised the threshold of cold pain compared with placebo. Groups were not assigned at random."),
        source: "Journal of Physical Therapy Science, 2016", url: "https://www.jstage.jst.go.jp/article/jpts/28/1/28_jpts-2015-697/_article/-char/en",
        how: ("Другий електрод вище на тильному боці передпліччя. Не ставте електроди один навпроти одного на PC6 і TE5, якщо пальці сильно смикаються.", "Second electrode higher on the back of the forearm. Do not place the electrodes opposite each other on PC6 and TE5 if the fingers jerk strongly."),
        width_us: 100, hz: 80, minutes: 15, basis: OURS,
    },
    Spot {
        code: "LI10", name: ("Шоусаньлі", "Shousanli"), part: Part::Elbow, at: (170, 194), body: (false, 32, 198), zone: Zone::Forearm,
        place: ("На три пальці нижче LI11, на лінії до основи великого пальця.", "Three finger widths below LI11, on the line to the base of the thumb."),
        check: ("Одна шоста відстані від ліктя до зап'ястя (2 цуні з 12). Стисніть кулак: під пальцем напружиться м'яз.", "One sixth of the way from elbow to wrist (2 cun of 12). Make a fist: a muscle tenses under your finger."),
        tradition: ("Біль у лікті й плечі, втома рук.", "Elbow and shoulder pain, tired arms."),
        proof: Proof::Other,
        found: ("Те саме дослідження, що й для LI11: 96 людей, голки, а не струм.", "The same trial as for LI11: 96 people, with needles, not current."),
        source: "PubMed 32301166, 2020", url: "https://pubmed.ncbi.nlm.nih.gov/32301166/",
        how: ("Другий електрод на LI11 або нижче по тому самому м'язу. Кисть може підніматись: зменште струм.", "Second electrode on LI11 or lower on the same muscle. The hand may lift: lower the current."),
        width_us: 100, hz: 80, minutes: 15, basis: OURS,
    },
    Spot {
        code: "BL25", name: ("Дачаншу", "Dachangshu"), part: Part::Back, at: (126, 188), body: (true, 107, 234), zone: Zone::LowerBack,
        place: ("Поперек, на рівні четвертого поперекового хребця, на два пальці вбік від хребта.", "Lower back, level with the fourth lumbar vertebra, two finger widths to the side of the spine."),
        check: ("Покладіть долоні на верх тазових кісток: великі пальці на спині покажуть рівень цього хребця. Від середини хребта 1,5 цуня.", "Rest your hands on the top of the pelvis: the thumbs on your back show the level of this vertebra. 1.5 cun from the midline."),
        tradition: ("Біль у попереку, травлення. Кишківник сама точка не лікує.", "Lower back pain, digestion. The point itself does not treat the bowel."),
        proof: Proof::Weak,
        found: ("Огляд 10 досліджень, 660 людей із болем у попереку, голки зі струмом. З ними полегшення більше, ніж лише зі звичайним лікуванням, але не більше, ніж від голок без струму. Певність доказів дуже низька.", "Review of 10 trials, 660 people with low back pain, needles with current. Relief was greater than with standard care alone, but no greater than with needles without current. Certainty is very low."),
        source: "Cureus, 2024", url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC11604241/",
        how: ("Другий електрод на BL23 з того самого боку. На сам хребет не ставте.", "Second electrode on BL23 on the same side. Never on the spine itself."),
        width_us: 150, hz: 80, minutes: 20, basis: OURS,
    },
    Spot {
        code: "ST34", name: ("Лянцю", "Liangqiu"), part: Part::Leg, at: (138, 22), body: (false, 84, 328), zone: Zone::Thigh,
        place: ("На три пальці вище зовнішнього верхнього краю колінної чашечки.", "Three finger widths above the outer upper edge of the kneecap."),
        check: ("Напружте стегно: точка в заглибленні між двома м'язами. SP10 лежить навпроти, з внутрішнього боку.", "Tense the thigh: the point is in the groove between two muscles. SP10 lies opposite, on the inner side."),
        tradition: ("Біль у коліні й шлунку.", "Knee and stomach pain."),
        proof: Proof::Weak,
        found: ("Огляд голок зі струмом при артрозі коліна: пара ST34 і SP10 одна з найуживаніших. Дослідження здебільшого малі й короткі, струм через шкіру окремо не оцінено.", "Review of needles with current for knee arthritis: ST34 with SP10 is among the most used pairs. Trials are mostly small and short; current through the skin was not assessed separately."),
        source: "PMC12495921", url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC12495921/",
        how: ("Другий електрод поруч, вище на стегні. М'яз може скорочуватись, це звичайно.", "Second electrode beside it, higher on the thigh. The muscle may contract, which is normal."),
        width_us: 200, hz: 80, minutes: 15, basis: OURS,
    },
    Spot {
        code: "SP9", name: ("Їньлінцюань", "Yinlingquan"), part: Part::Leg, at: (196, 140), body: (false, 108, 378), zone: Zone::Calf,
        place: ("Внутрішній бік гомілки під коліном, у ямці між кісткою і м'язом.", "Inner side of the leg below the knee, in the hollow between bone and muscle."),
        check: ("Ведіть пальцем угору вздовж внутрішнього краю гомілки, доки він не впреться в кістку: точка там.", "Slide a finger up the inner edge of the shin until bone stops it: the point is there."),
        tradition: ("Набряки, біль у коліні.", "Swelling, knee pain."),
        proof: Proof::Weak,
        found: ("Той самий огляд, що й для ST34: точку часто беруть при артрозі коліна, але дослідження малі й короткі.", "The same review as for ST34: often used for knee arthritis, but the trials are small and short."),
        source: "PMC12495921", url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC12495921/",
        how: ("Другий електрод нижче на внутрішньому боці гомілки. При варикозі, тромбозі або набряку невідомої причини не вмикайте.", "Second electrode lower on the inner side of the leg. Not with varicose veins, thrombosis or unexplained swelling."),
        width_us: 100, hz: 80, minutes: 15, basis: OURS,
    },
    Spot {
        code: "BL57", name: ("Ченшань", "Chengshan"), part: Part::Calf, at: (160, 150), body: (true, 94, 410), zone: Zone::Calf,
        place: ("Задній бік гомілки посередині, де литковий м'яз переходить у сухожилля.", "Middle of the back of the leg, where the calf muscle turns into tendon."),
        check: ("Станьте навшпиньки: під опуклістю литки з'явиться гостра ямка. Це приблизно половина шляху від коліна до п'яти.", "Stand on tiptoe: a sharp dip appears under the bulge of the calf. It is about halfway from knee to heel."),
        tradition: ("Судоми литок, біль у попереку.", "Calf cramps, lower back pain."),
        proof: Proof::Current,
        found: ("60 людей зі спастичністю після травми мозку. Струм 100 Гц на ST36–BL57 і LI4–LU10 послабив спазм зап'ястя краще за імітацію, 2 Гц майже ні. Струм був близько 30 мА, прилад дає до 15.", "60 people with spasticity after brain injury. 100 Hz current at ST36–BL57 and LI4–LU10 eased wrist spasm more than sham; 2 Hz hardly did. The current was about 30 mA, the device gives up to 15."),
        source: "PLOS ONE, 2015", url: "https://pmc.ncbi.nlm.nih.gov/articles/PMC4314074",
        how: ("Другий електрод вище на литці. Литка може скоротитися, тому сядьте. З тромбозом або підозрою на нього не можна.", "Second electrode higher on the calf. The calf may contract, so sit down. Never with a known or suspected clot."),
        width_us: 200, hz: 100, minutes: 20, basis: ("Довжина фази й частота з дослідження. Там сеанс тривав 30 хв, прилад дозволяє 20.", "Phase width and rate come from the trial. Its sessions took 30 min; the device allows 20."),
    },
    Spot {
        code: "BL60", name: ("Куньлунь", "Kunlun"), part: Part::AnkleOut, at: (97, 178), body: (true, 84, 446), zone: Zone::Foot,
        place: ("Ямка між зовнішньою кісточкою й ахілловим сухожиллям.", "The hollow between the outer ankle bone and the Achilles tendon."),
        check: ("На рівні кінчика кісточки, посередині між ним і сухожиллям. Навпроти KI3.", "Level with the tip of the ankle bone, halfway between it and the tendon. Opposite KI3."),
        tradition: ("Біль у п'яті й попереку. Традиція забороняє цю точку під час вагітності.", "Heel and lower back pain. Tradition forbids this point in pregnancy."),
        proof: Proof::Current,
        found: ("109 людей після інсульту, 4 тижні. Струм на ST36, LR3, GB34 і BL60 разом із вправами покращив ходьбу більше, ніж вправи з вимкненим приладом. На здорових це не переноситься.", "109 people after a stroke, 4 weeks. Current at ST36, LR3, GB34 and BL60 plus exercise improved walking more than exercise with the device off. This does not carry over to healthy people."),
        source: "Hong Kong Medical Journal, 2009", url: "https://www.hkmj.org/system/files/hkm0906sp4p42.pdf",
        how: ("Другий електрод вище на зовнішньому боці гомілки. Під час вагітності прилад не можна.", "Second electrode higher on the outer side of the leg. The device is not for use in pregnancy."),
        width_us: 100, hz: 80, minutes: 15, basis: OURS,
    },
    Spot {
        code: "LR3", name: ("Тайчун", "Taichong"), part: Part::Foot, at: (140, 182), body: (false, 95, 472), zone: Zone::Foot,
        place: ("Верх стопи, у ямці між кістками великого й другого пальців.", "Top of the foot, in the hollow between the bones of the big and second toes."),
        check: ("Ведіть пальцем від проміжку між пальцями вгору: він зупиниться там, де кістки сходяться. Точка перед цим місцем.", "Slide a finger up from the gap between the toes: it stops where the bones meet. The point is just before that."),
        tradition: ("Головний біль, дратівливість.", "Headache, irritability."),
        proof: Proof::Current,
        found: ("109 людей після інсульту, 4 тижні. Струм на ST36, LR3, GB34 і BL60 разом із вправами покращив ходьбу більше, ніж вправи з вимкненим приладом. На здорових це не переноситься.", "109 people after a stroke, 4 weeks. Current at ST36, LR3, GB34 and BL60 plus exercise improved walking more than exercise with the device off. This does not carry over to healthy people."),
        source: "Hong Kong Medical Journal, 2009", url: "https://www.hkmj.org/system/files/hkm0906sp4p42.pdf",
        how: ("Шкіра тонка, поруч артерія: починайте з найменшого струму. Другий електрод вище на верху тієї самої стопи.", "The skin is thin and an artery runs close by: start with the smallest current. Second electrode higher on top of the same foot."),
        width_us: 100, hz: 80, minutes: 15, basis: OURS,
    },
];

/// A well-known point that must not be stimulated with this device.
pub struct Ban {
    pub code: &'static str,
    pub name: Both,
    /// On the figure; `true` is the view from behind.
    pub body: (bool, i32, i32),
    pub place: Both,
    pub why: Both,
}

const SEIZURE: Both = ("Струм через голову може спричинити судоми. Це робота лише для спеціально навченого лікаря.", "Current through the head can cause a seizure. Only a specially trained doctor may do this.");
const HEART: Both = ("Струм пішов би поруч із серцем і може порушити його ритм.", "The current would pass near the heart and may disturb its rhythm.");
const BELLY: Both = ("Як струм діє на матку й вагітність, до кінця не відомо, а про вагітність можна ще не знати. Живіт для прототипу закрито повністю.", "How current affects the womb and a pregnancy is not fully known, and a pregnancy may not be known yet. For this prototype the abdomen is closed entirely.");

pub const BANS: [Ban; 12] = [
    Ban { code: "GV20", name: ("Байхуей", "Baihui"), body: (true, 120, 14), place: ("маківка", "top of the head"), why: SEIZURE },
    Ban { code: "EX-HN5", name: ("Тайян", "Taiyang"), body: (false, 98, 38), place: ("скроня", "temple"), why: SEIZURE },
    Ban { code: "BL1", name: ("Цзінмін", "Jingming"), body: (false, 116, 36), place: ("внутрішній кут ока", "inner corner of the eye"), why: ("Дія струму на око невідома, а шкіра тут дуже тонка.", "The effect of current on the eye is unknown, and the skin here is very thin.") },
    Ban { code: "ST9", name: ("Женьїн", "Renying"), body: (false, 110, 88), place: ("шия спереду, біля сонної артерії", "front of the neck, beside the carotid artery"), why: ("Тут датчики тиску й нерви гортані. Струм може різко сповільнити серце, знизити тиск або спричинити спазм гортані.", "Pressure sensors and the nerves of the larynx are here. Current can suddenly slow the heart, drop blood pressure or cause a spasm of the larynx.") },
    Ban { code: "GB20", name: ("Фенчі", "Fengchi"), body: (true, 107, 70), place: ("під потилицею", "below the back of the skull"), why: ("Близько мозок і нерви шиї. На голові й шиї струм може спричинити судоми.", "The brain and the nerves of the neck are close. On the head and neck current may cause a seizure.") },
    Ban { code: "GB21", name: ("Цзяньцзін", "Jianjing"), body: (true, 86, 106), place: ("верх плеча, біля шиї", "top of the shoulder, near the neck"), why: ("Надто близько до шиї; електроди на двох плечах пустили б струм через груди.", "Too close to the neck; electrodes on both shoulders would send current across the chest.") },
    Ban { code: "CV17", name: ("Шаньчжун", "Shanzhong"), body: (false, 120, 142), place: ("середина грудей", "middle of the chest"), why: HEART },
    Ban { code: "PC1", name: ("Тяньчі", "Tianchi"), body: (false, 92, 146), place: ("груди, біля соска", "chest, beside the nipple"), why: HEART },
    Ban { code: "BL13", name: ("Фейшу", "Feishu"), body: (true, 107, 126), place: ("спина між лопатками", "back, between the shoulder blades"), why: HEART },
    Ban { code: "BL15", name: ("Сіньшу", "Xinshu"), body: (true, 107, 152), place: ("спина на рівні серця", "back, level with the heart"), why: HEART },
    Ban { code: "CV12", name: ("Чжунвань", "Zhongwan"), body: (false, 120, 208), place: ("живіт над пупком", "abdomen above the navel"), why: BELLY },
    Ban { code: "CV4", name: ("Гуаньюань", "Guanyuan"), body: (false, 120, 234), place: ("низ живота", "lower abdomen"), why: BELLY },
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
            Part::WristBack => ("M116 300L124 156Q98 122 98 74V0H216V62L250 22Q268 10 274 32L228 128Q208 146 200 158L208 300Z",
                "M126 152Q162 146 199 153M142 168V292M184 168V292M233 152H245M239 152V200M233 200H245", &[]),
            Part::Calf => ("M112 0H208Q222 60 214 110Q204 170 186 210L182 300H138L134 210Q116 170 106 110Q98 60 112 0Z",
                "M110 16Q160 28 210 16M160 40V128M120 122Q140 158 160 134Q180 158 200 122M152 176V300M168 176V300", &[]),
            Part::AnkleOut => ("M154 0H70L80 160Q56 196 60 232Q64 252 88 252H278Q300 248 290 230Q260 206 210 192Q160 176 154 128Z",
                "M114 10L117 156M80 60V160", &[(124, 176, 14)]),
            Part::Foot => ("M118 300Q112 220 98 160Q88 110 96 72Q100 40 122 40Q142 42 140 76V84Q142 62 154 62T168 82V90Q170 72 181 72T194 90V100Q197 84 206 86T216 104V114Q220 102 227 106T232 126Q230 190 206 240L202 300Z",
                "M120 90L133 200M154 96L147 200", &[]),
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
            Part::WristBack => &[(250, 181, "start", ("3 пальці", "3 fingers")), (112, 150, "end", ("складка", "crease")), (112, 250, "end", ("дві кістки", "two bones"))],
            Part::Calf => &[(222, 24, "start", ("коліно", "knee")), (226, 120, "start", ("литка", "calf")), (194, 262, "start", ("сухожилля", "tendon"))],
            Part::AnkleOut => &[(170, 160, "start", ("кісточка", "ankle bone")), (62, 90, "end", ("сухо-", "Achilles")), (62, 108, "end", ("жилля", "tendon")), (60, 280, "start", ("зовнішній бік стопи", "outer side of the foot"))],
            Part::Foot => &[(88, 66, "end", ("великий", "big toe")), (156, 52, "start", ("другий", "second"))],
            Part::Ankle => &[(272, 134, "start", ("4", "4")), (272, 152, "start", ("пальці", "fingers")), (150, 160, "end", ("кісточка", "ankle bone")), (60, 280, "start", ("внутрішній бік стопи", "inner side of the foot"))],
            Part::Back => &[(166, 172, "start", ("2 пальці", "2 fingers")), (160, 226, "middle", ("край таза", "top of the pelvis")), (166, 24, "start", ("хребет", "spine"))],
        }
    }
}

#[component]
fn Figure(app: App, back: bool, chosen: RwSignal<usize>, ban: RwSignal<Option<usize>>) -> impl IntoView {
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
                        <g class="spot" class:on=move || chosen.get() == i && ban.get().is_none() on:click=move |_| { chosen.set(i); ban.set(None) }>
                            <circle class="twin" cx=240 - x cy=y r="4"/>
                            <circle class="tap" cx=x cy=y r="13"/>
                            <circle class="dot" cx=x cy=y r="8"/>
                        </g>
                    }
                }).collect_view()}
                {BANS.iter().enumerate().filter(|(_, b)| b.body.0 == back).map(|(i, b)| {
                    let (_, x, y) = b.body;
                    view! {
                        <g class="ban" class:on=move || ban.get() == Some(i) on:click=move |_| ban.set(Some(i))>
                            <circle class="ring" cx=x cy=y r="7"/>
                            <path d=format!("M{} {}l6 6m0-6l-6 6", x - 3, y - 3)/>
                            <circle class="tap" cx=x cy=y r="12"/>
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
    let ban = RwSignal::new(None::<usize>);
    let mode = RwSignal::new(Mode::P1);
    let sent = RwSignal::new(None::<usize>);
    let idle = Memo::new(move |_| app.is(State::Idle));
    let send = move |_| {
        let i = chosen.get();
        let s = &SPOTS[i];
        // The mode first: choosing one resets width and rate.
        app.send(Command::SetMode(mode.get()));
        app.send(Command::SetWidth(s.width_us));
        if !mode.get().rate_is_fixed() {
            app.send(Command::SetFreq(s.hz));
        }
        app.send(Command::SetTime(s.minutes));
        sent.set(Some(i));
    };
    let say = move |pick: fn(&Spot) -> Both| { let (uk, en) = pick(&SPOTS[chosen.get()]); app.t(uk, en) };
    view! {
        <section class="map">
            <div>
                <h1>{move || app.t("Карта точок", "Point map")}</h1>
                <p>{move || app.t(
                    "Торкніться точки на тілі або виберіть її код. Червоні хрестики: точки, які чіпати не можна, і чому. Традиція й дослідження показані окремо, бо вони часто не збігаються.",
                    "Tap a point on the body or choose its code. Red crosses are points to leave alone, and why. Tradition and research are shown apart, because they often disagree.")}</p>
                <div class="pair"><Figure app back=false chosen ban/><Figure app back=true chosen ban/></div>
                {move || ban.get().map(|i| { let b = &BANS[i]; view! {
                    <p class="stopped" role="status"><strong>{app.t("Не стимулювати: ", "Do not stimulate: ")}{b.code}" "{app.t(b.name.0, b.name.1)}", "{app.t(b.place.0, b.place.1)}". "</strong>{app.t(b.why.0, b.why.1)}</p>
                }})}
                <div class="pick">{SPOTS.iter().enumerate().map(|(i, s)| view! {
                    <button aria-pressed=move || (chosen.get() == i).to_string() on:click=move |_| { chosen.set(i); ban.set(None) }>{s.code}</button>
                }).collect_view()}</div>
                <p class="small">{move || app.t(
                    "На заштрихованих ділянках прилад не застосовують. Вухо, голову, шию, груди, верх спини й живіт закрито.",
                    "The device is not used on hatched areas. The ear, head, neck, chest, upper back and abdomen are closed.")}</p>
            </div>
            <div class="card">
                <h2>{move || SPOTS[chosen.get()].code}" "{move || say(|s| s.name)}</h2>
                <Close app chosen/>
                <h3>{move || app.t("Де шукати", "Where to find it")}</h3>
                <p>{move || say(|s| s.place)}</p>
                <p><strong>{move || app.t("Перевірте себе. ", "Check yourself. ")}</strong>{move || say(|s| s.check)}</p>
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
                <div class="pick">{[(Mode::P1, "P1: голка без проколу", "P1: needle-free"), (Mode::S1, "S1: рівний ритм", "S1: steady rhythm")].map(|(m, uk, en)| view! {
                    <button aria-pressed=move || (mode.get() == m).to_string() on:click=move |_| { mode.set(m); sent.set(None) }>{move || app.t(uk, en)}</button>
                })}</div>
                <p class="nums">{move || {
                    let (s, m) = (&SPOTS[chosen.get()], mode.get());
                    let hz = match m.rates(s.hz) { (lo, hi) if lo == hi => lo.to_string(), (lo, hi) => format!("{lo}/{hi}") };
                    format!("{}, {} {}, {hz} {}, {} {}", m.code(), s.width_us, app.t("мкс", "µs"), app.t("Гц", "Hz"), s.minutes, app.t("хв", "min"))
                }}</p>
                <p class="small">{move || if mode.get() == Mode::P1 {
                    app.t("Хвиля з китайських досліджень стимуляції точок через шкіру: 3 с по 2 Гц, 3 с по 100 Гц. Прилад не проколює шкіру, і чи діє він як голка, не доведено.",
                        "The wave of Chinese studies that stimulate points through the skin: 3 s at 2 Hz, 3 s at 100 Hz. Nothing pierces the skin, and whether it acts like a needle is unproven.")
                } else { say(|s| s.basis) }}" "
                    <Show when=move || mode.get() == Mode::P1><a href="https://cjournal.hep.com.cn/2097-7174/CN/10.3969/j.issn.2097-7174.2026.02.011" target="_blank" rel="noopener">{move || app.t("Китай, огляд, 2026", "China, review, 2026")}</a></Show></p>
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
                <h3>{move || app.t("Як міряти пальцями", "Measuring with fingers")}</h3>
                <p>{move || app.t(
                    "Беріть пальці тієї людини, на якій шукаєте. Ширина великого пальця це 1 цунь, чотири складені пальці це 3 цуні. Ставте електрод так, щоб точка була під його серединою.",
                    "Use the fingers of the person you are measuring. The width of the thumb is 1 cun, four fingers held together are 3 cun. Place the electrode so that the point is under its middle.")}</p>
                <h3>{move || app.t("Для кожної точки", "For every point")}</h3>
                <ol class="steps">
                    <li>{move || app.t("Очистіть шкіру. Подразнену чи пошкоджену шкіру не чіпайте.", "Clean the skin. Leave irritated or broken skin alone.")}</li>
                    <li>{move || app.t("Поставте обидва електроди на одну руку, ногу або один бік попереку. Ніколи не ставте по одному на різні руки: струм піде через груди.", "Put both electrodes on one arm, one leg or one side of the lower back. Never one on each arm: the current would cross the chest.")}</li>
                    <li>{move || app.t("Піднімайте струм від нуля до виразного, але приємного поколювання. Болю бути не повинно.", "Raise the current from zero to a clear but comfortable tingle. It must not hurt.")}</li>
                    <li>{move || app.t("Після сеансу огляньте шкіру. Якщо почервоніння не минає, зробіть перерву.", "Check the skin afterwards. If redness does not fade, take a break.")}</li>
                </ol>
                <p class="small">{move || app.t(
                    "Навіть досвідчені лікарі ставлять ту саму точку в помітно різних місцях, а за опором шкіри її надійно не знайти. Точність місця важить менше, ніж здається. У великому огляді (39 досліджень, 20 827 людей) різниця між справжньою голкою та імітацією була малою. ",
                    "Even trained doctors mark the same point in clearly different places, and skin resistance does not find it reliably. The exact spot matters less than it seems. In a large review (39 trials, 20,827 people) the gap between real and sham needling was small. ")}
                    <a href="https://pmc.ncbi.nlm.nih.gov/articles/PMC5927830" target="_blank" rel="noopener">"Journal of Pain, 2018"</a>", "<a href="https://opus.lib.uts.edu.au/handle/10453/134832" target="_blank" rel="noopener">{move || app.t("огляд точності", "review of precision")}</a></p>
                <p class="small">{move || app.t(
                    "Це довідка, а не призначення. Прототип ще не перевірено на стенді, тому поки що лише резистори, не шкіра.",
                    "This is reference, not a prescription. The prototype has not been bench-tested, so for now use resistors only, not skin.")}</p>
            </div>
        </section>
        <section class="bans">
            <h2>{move || app.t("Куди струм не можна", "Where current must not go")}</h2>
            <p>{move || app.t(
                "Голка в цих точках і струм через шкіру не те саме: струм розтікається ширше й глибше. Тому навіть відомі точки тут закрито.",
                "A needle at these points and current through the skin are not the same: current spreads wider and deeper. So even well-known points are closed here.")}" "
                <a href="https://www.healthcare.uiowa.edu/marcom/uihc/pain_medicine/contraindication_precautions_best062018.pdf" target="_blank" rel="noopener">{move || app.t("Протипоказання, University of Iowa, 2018", "Contraindications, University of Iowa, 2018")}</a></p>
            <ul>{BANS.iter().map(|b| view! {
                <li><h3>{b.code}" "{move || app.t(b.name.0, b.name.1)}<small>{move || app.t(b.place.0, b.place.1)}</small></h3><p>{move || app.t(b.why.0, b.why.1)}</p></li>
            }).collect_view()}</ul>
            <p>{move || app.t(
                "Також ніде: на ранах і подразненій шкірі, над тромбом, пухлиною чи імплантом, при інфекції, після недавньої кровотечі чи опромінення цього місця. Якщо причину болю не з'ясовано, спершу до лікаря.",
                "Also nowhere: on wounds or irritated skin, over a clot, tumour or implant, with an infection, or where there was recent bleeding or radiotherapy. If the cause of the pain is unknown, see a doctor first.")}</p>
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

    #[test]
    fn no_point_lies_in_a_closed_area_and_every_dot_can_be_tapped() {
        for (i, s) in SPOTS.iter().enumerate() {
            let (back, x, y) = s.body;
            // Trunk: only the lower back, and only from behind.
            assert!(!(66..=174).contains(&x) || y >= 250 || (back && y >= 196), "{}", s.code);
            assert!(!BANS.iter().any(|b| b.code == s.code));
            for o in &SPOTS[i + 1..] {
                assert_ne!(s.code, o.code);
                let apart = |a: (i32, i32), b: (i32, i32)| (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2);
                assert!(o.body.0 != back || apart((x, y), (o.body.1, o.body.2)) > 144, "{} {}", s.code, o.code);
                assert!(o.part != s.part || apart(s.at, o.at) > 400, "{} {}", s.code, o.code);
            }
        }
        // The rest of the trunk, the neck and the head are where the bans are.
        assert!(BANS.iter().all(|b| b.body.2 < if b.body.0 { 196 } else { 245 }));
    }
}
