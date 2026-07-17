use core::time::Duration;

use crossterm::event::KeyCode;
use tetris_backend::core::block::{BlockPoints, BlockShape};
use tetris_backend::core::event_emitter::InputEvent;
use tetris_backend::core::math::Point;
use tetris_backend::game::GameConfig;
use tetris_backend::score_computer::{
    BackToBack,
    LevelMultiplier,
    ScoreComputerConfig,
    ScoredActionConfig,
};

pub const BOARD_X: usize = 10;
pub const BOARD_Y: usize = 21;
pub const BLOCK_QUEUE_L: usize = 3;
pub const BLOCK_CUBE_C: usize = 4;
pub const BLOCK_C: usize = 7;
pub const MAX_SCORED_ACTION_C: usize = 4;
pub const MAX_POINTS_C: usize = 5;
pub const LINES_PER_LEVEL: u64 = 10;

pub static GAME_CONFIG: GameConfig<BLOCK_CUBE_C, BLOCK_C> = GameConfig {
    block_points: BlockPoints::new(&[
        BlockShape::new([(-1, 0), (0, 0), (1, 0), (2, 0)], Point::RIGHT),
        BlockShape::new([(0, -1), (1, -1), (0, 0), (1, 0)], Point::UP),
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

pub const fn key_events(key_code: KeyCode) -> Option<InputEvent> {
    Some(match key_code {
        KeyCode::Char('h') | KeyCode::Left => InputEvent::Move(-1),
        KeyCode::Char('j') | KeyCode::Down => InputEvent::SoftDrop,
        KeyCode::Char('l') | KeyCode::Right => InputEvent::Move(1),
        KeyCode::Char('k') | KeyCode::Up => InputEvent::Rotate(1),
        KeyCode::Char('z') => InputEvent::Rotate(-1),
        KeyCode::Char('x') => InputEvent::HardDrop(false),
        KeyCode::Char(' ') => InputEvent::HardDrop(true),
        KeyCode::Char('c') => InputEvent::Hold,
        KeyCode::Char('s') => InputEvent::Play,
        KeyCode::Char('p') => InputEvent::Pause,
        KeyCode::Char('q') => InputEvent::Quit,
        _ => return None,
    })
}

const fn level_applier(points: u64, level: u64) -> u64 {
    points * level
}

const fn b2b_applier(points: u64) -> u64 {
    points + points / 2
}

pub static SCORE_COMPUTER_CONFIG: ScoreComputerConfig = ScoreComputerConfig {
    single: ScoredActionConfig::new(
        100,
        "SINGLE",
        BackToBack::Break,
        LevelMultiplier::Apply(level_applier),
    ),
    double: ScoredActionConfig::new(
        200,
        "DOUBLE",
        BackToBack::Break,
        LevelMultiplier::Apply(level_applier),
    ),
    triple: ScoredActionConfig::new(
        500,
        "TRIPLE",
        BackToBack::Break,
        LevelMultiplier::Apply(level_applier),
    ),
    tetris: ScoredActionConfig::new(
        800,
        "TETRIS",
        BackToBack::Apply(b2b_applier),
        LevelMultiplier::Apply(level_applier),
    ),
    mini_t_spin: ScoredActionConfig::new(
        100,
        "M-T-SPIN",
        BackToBack::Ignore,
        LevelMultiplier::Apply(level_applier),
    ),
    t_spin: ScoredActionConfig::new(
        400,
        "T-SPIN",
        BackToBack::Ignore,
        LevelMultiplier::Apply(level_applier),
    ),
    mini_t_spin_single: ScoredActionConfig::new(
        200,
        "M-T-SPIN",
        BackToBack::Apply(b2b_applier),
        LevelMultiplier::Apply(level_applier),
    ),
    t_spin_single: ScoredActionConfig::new(
        800,
        "T-SPIN",
        BackToBack::Apply(b2b_applier),
        LevelMultiplier::Apply(level_applier),
    ),
    mini_t_spin_double: ScoredActionConfig::new(
        400,
        "M-T-SPIN-2",
        BackToBack::Apply(b2b_applier),
        LevelMultiplier::Apply(level_applier),
    ),
    t_spin_double: ScoredActionConfig::new(
        1200,
        "T-SPIN-2",
        BackToBack::Apply(b2b_applier),
        LevelMultiplier::Apply(level_applier),
    ),
    t_spin_triple: ScoredActionConfig::new(
        1600,
        "T-SPIN-3",
        BackToBack::Apply(b2b_applier),
        LevelMultiplier::Apply(level_applier),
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
        "P-CLEAR",
        BackToBack::Ignore,
        LevelMultiplier::Apply(level_applier),
    ),
    perfect_clear_double: ScoredActionConfig::new(
        1500,
        "P-CLEAR-2",
        BackToBack::Ignore,
        LevelMultiplier::Apply(level_applier),
    ),
    perfect_clear_triple: ScoredActionConfig::new(
        2300,
        "P-CLEAR-3",
        BackToBack::Ignore,
        LevelMultiplier::Apply(level_applier),
    ),
    perfect_clear_tetris: ScoredActionConfig::new(
        2800,
        "P-CLEAR-4",
        BackToBack::Apply(|_| 4000),
        LevelMultiplier::Apply(level_applier),
    ),
    combo: ScoredActionConfig::new(
        50,
        "COMBO",
        BackToBack::Ignore,
        LevelMultiplier::Apply(level_applier),
    ),
    cancel_combo: ScoredActionConfig::new(
        0,
        "CANCEL_COMBO",
        BackToBack::Ignore,
        LevelMultiplier::Ignore,
    ),
    back_to_back: ScoredActionConfig::new(
        0,
        "B2B",
        BackToBack::Ignore,
        LevelMultiplier::Ignore,
    ),
    cancel_back_to_back: ScoredActionConfig::new(
        0,
        "CANCEL_B2B",
        BackToBack::Ignore,
        LevelMultiplier::Ignore,
    ),
};
