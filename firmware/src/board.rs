//! Every pin, in one place. Follows "Карта пінів і BOM біорезонатора".
//!
//! To move a signal, change it here; the compiler refuses a pin that cannot
//! do the job. The only exceptions are the phase and trip pins, whose
//! alternate function is fixed in `output.rs`.
use bioreso_core::Board as Version;
use embassy_stm32::{gpio::{AnyPin, Level}, peripherals::*, Peri, Peripherals};

pub const VERSION: Version = if cfg!(feature = "board04") { Version::V04 } else { Version::V03 };

/// The 100 mA range of board 0.4 has only been simulated. Leave this at false
/// until the bench plan in `hardware/bench` has been passed on resistors, with
/// every protection seen to work. While it is false, the switch in the 100 mA
/// position keeps the output off.
pub const STRONG_RANGE_TESTED: bool = false;

/// Level of the trip line (PB12) that means "protection has fired".
/// ASSUMPTION: high. With the internal pull-up a broken wire also reads as a
/// trip. Must match the output of the 74HC74 that is wired to PB12.
pub const TRIP_LEVEL: Level = Level::High;

/// PB2 above this many ADC counts (about 1 V) means USB is plugged in.
/// The WeAct board has no divider of its own: this needs a wire from VBUS (anode
/// of D4) through 10k / 4.7k to PB2, giving about 1.6 V. Without it the pin floats
/// and the reading means nothing; if the wire breaks, it reads "no USB". So this
/// is a secondary protection only.
pub const USB_COUNTS: u16 = 1_240;

/// The board has a relay on PB6 and a load behind it (1 kΩ on board 0.3,
/// 470 Ω on board 0.4), and the firmware
/// checks the output stage on that load before every session. Set to false only
/// for a breadboard without them, and then use resistors only, never a body.
pub const SELF_CHECK: bool = true;
/// Factory speed of the JDY-23.
pub const BLUETOOTH_BAUD: u32 = 9_600;

pub struct Output {
    pub tim: Peri<'static, TIM1>,
    pub plus: Peri<'static, PA8>,
    pub minus: Peri<'static, PA9>,
    pub trip: Peri<'static, PB12>,
    pub dac: Peri<'static, DAC1>,
    pub level: Peri<'static, PA4>,
    pub adc_i: Peri<'static, ADC1>,
    pub current: Peri<'static, PA1>,
    pub battery: Peri<'static, PA2>,
    pub adc_v: Peri<'static, ADC2>,
    pub electrode_a: Peri<'static, PA0>,
    /// Sits on ADC1, unlike electrode A.
    pub electrode_b: Peri<'static, PA3>,
    pub rail: Peri<'static, PC4>,
    pub usb: Peri<'static, PB2>,
    pub alive: Peri<'static, PB5>,
    /// High connects the electrodes; low leaves the output on the load inside.
    pub relay: Peri<'static, PB6>,
    /// Muscle amplifier, board 0.4 only.
    pub muscle: Option<Peri<'static, PB1>>,
    /// High when the switch stands at 100 mA, board 0.4 only.
    pub range: Option<Peri<'static, PA10>>,
}

pub struct Panel {
    pub encoder: Peri<'static, TIM2>,
    pub encoder_a: Peri<'static, PA15>,
    pub encoder_b: Peri<'static, PB3>,
    /// Active low, pull-up.
    pub ok: Peri<'static, PC10>,
    /// Active low, pull-up.
    pub back: Peri<'static, PB7>,
    /// On the board itself: ACTIVE HIGH, pull-down.
    pub menu: Peri<'static, PC13>,
    pub piezo_tim: Peri<'static, TIM4>,
    pub piezo: Peri<'static, PB9>,
    pub led: Peri<'static, PC6>,
}

pub struct Display {
    pub spi: Peri<'static, SPI1>,
    pub sck: Peri<'static, PA5>,
    pub miso: Peri<'static, PA6>,
    pub mosi: Peri<'static, PA7>,
    pub cs: Peri<'static, PB0>,
    pub dc: Peri<'static, AnyPin>,
    /// Board 0.4 resets the display with a resistor and a capacitor.
    pub reset: Option<Peri<'static, AnyPin>>,
}

pub struct Card {
    pub spi: Peri<'static, SPI2>,
    pub sck: Peri<'static, PB13>,
    pub miso: Peri<'static, PB14>,
    pub mosi: Peri<'static, PB15>,
    pub cs: Peri<'static, PC11>,
}

pub struct Bluetooth {
    pub uart: Peri<'static, USART3>,
    pub tx: Peri<'static, PB10>,
    pub rx: Peri<'static, PB11>,
}

pub struct Board {
    pub output: Output,
    pub panel: Panel,
    pub display: Display,
    pub card: Card,
    pub bluetooth: Bluetooth,
    pub flash: Peri<'static, FLASH>,
    pub watchdog: Peri<'static, IWDG>,
    pub random: Peri<'static, RNG>,
}

impl Board {
    pub fn new(p: Peripherals) -> Board {
        // PB4 and PB6 are also USB-C pins with pull-downs of their own; embassy
        // switches those off unless asked to keep them.
        #[cfg(feature = "board04")]
        let (dc, reset, muscle, range) = (p.PB4.into(), None, Some(p.PB1), Some(p.PA10));
        #[cfg(not(feature = "board04"))]
        let (dc, reset, muscle, range) = (p.PB1.into(), Some(p.PA10.into()), None, None);
        Board {
            output: Output {
                tim: p.TIM1, plus: p.PA8, minus: p.PA9, trip: p.PB12,
                dac: p.DAC1, level: p.PA4,
                adc_i: p.ADC1, current: p.PA1, battery: p.PA2,
                adc_v: p.ADC2, electrode_a: p.PA0, electrode_b: p.PA3, rail: p.PC4, usb: p.PB2,
                alive: p.PB5, relay: p.PB6, muscle, range,
            },
            panel: Panel {
                encoder: p.TIM2, encoder_a: p.PA15, encoder_b: p.PB3,
                ok: p.PC10, back: p.PB7, menu: p.PC13,
                piezo_tim: p.TIM4, piezo: p.PB9, led: p.PC6,
            },
            display: Display { spi: p.SPI1, sck: p.PA5, miso: p.PA6, mosi: p.PA7, cs: p.PB0, dc, reset },
            card: Card { spi: p.SPI2, sck: p.PB13, miso: p.PB14, mosi: p.PB15, cs: p.PC11 },
            bluetooth: Bluetooth { uart: p.USART3, tx: p.PB10, rx: p.PB11 },
            flash: p.FLASH,
            watchdog: p.IWDG,
            random: p.RNG,
        }
    }
}
