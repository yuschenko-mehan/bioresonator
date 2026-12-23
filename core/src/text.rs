//! Ukrainian and English strings shown by the device and shared with the app.
use crate::{Mode, State, Why};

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
            State::Probing => self.pick("Шукаю контакт", "Finding contact"),
            State::Running => self.pick("Працює", "Running"),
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
            Why::Rail => self.pick("Збій живлення 24 В", "24 V supply failure"),
            Why::HardwareTrip => self.pick("Захист: вийміть батарею", "Tripped: remove battery"),
            Why::OverCurrent => self.pick("Струм вищий за заданий", "Current above setting"),
            Why::Imbalance => self.pick("Заряди фаз не рівні", "Phase charges differ"),
            Why::NoReading => self.pick("Немає вимірювань", "No measurements"),
        }
    }

    pub const fn mode(self, m: Mode) -> &'static str {
        match m {
            Mode::S1 => self.pick("Рівний ритм", "Steady rhythm"),
            Mode::M1 => self.pick("Повільні поштовхи", "Slow twitches"),
            Mode::M2 => self.pick("4 с роботи, 8 с паузи", "4 s on, 8 s off"),
            Mode::M3 => self.pick("Плавна зміна частоти", "Sweeping frequency"),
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
