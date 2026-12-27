//! Bioresonator firmware for the WeAct STM32G431CBU6.
//!
//! Two priorities, nothing else:
//! * `control` runs from an interrupt every millisecond. It owns the output
//!   stage, the buttons, the watchdog and the "alive" signal.
//! * Everything slow (screen, SD card, Bluetooth, flash) runs in the main
//!   thread and can be interrupted at any point.
//!
//! All decisions are made by `bioreso_core::Engine`, which is tested on a PC.
#![no_std]
#![no_main]

mod board;
mod journal;
mod output;
mod panel;
mod storage;

use bioreso_core::{
    analog,
    protocol::{encode_reading, CommandError, LineReader, Reply},
    screen::{Page, Screen},
    Engine, Settings, State, Status,
};
use board::Board;
use core::{
    cell::RefCell,
    sync::atomic::{AtomicU32, Ordering},
};
use embassy_executor::{InterruptExecutor, Spawner};
use embassy_futures::select::{select, Either};
use embassy_stm32::{
    bind_interrupts,
    gpio::{Level, Output, Speed},
    interrupt::{self, InterruptExt, Priority},
    rcc,
    rng::{self, Rng},
    spi::{self, Spi},
    time::mhz,
    usart::{self, BufferedUart},
    wdg::IndependentWatchdog,
};
use embassy_sync::{
    blocking_mutex::{raw::CriticalSectionRawMutex, Mutex},
    signal::Signal,
};
use embassy_time::{with_timeout, Delay, Duration, Instant, Ticker, Timer};
use embedded_hal_bus::spi::ExclusiveDevice;
use embedded_io_async::{Read, Write};
use static_cell::{ConstStaticCell, StaticCell};

bind_interrupts!(struct Irqs {
    USART3 => usart::BufferedInterruptHandler<embassy_stm32::peripherals::USART3>;
    RNG => rng::InterruptHandler<embassy_stm32::peripherals::RNG>;
});

static ENGINE: Mutex<CriticalSectionRawMutex, RefCell<Option<Engine>>> = Mutex::new(RefCell::new(None));
static UNSAVED: Signal<CriticalSectionRawMutex, Settings> = Signal::new();
/// Last sign of life from the main thread, in milliseconds.
static UI_ALIVE_MS: AtomicU32 = AtomicU32::new(0);
const UI_STALL_MS: u32 = 5_000;

static CONTROL: InterruptExecutor = InterruptExecutor::new();

/// UART4 is not used by the board; its interrupt only carries the executor.
#[embassy_stm32::interrupt]
unsafe fn UART4() {
    CONTROL.on_interrupt()
}

fn engine<R>(f: impl FnOnce(&mut Engine, u64) -> R) -> R {
    ENGINE.lock(|cell| {
        let mut slot = cell.borrow_mut();
        // Filled in `main` before any task starts.
        f(slot.as_mut().unwrap(), Instant::now().as_micros())
    })
}

fn snapshot() -> (Page, Status, u64) {
    engine(|e, now| (e.page(), e.status(now), now))
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let mut config = embassy_stm32::Config::default();
    {
        use rcc::*;
        // 16 MHz / 4 * 72 / 2 = 144 MHz from the internal oscillator.
        config.rcc.pll = Some(Pll {
            source: PllSource::HSI,
            prediv: PllPreDiv::DIV4,
            mul: PllMul::MUL72,
            divp: None,
            divq: None,
            divr: Some(PllRDiv::DIV2),
        });
        config.rcc.sys = Sysclk::PLL1_R;
        config.rcc.mux.adc12sel = mux::Adcsel::SYS;
    }
    let board = Board::new(embassy_stm32::init(config));

    // Outputs first: until this line only the 10 kΩ resistors hold them low.
    let stage = output::Stage::new(board.output);
    let panel = panel::Panel::new(board.panel);
    let (mut storage, settings) = storage::Storage::open(board.flash);
    let mut brain = Engine::new(settings, board::VERSION);
    if board::STRONG_RANGE_TESTED {
        brain.release_strong_range();
    }
    if !board::SELF_CHECK {
        brain.skip_self_check();
    }
    ENGINE.lock(|cell| cell.replace(Some(brain)));

    let watchdog = IndependentWatchdog::new(board.watchdog, 10_000);
    // Bluetooth bytes may wait for the end of a pulse, never the reverse.
    interrupt::USART3.set_priority(Priority::P7);
    interrupt::UART4.set_priority(Priority::P6);
    let fast = CONTROL.start(interrupt::UART4);
    fast.spawn(control(stage, panel, watchdog).unwrap());

    spawner.spawn(bluetooth(board.bluetooth, board.random).unwrap());
    spawner.spawn(slow(board.display, board.card).unwrap());
    loop {
        let settings = UNSAVED.wait().await;
        storage.save(&settings);
    }
}

