//! The 320 × 240 screen, drawn straight to any `DrawTarget`.
//!
//! The microcontroller has 32 KB of RAM and a full frame needs 150 KB, so the
//! screen is split into zones and only a zone whose content changed is sent.
//! The app runs the very same code on a canvas.
use crate::{engine::*, limits::*, muscle::{Reading, Step}, protocol::*, Lang, Mode, Volume};
use core::fmt::Write;
use embedded_graphics::{
    pixelcolor::Rgb565,
    prelude::*,
    primitives::{Line as Stroke, PrimitiveStyle, Rectangle, RoundedRectangle},
};
use u8g2_fonts::{fonts, types::*, FontRenderer};

pub const WIDTH: u32 = 320;
pub const HEIGHT: u32 = 240;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Splash,
    Safety,
    /// Which electrodes are used today.
    Electrodes,
    Main,
    Menu { row: u8, editing: bool },
    /// Six digits to type into the phone.
    Code(u32),
}

const ROWS: u8 = 8;

impl Engine {
    /// A button on a page while nothing is running.
    pub(crate) fn page_button(&mut self, button: Button) -> Wish {
        self.page = match (self.page, button) {
            (Page::Splash, Button::Ok) => Page::Safety,
            (Page::Safety, Button::Ok) => Page::Electrodes,
            (Page::Electrodes, Button::Ok) => {
                self.ready = true;
                Page::Main
            }
            (Page::Electrodes, Button::Back) => Page::Safety,
            (Page::Safety, Button::Back) => Page::Splash,
            (Page::Main, Button::Ok) => return Wish::Start,
            (Page::Main, Button::Menu) => Page::Menu { row: 0, editing: false },
            (Page::Main, Button::Back) => Page::Safety,
            (Page::Menu { row: 7, .. }, Button::Ok) => return Wish::Listen,
            (Page::Menu { row, editing }, Button::Ok) => Page::Menu { row, editing: !editing },
            (Page::Menu { row, editing: true }, Button::Back) => Page::Menu { row, editing: false },
            (Page::Menu { .. }, _) => Page::Main,
            (page, _) => page,
        };
        Wish::Nothing
    }

    pub(crate) fn page_rotate(&mut self, clicks: i8) {
        let step = |v: u16, by: u16, lo: u16, hi: u16| {
            (v as i32 + clicks as i32 * by as i32).clamp(lo as i32, hi as i32) as u16
        };
        match self.page {
            Page::Splash => self.edit(|s| if clicks % 2 != 0 { s.lang = s.lang.other() }),
            Page::Safety | Page::Code(_) => {}
            Page::Electrodes => self.edit(|s| s.size = s.size.shifted(clicks)),
            // The first turn only gives the secret away.
            Page::Main if self.hidden => self.hidden = false,
            Page::Main => {
                let mode = self.settings.now.mode.shifted(clicks);
                self.edit(|s| {
                    let minutes = s.now.minutes;
                    s.now = crate::settings::Profile { minutes, ..crate::settings::Profile::preset(mode) };
                });
            }
            Page::Menu { row, editing: false } => {
                let row = (row as i32 + clicks as i32).rem_euclid(ROWS as i32) as u8;
                self.page = Page::Menu { row, editing: false };
            }
            // Not a setting to keep: a device just switched on always means a body.
            Page::Menu { row: 6, editing: true } => self.inner ^= clicks % 2 != 0 && self.has_self_check(),
            // Two of these are part of the secret.
            Page::Menu { row: 1 | 2, editing: true } if self.hidden => {}
            Page::Menu { row, editing: true } => self.edit(|s| match row {
                0 => s.now.minutes = step(s.now.minutes as u16, 1, MIN_MINUTES as u16, MAX_MINUTES as u16) as u8,
                1 => s.now.width_us = step(s.now.width_us, 10, MIN_WIDTH_US, MAX_WIDTH_US),
                2 if !s.now.mode.rate_is_fixed() => s.now.hz = step(s.now.hz, 5, MIN_HZ, MAX_HZ),
                2 => {}
                3 => s.size = s.size.shifted(clicks),
                4 => s.sound = s.sound.shifted(clicks),
                _ => if clicks % 2 != 0 { s.lang = s.lang.other() },
            }),
        }
    }
}

