use core::time::Duration;

use tetris_backend::core::block::{BlockPoints, BlockShape};
use tetris_backend::core::event_emitter::InputEvent;
use tetris_backend::core::math::Vec2;
use tetris_backend::core::points;
use tetris_backend::crossterm::event::KeyCode;
use tetris_backend::score_computer::{
    BackToBack,
    LevelMultiplier,
    ScoreComputerConfig,
    ScoredActionConfig,
};

use crate::event_emitter::EventEmitterConfig;

pub const BOARD_X: usize = 10;
pub const BOARD_Y: usize = 21;
pub const BLOCK_QUEUE_L: usize = 3;
pub const BLOCK_CUBE_C: usize = 4;
pub const BLOCK_C: usize = 7;
pub const MAX_SCORED_ACTION_C: usize = 4;
pub const MAX_POINTS_C: usize = 5;
pub const LINES_PER_LEVEL: u64 = 10;

pub const INITIAL_BLOCK_POSITION: Vec2 = Vec2::new(4, 2);
pub const INITIAL_LEVEL: u64 = 1;

const POOL_DURATION: Duration = Duration::from_millis(8);

const fn key_events(key_code: KeyCode) -> Option<InputEvent> {
    Some(match key_code {
        KeyCode::Char('h') => InputEvent::Move(-1),
        KeyCode::Char('j') => InputEvent::SoftDrop,
        KeyCode::Char('l') => InputEvent::Move(1),
        KeyCode::Char('k') => InputEvent::Rotate(1),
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

pub static EVENT_EMITTER_CONFIG: EventEmitterConfig = EventEmitterConfig {
    key_events,
    pool_duration: POOL_DURATION,
};

static BLOCK_SHAPES: [BlockShape<BLOCK_CUBE_C>; BLOCK_C] = [
    BlockShape::new(points![(-1, 0), (0, 0), (1, 0), (2, 0)], Vec2::RIGHT),
    BlockShape::new(points![(0, -1), (1, -1), (0, 0), (1, 0)], Vec2::UP),
    BlockShape::new(points![(-1, -1), (0, -1), (0, 0), (1, 0)], Vec2::ZERO),
    BlockShape::new(points![(0, -1), (1, -1), (-1, 0), (0, 0)], Vec2::ZERO),
    BlockShape::new(points![(0, -1), (-1, 0), (0, 0), (1, 0)], Vec2::ZERO),
    BlockShape::new(points![(-1, -1), (-1, 0), (0, 0), (1, 0)], Vec2::ZERO),
    BlockShape::new(points![(1, -1), (-1, 0), (0, 0), (1, 0)], Vec2::ZERO),
];

pub static BLOCK_POINTS: BlockPoints<BLOCK_CUBE_C, BLOCK_C> =
    BlockPoints::new(&BLOCK_SHAPES);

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
        "MINI T-SPIN",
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
        "MINI T-SPIN",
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
        "MINI T-SPIN",
        BackToBack::Apply(b2b_applier),
        LevelMultiplier::Apply(level_applier),
    ),
    t_spin_double: ScoredActionConfig::new(
        1200,
        "T-SPIN",
        BackToBack::Apply(b2b_applier),
        LevelMultiplier::Apply(level_applier),
    ),
    t_spin_triple: ScoredActionConfig::new(
        1600,
        "T-SPIN",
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
        "PERFECT CLEAR",
        BackToBack::Ignore,
        LevelMultiplier::Apply(level_applier),
    ),
    perfect_clear_double: ScoredActionConfig::new(
        1500,
        "PERFECT CLEAR",
        BackToBack::Ignore,
        LevelMultiplier::Apply(level_applier),
    ),
    perfect_clear_triple: ScoredActionConfig::new(
        2300,
        "PERFECT CLEAR",
        BackToBack::Ignore,
        LevelMultiplier::Apply(level_applier),
    ),
    perfect_clear_tetris: ScoredActionConfig::new(
        2800,
        "PERFECT CLEAR",
        BackToBack::Apply(|_| 4000),
        LevelMultiplier::Apply(level_applier),
    ),
    combo: ScoredActionConfig::new(
        50,
        "COMBO",
        BackToBack::Ignore,
        LevelMultiplier::Apply(level_applier),
    ),
    back_to_back: ScoredActionConfig::new(
        0,
        "BACK-TO-BACK",
        BackToBack::Ignore,
        LevelMultiplier::Ignore,
    ),
};
