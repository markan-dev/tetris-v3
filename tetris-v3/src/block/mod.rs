mod block_bag;
mod block_points;
mod block_queue;

pub use block_bag::*;
pub use block_points::*;
pub use block_queue::*;

use crate::math::Point;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Block {
    pub id: BlockId,
    pub position: Point,
    pub rotation: usize,
}

impl Block {
    #[must_use]
    pub const fn new(id: BlockId, position: Point, rotation: usize) -> Self {
        Self {
            id,
            position,
            rotation,
        }
    }
}
