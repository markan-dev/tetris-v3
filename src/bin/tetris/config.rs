use std::collections::HashMap;
use std::time::Duration;

use crossterm::event::KeyCode;
use crossterm::style::Color;
use lazy_static::lazy_static;
use tetris::prelude::*;
use tetris::ui::components::renderer::config::SrBarConfig;

pub const MATRIX_SIZE: usize = 64;
pub const BOARD_WIDTH: usize = 10;
pub const BOARD_HEIGHT: usize = 21;
pub const BLOCK_QUEUE_SIZE: usize = 3;

pub const GAME_OPTIONS: GameOptions = GameOptions {
    initial_level: 1,
    ghost_enabled: true,
};

pub const UI_OPTIONS: UiOptions = UiOptions {
    lines_animation: UiAnimation {
        enabled: true,
        frame_duration: Duration::from_millis(10),
    },
    points_animation: UiAnimation {
        enabled: true,
        frame_duration: Duration::from_millis(10),
    },
};

lazy_static! {
    pub static ref COLORS: HashMap<ColorId, Color> = HashMap::from([
        (ColorId(0), Color::Black),
        (ColorId(1), Color::Cyan),
        (ColorId(2), Color::Yellow),
        (ColorId(3), Color::Red),
        (ColorId(4), Color::Green),
        (ColorId(5), Color::Magenta),
        (ColorId(6), Color::DarkBlue),
        (ColorId(7), Color::DarkYellow),
        (ColorId(8), Color::White),
    ]);
    pub static ref CONTROLS: HashMap<KeyCode, InputAction> = HashMap::from([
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
    ]);
}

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

pub const BLOCK_IDS: [BlockId; 7] = [
    BlockId(0),
    BlockId(1),
    BlockId(2),
    BlockId(3),
    BlockId(4),
    BlockId(5),
    BlockId(6),
];

