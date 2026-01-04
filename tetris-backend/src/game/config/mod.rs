use tetris_core::game::block::BlockPoints;
use tetris_core::math::Vec2I;

#[derive(Debug, Clone)]
pub struct GameConfig<'a, const BLOCK_CUBE_C: usize, const BLOCK_C: usize> {
    pub block_points: &'a BlockPoints<BLOCK_CUBE_C, BLOCK_C>,
    pub initial_block_pos: Vec2I,
}
