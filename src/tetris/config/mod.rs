pub mod controller;
pub mod game;
pub mod score_computer;

use controller::ControllerConfig;
use crossterm::event::KeyCode;
use game::GameConfig;
use score_computer::ScoreComputerConfig;

use super::core::block::name::BlockName;
use super::core::block::points::BlockPoints;
use super::core::block::shape::BlockShape;
use super::core::game::options::GameOptions;
use super::core::utils::create_points;
use super::core::vector2i::Vector2I;
use super::input::map::controls::{Controls, KeyId};
use crate::core::computer::score::score_table::ScoreTable;
use crate::core::computer::score::score_table::drops::DropsScoreTable;
use crate::core::computer::score::score_table::line_clears::LineClearsScoreTable;
use crate::core::computer::score::score_table::perfect_clear::PerfectClearScoreTable;
use crate::core::computer::score::score_table::t_spins::TSpinsScoreTable;
use crate::core::computer::score::score_table::t_spins::t_spin_score::TSpinScore;

pub struct Config<T: KeyId, const S: usize, const N: usize> {
    pub controller: ControllerConfig<T>,
    pub game: GameConfig<S, N>,
    pub game_options: GameOptions,
    pub score_computer: ScoreComputerConfig,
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
    game_options: GameOptions { initial_level: 1 },
    score_computer: ScoreComputerConfig {
        score_table: ScoreTable {
            line_clears: LineClearsScoreTable {
                single: 100,
                double: 300,
                triple: 500,
                tetris: 800,
            },
            t_spins: TSpinsScoreTable {
                no_lines: TSpinScore {
                    mini: 100,
                    normal: 400,
                },
                single: TSpinScore {
                    mini: 200,
                    normal: 800,
                },
                double: TSpinScore {
                    mini: 400,
                    normal: 1200,
                },
                triple: 1600,
            },
            drops: DropsScoreTable { soft: 1, hard: 2 },
            perfect_clear: PerfectClearScoreTable {
                single: 800,
                double: 1200,
                triple: 1800,
                tetris: 2000,
                back_to_back_tetris: 3200,
            },
            combo: 50,
            back_to_back_multiplier: 1.5,
        },
    },
};
