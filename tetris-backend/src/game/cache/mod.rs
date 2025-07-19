use tetris_core::Vec2I;

#[derive(Debug, Clone)]
pub struct GameCache<const N: usize> {
    pub block_points: [Vec2I; N],
}

impl<const N: usize> Default for GameCache<N> {
    fn default() -> Self {
        Self {
            block_points: [Vec2I::ZERO; N],
        }
    }
}
