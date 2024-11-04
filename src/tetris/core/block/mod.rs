pub(crate) use name::*;
pub(crate) use points::*;
pub(crate) use shape::*;

use super::Vector2I;

pub(crate) mod name;
pub(crate) mod points;
pub(crate) mod shape;

#[derive(Debug, PartialEq, Eq, Clone, Copy, Default)]
pub struct Block {
    pub name: BlockName,
    pub position: Vector2I,
    pub rotation: usize,
}

impl Block {
    pub fn new(name: BlockName, position: Vector2I) -> Self {
        Self {
            name,
            position,
            ..Self::default()
        }
    }
}