#[embassy_executor::task]
async fn control(mut stage: output::Stage, mut panel: panel::Panel, mut watchdog: IndependentWatchdog<'static, embassy_stm32::peripherals::IWDG>) {
    watchdog.unleash();
    let mut tick = Ticker::every(Duration::from_millis(1));
    // Four readings a millisecond, averaged: the amplifier's filter is gentle,
    // and one reading would fold faster noise into the signal.
    let mut heard = (0u32, 0u32);
    loop {
        if engine(|e, _| e.listening()) {
            for _ in 0..3 {
                Timer::after_micros(250).await;
                heard = (heard.0 + stage.muscle().unwrap_or(0) as u32, heard.1 + 1);
            }
        }
        tick.next().await;
        if heard.1 > 0 {
            let sum = heard.0 + stage.muscle().unwrap_or(0) as u32;
            let uv = analog::muscle_uv(sum as f32 / (heard.1 + 1) as f32);
            engine(|e, _| e.heard(uv));
            heard = (0, 0);
        }
        let sense = stage.sense();
        let button = panel.button();
        let clicks = panel.clicks();
        let (pulse, electrodes) = engine(|e, now| {
            // A press stops the output before anything else is considered.
            if let Some(b) = button {
                e.button(b, now);
            }
            if clicks != 0 {
                e.rotate(clicks, now);
            }
            e.tick(sense, now);
            (e.next_pulse(now), e.electrodes_on())
        });
        stage.connect(electrodes);
        // The lock is free again: the pulse itself may take 0.7 ms.
        let sample = pulse.map(|p| (p, stage.emit(p)));
        let (sound, on, healthy) = engine(|e, now| {
            if let Some((p, s)) = sample {
                e.measured(p, s, now);
            }
            if let Some(s) = e.take_unsaved() {
                UNSAVED.signal(s);
            }
            (e.take_sound(), e.output_on(), e.healthy())
        });
        panel.sound(sound, on);
        // At once, not in the next round: a fault may have been found just now.
        if !on {
            stage.connect(false);
        }
        if healthy {
            stage.beat();
        }

        // If the main thread hangs, let the watchdog restart everything.
        let now_ms = Instant::now().as_millis() as u32;
        if now_ms.wrapping_sub(UI_ALIVE_MS.load(Ordering::Relaxed)) < UI_STALL_MS {
            watchdog.pet();
        }
    }
}

/// Screen and SD card share a task: both block, neither is urgent.
#[embassy_executor::task]
async fn slow(d: board::Display, card: board::Card) {
    static BUFFER: ConstStaticCell<[u8; 512]> = ConstStaticCell::new([0; 512]);
    let mut config = spi::Config::default();
    config.frequency = mhz(18);
    let bus = Spi::new_blocking(d.spi, d.sck, d.mosi, d.miso, config);
    let cs = Output::new(d.cs, Level::High, Speed::VeryHigh);
    let Ok(device) = ExclusiveDevice::new_no_delay(bus, cs);
    let dc = Output::new(d.dc, Level::Low, Speed::VeryHigh);
    let interface = mipidsi::interface::SpiInterface::new(device, dc, BUFFER.take());
    use mipidsi::options::{ColorOrder, Orientation, Rotation};
    if let Some(reset) = d.reset {
        // Low for a moment, then time to wake up. Without the pin the display
        // gets a reset command instead, which `init` always sends.
        let mut reset = Output::new(reset, Level::Low, Speed::Low);
        Timer::after_millis(1).await;
        reset.set_high();
        core::mem::forget(reset);
        Timer::after_millis(120).await;
    }
    let mut display = mipidsi::Builder::new(mipidsi::models::ILI9341Rgb565, interface)
        .color_order(ColorOrder::Bgr)
        .orientation(Orientation::new().rotate(Rotation::Deg90).flip_horizontal())
        .init(&mut Delay)
        .ok();

    static JOURNAL: StaticCell<Option<journal::Journal>> = StaticCell::new();
    let journal = JOURNAL.init(journal::Journal::new(card));
    let mut screen = Screen::new();
    let mut tick = Ticker::every(Duration::from_millis(100));
    loop {
        let (page, status, now) = snapshot();
        if let Some(display) = display.as_mut() {
            let _ = screen.draw(display, page, &status, now);
        }
        if let Some(journal) = journal.as_mut() {
            journal.record(&status, (now / 1_000_000) as u32);
        }
        UI_ALIVE_MS.store(Instant::now().as_millis() as u32, Ordering::Relaxed);
        tick.next().await;
    }
}

