mod block_change;

pub use block_change::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameStateEvent {
    StatusChanged,
    HoldBlockChanged,
    ScoreChanged,
    LevelChanged,
    BlockGenerated,
    BlockRotated,
    BlockMoved,
    BlockDropped,
    BlockSoftDropped,
    BlockHardDropped,
    BlockPlaced,
    LinesCreated,
    PointsScored,
}