const BG: Rgb565 = Rgb565::new(3, 3, 5);
const PANEL: Rgb565 = Rgb565::new(7, 9, 9);
const INK: Rgb565 = Rgb565::new(31, 61, 30);
const DIM: Rgb565 = Rgb565::new(20, 38, 21);
const CORAL: Rgb565 = Rgb565::new(31, 31, 13);
const BLUE: Rgb565 = Rgb565::new(15, 42, 31);
const RED: Rgb565 = Rgb565::new(28, 9, 8);

const BODY: FontRenderer = FontRenderer::new::<fonts::u8g2_font_9x15_t_cyrillic>();
const HEAD: FontRenderer = FontRenderer::new::<fonts::u8g2_font_10x20_t_cyrillic>();
const LARGE: FontRenderer = FontRenderer::new::<fonts::u8g2_font_inr24_t_cyrillic>();
const HUGE: FontRenderer = FontRenderer::new::<fonts::u8g2_font_logisoso50_tn>();

fn fill<D: DrawTarget<Color = Rgb565>>(d: &mut D, x: i32, y: i32, w: u32, h: u32, c: Rgb565) -> Result<(), D::Error> {
    d.fill_solid(&Rectangle::new(Point::new(x, y), Size::new(w, h)), c)
}

/// Text with its vertical centre at `y`.
fn text<D: DrawTarget<Color = Rgb565>>(
    d: &mut D, font: &FontRenderer, s: &str, x: i32, y: i32, align: HorizontalAlignment, c: Rgb565,
) -> Result<(), D::Error> {
    match font.render_aligned(s, Point::new(x, y), VerticalPosition::Center, align, FontColor::Transparent(c), d) {
        Err(u8g2_fonts::Error::DisplayError(e)) => Err(e),
        // Every string is checked for glyph coverage in the tests.
        _ => Ok(()),
    }
}
use HorizontalAlignment::{Center as Mid, Left, Right};

/// Everything visible, zone by zone. Equal zones are not redrawn.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Shown {
    page: Page,
    lang: Lang,
    top: (State, u8, u16),
    middle: (Mode, u32, u32, u32, u16, u16, u8),
    side: (Option<u32>, Option<u32>, bool),
    bottom: (Why, State, bool),
    sound: Volume,
    size: crate::Size,
    care: Option<u8>,
    inner: bool,
    hidden: bool,
    muscle: Option<Reading>,
}

/// Resistance chart: a sweep, like a bedside monitor, so each new point costs
/// a few pixels rather than a full redraw.
const CHART: Rectangle = Rectangle::new(Point::new(10, 112), Size::new(300, 80));
const CHART_MAX_OHM: u32 = 8_000;

#[derive(Default)]
pub struct Screen {
    shown: Option<Shown>,
    x: u32,
    last_y: Option<i32>,
    plotted_us: u64,
}

impl Screen {
    pub const fn new() -> Screen {
        Screen { shown: None, x: 0, last_y: None, plotted_us: 0 }
    }

