#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum GameState {
    Initialized,
    InProgress,
    Paused,
    Ended,
}
