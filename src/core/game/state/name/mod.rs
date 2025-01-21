#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum GameStateName {
    Initialized,
    Active,
    Paused,
    Ended,
}