    /// Takes a copy of the state rather than the engine: a redraw can last
    /// tens of milliseconds, and the feedback loop must not wait for it.
    pub fn draw<D: DrawTarget<Color = Rgb565>>(&mut self, d: &mut D, page: Page, s: &Status, now: u64) -> Result<(), D::Error> {
        let now_shown = Shown {
            page,
            lang: s.lang,
            top: (s.state, s.battery / 5, s.left_s),
            middle: (s.mode, s.amp_ua, s.goal_ua, s.max_ua, s.width_us, s.hz, s.minutes),
            side: (s.z_ohm.map(round), s.rs_ohm.map(round), s.settled),
            bottom: (s.why, s.state, s.rest),
            sound: s.sound,
            size: s.size,
            care: s.care,
            inner: s.inner,
            hidden: s.hidden,
            muscle: s.muscle,
        };
        let old = self.shown;
        let live = |st: State| matches!(st, State::Checking | State::Probing | State::Running);
        let fresh = old.is_none_or(|o| {
            o.page != now_shown.page || o.lang != now_shown.lang || live(o.top.0) != live(s.state)
                || (o.top.0 != s.state && !live(s.state))
        });
        if !fresh && old == Some(now_shown) && !live(s.state) {
            return Ok(());
        }
        self.shown = Some(now_shown);
        match page {
            Page::Splash => splash(d, s.lang),
            Page::Safety => if fresh { safety(d, s.lang) } else { Ok(()) },
            Page::Electrodes => electrodes(d, s),
            Page::Code(code) => if fresh { code_page(d, s.lang, code) } else { Ok(()) },
            Page::Menu { row, editing } => menu(d, s, row, editing),
            Page::Main => {
                if fresh {
                    fill(d, 0, 0, WIDTH, HEIGHT, BG)?;
                }
                let changed = |same: fn(&Shown, &Shown) -> bool| fresh || !old.is_some_and(|o| same(&o, &now_shown));
                if changed(|a, b| a.top == b.top) {
                    top(d, s)?;
                }
                if let Some(r) = s.muscle {
                    let step = fresh || old.and_then(|o| o.muscle).is_none_or(|o| o.step != r.step);
                    return if changed(|a, b| a.muscle == b.muscle) { listening(d, s.lang, &r, step) } else { Ok(()) };
                }
                if !live(s.state) {
                    if changed(|a, b| a.middle == b.middle && a.bottom == b.bottom && a.inner == b.inner && a.hidden == b.hidden) {
                        resting(d, s)?;
                    }
                    return Ok(());
                }
                if changed(|a, b| a.middle == b.middle) {
                    current(d, s)?;
                }
                if changed(|a, b| a.side == b.side) {
                    side(d, s)?;
                }
                if changed(|a, b| a.bottom == b.bottom) {
                    footer(d, s)?;
                }
                if fresh {
                    fill(d, CHART.top_left.x, CHART.top_left.y, CHART.size.width, CHART.size.height, PANEL)?;
                    (self.x, self.last_y) = (0, None);
                }
                self.plot(d, s.z_ohm, now)
            }
        }
    }

    fn plot<D: DrawTarget<Color = Rgb565>>(&mut self, d: &mut D, z: Option<u32>, now: u64) -> Result<(), D::Error> {
        if now < self.plotted_us + 200_000 {
            return Ok(());
        }
        self.plotted_us = now;
        const DX: u32 = 2;
        let (left, top, h) = (CHART.top_left.x, CHART.top_left.y, CHART.size.height);
        if self.x + DX >= CHART.size.width {
            (self.x, self.last_y) = (0, None);
        }
        let x = left + self.x as i32;
        // Erase a little ahead of the pen.
        let ahead = 12.min(CHART.size.width - self.x);
        fill(d, x + 1, top, ahead - 1, h, PANEL)?;
        let y = z.map(|z| top + h as i32 - 5 - (z.min(CHART_MAX_OHM) * (h - 10) / CHART_MAX_OHM) as i32);
        if let (Some(a), Some(b)) = (self.last_y, y) {
            Stroke::new(Point::new(x, a), Point::new(x + DX as i32, b))
                .into_styled(PrimitiveStyle::with_stroke(CORAL, 2))
                .draw(&mut d.clipped(&CHART))?;
        }
        self.last_y = y;
        self.x += DX;
        Ok(())
    }
}

/// Two significant digits are all the measurement deserves.
fn round(z: u32) -> u32 {
    if z >= 1_000 { z / 100 * 100 } else { z / 10 * 10 }
}

fn splash<D: DrawTarget<Color = Rgb565>>(d: &mut D, lang: Lang) -> Result<(), D::Error> {
    fill(d, 0, 0, WIDTH, HEIGHT, CORAL)?;
    text(d, &LARGE, "Біорезонатор", 160, 44, Mid, BG)?;
    text(d, &HEAD, "Bioresonator", 160, 74, Mid, BG)?;
    // The device's own signature: one balanced pulse.
    let mut from = Point::new(40, 112);
    for (x, y) in [(120, 112), (120, 94), (156, 94), (156, 112), (164, 112), (164, 130), (200, 130), (200, 112), (280, 112)] {
        let to = Point::new(x, y);
        Stroke::new(from, to).into_styled(PrimitiveStyle::with_stroke(BG, 3)).draw(d)?;
        from = to;
    }
    for (i, (l, name)) in [(Lang::Uk, "Українська"), (Lang::En, "English")].into_iter().enumerate() {
        let x = 14 + i as i32 * 150;
        let on = l == lang;
        RoundedRectangle::with_equal_corners(Rectangle::new(Point::new(x, 150), Size::new(142, 40)), Size::new(8, 8))
            .into_styled(if on { PrimitiveStyle::with_fill(BG) } else { PrimitiveStyle::with_stroke(BG, 2) })
            .draw(d)?;
        text(d, &HEAD, name, x + 71, 170, Mid, if on { INK } else { BG })?;
    }
    text(d, &BODY, lang.pick("Натисніть ручку: далі", "Press the knob: next"), 160, 216, Mid, BG)
}

