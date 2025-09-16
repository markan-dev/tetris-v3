mod block_change;

pub use block_change::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameEvent {
    Status,
    HoldBlock,
    Board,
    CurBlock,
    GhostOffset,
    BlockQueue,
    Score,
    Level,
    Lines,
    Points,
}
