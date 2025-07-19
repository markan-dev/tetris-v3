use crate::game::GameState;

#[derive(Debug, Clone, PartialEq, Eq)]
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

impl<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
> From<&GameState<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C>>
    for GameStats
{
    fn from(
        value: &GameState<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C>,
    ) -> Self {
        Self::new(*value.level.get(), *value.score.get())
    }
}
