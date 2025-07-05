use tetris_backend::core::features::block::{BlockPoints, BlockShape};
use tetris_backend::core::{Vec2I, points};

pub const BLOCK_CUBE_C: usize = 4;

pub const BLOCK_C: usize = 7;

pub const BLOCK_SHAPES: [BlockShape<BLOCK_CUBE_C>; BLOCK_C] = [
    BlockShape::new(points![(-1, 0), (0, 0), (1, 0), (2, 0)], Vec2I::RIGHT),
    BlockShape::new(points![(0, -1), (1, -1), (0, 0), (1, 0)], Vec2I::UP),
    BlockShape::new(points![(-1, -1), (0, -1), (0, 0), (1, 0)], Vec2I::ZERO),
    BlockShape::new(points![(0, -1), (1, -1), (-1, 0), (0, 0)], Vec2I::ZERO),
    BlockShape::new(points![(0, -1), (-1, 0), (0, 0), (1, 0)], Vec2I::ZERO),
    BlockShape::new(points![(-1, -1), (-1, 0), (0, 0), (1, 0)], Vec2I::ZERO),
    BlockShape::new(points![(1, -1), (-1, 0), (0, 0), (1, 0)], Vec2I::ZERO),
];

pub const BLOCK_POINTS: BlockPoints<BLOCK_CUBE_C, BLOCK_C> =
    BlockPoints::new(&BLOCK_SHAPES);
