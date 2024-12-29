use name::GameStateName;
use stats::GameStats;

pub(crate) mod name;
pub(crate) mod stats;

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
