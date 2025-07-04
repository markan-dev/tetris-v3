use tetris_core::Vec2I;
use tetris_core::features::block::BlockPoints;

#[derive(Debug, Clone)]
pub struct GameConfig<const BLOCK_CUBE_COUNT: usize, const BLOCK_COUNT: usize> {
    pub block_points: BlockPoints<BLOCK_CUBE_COUNT, BLOCK_COUNT>,
    pub initial_block_position: Vec2I,
}
