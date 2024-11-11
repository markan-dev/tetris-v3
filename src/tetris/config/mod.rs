pub(crate) use block::*;
pub(crate) use board::*;
pub(crate) use game::*;

use super::{create_points, BlockName, BlockPoints, BlockShape, Vector2I};

mod block;
mod board;
mod game;

pub struct Config<const S: usize, const N: usize> {
    pub game: GameConfig<S, N>,
    pub board: BoardConfig,
    pub block: BlockConfig,
    pub next_blocks_count: usize,
}

pub const CONFIG: Config<4, 7> = Config {
    game: GameConfig {
        block_names: [
            BlockName::I,
            BlockName::J,
            BlockName::O,
            BlockName::Z,
            BlockName::S,
            BlockName::T,
            BlockName::L,
        ],
        block_points: BlockPoints::new([
            BlockShape::new(
                create_points([(-1, 0), (0, 0), (1, 0), (2, 0)]),
                Some(Vector2I::new(1, 0)),
            ),
            BlockShape::new(
                create_points([(0, -1), (1, -1), (0, 0), (1, 0)]),
                Some(Vector2I::new(0, -1)),
            ),
            BlockShape::new(
                create_points([(-1, -1), (0, -1), (0, 0), (1, 0)]),
                None,
            ),
            BlockShape::new(
                create_points([(0, -1), (1, -1), (-1, 0), (0, 0)]),
                None,
            ),
            BlockShape::new(
                create_points([(0, -1), (-1, 0), (0, 0), (1, 0)]),
                None,
            ),
            BlockShape::new(
                create_points([(-1, -1), (-1, 0), (0, 0), (1, 0)]),
                None,
            ),
            BlockShape::new(
                create_points([(1, -1), (-1, 0), (0, 0), (1, 0)]),
                None,
            ),
        ]),
        initial_block_position: Vector2I::new(4, 1),
    },
    block: BlockConfig { size: 4, count: 7 },
    board: BoardConfig {
        width: 10,
        height: 20,
    },
    next_blocks_count: 3,
};