fn safety<D: DrawTarget<Color = Rgb565>>(d: &mut D, lang: Lang) -> Result<(), D::Error> {
    fill(d, 0, 0, WIDTH, HEIGHT, BG)?;
    text(d, &HEAD, lang.pick("Не застосовувати, якщо:", "Do not use with:"), 12, 20, Left, CORAL)?;
    for (i, w) in lang.warnings().into_iter().enumerate() {
        let y = 50 + i as i32 * 24;
        fill(d, 14, y - 2, 5, 5, CORAL)?;
        text(d, &BODY, w, 28, y, Left, INK)?;
    }
    fill(d, 0, 200, WIDTH, 40, BLUE)?;
    text(d, &HEAD, lang.pick("Ручка: нічого з цього", "Knob: none of these"), 160, 220, Mid, BG)
}

fn electrodes<D: DrawTarget<Color = Rgb565>>(d: &mut D, s: &Status) -> Result<(), D::Error> {
    let l = s.lang;
    fill(d, 0, 0, WIDTH, HEIGHT, BG)?;
    text(d, &HEAD, l.pick("Менший з електродів:", "The smaller electrode:"), 160, 24, Mid, CORAL)?;
    text(d, &LARGE, s.size.name(l), 160, 82, Mid, INK)?;
    let mut t = heapless::String::<48>::new();
    let _ = write!(t, "{} {} {}", l.pick("Струм до", "Current up to"), Ma(s.max_ua), l.pick("мА", "mA"));
    text(d, &HEAD, &t, 160, 130, Mid, INK)?;
    text(d, &BODY, l.pick("Поверніть, щоб змінити", "Turn to change"), 160, 166, Mid, DIM)?;
    fill(d, 0, 200, WIDTH, 40, BLUE)?;
    text(d, &HEAD, l.pick("Ручка: так, саме такі", "Knob: yes, these"), 160, 220, Mid, BG)
}

fn code_page<D: DrawTarget<Color = Rgb565>>(d: &mut D, l: Lang, code: u32) -> Result<(), D::Error> {
    fill(d, 0, 0, WIDTH, HEIGHT, BG)?;
    text(d, &HEAD, l.pick("Код для телефона", "Code for the phone"), 160, 28, Mid, CORAL)?;
    let mut t = heapless::String::<8>::new();
    let _ = write!(t, "{:03} {:03}", code / 1_000, code % 1_000);
    text(d, &HUGE, &t, 160, 92, Mid, INK)?;
    text(d, &BODY, l.pick("Введіть його в застосунку.", "Type it into the app."), 160, 150, Mid, INK)?;
    text(d, &BODY, l.pick("Не ваш телефон? Закрийте.", "Not your phone? Close this."), 160, 174, Mid, DIM)?;
    fill(d, 0, 200, WIDTH, 40, PANEL)?;
    text(d, &HEAD, l.pick("Кнопка: закрити", "Any button: close"), 160, 220, Mid, INK)
}

fn top<D: DrawTarget<Color = Rgb565>>(d: &mut D, s: &Status) -> Result<(), D::Error> {
    let (bg, ink) = match s.state {
        State::Running => (CORAL, BG),
        State::Fault => (RED, INK),
        State::Confirm => (BLUE, BG),
        _ => (PANEL, INK),
    };
    fill(d, 0, 0, WIDTH, 30, bg)?;
    text(d, &HEAD, s.lang.state(s.state), 10, 15, Left, ink)?;
    let mut t = heapless::String::<16>::new();
    let _ = write!(t, "{}:{:02}", s.left_s / 60, s.left_s % 60);
    text(d, &HEAD, &t, 262, 15, Right, ink)?;
    // Battery outline with a level.
    Rectangle::new(Point::new(274, 8), Size::new(34, 15)).into_styled(PrimitiveStyle::with_stroke(ink, 1)).draw(d)?;
    fill(d, 308, 12, 3, 7, ink)?;
    fill(d, 276, 10, s.battery.min(100) as u32 * 30 / 100, 11, ink)
}

