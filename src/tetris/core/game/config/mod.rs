mod block;

pub use block::*;

use crate::core::Vec2I;

pub struct GameConfig<const S: usize, const N: usize> {
    pub block_points: BlockPoints<S, N>,
    pub initial_block_position: Vec2I,
    pub board_offset: u16,
}
