use crate::core::Vec2I;
use crate::prelude::BlockId;

#[derive(Clone)]
pub struct UiBlock<const N: usize> {
    pub points: [Vec2I; N],
    pub id: BlockId,
}

impl<const N: usize> UiBlock<N> {
    #[must_use]
    pub const fn new(points: [Vec2I; N], id: BlockId) -> Self {
        Self { points, id }
    }
}
