//! Shared brain of the bioresonator.
//!
//! Everything that decides *whether* and *how much* current flows lives here,
//! free of hardware, so the same code runs in the STM32 firmware, in the phone
//! app's demo and in ordinary `cargo test`.
#![cfg_attr(not(feature = "sim"), no_std)]
#![forbid(unsafe_code)]

pub mod analog;
pub mod board;
pub mod electrode;
pub mod engine;
pub mod limits;
pub mod modes;
pub mod muscle;
pub mod pairing;
pub mod protocol;
pub mod screen;
pub mod settings;
#[cfg(feature = "sim")]
pub mod sim;
pub mod sound;
pub mod text;

pub use board::Board;
pub use electrode::Size;
pub use engine::{Button, Engine, Fault, Pulse, Sample, Sense, State, Why};
pub use modes::{Group, Mode};
pub use protocol::{Command, CommandError, Status};
pub use settings::Settings;
pub use sound::{Sound, Volume};
pub use text::Lang;
