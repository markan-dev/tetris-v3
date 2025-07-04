mod blocks;

use core::time::Duration;

pub use blocks::*;
use tetris_core::TickTimer;
use tetris_core::game::GameStatus;

use crate::game::GameOptions;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameState {
    pub status: GameStatus,
    pub level: u64,
    pub score: u64,
    pub lines: u64,
    pub initial_level: u64,
    pub tick_timer: TickTimer,
    pub ghost_enabled: bool,
}

impl GameState {
    #[must_use]
    pub const fn new(options: GameOptions) -> Self {
        let GameOptions {
            initial_level,
            ghost_enabled,
        } = options;
        Self {
            status: GameStatus::Initialized,
            level: initial_level,
            score: 0,
            lines: 0,
            initial_level,
            tick_timer: TickTimer::new(Duration::ZERO),
            ghost_enabled,
        }
    }
}
