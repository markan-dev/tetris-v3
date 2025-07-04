use tetris_core::Vec2I;

#[derive(Debug, Clone)]
pub struct GameCache<const N: usize> {
    pub falling_block: [Vec2I; N],
}

impl<const N: usize> Default for GameCache<N> {
    fn default() -> Self {
        Self {
            falling_block: [(); N].map(|()| Vec2I::ZERO),
        }
    }
}
