mod blocks;
mod options;
mod stats;
mod status;

pub use blocks::*;
pub use options::*;
pub use stats::*;
pub use status::*;

#[derive(Debug, PartialEq, Eq)]
pub struct GameState {
    pub level: usize,
    pub score: usize,
    pub is_finished: bool,
    pub ghost_enabled: bool,
}

impl GameState {
    #[must_use]
    pub const fn new(options: &GameOptions) -> Self {
        Self {
            level: options.initial_level,
            score: 0,
            is_finished: false,
            ghost_enabled: options.ghost_enabled,
        }
    }
}
