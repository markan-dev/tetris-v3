mod block_bag;
mod block_points;
mod block_queue;

pub use block_bag::*;
pub use block_points::*;
pub use block_queue::*;

use crate::math::Vec2I;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Block {
    pub id: BlockId,
    pub position: Vec2I,
    pub rotation: usize,
}

impl Block {
    #[must_use]
    pub const fn new(id: BlockId, position: Vec2I, rotation: usize) -> Self {
        Self {
            id,
            position,
            rotation,
        }
    }
}
