use crate::core::block::BlockPoints;
use crate::core::math::Point;

#[derive(Debug, Clone)]
pub struct GameConfig<const BLOCK_CUBE_C: usize, const BLOCK_C: usize> {
    pub block_points: BlockPoints<BLOCK_CUBE_C, BLOCK_C>,
    pub initial_block_position: Point,
    pub level: u64,
}
