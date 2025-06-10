use std::collections::HashMap;
use std::ops::Mul;
use std::time::Duration;

use crossterm::event::KeyCode;
use crossterm::style::Color;
use lazy_static::lazy_static;
use tetris::prelude::*;

pub const B2B_APPLIER: fn(u32) -> u32 = |p| p + p / 2;

pub const DURATION_COMPUTER: fn(u32) -> Duration = |level| {
    Duration::from_millis(
        ((level as f64 - 1.0)
            .mul_add(-0.007, 0.8)
            .powi(level as i32 - 1)
            * 1000.0) as u64,
    )
};

pub const MATRIX_SIZE: usize = 64;
pub const BOARD_WIDTH: usize = 10;
pub const BOARD_HEIGHT: usize = 21;
pub const BLOCK_QUEUE_SIZE: usize = 3;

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

pub const SCORE_COMPUTER_CONFIG: ScoreComputerConfig = ScoreComputerConfig {
    single: ScoredActionConfig::new(
        100,
        "SINGLE",
        BackToBack::Break,
        LevelMultiplier::Apply(u32::mul),
    ),
    double: ScoredActionConfig::new(
        200,
        "DOUBLE",
        BackToBack::Break,
        LevelMultiplier::Apply(u32::mul),
    ),
    triple: ScoredActionConfig::new(
        500,
        "TRIPLE",
        BackToBack::Break,
        LevelMultiplier::Apply(u32::mul),
    ),
    tetris: ScoredActionConfig::new(
        800,
        "TETRIS",
        BackToBack::Apply(B2B_APPLIER),
        LevelMultiplier::Apply(u32::mul),
    ),
    mini_t_spin: ScoredActionConfig::new(
        100,
        "MINI_T_SPIN",
        BackToBack::Ignore,
        LevelMultiplier::Apply(u32::mul),
    ),
    t_spin: ScoredActionConfig::new(
        400,
        "T_SPIN",
        BackToBack::Ignore,
        LevelMultiplier::Apply(u32::mul),
    ),
    mini_t_spin_single: ScoredActionConfig::new(
        200,
        "MINI_T_SPIN_SINGLE",
        BackToBack::Apply(B2B_APPLIER),
        LevelMultiplier::Apply(u32::mul),
    ),
    t_spin_single: ScoredActionConfig::new(
        800,
        "T_SPIN_SINGLE",
        BackToBack::Apply(B2B_APPLIER),
        LevelMultiplier::Apply(u32::mul),
    ),
    mini_t_spin_double: ScoredActionConfig::new(
        400,
        "MINI_T_SPIN_DOUBLE",
        BackToBack::Apply(B2B_APPLIER),
        LevelMultiplier::Apply(u32::mul),
    ),
    t_spin_double: ScoredActionConfig::new(
        1200,
        "T_SPIN_DOUBLE",
        BackToBack::Apply(B2B_APPLIER),
        LevelMultiplier::Apply(u32::mul),
    ),
    t_spin_triple: ScoredActionConfig::new(
        1600,
        "T_SPIN_TRIPLE",
        BackToBack::Apply(B2B_APPLIER),
        LevelMultiplier::Apply(u32::mul),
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
        LevelMultiplier::Apply(u32::mul),
    ),
    perfect_clear_double: ScoredActionConfig::new(
        1500,
        "PERFECT_CLEAR_DOUBLE",
        BackToBack::Ignore,
        LevelMultiplier::Apply(u32::mul),
    ),
    perfect_clear_triple: ScoredActionConfig::new(
        2300,
        "PERFECT_CLEAR_TRIPLE",
        BackToBack::Ignore,
        LevelMultiplier::Apply(u32::mul),
    ),
    perfect_clear_tetris: ScoredActionConfig::new(
        2800,
        "PERFECT_CLEAR_TETRIS",
        BackToBack::Apply(|_| 4000),
        LevelMultiplier::Apply(u32::mul),
    ),
    combo: ScoredActionConfig::new(
        50,
        "COMBO",
        BackToBack::Ignore,
        LevelMultiplier::Apply(u32::mul),
    ),
    back_to_back: ScoredActionConfig::new(
        0,
        "BACK_TO_BACK",
        BackToBack::Ignore,
        LevelMultiplier::Ignore,
    ),
};