fn resting<D: DrawTarget<Color = Rgb565>>(d: &mut D, s: &Status) -> Result<(), D::Error> {
    let l = s.lang;
    fill(d, 0, 30, WIDTH, HEIGHT - 30, BG)?;
    match s.state {
        State::Fault => {
            text(d, &HEAD, l.why(s.why), 160, 96, Mid, INK)?;
            let hint = if s.why == Why::HardwareTrip {
                l.pick("Перевірте плату", "Check the board")
            } else {
                l.pick("Назад: скинути", "Back: clear")
            };
            return text(d, &BODY, hint, 160, 136, Mid, DIM);
        }
        State::Confirm => {
            text(d, &HEAD, l.pick("Телефон просить старт", "Phone asks to start"), 160, 96, Mid, INK)?;
            fill(d, 0, 200, WIDTH, 40, BLUE)?;
            return text(d, &HEAD, l.pick("Ручка: дозволити", "Knob: allow"), 160, 220, Mid, BG);
        }
        _ => {}
    }
    let mut t = heapless::String::<48>::new();
    let min = l.pick("хв", "min");
    if s.hidden {
        text(d, &LARGE, "?", 160, 60, Mid, CORAL)?;
        text(d, &HEAD, l.pick("Сліпе порівняння", "Blind comparison"), 160, 92, Mid, INK)?;
        text(d, &BODY, l.pick("Оберт ручки покаже режим", "Turn the knob to see the mode"), 160, 180, Mid, DIM)?;
        let _ = write!(t, "{} {min}", s.minutes);
    } else {
        text(d, &BODY, l.group(s.mode.group()), 160, 43, Mid, DIM)?;
        text(d, &LARGE, s.mode.code(), 160, 68, Mid, CORAL)?;
        text(d, &HEAD, l.mode(s.mode), 160, 98, Mid, INK)?;
        let us = l.pick("мкс", "us");
        let _ = write!(t, "{} {us}   {}   {} {min}", s.width_us, rate(s), s.minutes);
    }
    text(d, &BODY, &t, 160, 128, Mid, DIM)?;
    text(d, &BODY, l.why(s.why), 160, 156, Mid, INK)?;
    if s.inner && !s.hidden {
        text(d, &BODY, l.pick("Імітація тіла: електроди вимкнено", "Mock body: electrodes are off"), 160, 182, Mid, BLUE)?;
    } else if let (Some(ma), false) = (s.care, s.hidden) {
        let mut t = heapless::String::<48>::new();
        let _ = write!(t, "{} {ma} {}", l.pick("Обережне місце: до", "Delicate place: up to"), l.pick("мА", "mA"));
        text(d, &BODY, &t, 160, 182, Mid, CORAL)?;
    }
    fill(d, 0, 200, WIDTH, 40, CORAL)?;
    text(d, &HEAD, l.pick("Ручка: старт", "Knob: start"), 160, 220, Mid, BG)
}

/// "80 Hz", or both ends where the program changes the rate itself.
fn rate(s: &Status) -> heapless::String<16> {
    let mut t = heapless::String::new();
    let hz = s.lang.pick("Гц", "Hz");
    let _ = match s.mode.rates(s.hz) {
        (lo, hi) if lo == hi => write!(t, "{lo} {hz}"),
        (lo, hi) => write!(t, "{lo}-{hi} {hz}"),
    };
    t
}

fn current<D: DrawTarget<Color = Rgb565>>(d: &mut D, s: &Status) -> Result<(), D::Error> {
    fill(d, 0, 32, 190, 76, BG)?;
    let mut t = heapless::String::<48>::new();
    let _ = if s.amp_ua < 100_000 { write!(t, "{}", Ma(s.amp_ua)) } else { write!(t, "{}", s.amp_ua / 1_000) };
    let w = text_width(&HUGE, &t);
    text(d, &HUGE, &t, 10, 66, Left, INK)?;
    text(d, &HEAD, s.lang.pick("мА", "mA"), 18 + w, 80, Left, DIM)?;
    if s.hidden {
        return Ok(());
    }
    t.clear();
    if s.goal_ua > s.amp_ua {
        let _ = write!(t, "{} {}", s.lang.pick("повертаю до", "returning to"), Ma(s.goal_ua));
        return text(d, &BODY, &t, 10, 101, Left, CORAL);
    }
    // Charge per phase is what the skin feels; the older devices never show it.
    let nc = s.amp_ua * s.width_us as u32 / 1_000;
    let _ = write!(t, "{} {}.{:02} {}", s.mode.code(), nc / 1_000, nc % 1_000 / 10, s.lang.pick("мкКл", "uC"));
    text(d, &BODY, &t, 10, 101, Left, DIM)
}

