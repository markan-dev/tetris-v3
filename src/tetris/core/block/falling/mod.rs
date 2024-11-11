use std::default;

use crate::tetris::Vector2I;

use super::BlockName;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct FallingBlock<const N: usize> {
    pub name: BlockName,
    pub points: [Vector2I; N],
    pub position: Vector2I,
    pub rotation: usize,
}

impl<const N: usize> Default for FallingBlock<N> {
    fn default() -> Self {
        Self {
            name: BlockName::default(),
            points: [Vector2I::ZERO; N],
            position: Vector2I::ZERO,
            rotation: 0,
        }
    }
}
