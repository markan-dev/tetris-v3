use tetris_core::Vec2I;
use tetris_core::features::block::BlockPoints;

#[derive(Debug, Clone)]
pub struct GameConfig<const BLOCK_CUBE_C: usize, const BLOCK_C: usize> {
    pub block_points: BlockPoints<BLOCK_CUBE_C, BLOCK_C>,
    pub initial_block_position: Vec2I,
}