/// How hard the muscle works, against its own rest and strongest squeeze.
fn listening<D: DrawTarget<Color = Rgb565>>(d: &mut D, l: Lang, r: &Reading, step: bool) -> Result<(), D::Error> {
    if step {
        fill(d, 0, 30, WIDTH, HEIGHT - 30, BG)?;
        text(d, &HEAD, l.step(r.step), 160, 54, Mid, if r.step == Step::Squeeze { CORAL } else { INK })?;
        text(d, &BODY, l.pick("Струму немає", "No current"), 160, 184, Mid, DIM)?;
        fill(d, 0, 200, WIDTH, 40, PANEL)?;
        text(d, &HEAD, l.pick("Кнопка: закінчити", "Any button: finish"), 160, 220, Mid, INK)?;
    }
    let mut t = heapless::String::<16>::new();
    // Before there is a scale of one's own, a full bar is a usual strong squeeze.
    let share = match r.percent() {
        Some(p) => {
            let _ = write!(t, "{p} %");
            p as u32
        }
        None => {
            let _ = write!(t, "{} {}", r.uv, l.pick("мкВ", "uV"));
            (r.uv as u32 * 100 / 300).min(100)
        }
    };
    fill(d, 60, 76, 200, 44, BG)?;
    text(d, &LARGE, &t, 160, 98, Mid, CORAL)?;
    fill(d, 20, 130, share * 280 / 100, 30, CORAL)?;
    fill(d, 20 + (share * 280 / 100) as i32, 130, 280 - share * 280 / 100, 30, PANEL)
}

fn text_width(font: &FontRenderer, s: &str) -> i32 {
    font.get_rendered_dimensions(s, Point::zero(), VerticalPosition::Center).map_or(0, |r| r.advance.x)
}

fn side<D: DrawTarget<Color = Rgb565>>(d: &mut D, s: &Status) -> Result<(), D::Error> {
    fill(d, 190, 32, 130, 76, BG)?;
    text(d, &BODY, if s.inner { s.lang.pick("Імітація", "Mock body") } else { s.lang.pick("Опір тіла", "Resistance") }, 310, 44, Right, DIM)?;
    let mut t = heapless::String::<24>::new();
    let _ = match s.z_ohm.map(round) {
        Some(z) if z >= 1_000 => write!(t, "{}.{} {}", z / 1_000, z % 1_000 / 100, s.lang.pick("кОм", "kohm")),
        Some(z) => write!(t, "{z} {}", s.lang.pick("Ом", "ohm")),
        None => write!(t, "---"),
    };
    text(d, &HEAD, &t, 310, 68, Right, CORAL)?;
    if s.settled {
        return text(d, &BODY, s.lang.pick("Вирівнявся", "Settled"), 310, 96, Right, BLUE);
    }
    text(d, &BODY, s.lang.pick("Контакт", "Contact"), 268, 96, Right, DIM)?;
    let bars = s.z_ohm.map_or(0, contact_bars) as i32;
    for i in 0..4 {
        let h = 5 + i * 4;
        fill(d, 276 + i * 9, 103 - h, 6, h as u32, if i < bars { CORAL } else { PANEL })?;
    }
    Ok(())
}

fn footer<D: DrawTarget<Color = Rgb565>>(d: &mut D, s: &Status) -> Result<(), D::Error> {
    fill(d, 0, 200, WIDTH, 40, PANEL)?;
    let msg = if s.why != Why::Nothing {
        s.lang.why(s.why)
    } else if s.inner && s.state == State::Running {
        s.lang.pick("Імітація. Кнопка: стоп", "Mock body. Button: stop")
    } else if s.state == State::Checking {
        s.lang.pick("Перевіряю сам себе", "Checking myself")
    } else if s.state == State::Probing {
        s.lang.pick("Притисніть електроди", "Press the electrodes")
    } else if s.rest {
        s.lang.pick("Пауза. Кнопка: стоп", "Rest. Any button: stop")
    } else {
        s.lang.pick("Кнопка: стоп", "Any button: stop")
    };
    text(d, &HEAD, msg, 160, 220, Mid, INK)
}

