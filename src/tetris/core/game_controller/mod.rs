mod r#impl;

pub use r#impl::*;

use super::game::GameStats;

pub trait GameController {
    type Action;

    fn play(&mut self) -> &GameStats;
}
