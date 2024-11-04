pub(crate) use bag::*;
pub(crate) use board::*;
pub(crate) use game::*;

use super::{BlockName, BlockPoints, BlockShape, Vector2I};

mod bag;
mod board;
mod game;

pub struct Config<const S: usize, const N: usize> {
    pub game: GameConfig<S, N>,
    pub bag: BagConfig<N>,
    pub board: BoardConfig,
}

pub const CONFIG: Config<4, 7> = Config {
    game: GameConfig::new(
        BlockPoints::new([
            BlockShape::new(
                Vector2I::create_points([(-1, 0), (0, 0), (1, 0), (2, 0)]),
                Some(Vector2I::new(1, 0)),
            ),
            BlockShape::new(
                Vector2I::create_points([(0, -1), (1, -1), (0, 0), (1, 0)]),
                Some(Vector2I::new(0, -1)),
            ),
            BlockShape::new(
                Vector2I::create_points([(-1, -1), (0, -1), (0, 0), (1, 0)]),
                None,
            ),
            BlockShape::new(
                Vector2I::create_points([(0, -1), (1, -1), (-1, 0), (0, 0)]),
                None,
            ),
            BlockShape::new(
                Vector2I::create_points([(0, -1), (-1, 0), (0, 0), (1, 0)]),
                None,
            ),
            BlockShape::new(
                Vector2I::create_points([(-1, -1), (-1, 0), (0, 0), (1, 0)]),
                None,
            ),
            BlockShape::new(
                Vector2I::create_points([(1, -1), (-1, 0), (0, 0), (1, 0)]),
                None,
            ),
        ]),
        Vector2I::new(4, 1),
    ),
    bag: BagConfig {
        block_names: [
            BlockName::I,
            BlockName::J,
            BlockName::O,
            BlockName::Z,
            BlockName::S,
            BlockName::T,
            BlockName::L,
        ],
    },
    board: BoardConfig {
        width: 10,
        height: 20,
    },
};
