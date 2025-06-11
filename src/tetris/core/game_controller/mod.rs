mod r#impl;
pub mod time;

pub use r#impl::*;

use crate::core::game::state::GameStats;

pub trait GameController {
    type Action;

    fn play(&mut self) -> GameStats;
}
