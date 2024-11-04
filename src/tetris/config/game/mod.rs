use crate::tetris::{BlockPoints, Vector2I};

pub struct GameConfig<const S: usize, const N: usize> {
    pub block_points: BlockPoints<S, N>,
    pub initial_block_position: Vector2I,
}

impl<const S: usize, const N: usize> GameConfig<S, N> {
    pub const fn new(
        block_points: BlockPoints<S, N>,
        initial_block_position: Vector2I,
    ) -> Self {
        Self {
            block_points,
            initial_block_position,
        }
    }
}
