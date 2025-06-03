#![feature(generic_arg_infer)]
use std::collections::HashMap;
use std::ops::Mul;
use std::time::{Duration, SystemTime};

use crossterm::event::KeyCode;
use crossterm::style::Color;
use rand::rng;
use tetris::prelude::*;
use tetris::ui::sprite::WrappedArgs;

const B2B_APPLIER: fn(u32) -> u32 = |p| p + p / 2;

const MATRIX_SIZE: usize = 64;
const BOARD_WIDTH: usize = 10;
const BOARD_HEIGHT: usize = 21;
const BLOCK_QUEUE_SIZE: usize = 3;
const SCORE_TEXT_LENGTH: usize = 9;
const LEVEL_TEXT_LENGTH: usize = 3;

const BLOCK_IDS: [BlockId; 7] = [
    BlockId(0),
    BlockId(1),
    BlockId(2),
    BlockId(3),
    BlockId(4),
    BlockId(5),
    BlockId(6),
];

const GAME_CONFIG: GameConfig<4, 7> = GameConfig {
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
};

const SCORE_COMPUTER_CONFIG: ScoreComputerConfig = ScoreComputerConfig {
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
};

const CONTROLS_CONFIG: ControlsConfig<KeyCode> = ControlsConfig {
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
};

const SPRITE_RENDERER_CONFIG: SpriteRendererConfig<12> = SpriteRendererConfig {
    colors: SpriteRendererColorsConfig {
        bg: ColorId::BLACK,
        border: ColorId(8),
        score: ColorId(3),
        level: ColorId(3),
        modal: ColorId(3),
    },
    border: [
        Rectangle::new(Vec2I::new(0, 0), Vec2U::new(1, 64)),
        Rectangle::new(Vec2I::new(16, 0), Vec2U::new(1, 64)),
        Rectangle::new(Vec2I::new(47, 0), Vec2U::new(1, 64)),
        Rectangle::new(Vec2I::new(63, 0), Vec2U::new(1, 64)),
        Rectangle::new(Vec2I::new(0, 63), Vec2U::new(64, 1)),
        Rectangle::new(Vec2I::new(1, 0), Vec2U::new(15, 1)),
        Rectangle::new(Vec2I::new(1, 11), Vec2U::new(15, 1)),
        Rectangle::new(Vec2I::new(1, 21), Vec2U::new(15, 1)),
        Rectangle::new(Vec2I::new(1, 53), Vec2U::new(15, 1)),
        Rectangle::new(Vec2I::new(48, 0), Vec2U::new(15, 1)),
        Rectangle::new(Vec2I::new(48, 31), Vec2U::new(15, 1)),
        Rectangle::new(Vec2I::new(48, 41), Vec2U::new(15, 1)),
    ],
    blocks_queue: WrappedArgs {
        position: Vec2I::new(48, 1),
        row_width: 15,
        gaps: Vec2U::ZERO,
    },
    score: WrappedArgs {
        position: Vec2I::new(48, 32),
        row_width: 15,
        gaps: Vec2U::new(1, 1),
    },
    level: WrappedArgs {
        position: Vec2I::new(1, 12),
        row_width: 15,
        gaps: Vec2U::new(1, 1),
    },
    board: Rectangle::new(Vec2I::new(17, 0), Vec2U::new(30, 63)),
    block_display_size: Vec2U::new(15, 10),
    hold_block_position: Vec2I::new(1, 1),
    cube_size: 3,
};

fn main() {
    let keyboard = {
        let controls = ControlsImpl::new(&CONTROLS_CONFIG);
        ConsoleKeyboardImpl::new(Box::new(controls))
    };

    let timer = {
        let time_getter = SystemTime::now;
        let duration_computer = |level| {
            Duration::from_millis(
                ((level as f64 - 1.0)
                    .mul_add(-0.007, 0.8)
                    .powi(level as i32 - 1)
                    * 1000.0) as u64,
            )
        };

        TimerImpl::new(Box::new(time_getter), Box::new(duration_computer))
    };

    let ui = {
        let colors = HashMap::from([
            (ColorId(1), Color::Cyan),
            (ColorId(2), Color::Yellow),
            (ColorId(3), Color::Red),
            (ColorId(4), Color::Green),
            (ColorId(5), Color::Magenta),
            (ColorId(6), Color::DarkBlue),
            (ColorId(7), Color::DarkYellow),
            (ColorId(8), Color::White),
        ]);

        let matrix_display =
            ConsoleMatrixDisplayImpl::<MATRIX_SIZE, MATRIX_SIZE>::new(colors);
        let renderer = SpriteRendererImpl::new(&SPRITE_RENDERER_CONFIG);

        UiImpl::<
            _,
            _,
            _,
            _,
            _,
            _,
            BLOCK_QUEUE_SIZE,
            SCORE_TEXT_LENGTH,
            LEVEL_TEXT_LENGTH,
        >::new(Box::new(matrix_display), Box::new(renderer))
    };

    let components = {
        let board = BoardImpl::<BOARD_WIDTH, BOARD_HEIGHT>::new();
        let bag = BlocksBagImpl::new(BLOCK_IDS, Box::new(rng()));
        let level_computer = FixedLevelComputerImpl::new(10);
        let score_computer = ScoreComputerImpl::new(&SCORE_COMPUTER_CONFIG);

        GameComponents {
            board: Box::new(board),
            blocks_bag: Box::new(bag),
            level_computer: Box::new(level_computer),
            score_computer: Box::new(score_computer),
            ui: Box::new(ui),
        }
    };

    let game = {
        let options = GameOptions {
            initial_level: 1,
            ghost_enabled: true,
        };

        GameImpl::new(&GAME_CONFIG, &options, components)
    };

    let mut controller = GameControllerImpl::new(
        Box::new(timer),
        Box::new(keyboard),
        Box::new(game),
    );

    controller.play();
}
