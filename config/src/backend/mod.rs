use core::time::Duration;

use tetris_v3::backend::game::GameConfig;
use tetris_v3::backend::score_computer::{
    BackToBack,
    LevelMultiplier,
    ScoreComputerConfig,
    ScoredActionConfig,
};
use tetris_v3::block::{BlockPoints, BlockShape};
use tetris_v3::math::Point;

pub const BOARD_X: usize = 10;
pub const BOARD_Y: usize = 21;
pub const BLOCK_QUEUE_L: usize = 3;
pub const BLOCK_CUBE_C: usize = 4;
pub const BLOCK_C: usize = 7;
pub const MAX_SCORED_ACTION_C: usize = 4;
pub const MAX_POINTS_C: usize = 5;
pub const LINES_PER_LEVEL: u64 = 10;

pub static GAME_CONFIG: GameConfig<BLOCK_CUBE_C, BLOCK_C> = GameConfig {
    block_points: BlockPoints::new([
        BlockShape::new([(-1, 0), (0, 0), (1, 0), (2, 0)], Point::new(1, 0)),
        BlockShape::new([(0, -1), (1, -1), (0, 0), (1, 0)], Point::new(0, -1)),
        BlockShape::new([(-1, -1), (0, -1), (0, 0), (1, 0)], Point::ZERO),
        BlockShape::new([(0, -1), (1, -1), (-1, 0), (0, 0)], Point::ZERO),
        BlockShape::new([(0, -1), (-1, 0), (0, 0), (1, 0)], Point::ZERO),
        BlockShape::new([(-1, -1), (-1, 0), (0, 0), (1, 0)], Point::ZERO),
        BlockShape::new([(1, -1), (-1, 0), (0, 0), (1, 0)], Point::ZERO),
    ]),
    initial_block_position: Point::new(4, 2),
    level: 1,
};

pub const POOL_DURATION: Duration = Duration::from_millis(8);

const fn level_applier(points: u64, level: u64) -> u64 {
    points * level
}

const fn b2b_applier(points: u64) -> u64 {
    points + points / 2
}

pub static SCORE_COMPUTER_CONFIG: ScoreComputerConfig = ScoreComputerConfig {
    single: ScoredActionConfig::new(
        100,
        b"SINGLE",
        BackToBack::Break,
        LevelMultiplier::Apply(level_applier),
    ),
    double: ScoredActionConfig::new(
        200,
        b"DOUBLE",
        BackToBack::Break,
        LevelMultiplier::Apply(level_applier),
    ),
    triple: ScoredActionConfig::new(
        500,
        b"TRIPLE",
        BackToBack::Break,
        LevelMultiplier::Apply(level_applier),
    ),
    tetris: ScoredActionConfig::new(
        800,
        b"TETRIS",
        BackToBack::Apply(b2b_applier),
        LevelMultiplier::Apply(level_applier),
    ),
    mini_t_spin: ScoredActionConfig::new(
        100,
        b"M-T-SPIN",
        BackToBack::Ignore,
        LevelMultiplier::Apply(level_applier),
    ),
    t_spin: ScoredActionConfig::new(
        400,
        b"T-SPIN",
        BackToBack::Ignore,
        LevelMultiplier::Apply(level_applier),
    ),
    mini_t_spin_single: ScoredActionConfig::new(
        200,
        b"M-T-SPIN",
        BackToBack::Apply(b2b_applier),
        LevelMultiplier::Apply(level_applier),
    ),
    t_spin_single: ScoredActionConfig::new(
        800,
        b"T-SPIN",
        BackToBack::Apply(b2b_applier),
        LevelMultiplier::Apply(level_applier),
    ),
    mini_t_spin_double: ScoredActionConfig::new(
        400,
        b"M-T-SPIN-2",
        BackToBack::Apply(b2b_applier),
        LevelMultiplier::Apply(level_applier),
    ),
    t_spin_double: ScoredActionConfig::new(
        1200,
        b"T-SPIN-2",
        BackToBack::Apply(b2b_applier),
        LevelMultiplier::Apply(level_applier),
    ),
    t_spin_triple: ScoredActionConfig::new(
        1600,
        b"T-SPIN-3",
        BackToBack::Apply(b2b_applier),
        LevelMultiplier::Apply(level_applier),
    ),
    soft_drop: ScoredActionConfig::new(
        1,
        b"",
        BackToBack::Ignore,
        LevelMultiplier::Ignore,
    ),
    hard_drop: ScoredActionConfig::new(
        2,
        b"",
        BackToBack::Ignore,
        LevelMultiplier::Ignore,
    ),
    perfect_clear_single: ScoredActionConfig::new(
        900,
        b"P-CLEAR",
        BackToBack::Ignore,
        LevelMultiplier::Apply(level_applier),
    ),
    perfect_clear_double: ScoredActionConfig::new(
        1500,
        b"P-CLEAR-2",
        BackToBack::Ignore,
        LevelMultiplier::Apply(level_applier),
    ),
    perfect_clear_triple: ScoredActionConfig::new(
        2300,
        b"P-CLEAR-3",
        BackToBack::Ignore,
        LevelMultiplier::Apply(level_applier),
    ),
    perfect_clear_tetris: ScoredActionConfig::new(
        2800,
        b"P-CLEAR-4",
        BackToBack::Apply(|_| 4000),
        LevelMultiplier::Apply(level_applier),
    ),
    combo: ScoredActionConfig::new(
        50,
        b"COMBO",
        BackToBack::Ignore,
        LevelMultiplier::Apply(level_applier),
    ),
    cancel_combo: ScoredActionConfig::new(
        0,
        b"C-COMBO",
        BackToBack::Ignore,
        LevelMultiplier::Ignore,
    ),
    back_to_back: ScoredActionConfig::new(
        0,
        b"B2B",
        BackToBack::Ignore,
        LevelMultiplier::Ignore,
    ),
    cancel_back_to_back: ScoredActionConfig::new(
        0,
        b"C-B2B",
        BackToBack::Ignore,
        LevelMultiplier::Ignore,
    ),
};
