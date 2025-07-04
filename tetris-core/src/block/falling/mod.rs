use super::BlockId;
use crate::Vec2I;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FallingBlock {
    pub id: BlockId,
    pub position: Vec2I,
    pub rotation: usize,
    pub ghost_y_offset: Option<u8>,
}

impl FallingBlock {
    #[must_use]
    pub const fn new(
        id: BlockId,
        position: Vec2I,
        rotation: usize,
        ghost_y_offset: Option<u8>,
    ) -> Self {
        Self {
            id,
            position,
            rotation,
            ghost_y_offset,
        }
    }
}
