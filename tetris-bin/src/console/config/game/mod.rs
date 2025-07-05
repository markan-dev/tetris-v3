use std::time::Duration;

use tetris_backend::core::features::block::{BlockPoints, BlockShape};
use tetris_backend::core::ui::InputAction;
use tetris_backend::core::{Vec2I, points};
use tetris_backend::game::GameConfig;
use tetris_backend::score_computer::{
    BackToBack,
    LevelMultiplier,
    ScoreComputerConfig,
    ScoredActionConfig,
};
use tetris_matrix_ui::crossterm::event::KeyCode;

pub const CONTROLS: [(KeyCode, InputAction); 11] = [
    (KeyCode::Left, InputAction::Move(-1)),
    (KeyCode::Down, InputAction::SoftDrop),
    (KeyCode::Right, InputAction::Move(1)),
    (KeyCode::Up, InputAction::Rotate(1)),
    (KeyCode::Char('z'), InputAction::Rotate(-1)),
    (KeyCode::Char('x'), InputAction::HardDrop(false)),
    (KeyCode::Char(' '), InputAction::HardDrop(true)),
    (KeyCode::Char('c'), InputAction::Hold),
    (KeyCode::Enter, InputAction::Play),
    (KeyCode::Char('p'), InputAction::Pause),
    (KeyCode::Esc, InputAction::Quit),
];

pub const BLOCK_CUBE_C: usize = 4;
pub const BLOCK_C: usize = 7;

const BLOCK_SHAPES: [BlockShape<BLOCK_CUBE_C>; BLOCK_C] = [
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

pub const GAME_CONFIG: GameConfig<BLOCK_CUBE_C, BLOCK_C> = GameConfig {
    block_points: BLOCK_POINTS,
    initial_block_position: Vec2I::new(4, 2),
};

pub const TICK_DURATION_COMPUTER: fn(u64) -> Duration = |level| {
    Duration::from_millis(
        ((level as f64 - 1.0)
            .mul_add(-0.007, 0.8)
            .powi(level as i32 - 1)
            * 1000.0) as u64,
    )
};

pub const LEVEL_COMPUTER: fn(u64, u64) -> u64 =
    |initial, lines| lines / 10 + initial;

const LEVEL_APPLIER: fn(u64, u64) -> u64 = |points, level| points * level;

const B2B_APPLIER: fn(u64) -> u64 = |points| points + points / 2;

pub const SCORE_COMPUTER_CONFIG: ScoreComputerConfig = ScoreComputerConfig {
    single: ScoredActionConfig::new(
        100,
        "SINGLE",
        BackToBack::Break,
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    double: ScoredActionConfig::new(
        200,
        "DOUBLE",
        BackToBack::Break,
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    triple: ScoredActionConfig::new(
        500,
        "TRIPLE",
        BackToBack::Break,
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    tetris: ScoredActionConfig::new(
        800,
        "TETRIS",
        BackToBack::Apply(B2B_APPLIER),
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    mini_t_spin: ScoredActionConfig::new(
        100,
        "MINI T-SPIN",
        BackToBack::Ignore,
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    t_spin: ScoredActionConfig::new(
        400,
        "T-SPIN",
        BackToBack::Ignore,
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    mini_t_spin_single: ScoredActionConfig::new(
        200,
        "MINI T-SPIN",
        BackToBack::Apply(B2B_APPLIER),
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    t_spin_single: ScoredActionConfig::new(
        800,
        "T-SPIN",
        BackToBack::Apply(B2B_APPLIER),
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    mini_t_spin_double: ScoredActionConfig::new(
        400,
        "MINI T-SPIN",
        BackToBack::Apply(B2B_APPLIER),
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    t_spin_double: ScoredActionConfig::new(
        1200,
        "T-SPIN",
        BackToBack::Apply(B2B_APPLIER),
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    t_spin_triple: ScoredActionConfig::new(
        1600,
        "T-SPIN",
        BackToBack::Apply(B2B_APPLIER),
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    soft_drop: ScoredActionConfig::new(
        1,
        "",
        BackToBack::Ignore,
        LevelMultiplier::Ignore,
    ),
    hard_drop: ScoredActionConfig::new(
        2,
        "",
        BackToBack::Ignore,
        LevelMultiplier::Ignore,
    ),
    perfect_clear_single: ScoredActionConfig::new(
        900,
        "PERFECT CLEAR",
        BackToBack::Ignore,
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    perfect_clear_double: ScoredActionConfig::new(
        1500,
        "PERFECT CLEAR",
        BackToBack::Ignore,
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    perfect_clear_triple: ScoredActionConfig::new(
        2300,
        "PERFECT CLEAR",
        BackToBack::Ignore,
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    perfect_clear_tetris: ScoredActionConfig::new(
        2800,
        "PERFECT CLEAR",
        BackToBack::Apply(|_| 4000),
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    combo: ScoredActionConfig::new(
        50,
        "COMBO",
        BackToBack::Ignore,
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    back_to_back: ScoredActionConfig::new(
        0,
        "BACK-TO-BACK",
        BackToBack::Ignore,
        LevelMultiplier::Ignore,
    ),
};
