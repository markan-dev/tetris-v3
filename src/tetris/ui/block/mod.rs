use crate::core::Vec2I;
use crate::core::block::BlockRange;
use crate::ui::BlockId;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct UiBlock<const N: usize> {
    pub id: BlockId,
    pub points: [Vec2I; N],
    pub range: BlockRange,
}

impl<const N: usize> UiBlock<N> {
    #[must_use]
    pub const fn new(
        id: BlockId,
        points: [Vec2I; N],
        range: BlockRange,
    ) -> Self {
        Self { id, points, range }
    }
}
