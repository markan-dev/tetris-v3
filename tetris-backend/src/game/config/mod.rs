use tetris_core::Vec2I;
use tetris_core::block::BlockPoints;

pub struct GameConfig<const BLOCK_SIZE: usize, const BLOCK_COUNT: usize> {
    pub block_points: BlockPoints<BLOCK_SIZE, BLOCK_COUNT>,
    pub initial_block_position: Vec2I,
}
