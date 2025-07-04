#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameStatus {
    Initialized,
    Active,
    Paused,
    Ended,
}
