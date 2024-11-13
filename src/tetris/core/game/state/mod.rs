#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum GameState {
    Initialized,
    Active,
    Paused,
    Ended,
}
