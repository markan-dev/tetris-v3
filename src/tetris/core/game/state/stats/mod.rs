use crate::core::game::state::GameState;

#[derive(Debug, PartialEq, Eq)]
pub struct GameStats {
    pub level: u32,
    pub score: u32,
}

impl GameStats {
    #[must_use]
    pub const fn new(level: u32, score: u32) -> Self {
        Self { level, score }
    }
}

impl From<&GameState> for GameStats {
    fn from(value: &GameState) -> Self {
        Self::new(value.level, value.score)
    }
}
