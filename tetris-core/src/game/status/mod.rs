#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameStatus {
    #[default]
    Initialized,
    Active,
    Paused,
    Ended,
}
