use crate::app::game::block::BlockId;
use crate::math::Vec2I;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlockState {
    pub id: BlockId,
    pub position: Vec2I,
    pub rotation: usize,
}

impl BlockState {
    #[must_use]
    pub const fn new(id: BlockId, position: Vec2I, rotation: usize) -> Self {
        Self {
            id,
            position,
            rotation,
        }
    }
}
