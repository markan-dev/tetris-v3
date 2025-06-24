use crate::Vec2I;
use crate::block::BlockPoints;
use crate::constants::{BLOCK_SIZE, BLOCKS_COUNT};

pub struct GameConfig {
    pub block_points: BlockPoints<BLOCK_SIZE, BLOCKS_COUNT>,
    pub initial_block_position: Vec2I,
}
