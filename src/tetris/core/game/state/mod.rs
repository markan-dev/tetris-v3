mod blocks;
mod stats;
mod status;

use std::time::Duration;

pub use blocks::*;
pub use stats::*;
pub use status::*;

use crate::core::game::GameOptions;

#[derive(Debug, PartialEq, Eq)]
pub struct GameState {
    pub status: GameStatus,
    pub level: u32,
    pub score: u32,
    pub tick_duration: Duration,
    pub elapsed_time: Duration,
    pub ghost_enabled: bool,
}

impl GameState {
    #[must_use]
    pub const fn new(options: &GameOptions) -> Self {
        Self {
            status: GameStatus::Initialized,
            level: options.initial_level,
            score: 0,
            tick_duration: Duration::ZERO,
            elapsed_time: Duration::ZERO,
            ghost_enabled: options.ghost_enabled,
        }
    }
}
