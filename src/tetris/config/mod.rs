mod controls;
mod game;
mod score_computer;
pub mod ui;

use std::hash::Hash;
use std::ops::Mul;

pub use controls::*;
use crossterm::event::KeyCode;
pub use game::*;
pub use score_computer::*;
use ui::{
    UiBackgroundConfig, UiBlockConfig, UiBoardConfig, UiBorderConfig, UiConfig,
    UiHoldBlockConfig,
};

use self::scored_action::{BackToBack, LevelMultiplier, ScoredActionConfig};
use super::core::Vec2I;
use crate::core::Vec2U;
use crate::core::game::block::{BlockId, BlockPoints, BlockShape};
use crate::points;
use crate::ui::color::ColorId;

pub struct Config<KeyId, const S: usize, const N: usize, const BORDERS: usize>
where
    KeyId: Hash + Eq + Copy,
{
    pub controls: ControlsConfig<KeyId>,
    pub block_ids: [BlockId; N],
    pub game: GameConfig<S, N>,
    pub score_computer: ScoreComputerConfig,
    pub ui: UiConfig<BORDERS>,
}

const B2B_APPLIER: fn(u32) -> u32 = |p| p + p / 2;

pub const CONFIG: Config<KeyCode, 4, 7, 1> = Config {
    controls: ControlsConfig {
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
    block_ids: [
        BlockId(0),
        BlockId(1),
        BlockId(2),
        BlockId(3),
        BlockId(4),
        BlockId(5),
        BlockId(6),
    ],
    game: GameConfig {
        block_points: BlockPoints::new(&[
            BlockShape::new(
                points![(-1, 0), (0, 0), (1, 0), (2, 0)],
                Some(Vec2I::new(1, 0)),
            ),
            BlockShape::new(
                points![(0, -1), (1, -1), (0, 0), (1, 0)],
                Some(Vec2I::new(0, -1)),
            ),
            BlockShape::new(points![(-1, -1), (0, -1), (0, 0), (1, 0)], None),
            BlockShape::new(points![(0, -1), (1, -1), (-1, 0), (0, 0)], None),
            BlockShape::new(points![(0, -1), (-1, 0), (0, 0), (1, 0)], None),
            BlockShape::new(points![(-1, -1), (-1, 0), (0, 0), (1, 0)], None),
            BlockShape::new(points![(1, -1), (-1, 0), (0, 0), (1, 0)], None),
        ]),
        initial_block_position: Vec2I::new(4, 2),
        board_offset: 1,
    },
    score_computer: ScoreComputerConfig {
        single: ScoredActionConfig::new(
            100,
            "single",
            BackToBack::Break,
            LevelMultiplier::Apply(u32::mul),
        ),
        double: ScoredActionConfig::new(
            200,
            "double",
            BackToBack::Break,
            LevelMultiplier::Apply(u32::mul),
        ),
        triple: ScoredActionConfig::new(
            500,
            "triple",
            BackToBack::Break,
            LevelMultiplier::Apply(u32::mul),
        ),
        tetris: ScoredActionConfig::new(
            800,
            "tetris",
            BackToBack::Apply(B2B_APPLIER),
            LevelMultiplier::Apply(u32::mul),
        ),
        mini_t_spin: ScoredActionConfig::new(
            100,
            "mini_t_spin",
            BackToBack::Ignore,
            LevelMultiplier::Apply(u32::mul),
        ),
        t_spin: ScoredActionConfig::new(
            400,
            "t_spin",
            BackToBack::Ignore,
            LevelMultiplier::Apply(u32::mul),
        ),
        mini_t_spin_single: ScoredActionConfig::new(
            200,
            "mini_t_spin_single",
            BackToBack::Apply(B2B_APPLIER),
            LevelMultiplier::Apply(u32::mul),
        ),
        t_spin_single: ScoredActionConfig::new(
            800,
            "t_spin_single",
            BackToBack::Apply(B2B_APPLIER),
            LevelMultiplier::Apply(u32::mul),
        ),
        mini_t_spin_double: ScoredActionConfig::new(
            400,
            "mini_t_spin_double",
            BackToBack::Apply(B2B_APPLIER),
            LevelMultiplier::Apply(u32::mul),
        ),
        t_spin_double: ScoredActionConfig::new(
            1200,
            "t_spin_double",
            BackToBack::Apply(B2B_APPLIER),
            LevelMultiplier::Apply(u32::mul),
        ),
        t_spin_triple: ScoredActionConfig::new(
            1600,
            "t_spin_triple",
            BackToBack::Apply(B2B_APPLIER),
            LevelMultiplier::Apply(u32::mul),
        ),
        soft_drop: ScoredActionConfig::new(
            1,
            "soft_drop",
            BackToBack::Ignore,
            LevelMultiplier::Ignore,
        ),
        hard_drop: ScoredActionConfig::new(
            2,
            "hard_drop",
            BackToBack::Ignore,
            LevelMultiplier::Ignore,
        ),
        perfect_clear_single: ScoredActionConfig::new(
            900,
            "perfect_clear_single",
            BackToBack::Ignore,
            LevelMultiplier::Apply(u32::mul),
        ),
        perfect_clear_double: ScoredActionConfig::new(
            1500,
            "perfect_clear_double",
            BackToBack::Ignore,
            LevelMultiplier::Apply(u32::mul),
        ),
        perfect_clear_triple: ScoredActionConfig::new(
            2300,
            "perfect_clear_triple",
            BackToBack::Ignore,
            LevelMultiplier::Apply(u32::mul),
        ),
        perfect_clear_tetris: ScoredActionConfig::new(
            2800,
            "perfect_clear_tetris",
            BackToBack::Apply(|_| 4000),
            LevelMultiplier::Apply(u32::mul),
        ),
        combo: ScoredActionConfig::new(
            50,
            "combo",
            BackToBack::Ignore,
            LevelMultiplier::Apply(u32::mul),
        ),
        back_to_back: ScoredActionConfig::new(
            0,
            "back_to_back",
            BackToBack::Ignore,
            LevelMultiplier::Ignore,
        ),
    },
    ui: UiConfig {
        background: UiBackgroundConfig {
            color: ColorId::BLACK,
        },
        block: UiBlockConfig {
            cube_size: 3,
            hold: UiHoldBlockConfig {
                position: Vec2I::new(5, 5),
            },
        },
        board: UiBoardConfig {
            position: Vec2I::new(17, 1),
        },
        border: UiBorderConfig {
            color: ColorId(8),
            shapes: [(Vec2I::new(0, 63), Vec2U::new(64, 1))],
        },
    },
};
