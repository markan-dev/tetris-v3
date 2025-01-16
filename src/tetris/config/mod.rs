pub mod block;
pub mod board;
pub mod controller;
pub mod game;
pub mod score_computer;

use block::BlockConfig;
use board::BoardConfig;
use controller::ControllerConfig;
use crossterm::event::KeyCode;
use game::GameConfig;
use score_computer::ScoreComputerConfig;

use super::core::block::name::BlockName;
use super::core::block::points::BlockPoints;
use super::core::block::shape::BlockShape;
use super::core::utils::create_points;
use super::core::vector2i::Vector2I;
use super::input::map::controls::{Controls, KeyId};

pub struct Config<T: KeyId, const S: usize, const N: usize> {
    pub controller: ControllerConfig<T>,
    pub game: GameConfig<S, N>,
    pub score_computer: ScoreComputerConfig,
    pub board: BoardConfig,
    pub block: BlockConfig,
}

pub const CONFIG: Config<KeyCode, 4, 7> = Config {
    controller: ControllerConfig {
        input_keys: Controls {
            move_left: KeyCode::Left,
            soft_drop: KeyCode::Down,
            move_right: KeyCode::Right,
            rotate_right: KeyCode::Up,
            rotate_left: KeyCode::Char('z'),
            hard_drop: KeyCode::Char('x'),
            locking_hard_drop: KeyCode::Char(' '),
            hold: KeyCode::Char('c'),
            play: KeyCode::Enter,
            pause: KeyCode::Char('p'),
            quit: KeyCode::Esc,
        },
    },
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
        block_points: BlockPoints::new(&[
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
        initial_block_position: Vector2I::new(4, 2),
        board_offset: 1,
    },
    score_computer: ScoreComputerConfig {},
    board: BoardConfig {
        width: 10,
        height: 20,
    },
    block: BlockConfig {
        size: 4,
        count: 7,
        queue_size: 3,
    },
};
