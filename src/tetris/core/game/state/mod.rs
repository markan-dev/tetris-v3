pub(crate) use name::*;
pub(crate) use stats::*;

mod name;
mod stats;

pub struct GameState {
    pub name: GameStateName,
    pub stats: GameStats,
}

impl GameState {
    pub fn new(level: usize) -> Self {
        Self {
            name: GameStateName::Initialized,
            stats: GameStats { level, score: 0 },
        }
    }
}
