mod r#impl;

pub use r#impl::*;

use super::game::GameStats;

pub trait GameController {
    fn play(&mut self) -> &GameStats;
}
