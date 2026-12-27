//! The points that have trials behind them: what was found, how to check the
//! place by touch, starting settings, and a close-up drawing.
//!
//! Tradition and evidence are always kept apart.
use crate::{App, Both};
use leptos::prelude::*;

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
    pub part: Part,
    /// In the close-up.
    pub at: (i32, i32),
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

pub const OURS: Both = ("Це наші обережні стартові налаштування, а не числа з дослідження.", "These are our cautious starting settings, not numbers from a trial.");

pub const STUDIED: [Spot; 18] = [
    Spot {
        code: "PC6", part: Part::Wrist, at: (162, 200),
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
        code: "HT7", part: Part::Wrist, at: (137, 152),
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
        code: "LI4", part: Part::Hand, at: (124, 176),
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
        code: "LI11", part: Part::Elbow, at: (120, 184),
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
        code: "BL23", part: Part::Back, at: (126, 140),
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
        code: "SP10", part: Part::Leg, at: (187, 22),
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
        code: "GB34", part: Part::Leg, at: (128, 151),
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
        code: "ST36", part: Part::Leg, at: (141, 186),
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
        code: "SP6", part: Part::Ankle, at: (212, 100),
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
        code: "KI3", part: Part::Ankle, at: (223, 178),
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
        code: "TE5", part: Part::WristBack, at: (162, 200),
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
        code: "LI10", part: Part::Elbow, at: (170, 194),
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
        code: "BL25", part: Part::Back, at: (126, 188),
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
        code: "ST34", part: Part::Leg, at: (138, 22),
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
        code: "SP9", part: Part::Leg, at: (196, 140),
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
        code: "BL57", part: Part::Calf, at: (160, 150),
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
        code: "BL60", part: Part::AnkleOut, at: (97, 178),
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
        code: "LR3", part: Part::Foot, at: (140, 182),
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

/// Which studied point this is, if it is one.
pub fn studied(code: &str) -> Option<&'static Spot> { STUDIED.iter().find(|s| s.code == code) }

/// The close-up with landmarks. `choose` gets the code of a tapped point.
#[component]
pub fn Close(app: App, spot: &'static Spot, choose: impl Fn(&'static str) + Copy + Send + 'static) -> impl IntoView {
    let part = spot.part;
    let (outline, lines, bones) = part.drawing();
    view! {
        <svg class="close" viewBox="0 0 320 300" role="img" aria-label=move || app.say(spot.place)>
            <path class="flesh" d=outline/>
            {bones.iter().map(|(x, y, r)| view! { <circle class="bone" cx=*x cy=*y r=*r/> }).collect_view()}
            <path class="line" d=lines/>
            {part.words().iter().map(|(x, y, anchor, w)| view! { <text x=*x y=*y text-anchor=*anchor>{move || app.say(*w)}</text> }).collect_view()}
            {STUDIED.iter().filter(|s| s.part == part).map(|s| view! {
                <g class="spot" class:on=s.code == spot.code on:click=move |_| choose(s.code)>
                    {(part == Part::Back).then(|| view! { <circle class="dot" cx=320 - s.at.0 cy=s.at.1 r="8"/> })}
                    <circle class="dot" cx=s.at.0 cy=s.at.1 r="8"/>
                    <circle class="tap" cx=s.at.0 cy=s.at.1 r="20"/>
                </g>
            }).collect_view()}
        </svg>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atlas::{index, points, Rule};
    use bioreso_core::protocol::Command;

    #[test]
    fn every_studied_point_is_allowed_can_be_sent_and_has_a_source() {
        for s in &STUDIED {
            assert!(matches!(points()[index(s.code).unwrap()].rule, Rule::Allowed(_)), "{}", s.code);
            for c in [Command::SetWidth(s.width_us), Command::SetFreq(s.hz), Command::SetTime(s.minutes)] {
                assert_eq!(Command::parse(&c.encode()), Ok(c), "{}", s.code);
            }
            assert!(s.url.starts_with("https://"), "{}", s.code);
        }
    }

    #[test]
    fn points_of_one_drawing_can_be_told_apart() {
        for (i, s) in STUDIED.iter().enumerate() {
            for o in STUDIED[i + 1..].iter().filter(|o| o.part == s.part) {
                assert!((s.at.0 - o.at.0).pow(2) + (s.at.1 - o.at.1).pow(2) > 400, "{} {}", s.code, o.code);
            }
        }
    }
}
