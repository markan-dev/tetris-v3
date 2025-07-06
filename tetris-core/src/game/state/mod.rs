use crate::game::GameStatus;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameState2 {
    pub status: GameStatus,
    pub level: u64,
    pub score: u64,
}
