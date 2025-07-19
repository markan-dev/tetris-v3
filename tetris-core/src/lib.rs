#![no_std]

mod app;
mod board;
mod color_id;
mod cow;
mod event;
mod event_emitter;
mod observable;
mod range_for;
mod rect_i;
mod rect_u;
mod score_computer;
mod tick_timer;
mod time;
mod vec2_i;
mod vec2_u;

pub use app::*;
pub use board::*;
pub use color_id::*;
pub use cow::*;
pub use event::*;
pub use event_emitter::*;
pub use observable::*;
pub use rect_i::*;
pub use rect_u::*;
pub use score_computer::*;
pub use tick_timer::*;
pub use time::*;
pub use vec2_i::*;
pub use vec2_u::*;
pub mod block;
pub mod constants;
pub mod features;
pub mod game;
pub mod ui;
pub mod utils;

pub extern crate arrayvec;

#[cfg(test)]
extern crate std;

#[cfg(test)]
mod test;
