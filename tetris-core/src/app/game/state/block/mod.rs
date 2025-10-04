use crate::app::game::block::BlockId;
use crate::math::Vec2I;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockState {
    pub id: BlockId,
    pub position: Vec2I,
    pub rotation: usize,
    pub ghost_offset: i16,
}

impl BlockState {
    #[must_use]
    pub const fn new(id: BlockId, position: Vec2I) -> Self {
        Self {
            id,
            position,
            ghost_offset: 0,
            rotation: 0,
        }
    }
}
