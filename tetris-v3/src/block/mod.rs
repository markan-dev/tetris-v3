mod bag;
mod points;
mod queue;

pub use bag::*;
pub use points::*;
pub use queue::*;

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
