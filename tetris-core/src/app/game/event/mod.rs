mod block_change;

use arrayvec::ArrayVec;
pub use block_change::*;

use crate::app::game::GameStatus;
use crate::app::game::block::BlockId;
use crate::app::game::score_computer::Points;

#[derive(Clone, Debug)]
pub enum GameEvent<
    'a,
    const BLOCK_CUBE_C: usize,
    const MAX_POINTS_C: usize,
    const BOARD_X: usize,
> {
    Status(GameStatus),
    HoldBlock(BlockId),
    Board(&'a [[BlockId; BOARD_X]]),
    CurBlock(BlockChange),
    GhostOffset(BlockId, u8),
    BlockQueue(&'a [BlockId]),
    Score(u64),
    Level(u64),
    Lines(u64, &'a ArrayVec<usize, BLOCK_CUBE_C>),
    Points(&'a ArrayVec<Points, MAX_POINTS_C>),
}