#[embassy_executor::task]
async fn bluetooth(p: board::Bluetooth, random: embassy_stm32::Peri<'static, embassy_stm32::peripherals::RNG>) {
    static TX: ConstStaticCell<[u8; 256]> = ConstStaticCell::new([0; 256]);
    static RX: ConstStaticCell<[u8; 128]> = ConstStaticCell::new([0; 128]);
    let mut config = usart::Config::default();
    config.baudrate = board::BLUETOOTH_BAUD;
    let Ok(uart) = BufferedUart::new(p.uart, p.rx, p.tx, TX.take(), RX.take(), Irqs, config) else {
        return;
    };
    let (mut tx, mut rx) = uart.split();
    let mut reader = LineReader::new();
    let mut dice = Rng::new(random, Irqs);
    let mut tick = Ticker::every(Duration::from_millis(100));
    let mut turn = 0u8;
    let mut heard: Option<Instant> = None;
    let mut chunk = [0u8; 32];
    loop {
        match select(rx.read(&mut chunk), tick.next()).await {
            Either::First(Ok(n)) => {
                for byte in &chunk[..n] {
                    let Some(line) = reader.push(*byte) else { continue };
                    // The module's own messages start with a plus sign.
                    if line.starts_with('+') {
                        continue;
                    }
                    // Only a request for a code needs chance. A generator that
                    // fails must not lead to a code that can be guessed.
                    let mut seed = [0; 8];
                    let asks = line.starts_with("HELLO:");
                    let rolled = !asks || matches!(with_timeout(Duration::from_millis(50), dice.async_fill_bytes(&mut seed)).await, Ok(Ok(())));
                    let reply = if rolled {
                        engine(|e, now| e.line(&line, u64::from_le_bytes(seed), now))
                    } else {
                        Reply::Refused(CommandError::Blocked)
                    };
                    if !asks && reply.trusted() {
                        heard = Some(Instant::now());
                    }
                    if let Some(out) = reply.encode() {
                        send(&mut tx, &out).await;
                    }
                }
            }
            // Noise on the line; the reader drops the damaged command.
            Either::First(Err(_)) => {}
            Either::Second(()) => {
                // Silent until the paired phone speaks, so the module never sees text
                // it could take for a setting.
                if heard.is_some_and(|t| t.elapsed() < Duration::from_secs(3)) {
                    // A whole status twice a second, and only the reading in between.
                    turn = (turn + 1) % 5;
                    let (_, status, _) = snapshot();
                    if turn == 0 {
                        send(&mut tx, &status.encode()).await;
                    } else if let Some(r) = status.muscle {
                        send(&mut tx, &encode_reading(&r)).await;
                    }
                }
            }
        }
    }
}

async fn send(tx: &mut impl Write, line: &str) {
    let _ = tx.write_all(line.as_bytes()).await;
    let _ = tx.write_all(b"\n").await;
}

const _: () = {
    // The states the output may be on in; a new one must be thought about.
    assert!(State::ALL.len() == 7);
};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    cortex_m::interrupt::disable();
    output::kill();
    // The watchdog restarts the device; the output stays off meanwhile.
    loop {
        cortex_m::asm::nop();
    }
}