fn menu<D: DrawTarget<Color = Rgb565>>(d: &mut D, s: &Status, row: u8, editing: bool) -> Result<(), D::Error> {
    let l = s.lang;
    fill(d, 0, 0, WIDTH, HEIGHT, BG)?;
    text(d, &HEAD, l.pick("Налаштування", "Settings"), 12, 18, Left, CORAL)?;
    for i in 0..ROWS {
        let y = 32 + i as i32 * 23;
        let on = i == row;
        if on {
            fill(d, 0, y, WIDTH, 22, if editing { BLUE } else { PANEL })?;
        }
        let ink = if on && editing { BG } else { INK };
        let mut t = heapless::String::<24>::new();
        let (name, _) = match i {
            0 => (l.pick("Час сеансу", "Session time"), write!(t, "{} {}", s.minutes, l.pick("хв", "min"))),
            1 if s.hidden => (l.pick("Довжина фази", "Phase width"), write!(t, "?")),
            2 if s.hidden => (l.pick("Частота", "Frequency"), write!(t, "?")),
            1 => (l.pick("Довжина фази", "Phase width"), write!(t, "{} {}", s.width_us, l.pick("мкс", "us"))),
            2 => (l.pick("Частота", "Frequency"), t.push_str(&rate(s)).map_err(|_| core::fmt::Error)),
            3 => (l.pick("Електроди", "Electrodes"), write!(t, "{}", s.size.name(l))),
            4 => (l.pick("Звук", "Sound"), write!(t, "{}", l.volume(s.sound))),
            6 => (l.pick("Струм іде", "Current goes"), write!(t, "{}", if s.inner { l.pick("в імітацію тіла", "into a mock body") } else { l.pick("в електроди", "to electrodes") })),
            7 => (l.pick("Сигнал м'яза", "Muscle signal"), write!(t, "{}", if s.can_listen { l.pick("почати", "start") } else { l.pick("немає входу", "no input") })),
            _ => (l.pick("Мова", "Language"), write!(t, "{}", l.pick("Українська", "English"))),
        };
        text(d, &HEAD, name, 12, y + 11, Left, ink)?;
        text(d, &HEAD, &t, 308, y + 11, Right, ink)?;
    }
    text(d, &BODY, l.pick("Ручка: змінити   Меню: вийти", "Knob: change   Menu: exit"), 160, 224, Mid, DIM)
}

#[cfg(test)]
mod tests {
    use super::*;
    use u8g2_fonts::types::VerticalPosition::Center;

    fn fits(font: &FontRenderer, s: &str, max: u32) {
        let r = font.get_rendered_dimensions(s, Point::zero(), Center);
        let r = r.unwrap_or_else(|e| panic!("{s:?}: {e:?}"));
        let w = r.bounding_box.map_or(0, |b| b.size.width);
        assert!(w <= max, "{s:?} is {w} px, room for {max}");
    }

    #[test]
    fn every_string_has_glyphs_and_fits() {
        for l in Lang::ALL {
            for w in Why::ALL {
                fits(&HEAD, l.why(*w), 312);
            }
            for s in State::ALL {
                fits(&HEAD, l.state(*s), 190);
            }
            for m in Mode::ALL {
                fits(&HEAD, l.mode(m), 312);
                fits(&BODY, l.group(m.group()), 312);
            }
            for v in Volume::ALL {
                fits(&HEAD, l.volume(v), 200);
            }
            for s in crate::Size::ALL {
                fits(&LARGE, s.name(l), 312);
                fits(&HEAD, s.name(l), 180);
            }
            for s in Step::ALL {
                fits(&HEAD, l.step(s), 312);
            }
            for w in l.warnings() {
                fits(&BODY, w, 286);
            }
        }
        fits(&LARGE, "Біорезонатор", 312);
        fits(&LARGE, "65535 мкВ", 200);
        fits(&HUGE, "30.0", 140);
        fits(&HUGE, "000 000", 312);
    }
}
