mod block_change;

pub use block_change::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameStateEvent {
    StatusChanged,
    ScoreChanged,
    LevelChanged,
    LinesChanged,
    HoldBlockChanged,
    BlockGenerated,
    Rotated,
    Moved,
    SoftDropped,
    HardDropped,
}
