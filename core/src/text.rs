//! Ukrainian and English strings shown by the device and shared with the app.
use crate::{muscle::Step, Group, Mode, Sound, State, Volume, Why};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Lang {
    #[default]
    Uk,
    En,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::Uk, Lang::En];
    pub const fn code(self) -> &'static str { self.pick("UK", "EN") }
    pub fn parse(s: &str) -> Option<Lang> { Self::ALL.into_iter().find(|l| l.code() == s) }
    pub const fn other(self) -> Lang {
        match self { Lang::Uk => Lang::En, Lang::En => Lang::Uk }
    }
    /// Both languages sit side by side, so neither can be forgotten.
    pub const fn pick(self, uk: &'static str, en: &'static str) -> &'static str {
        match self { Lang::Uk => uk, Lang::En => en }
    }

    pub const fn state(self, s: State) -> &'static str {
        match s {
            State::Idle => self.pick("Готовий", "Ready"),
            State::Confirm => self.pick("Підтвердіть", "Confirm"),
            State::Checking => self.pick("Самоперевірка", "Self-check"),
            State::Probing => self.pick("Шукаю контакт", "Finding contact"),
            State::Running => self.pick("Працює", "Running"),
            State::Listening => self.pick("Слухаю м'яз", "Reading muscle"),
            State::Fault => self.pick("Аварія", "Fault"),
        }
    }

    pub const fn why(self, w: Why) -> &'static str {
        match w {
            Why::Nothing => "",
            Why::Stopped => self.pick("Зупинено", "Stopped"),
            Why::TimeUp => self.pick("Час сеансу минув", "Session time is over"),
            Why::NoContact => self.pick("Немає контакту зі шкірою", "No contact with skin"),
            Why::Touching => self.pick("Електроди торкаються", "Electrodes are touching"),
            Why::Jump => self.pick("Опір різко змінився", "Resistance jumped"),
            Why::LinkLost => self.pick("Зв'язок із телефоном зник", "Phone connection lost"),
            Why::NotConfirmed => self.pick("Старт не підтверджено", "Start was not confirmed"),
            Why::Usb => self.pick("Від'єднайте USB", "Disconnect USB"),
            Why::BatteryLow => self.pick("Замініть батарею", "Replace the battery"),
            Why::Rail => self.pick("Збій живлення виходу", "Output supply failure"),
            Why::Range => self.pick("Перемкніть вихід на 30 мА", "Set the switch to 30 mA"),
            Why::RangeMoved => self.pick("Перемикач струму зсунуто", "Current switch was moved"),
            Why::HardwareTrip => self.pick("Захист: вийміть батарею", "Tripped: remove battery"),
            Why::OverCurrent => self.pick("Струм вищий за заданий", "Current above setting"),
            Why::Imbalance => self.pick("Заряди фаз не рівні", "Phase charges differ"),
            Why::SelfCheck => self.pick("Самоперевірка не пройшла", "Self-check failed"),
            Why::Switch => self.pick("Пробито ключ виходу", "Output switch has failed"),
            Why::NoReading => self.pick("Немає вимірювань", "No measurements"),
        }
    }

    pub const fn mode(self, m: Mode) -> &'static str {
        match m {
            Mode::S1 => self.pick("Рівний ритм", "Steady rhythm"),
            Mode::M1 => self.pick("Повільні поштовхи", "Slow twitches"),
            Mode::M2 => self.pick("4 с роботи, 8 с паузи", "4 s on, 8 s off"),
            Mode::M3 => self.pick("Плавна зміна частоти", "Sweeping frequency"),
            Mode::E1 => self.pick("Поштовх щосекунди", "One twitch a second"),
            Mode::E2 => self.pick("Витривалість: 5 с, пауза 2 с", "Endurance: 5 s on, 2 s off"),
            Mode::E3 => self.pick("Сила: 10 с, пауза 20 с", "Strength: 10 s on, 20 s off"),
            Mode::E4 => self.pick("Ритм Коца: 10 с, пауза 50 с", "Kots rhythm: 10 s on, 50 off"),
            Mode::E5 => self.pick("Навчання: разом за сигналом", "Relearning: join on the cue"),
            Mode::P1 => self.pick("Голка без проколу: 2/100 Гц", "Needle-free: 2/100 Hz"),
        }
    }

    pub const fn group(self, g: Group) -> &'static str {
        match g {
            Group::Points => self.pick("Точки й відчуття", "Points and sensation"),
            Group::Muscles => self.pick("Міостимуляція", "Myostimulation"),
        }
    }

    /// What to do at each step of reading a muscle.
    pub const fn step(self, s: Step) -> &'static str {
        match s {
            Step::Settle => self.pick("Зачекайте", "Wait"),
            Step::Rest => self.pick("Розслабте м'яз", "Relax the muscle"),
            Step::Squeeze => self.pick("Стисніть щосили", "Squeeze hard"),
            Step::Show => self.pick("Ваше зусилля", "Your effort"),
            Step::Unclear => self.pick("Сигнал заслабкий", "Signal too weak"),
            Step::Loose => self.pick("Електрод відійшов", "Electrode is off"),
        }
    }

    pub const fn volume(self, v: Volume) -> &'static str {
        match v {
            Volume::Everything => self.pick("усе", "all"),
            Volume::NoClicks => self.pick("без клацання", "no clicks"),
            Volume::AlarmsOnly => self.pick("лише тривога", "alarms only"),
        }
    }

    pub const fn sound(self, s: Sound) -> &'static str {
        match s {
            Sound::Click { .. } => self.pick("Імпульс", "Pulse"),
            Sound::Key => self.pick("Натиснуто кнопку", "A button was pressed"),
            Sound::Ready => self.pick("Контакт є, можна піднімати струм", "Contact is good, the current may be raised"),
            Sound::Cue => self.pick("За секунду почнеться скорочення", "A contraction starts in a second"),
            Sound::Rest => self.pick("Скорочення закінчилось, відпочинок", "The contraction is over, rest"),
            Sound::Settled => self.pick("Опір змінився й вирівнявся", "Resistance changed and settled"),
            Sound::LastMinute => self.pick("Залишилась хвилина", "One minute left"),
            Sound::BatteryLow => self.pick("Батарея сідає", "The battery is running low"),
            Sound::End => self.pick("Сеанс закінчено", "The session is over"),
            Sound::ContactLost => self.pick("Контакт зник, струм скинуто на нуль", "Contact lost, current back to zero"),
            Sound::Alarm => self.pick("Аварія або вимушена зупинка", "Fault or forced stop"),
        }
    }

    /// Contraindications, from the project's research document.
    pub const fn warnings(self) -> [&'static str; 6] {
        match self {
            Lang::Uk => [
                "кардіостимулятор чи імплант",
                "груди, серце, голова, шия",
                "вагітність, епілепсія",
                "рани, інфекція, тромбоз",
                "пухлина в зоні дії",
                "прилад під'єднано до USB",
            ],
            Lang::En => [
                "pacemaker or any implant",
                "chest, heart, head, neck",
                "pregnancy, epilepsy",
                "wounds, infection, thrombosis",
                "tumour in the area",
                "device connected to USB",
            ],
        }
    }
}
