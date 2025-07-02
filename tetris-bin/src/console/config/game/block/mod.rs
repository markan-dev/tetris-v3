use tetris_backend::core::features::block::{BlockPoints, BlockShape};
use tetris_backend::core::{Vec2I, points};

pub const BLOCK_CUBE_COUNT: usize = 4;

pub const BLOCK_COUNT: usize = 7;

pub const BLOCK_SHAPES: [BlockShape<BLOCK_CUBE_COUNT>; BLOCK_COUNT] = [
    BlockShape::new(points![(-1, 0), (0, 0), (1, 0), (2, 0)], Vec2I::RIGHT),
    BlockShape::new(points![(0, -1), (1, -1), (0, 0), (1, 0)], Vec2I::UP),
    BlockShape::new(points![(-1, -1), (0, -1), (0, 0), (1, 0)], Vec2I::ZERO),
    BlockShape::new(points![(0, -1), (1, -1), (-1, 0), (0, 0)], Vec2I::ZERO),
    BlockShape::new(points![(0, -1), (-1, 0), (0, 0), (1, 0)], Vec2I::ZERO),
    BlockShape::new(points![(-1, -1), (-1, 0), (0, 0), (1, 0)], Vec2I::ZERO),
    BlockShape::new(points![(1, -1), (-1, 0), (0, 0), (1, 0)], Vec2I::ZERO),
];

pub const BLOCK_POINTS: BlockPoints<BLOCK_CUBE_COUNT, BLOCK_COUNT> =
    BlockPoints::new(&BLOCK_SHAPES);
