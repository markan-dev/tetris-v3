#![no_std]
#![feature(
    const_cmp,
    const_clone,
    const_convert,
    const_destruct,
    const_index,
    const_ops,
    const_trait_impl,
    derive_const
)]

mod app;
mod board;
mod game;
mod game_status;
mod input_event;
mod keyboard;
mod level_computer;
mod macros;
mod points;
mod score_computer;
mod scored_action;
mod tick_duration_computer;
mod time;
mod timer;
mod ui;

pub use app::*;
pub use board::*;
pub use game::*;
pub use game_status::*;
pub use input_event::*;
pub use keyboard::*;
pub use level_computer::*;
pub use points::*;
pub use score_computer::*;
pub use scored_action::*;
pub use tick_duration_computer::*;
pub use time::*;
pub use timer::*;
pub use ui::*;

pub mod block;
pub mod math;

pub extern crate arrayvec;
