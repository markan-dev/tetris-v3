#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum GameStatus {
    Initialized,
    Active,
    Paused,
    Ended,
}