pub const CONTROLS_CONFIG: ControlsConfig<KeyCode> = ControlsConfig {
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

pub const UI_MESSAGES: UiMessages = UiMessages {
    paused: "PAUSED",
    game_over: "GAME OVER",
};

pub const SPRITE_RENDERER_CONFIG: SpriteRendererConfig<12> =
    SpriteRendererConfig {
        colors: SrColorsConfig {
            bg: ColorId::BLACK,
            border: ColorId(8),
            score_label: ColorId(3),
            score_value: ColorId(3),
            level_label: ColorId(3),
            level_value: ColorId(3),
            modal_bg: ColorId::BLACK,
            modal_border: ColorId(8),
            modal_text: ColorId(3),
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
        score: SrLabeledValueConfig {
            label_text: "SCO",
            label: SrTextConfig {
                position: Vec2I::new(50, 34),
                gaps: Vec2U::new(1, 1),
            },
            value_format: SrValueFormatConfig {
                max_length: 9,
                wrap_at: 3,
            },
            value: SrTextConfig {
                position: Vec2I::new(50, 44),
                gaps: Vec2U::new(1, 1),
            },
        },
        level: SrLabeledValueConfig {
            label_text: "LVL",
            label: SrTextConfig {
                position: Vec2I::new(3, 14),
                gaps: Vec2U::new(1, 1),
            },
            value_format: SrValueFormatConfig {
                max_length: 3,
                wrap_at: 3,
            },
            value: SrTextConfig {
                position: Vec2I::new(3, 56),
                gaps: Vec2U::new(1, 1),
            },
        },
        modal: SrModalConfig {
            display: Rectangle::new(Vec2I::ZERO, Vec2U::new(64, 64)),
            message: SrTextConfig {
                position: Vec2I::ZERO,
                gaps: Vec2U::new(1, 1),
            },
            padding: Vec2U::new(6, 2),
            border: Vec2U::new(1, 1),
        },
        blocks_queue_position: Vec2I::new(48, 1),
        board: Rectangle::new(Vec2I::new(17, 0), Vec2U::new(30, 63)),
        block_centered_display: Vec2U::new(15, 10),
        hold_block_position: Vec2I::new(1, 1),
        cube_size: 3,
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

    #[rustfmt::skip]
    pub static ref FONT: HashMap<char, Shape> = HashMap::from([
        ('A', letter([
            "xxx",
            "x x",
            "xxx",
            "x x",
            "x x",
        ])),
        ('B', letter([
            "xx ",
            "x x",
            "xx ",
            "x x",
            "xx ",
        ])),
        ('C', letter([
            "xxx",
            "x  ",
            "x  ",
            "x  ",
            "xxx",
        ])),
        ('D', letter([
            "xx ",
            "x x",
            "x x",
            "x x",
            "xx ",
        ])),
        ('E', letter([
            "xxx",
            "x  ",
            "xxx",
            "x  ",
            "xxx",
        ])),
        ('F', letter([
            "xxx",
            "x  ",
            "xxx",
            "x  ",
            "x  ",
        ])),
        ('G', letter([
            " xx",
            "x  ",
            "x x",
            "x x",
            " xx",
        ])),
        ('H', letter([
            "x x",
            "x x",
            "xxx",
            "x x",
            "x x",
        ])),
        ('I', letter([
            " x ",
            " x ",
            " x ",
            " x ",
            " x ",
        ])),
        ('J', letter([
            "  x",
            "  x",
            "  x",
            "x x",
            " x ",
        ])),
        ('K', letter([
            "x x",
            "x x",
            "xx ",
            "x x",
            "x x",
        ])),
        ('L', letter([
            "x  ",
            "x  ",
            "x  ",
            "x  ",
            "xxx",
        ])),
        ('M', letter([
            "x   x",
            "xx xx",
            "x x x",
            "x   x",
            "x   x",
        ])),
        ('N', letter([
            "x  x",
            "xx x",
            "x xx",
            "x  x",
            "x  x",
        ])),
        ('O', letter([
            "xxx",
            "x x",
            "x x",
            "x x",
            "xxx",
        ])),
        ('P', letter([
            "xxx",
            "x x",
            "xxx",
            "x  ",
            "x  ",
        ])),
        ('Q', letter([
            " x  ",
            "x x ",
            "x x ",
            "x x ",
            " x x",
        ])),
        ('R', letter([
            "xx ",
            "x x",
            "xx ",
            "x x",
            "x x",
        ])),
        ('S', letter([
            "xxx",
            "x  ",
            "xxx",
            "  x",
            "xxx",
        ])),
        ('T', letter([
            "xxx",
            " x ",
            " x ",
            " x ",
            " x ",
        ])),
        ('U', letter([
            "x x",
            "x x",
            "x x",
            "x x",
            "xxx",
        ])),
        ('V', letter([
            "x x",
            "x x",
            "x x",
            "x x",
            " x ",
        ])),
        ('W', letter([
            "x   x",
            "x   x",
            "x x x",
            "xx xx",
            "x   x",
        ])),
        ('X', letter([
            "   ",
            "x x",
            " x ",
            "x x",
            "   ",
        ])),
        ('Y', letter([
            "x x",
            "x x",
            " x ",
            " x ",
            " x ",
        ])),
        ('Z', letter([
            "xxx",
            "  x",
            " x ",
            "x  ",
            "xxx",
        ])),
        ('0', letter([
            "xxx",
            "x x",
            "x x",
            "x x",
            "xxx",
        ])),
        ('1', letter([
            "  x",
            "  x",
            "  x",
            "  x",
            "  x",
        ])),
        ('2', letter([
            "xxx",
            "  x",
            "xxx",
            "x  ",
            "xxx",
        ])),
        ('3', letter([
            "xxx",
            "  x",
            "xxx",
            "  x",
            "xxx",
        ])),
        ('4', letter([
            "x x",
            "x x",
            "xxx",
            "  x",
            "  x",
        ])),
        ('5', letter([
            "xxx",
            "x  ",
            "xxx",
            "  x",
            "xxx",
        ])),
        ('6', letter([
            "xxx",
            "x  ",
            "xxx",
            "x x",
            "xxx",
        ])),
        ('7', letter([
            "xxx",
            "  x",
            "  x",
            "  x",
            "  x",
        ])),
        ('8', letter([
            "xxx",
            "x x",
            "xxx",
            "x x",
            "xxx",
        ])),
        ('9', letter([
            "xxx",
            "x x",
            "xxx",
            "  x",
            "xxx",
        ])),
        (' ', letter([
            "   ",
            "   ",
            "   ",
            "   ",
            "   ",
        ])),
    ]);
}