pub const GAME_CONFIG: GameConfig<4, 7> = GameConfig {
    block_points: GameBlockPointsConfig::new(&[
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
    messages: GameStateMessagesConfig {
        paused: "PAUSED",
        game_over: "GAME OVER",
    },
    initial_block_position: Vec2I::new(4, 2),
    board_offset: 1,
};

pub const SPRITE_RENDERER_CONFIG: SpriteRendererConfig<13> =
    SpriteRendererConfig {
        colors: SrColorsConfig {
            bg: ColorId::BLACK,
            border: ColorId(8),
            score_label: ColorId(3),
            score_value: ColorId(3),
            level_label: ColorId(3),
            level_value: ColorId(3),
            lines_bar: ColorId(4),
            modal_bg: ColorId::BLACK,
            modal_border: ColorId(8),
            modal_text: ColorId(3),
        },
        border: [
            Rectangle::new(Vec2I::new(0, 0), Vec2U::new(1, 64)),
            Rectangle::new(Vec2I::new(13, 32), Vec2U::new(1, 31)),
            Rectangle::new(Vec2I::new(16, 0), Vec2U::new(1, 64)),
            Rectangle::new(Vec2I::new(47, 0), Vec2U::new(1, 64)),
            Rectangle::new(Vec2I::new(63, 0), Vec2U::new(1, 64)),
            Rectangle::new(Vec2I::new(0, 63), Vec2U::new(64, 1)),
            Rectangle::new(Vec2I::new(1, 0), Vec2U::new(15, 1)),
            Rectangle::new(Vec2I::new(1, 11), Vec2U::new(15, 1)),
            Rectangle::new(Vec2I::new(1, 21), Vec2U::new(15, 1)),
            Rectangle::new(Vec2I::new(1, 31), Vec2U::new(15, 1)),
            Rectangle::new(Vec2I::new(48, 0), Vec2U::new(15, 1)),
            Rectangle::new(Vec2I::new(48, 31), Vec2U::new(15, 1)),
            Rectangle::new(Vec2I::new(48, 41), Vec2U::new(15, 1)),
        ],
        score: SrLabeledValueConfig {
            label_text: "SCO",
            label: SrTextConfig {
                position: Vec2I::new(50, 34),
                gap: Vec2U::new(1, 1),
            },
            value_format: SrValueFormatConfig {
                max_length: 9,
                wrap_at: 3,
            },
            value: SrTextConfig {
                position: Vec2I::new(50, 44),
                gap: Vec2U::new(1, 1),
            },
        },
        level: SrLabeledValueConfig {
            label_text: "LVL",
            label: SrTextConfig {
                position: Vec2I::new(3, 14),
                gap: Vec2U::new(1, 1),
            },
            value_format: SrValueFormatConfig {
                max_length: 3,
                wrap_at: 3,
            },
            value: SrTextConfig {
                position: Vec2I::new(3, 24),
                gap: Vec2U::new(1, 1),
            },
        },
        modal: SrModalConfig {
            display: Rectangle::new(Vec2I::ZERO, Vec2U::new(64, 64)),
            message: SrTextConfig {
                position: Vec2I::ZERO,
                gap: Vec2U::new(1, 1),
            },
            padding: Vec2U::new(6, 2),
            border: Vec2U::new(1, 1),
        },
        lines_bar: SrBarConfig {
            position: Vec2I::new(14, 32),
            segment_size: Vec2U::new(2, 3),
            length: 10,
        },
        board: Rectangle::new(Vec2I::new(17, 0), Vec2U::new(30, 63)),
        blocks_queue_position: Vec2I::new(48, 1),
        block_centered_display: Vec2U::new(15, 10),
        hold_block_position: Vec2I::new(1, 1),
        cube_size: 3,
    };

const B2B_APPLIER: fn(u64) -> u64 = |points| points + points / 2;
const LEVEL_APPLIER: fn(u64, u64) -> u64 = |points, level| points * level;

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
        "MINI_T_SPIN",
        BackToBack::Ignore,
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    t_spin: ScoredActionConfig::new(
        400,
        "T_SPIN",
        BackToBack::Ignore,
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    mini_t_spin_single: ScoredActionConfig::new(
        200,
        "MINI_T_SPIN_SINGLE",
        BackToBack::Apply(B2B_APPLIER),
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    t_spin_single: ScoredActionConfig::new(
        800,
        "T_SPIN_SINGLE",
        BackToBack::Apply(B2B_APPLIER),
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    mini_t_spin_double: ScoredActionConfig::new(
        400,
        "MINI_T_SPIN_DOUBLE",
        BackToBack::Apply(B2B_APPLIER),
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    t_spin_double: ScoredActionConfig::new(
        1200,
        "T_SPIN_DOUBLE",
        BackToBack::Apply(B2B_APPLIER),
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    t_spin_triple: ScoredActionConfig::new(
        1600,
        "T_SPIN_TRIPLE",
        BackToBack::Apply(B2B_APPLIER),
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    soft_drop: ScoredActionConfig::new(
        1,
        "SOFT_DROP",
        BackToBack::Ignore,
        LevelMultiplier::Ignore,
    ),
    hard_drop: ScoredActionConfig::new(
        2,
        "HARD_DROP",
        BackToBack::Ignore,
        LevelMultiplier::Ignore,
    ),
    perfect_clear_single: ScoredActionConfig::new(
        900,
        "PERFECT_CLEAR_SINGLE",
        BackToBack::Ignore,
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    perfect_clear_double: ScoredActionConfig::new(
        1500,
        "PERFECT_CLEAR_DOUBLE",
        BackToBack::Ignore,
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    perfect_clear_triple: ScoredActionConfig::new(
        2300,
        "PERFECT_CLEAR_TRIPLE",
        BackToBack::Ignore,
        LevelMultiplier::Apply(LEVEL_APPLIER),
    ),
    perfect_clear_tetris: ScoredActionConfig::new(
        2800,
        "PERFECT_CLEAR_TETRIS",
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
        "BACK_TO_BACK",
        BackToBack::Ignore,
        LevelMultiplier::Ignore,
    ),
};

lazy_static! {
    #[rustfmt::skip]
    pub static ref FONT: HashMap<char, Shape> = HashMap::from([
        ('A', Shape::from([
            "xxx",
            "x x",
            "xxx",
            "x x",
            "x x",
        ])),
        ('B', Shape::from([
            "xx ",
            "x x",
            "xx ",
            "x x",
            "xx ",
        ])),
        ('C', Shape::from([
            "xxx",
            "x  ",
            "x  ",
            "x  ",
            "xxx",
        ])),
        ('D', Shape::from([
            "xx ",
            "x x",
            "x x",
            "x x",
            "xx ",
        ])),
        ('E', Shape::from([
            "xxx",
            "x  ",
            "xxx",
            "x  ",
            "xxx",
        ])),
        ('F', Shape::from([
            "xxx",
            "x  ",
            "xxx",
            "x  ",
            "x  ",
        ])),
        ('G', Shape::from([
            " xx",
            "x  ",
            "x x",
            "x x",
            " xx",
        ])),
        ('H', Shape::from([
            "x x",
            "x x",
            "xxx",
            "x x",
            "x x",
        ])),
        ('I', Shape::from([
            " x ",
            " x ",
            " x ",
            " x ",
            " x ",
        ])),
        ('J', Shape::from([
            "  x",
            "  x",
            "  x",
            "x x",
            " x ",
        ])),
        ('K', Shape::from([
            "x x",
            "x x",
            "xx ",
            "x x",
            "x x",
        ])),
        ('L', Shape::from([
            "x  ",
            "x  ",
            "x  ",
            "x  ",
            "xxx",
        ])),
        ('M', Shape::from([
            "x   x",
            "xx xx",
            "x x x",
            "x   x",
            "x   x",
        ])),
        ('N', Shape::from([
            "x  x",
            "xx x",
            "x xx",
            "x  x",
            "x  x",
        ])),
        ('O', Shape::from([
            "xxx",
            "x x",
            "x x",
            "x x",
            "xxx",
        ])),
        ('P', Shape::from([
            "xxx",
            "x x",
            "xxx",
            "x  ",
            "x  ",
        ])),
        ('Q', Shape::from([
            " x  ",
            "x x ",
            "x x ",
            "x x ",
            " x x",
        ])),
        ('R', Shape::from([
            "xx ",
            "x x",
            "xx ",
            "x x",
            "x x",
        ])),
        ('S', Shape::from([
            "xxx",
            "x  ",
            "xxx",
            "  x",
            "xxx",
        ])),
        ('T', Shape::from([
            "xxx",
            " x ",
            " x ",
            " x ",
            " x ",
        ])),
        ('U', Shape::from([
            "x x",
            "x x",
            "x x",
            "x x",
            "xxx",
        ])),
        ('V', Shape::from([
            "x x",
            "x x",
            "x x",
            "x x",
            " x ",
        ])),
        ('W', Shape::from([
            "x   x",
            "x   x",
            "x x x",
            "xx xx",
            "x   x",
        ])),
        ('X', Shape::from([
            "   ",
            "x x",
            " x ",
            "x x",
            "   ",
        ])),
        ('Y', Shape::from([
            "x x",
            "x x",
            " x ",
            " x ",
            " x ",
        ])),
        ('Z', Shape::from([
            "xxx",
            "  x",
            " x ",
            "x  ",
            "xxx",
        ])),
        ('0', Shape::from([
            "xxx",
            "x x",
            "x x",
            "x x",
            "xxx",
        ])),
        ('1', Shape::from([
            "  x",
            "  x",
            "  x",
            "  x",
            "  x",
        ])),
        ('2', Shape::from([
            "xxx",
            "  x",
            "xxx",
            "x  ",
            "xxx",
        ])),
        ('3', Shape::from([
            "xxx",
            "  x",
            "xxx",
            "  x",
            "xxx",
        ])),
        ('4', Shape::from([
            "x x",
            "x x",
            "xxx",
            "  x",
            "  x",
        ])),
        ('5', Shape::from([
            "xxx",
            "x  ",
            "xxx",
            "  x",
            "xxx",
        ])),
        ('6', Shape::from([
            "xxx",
            "x  ",
            "xxx",
            "x x",
            "xxx",
        ])),
        ('7', Shape::from([
            "xxx",
            "  x",
            "  x",
            "  x",
            "  x",
        ])),
        ('8', Shape::from([
            "xxx",
            "x x",
            "xxx",
            "x x",
            "xxx",
        ])),
        ('9', Shape::from([
            "xxx",
            "x x",
            "xxx",
            "  x",
            "xxx",
        ])),
        (' ', Shape::from([
            "   ",
            "   ",
            "   ",
            "   ",
            "   ",
        ])),
    ]);
}
