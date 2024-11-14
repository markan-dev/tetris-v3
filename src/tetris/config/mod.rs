use std::time::Duration;

pub(crate) use block::*;
pub(crate) use board::*;
pub(crate) use controller::*;
pub(crate) use game::*;
pub(crate) use timer::*;

mod block;
mod board;
mod controller;
mod game;
mod timer;

use super::{
    core::{create_points, BlockName, BlockPoints, BlockShape, Vector2I},
    InputKeys,
};
use crossterm::event::KeyCode;

pub struct Config<T, const S: usize, const N: usize> {
    pub game: GameConfig<S, N>,
    pub board: BoardConfig,
    pub block: BlockConfig,
    pub controller: ControllerConfig<T>,
}

pub const CONFIG: Config<KeyCode, 4, 7> = Config {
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
        initial_block_position: Vector2I::new(4, 4),
        board_offset: 2,
    },
    block: BlockConfig {
        size: 4,
        count: 7,
        queue_size: 3,
    },
    board: BoardConfig {
        width: 10,
        height: 20,
        offset: 2,
    },
    controller: ControllerConfig {
        input_keys: InputKeys {
            move_left: KeyCode::Char('4'),
            move_down: KeyCode::Char('5'),
            move_right: KeyCode::Char('6'),
            rotate_clockwise: KeyCode::Char('8'),
            rotate_counter_clockwise: KeyCode::Char('7'),
            hard_drop: KeyCode::Char('2'),
            locking_hard_drop: KeyCode::Char('1'),
            hold: KeyCode::Char('3'),
            play: KeyCode::Char('0'),
            pause: KeyCode::Char('9'),
            quit: KeyCode::Char('-'),
        },
        timer: TimerConfig {
            tick_duration: Duration::from_millis(1000),
            min: Duration::from_millis(100),
        },
    },
};
