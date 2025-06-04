use crate::core::Vec2I;
use crate::ui::BlockId;

#[derive(Clone)]
pub struct UiBlock<const N: usize> {
    pub id: BlockId,
    pub points: [Vec2I; N],
}

impl<const N: usize> UiBlock<N> {
    #[must_use]
    pub const fn new(id: BlockId, points: [Vec2I; N]) -> Self {
        Self { id, points }
    }
}
