//! All 361 points of the WHO standard: where each lies, whether this device
//! may be used there, and why not. Also the "energy" places of tradition.
use crate::{body::{Body, V3}, lab::Zone, Both};
use std::sync::OnceLock;


pub struct Meridian {
    pub code: &'static str,
    pub name: Both,
    pub colour: [u8; 3],
}

const fn m(code: &'static str, uk: &'static str, en: &'static str, colour: [u8; 3]) -> Meridian { Meridian { code, name: (uk, en), colour } }

/// In the order of the standard, which is also the order of `points.tsv`.
pub const MERIDIANS: [Meridian; 14] = [
    m("LU", "Легені", "Lung", [201, 60, 120]),
    m("LI", "Товста кишка", "Large intestine", [152, 34, 128]),
    m("ST", "Шлунок", "Stomach", [138, 82, 24]),
    m("SP", "Селезінка", "Spleen", [150, 112, 0]),
    m("HT", "Серце", "Heart", [200, 40, 40]),
    m("SI", "Тонка кишка", "Small intestine", [30, 112, 180]),
    m("BL", "Сечовий міхур", "Bladder", [20, 92, 72]),
    m("KI", "Нирки", "Kidney", [36, 66, 160]),
    m("PC", "Перикард", "Pericardium", [70, 60, 90]),
    m("TE", "Три обігрівачі", "Triple energizer", [196, 92, 10]),
    m("GB", "Жовчний міхур", "Gallbladder", [104, 58, 176]),
    m("LR", "Печінка", "Liver", [10, 124, 126]),
    m("GV", "Задня серединна", "Governor vessel", [36, 128, 66]),
    m("CV", "Передня серединна", "Conception vessel", [96, 116, 10]),
];

/// Why a point is closed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Closed { Head, Eye, Throat, SkullBase, ShoulderTop, Chest, Back, Armpit, HighBelly, Belly, Groin, Perineum, Spine }

impl Closed {
    pub const ALL: [Closed; 13] = [
        Closed::Head, Closed::Eye, Closed::Throat, Closed::SkullBase, Closed::ShoulderTop, Closed::Chest, Closed::Back,
        Closed::Armpit, Closed::HighBelly, Closed::Belly, Closed::Groin, Closed::Perineum, Closed::Spine,
    ];

    fn parse(c: char) -> Option<Closed> {
        "henktcraubgms".find(c).map(|i| Closed::ALL[i])
    }

    pub fn place(self) -> Both {
        match self {
            Closed::Head => ("Голова й обличчя", "Head and face"),
            Closed::Eye => ("Навколо очей", "Around the eyes"),
            Closed::Throat => ("Шия спереду й збоку", "Front and side of the neck"),
            Closed::SkullBase => ("Основа черепа ззаду", "Base of the skull"),
            Closed::ShoulderTop => ("Верх плечей і низ шиї ззаду", "Top of the shoulders, lower back of the neck"),
            Closed::Chest => ("Груди спереду й боки", "Front and sides of the chest"),
            Closed::Back => ("Верх спини й лопатки", "Upper back and shoulder blades"),
            Closed::Armpit => ("Пахва й внутрішній бік плеча", "Armpit and inner upper arm"),
            Closed::HighBelly => ("Верх живота під серцем", "Top of the belly, under the heart"),
            Closed::Belly => ("Живіт", "Abdomen"),
            Closed::Groin => ("Пах і лобок", "Groin and pubic area"),
            Closed::Perineum => ("Промежина", "Perineum"),
            Closed::Spine => ("Хребет і крижі посередині", "Middle of the lower spine and sacrum"),
        }
    }

    pub fn why(self) -> Both {
        match self {
            Closed::Head => ("Струм через голову може спричинити судоми. Це робота лише для спеціально навченого лікаря.", "Current through the head can cause a seizure. Only a specially trained doctor may do this."),
            Closed::Eye => ("Дія струму на око невідома, шкіра тут дуже тонка, а через голову він може спричинити судоми.", "The effect of current on the eye is unknown, the skin here is very thin, and through the head it can cause a seizure."),
            Closed::Throat => ("Тут датчики тиску крові й нерви гортані. Струм може різко сповільнити серце, знизити тиск або спричинити спазм гортані.", "Pressure sensors and the nerves of the larynx are here. Current can suddenly slow the heart, drop blood pressure or cause a spasm of the larynx."),
            Closed::SkullBase => ("Надто близько до стовбура мозку й хребтових артерій, що живлять мозок. Струм тут може піти крізь голову.", "Too close to the brain stem and to the vertebral arteries that feed the brain. Current here may pass through the head."),
            Closed::ShoulderTop => ("Електроди на двох плечах пустили б струм через груди, а поруч шия. Це наша обережність.", "Electrodes on both shoulders would send current across the chest, and the neck is close. This is our own caution."),
            Closed::Chest => ("Струм пішов би через грудну клітку й може порушити ритм серця.", "The current would pass through the chest and may disturb the rhythm of the heart."),
            Closed::Back => ("Якщо другий електрод стоїть спереду або з іншого боку спини, струм іде крізь грудну клітку.", "With the other electrode in front or on the other side of the back, the current crosses the chest."),
            Closed::Armpit => ("Тут великі судини й нерви руки лежать неглибоко, а груди зовсім поруч. Це наша обережність.", "The large vessels and nerves of the arm lie shallow here, and the chest is close. This is our own caution."),
            Closed::HighBelly => ("Просто над цим місцем серце. Струм може зачепити його й порушити ритм.", "The heart lies right above this place. Current may reach it and disturb its rhythm."),
            Closed::Belly => ("Як струм діє на матку й вагітність, до кінця не відомо, а про вагітність можна ще не знати. Живіт для прототипу закрито повністю.", "How current affects the womb and a pregnancy is not fully known, and a pregnancy may not be known yet. For this prototype the abdomen is closed entirely."),
            Closed::Groin => ("Тонка шкіра, слизова й стегнова артерія. Електрод тут не тримається рівно й може обпекти.", "Thin skin, mucosa and the femoral artery. An electrode does not sit flat here and may burn."),
            Closed::Perineum => ("Слизова, статеві органи й анальний отвір поруч. Електрод тут не ляже рівно й обпече.", "Mucosa, the genitals and the anus are here. An electrode cannot lie flat and would burn."),
            Closed::Spine => ("Просто на хребет електроди не ставимо: струм пішов би вздовж спинного мозку. Це наша обережність.", "We do not place electrodes on the spine itself: the current would run along the spinal cord. This is our own caution."),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rule {
    /// With surface electrodes on one limb, or on one side of the lower back.
    Allowed(Zone),
    Closed(Closed),
    /// On a finger or a toe, where an electrode does not fit.
    TooSmall,
}

pub struct Point {
    pub code: &'static str,
    /// Ukrainian and pinyin.
    pub name: Both,
    pub chinese: &'static str,
    pub meridian: usize,
    pub rule: Rule,
    pub place: Both,
    cautions: &'static str,
}

impl Point {
    pub fn cautions(&self) -> impl Iterator<Item = Both> {
        self.cautions.chars().map(|c| match c {
            'p' => ("Традиція забороняє цю точку під час вагітності, а сам прилад вагітним не можна взагалі.", "Tradition forbids this point in pregnancy, and the device itself is not for use in pregnancy at all."),
            'a' => ("Під шкірою артерія: не ставте електрод просто на пульс і починайте з найменшого струму.", "An artery lies under the skin: do not put the electrode right on the pulse, and start with the smallest current."),
            'v' => ("Під коліном великі судини й нерви. При варикозі, тромбозі або набряку невідомої причини не вмикайте.", "Large vessels and nerves lie behind the knee. Not with varicose veins, thrombosis or unexplained swelling."),
            _ => ("Нерв тут під самою шкірою: у мізинці може різко поколювати. Починайте з найменшого струму.", "The nerve lies right under the skin here: the little finger may tingle sharply. Start with the smallest current."),
        })
    }

    /// Tradition keeps away from it in pregnancy.
    pub fn is_labour(&self) -> bool { self.cautions.contains('p') || self.code == "GB21" }

    /// Points on the midline have no twin.
    pub fn paired(&self) -> bool { self.meridian < 12 }

    /// One of the twelve "source" points, where tradition places the qi of a meridian.
    pub fn is_source(&self) -> bool {
        ["LU9", "LI4", "ST42", "SP3", "HT7", "SI4", "BL64", "KI3", "PC7", "TE4", "GB40", "LR3"].contains(&self.code)
    }

    pub fn matches(&self, query: &str) -> bool {
        let q = query.trim().to_lowercase();
        q.is_empty() || self.code.to_lowercase().starts_with(&q) || self.name.0.to_lowercase().contains(&q)
            || self.name.1.to_lowercase().contains(&q) || self.chinese == q
    }
}

fn parse(line: &'static str) -> Option<Point> {
    let f: Vec<&str> = line.split('\t').collect();
    let &[code, uk, pinyin, chinese, rule, place, place_en] = &f[..] else { return None };
    let mut r = rule.chars();
    let rule = match (r.next()?, r.next()?) {
        ('+', z) => Rule::Allowed(match z {
            'U' => Zone::Shoulder,
            'F' => Zone::Forearm,
            'B' => Zone::LowerBack,
            'T' => Zone::Thigh,
            'K' => Zone::Knee,
            'C' => Zone::Calf,
            'O' => Zone::Foot,
            _ => return None,
        }),
        ('-', c) => Rule::Closed(Closed::parse(c)?),
        ('~', _) => Rule::TooSmall,
        _ => return None,
    };
    let meridian = MERIDIANS.iter().position(|m| m.code == &code[..2])?;
    Some(Point { code, name: (uk, pinyin), chinese, meridian, rule, place: (place, place_en), cautions: r.as_str() })
}

pub fn points() -> &'static [Point] {
    static ALL: OnceLock<Vec<Point>> = OnceLock::new();
    ALL.get_or_init(|| include_str!("../assets/points.tsv").lines().map(|l| parse(l).expect(l)).collect())
}

/// What tradition uses each point for, by keys from `terms.tsv`.
/// Compiled from textbook indications; no claim that it works.
pub fn roles(code: &str) -> impl Iterator<Item = (&'static str, Both)> {
    let keys = include_str!("../assets/roles.tsv").lines().filter_map(|l| l.split_once('\t')).find(|(c, _)| *c == code).map_or("", |(_, k)| k);
    keys.split(' ').filter_map(|key| {
        include_str!("../assets/terms.tsv").lines().find_map(|l| {
            let (k, both) = l.split_once('\t')?;
            (k == key).then(|| both.split_once('\t')).flatten().map(|both| (k, both))
        })
    })
}

/// These call for an ambulance or a doctor, whatever tradition says.
pub fn is_urgent(key: &str) -> bool { ["heartpain", "faint", "stroke", "blood", "fits", "breath", "speech"].contains(&key) }

pub fn index(code: &str) -> Option<usize> { points().iter().position(|p| p.code == code) }

/// A place that tradition calls a centre of energy.
pub struct Centre {
    pub code: &'static str,
    pub name: Both,
    /// The standard point it is drawn at.
    near: &'static str,
    pub place: Both,
    pub tradition: Both,
}

pub const CENTRES: [Centre; 10] = [
    Centre { code: "Дань-1", name: ("Нижній даньтянь", "Lower dantian"), near: "CV6", place: ("Живіт, на кілька сантиметрів нижче пупка, у глибині.", "Abdomen, a few centimetres below the navel, deep inside."), tradition: ("У цигуні сюди спрямовують увагу під час спокійного дихання животом.", "In qigong, attention is brought here during calm belly breathing.") },
    Centre { code: "Дань-2", name: ("Середній даньтянь", "Middle dantian"), near: "CV17", place: ("Середина грудей.", "Middle of the chest."), tradition: ("Традиція пов'язує це місце з диханням і почуттями.", "Tradition links this place with breath and feelings.") },
    Centre { code: "Дань-3", name: ("Верхній даньтянь", "Upper dantian"), near: "", place: ("Лоб між бровами, у глибині.", "Forehead between the eyebrows, deep inside."), tradition: ("Традиція пов'язує це місце з увагою і ясністю думки.", "Tradition links this place with attention and a clear mind.") },
    Centre { code: "Чакра 1", name: ("Муладхара", "Muladhara"), near: "GV2", place: ("Основа хребта.", "Base of the spine."), tradition: ("Опора й безпека.", "Support and safety.") },
    Centre { code: "Чакра 2", name: ("Свадхістхана", "Svadhisthana"), near: "CV4", place: ("Низ живота.", "Lower abdomen."), tradition: ("Задоволення й творчість.", "Pleasure and creativity.") },
    Centre { code: "Чакра 3", name: ("Маніпура", "Manipura"), near: "CV12", place: ("Живіт над пупком.", "Abdomen above the navel."), tradition: ("Воля й сила.", "Will and strength.") },
    Centre { code: "Чакра 4", name: ("Анахата", "Anahata"), near: "CV17", place: ("Середина грудей.", "Middle of the chest."), tradition: ("Любов і співчуття.", "Love and compassion.") },
    Centre { code: "Чакра 5", name: ("Вішуддха", "Vishuddha"), near: "CV22", place: ("Горло.", "Throat."), tradition: ("Голос і правдивість.", "Voice and truth.") },
    Centre { code: "Чакра 6", name: ("Аджна", "Ajna"), near: "", place: ("Між бровами.", "Between the eyebrows."), tradition: ("Увага й уява.", "Attention and imagination.") },
    Centre { code: "Чакра 7", name: ("Сахасрара", "Sahasrara"), near: "GV20", place: ("Маківка.", "Top of the head."), tradition: ("Єдність зі світом.", "Oneness with the world.") },
];

impl Centre {
    pub fn code(&self, english: bool) -> String {
        if english { self.code.replace("Дань", "Dan").replace("Чакра", "Chakra") } else { self.code.into() }
    }

    pub fn at(&self, body: &Body) -> V3 {
        match index(self.near) {
            Some(i) => body.points[i],
            // Between the eyebrows: level with the inner ends of both.
            None => { let p = body.points[index("BL2").expect("BL2")]; [0.0, p[1] + 2.0, p[2] + 6.0] }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::{bodies, Sex, POINTS};

    #[test]
    fn the_whole_standard_is_here_in_order() {
        assert_eq!(points().len(), POINTS);
        let sizes = [11, 20, 45, 21, 9, 19, 67, 27, 9, 23, 44, 14, 28, 24];
        for (m, size) in sizes.into_iter().enumerate() {
            let own: Vec<_> = points().iter().filter(|p| p.meridian == m).map(|p| p.code.to_string()).collect();
            assert_eq!(own, (1..=size).map(|i| format!("{}{i}", MERIDIANS[m].code)).collect::<Vec<_>>());
        }
        assert!(points().iter().all(|p| p.place.0.ends_with('.') && p.place.1.ends_with('.')));
        assert_eq!(points().iter().filter(|p| p.is_source()).count(), 12);
        assert!(CENTRES.iter().all(|c| c.near.is_empty() || matches!(points()[index(c.near).unwrap()].rule, Rule::Closed(_))));
    }

    #[test]
    fn every_point_has_a_traditional_role() {
        for p in points() {
            let line = include_str!("../assets/roles.tsv").lines().find(|l| l.starts_with(&format!("{}\t", p.code))).expect(p.code);
            assert_eq!(line.split(['\t', ' ']).count() - 1, roles(p.code).count(), "{}", p.code);
            assert!(roles(p.code).count() > 0);
        }
    }

    /// The rule comes from the text, the place from the model: they must agree.
    #[test]
    fn nothing_is_allowed_on_the_head_chest_belly_or_upper_back() {
        for sex in [Sex::Man, Sex::Woman] {
            let b = bodies().of(sex);
            let y = |c: &str| b.points[index(c).unwrap()][1];
            let (armpit, waist, groin) = (y("SI9"), y("BL22"), y("CV2"));
            for (p, at) in points().iter().zip(&b.points) {
                let Rule::Allowed(zone) = p.rule else { continue };
                assert!(at[1] < y("GV14"), "{} is on the neck", p.code);
                let arm = matches!(zone, Zone::Shoulder | Zone::Forearm);
                if !arm && at[1] > groin {
                    assert!(at[1] <= waist + 5.0, "{} {sex:?} is above the waist", p.code);
                    // Sides of the hip belong to the thigh; the rest must be at the back.
                    assert!(at[2] < 0.0 || zone == Zone::Thigh, "{} {sex:?} is on the front", p.code);
                }
                if arm && at[1] > armpit {
                    assert!(at[0] > 120.0, "{} {sex:?} is on the trunk", p.code);
                }
            }
        }
    }

    #[test]
    fn search_finds_by_code_and_by_name() {
        let found = |q: &str| points().iter().filter(|p| p.matches(q)).map(|p| p.code).collect::<Vec<_>>();
        assert_eq!(found("pc6"), ["PC6"]);
        assert_eq!(found("Нейгуань"), ["PC6"]);
        assert_eq!(found("neiguan"), ["PC6"]);
        assert_eq!(found("").len(), POINTS);
    }
}
