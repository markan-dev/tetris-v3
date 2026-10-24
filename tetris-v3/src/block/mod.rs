mod bag;
mod points;
mod queue;

pub use bag::*;
pub use points::*;
pub use queue::*;

use crate::math::{Point, Translate};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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

const impl Translate for Block {
    fn translated(self, offset: Point) -> Self {
        Self {
            position: self.position + offset,
            ..self
        }
    }
}
