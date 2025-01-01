use name::GameStateName;
use stats::GameStats;

pub mod name;
pub mod stats;

pub struct GameState {
    pub name: GameStateName,
    pub stats: GameStats,
}

impl GameState {
    #[must_use]
    pub const fn new(level: usize) -> Self {
        Self {
            name: GameStateName::Initialized,
            stats: GameStats { level, score: 0 },
        }
    }
}
