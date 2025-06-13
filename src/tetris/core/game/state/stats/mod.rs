use crate::core::game::state::GameState;

#[derive(Debug, PartialEq, Eq)]
pub struct GameStats {
    pub level: u64,
    pub score: u64,
}

impl GameStats {
    #[must_use]
    pub const fn new(level: u64, score: u64) -> Self {
        Self { level, score }
    }
}

impl From<&GameState> for GameStats {
    fn from(value: &GameState) -> Self {
        Self::new(value.level, value.score)
    }
}
