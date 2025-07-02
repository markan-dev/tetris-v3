use std::time::Duration;

use crossterm::event::KeyCode;
use crossterm::style::Color;
use tetris_64x64_matrix_ui::UiOptions;
use tetris_64x64_matrix_ui::config::{BitmapPositions, ModalsConfig, UiConfig};
use tetris_64x64_matrix_ui::constants::{
    UI_BLOCK_CUBE_SIZE,
    UI_BLOCK_SIZE,
    UI_CHAR_HEIGHT,
    UI_CHAR_WIDTH,
    UI_DIGIT_HEIGHT,
    UI_DIGIT_WIDTH,
    UI_MODAL_HEIGHT,
};
use tetris_64x64_matrix_ui::state::animation::config::{
    AnimationDurations,
    AnimationFrames,
    AnimationsConfig,
};
use tetris_backend::core::features::bitmap::block_bitmaps::{
    BlockOutlineBitmaps,
    CenteredBlockBitmaps,
    FilledBlockBitmaps,
};
use tetris_backend::core::features::bitmap::style::{
    BorderStyle,
    BorderType,
    FontStyle,
};
use tetris_backend::core::features::bitmap::{Area, Bitmap, Digits, Font};
use tetris_backend::core::features::block::{BlockPoints, BlockShape};
use tetris_backend::core::ui::{ColorId, InputAction};
use tetris_backend::core::{Vec2I, Vec2U, bitmap, points};
use tetris_backend::game::{GameConfig, GameOptions};
use tetris_backend::score_computer::{
    BackToBack,
    LevelMultiplier,
    ScoreComputerConfig,
    ScoredActionConfig,
};

pub const COLORS: [Color; 9] = [
    Color::Black,
    Color::Cyan,
    Color::Yellow,
    Color::Red,
    Color::Green,
    Color::Magenta,
    Color::DarkBlue,
    Color::DarkYellow,
    Color::White,
];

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

pub const GAME_OPTIONS: GameOptions = GameOptions {
    initial_level: 1,
    ghost_enabled: true,
};

pub const BLOCK_COLORS: [ColorId; BLOCK_COUNT] = [
    ColorId(1),
    ColorId(2),
    ColorId(3),
    ColorId(4),
    ColorId(5),
    ColorId(6),
    ColorId(7),
];

pub const UI_OPTIONS: UiOptions = UiOptions {
    animations_enabled: true,
};

const MAIN_FONT_CHAR_COUNT: usize = 38;

const FONT_STYLE: FontStyle = FontStyle {
    color_id: ColorId(3),
    gap: 1,
    space_width: 3,
};

const BORDER_STYLE: BorderStyle = BorderStyle {
    color_id: ColorId(8),
    width: 1,
    border_type: BorderType::All,
};

const CUBE_BITMAP: Bitmap<UI_BLOCK_CUBE_SIZE> = bitmap!(
    [0 0 0]
    [0 0 .]
    [0 . .]
);

const FILLED_BLOCK_BITMAPS: FilledBlockBitmaps<
    UI_BLOCK_SIZE,
    UI_BLOCK_SIZE,
    BLOCK_COUNT,
> = FilledBlockBitmaps::new(&BLOCK_POINTS, &BLOCK_COLORS, &CUBE_BITMAP);

pub const UI_CONFIG: UiConfig<BLOCK_COUNT> = UiConfig {
    animations: AnimationsConfig {
        duration: AnimationDurations {
            lines: Duration::from_millis(10),
            lines_bar: Duration::from_millis(50),
            score: Duration::from_millis(50),
        },
        frames: AnimationFrames {
            lines: Bitmap::filled(ColorId::BLACK),
            lines_bar: Bitmap::filled(ColorId(4)),
        },
    },
    block_colors: &BLOCK_COLORS,
    digits: &DIGITS,
    blocks: FILLED_BLOCK_BITMAPS,
    block_outlines: BlockOutlineBitmaps::new(&FILLED_BLOCK_BITMAPS),
    centered_blocks: CenteredBlockBitmaps::new(&FILLED_BLOCK_BITMAPS),
    block_cube: CUBE_BITMAP,
    modals: ModalsConfig {
        paused: Bitmap::EMPTY.insert_centered(
            &Bitmap::<39, UI_MODAL_HEIGHT>::filled(ColorId::BLACK)
                .insert_centered_text("PAUSED", &MAIN_FONT, &FONT_STYLE)
                .insert_border(&BORDER_STYLE),
        ),
        game_over: Bitmap::EMPTY.insert_centered(
            &Bitmap::<54, UI_MODAL_HEIGHT>::filled(ColorId::BLACK)
                .insert_centered_text("GAME OVER", &MAIN_FONT, &FONT_STYLE)
                .insert_border(&BORDER_STYLE),
        ),
        start: Bitmap::EMPTY.insert_centered(
            &Bitmap::<54, UI_MODAL_HEIGHT>::filled(ColorId::BLACK)
                .insert_centered_text("TETRIS V3", &MAIN_FONT, &FONT_STYLE)
                .insert_border(&BORDER_STYLE),
        ),
    },
    bg: Bitmap::EMPTY
        .fill_area(Area::new(Vec2U::new(0, 0), Vec2U::new(1, 64)), ColorId(8))
        .fill_area(Area::new(Vec2U::new(16, 0), Vec2U::new(1, 64)), ColorId(8))
        .fill_area(Area::new(Vec2U::new(47, 0), Vec2U::new(1, 64)), ColorId(8))
        .fill_area(Area::new(Vec2U::new(63, 0), Vec2U::new(1, 64)), ColorId(8))
        .fill_area(Area::new(Vec2U::new(0, 63), Vec2U::new(64, 1)), ColorId(8))
        .fill_area(Area::new(Vec2U::new(1, 0), Vec2U::new(15, 1)), ColorId(8))
        .fill_area(Area::new(Vec2U::new(1, 11), Vec2U::new(15, 1)), ColorId(8))
        .fill_area(Area::new(Vec2U::new(1, 21), Vec2U::new(15, 1)), ColorId(8))
        .fill_area(Area::new(Vec2U::new(1, 31), Vec2U::new(15, 1)), ColorId(8))
        .fill_area(Area::new(Vec2U::new(48, 0), Vec2U::new(15, 1)), ColorId(8))
        .fill_area(Area::new(Vec2U::new(48, 31), Vec2U::new(15, 1)), ColorId(8))
        .fill_area(Area::new(Vec2U::new(48, 41), Vec2U::new(15, 1)), ColorId(8))
        .insert_text(Vec2I::new(50, 34), "SCO", &BG_FONT, &FONT_STYLE)
        .insert_text(Vec2I::new(3, 14), "LVL", &BG_FONT, &FONT_STYLE),
    positions: BitmapPositions {
        hold_block: Vec2I::new(1, 1),
        level: Vec2I::new(3, 24),
        modal: Vec2I::new(0, 26),
        board: Vec2I::new(17, 0),
        block_queue: Vec2I::new(48, 1),
        score: Vec2I::new(50, 44),
        lines_bar: Vec2I::new(13, 62),
    },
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

pub const BLOCK_COUNT: usize = 7;

const BLOCK_CUBE_COUNT: usize = 4;

const BLOCK_SHAPES: [BlockShape<BLOCK_CUBE_COUNT>; BLOCK_COUNT] = [
    BlockShape::new(points![(-1, 0), (0, 0), (1, 0), (2, 0)], Vec2I::RIGHT),
    BlockShape::new(points![(0, -1), (1, -1), (0, 0), (1, 0)], Vec2I::UP),
    BlockShape::new(points![(-1, -1), (0, -1), (0, 0), (1, 0)], Vec2I::ZERO),
    BlockShape::new(points![(0, -1), (1, -1), (-1, 0), (0, 0)], Vec2I::ZERO),
    BlockShape::new(points![(0, -1), (-1, 0), (0, 0), (1, 0)], Vec2I::ZERO),
    BlockShape::new(points![(-1, -1), (-1, 0), (0, 0), (1, 0)], Vec2I::ZERO),
    BlockShape::new(points![(1, -1), (-1, 0), (0, 0), (1, 0)], Vec2I::ZERO),
];

const BLOCK_POINTS: BlockPoints<BLOCK_CUBE_COUNT, BLOCK_COUNT> =
    BlockPoints::new(&BLOCK_SHAPES);

pub const GAME_CONFIG: GameConfig<BLOCK_CUBE_COUNT, BLOCK_COUNT> = GameConfig {
    block_points: BLOCK_POINTS,
    initial_block_position: Vec2I::new(4, 2),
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

pub const MAIN_FONT: Font<UI_CHAR_WIDTH, UI_CHAR_HEIGHT, MAIN_FONT_CHAR_COUNT> =
    Font::new([
        (
            'A',
            bitmap!(
                [. 0 0 . .]
                [0 . . 0 .]
                [0 0 0 0 .]
                [0 . . 0 .]
                [0 . . 0 .]
            ),
        ),
        (
            'B',
            bitmap!(
                [0 0 0 . .]
                [0 . . 0 .]
                [0 0 0 . .]
                [0 . . 0 .]
                [0 0 0 . .]
            ),
        ),
        (
            'C',
            bitmap!(
                [. 0 0 0 .]
                [0 . . . .]
                [0 . . . .]
                [0 . . . .]
                [. 0 0 0 .]
            ),
        ),
        (
            'D',
            bitmap!(
                [0 0 0 . .]
                [0 . . 0 .]
                [0 . . 0 .]
                [0 . . 0 .]
                [0 0 0 . .]
            ),
        ),
        (
            'E',
            bitmap!(
                [0 0 0 0 .]
                [0 . . . .]
                [0 0 0 . .]
                [0 . . . .]
                [0 0 0 0 .]
            ),
        ),
        (
            'F',
            bitmap!(
                [0 0 0 0 .]
                [0 . . . .]
                [0 0 0 . .]
                [0 . . . .]
                [0 . . . .]
            ),
        ),
        (
            'G',
            bitmap!(
                [. 0 0 0 .]
                [0 . . . .]
                [0 . 0 0 .]
                [0 . . 0 .]
                [. 0 0 0 .]
            ),
        ),
        (
            'H',
            bitmap!(
                [0 . . 0 .]
                [0 . . 0 .]
                [0 0 0 0 .]
                [0 . . 0 .]
                [0 . . 0 .]
            ),
        ),
        (
            'I',
            bitmap!(
                [0 0 0 . .]
                [. 0 . . .]
                [. 0 . . .]
                [. 0 . . .]
                [0 0 0 . .]
            ),
        ),
        (
            'J',
            bitmap!(
                [. . . 0 .]
                [. . . 0 .]
                [. . . 0 .]
                [0 . . 0 .]
                [. 0 0 . .]
            ),
        ),
        (
            'K',
            bitmap!(
                [0 . . 0 .]
                [0 . 0 . .]
                [0 0 . . .]
                [0 . 0 . .]
                [0 . . 0 .]
            ),
        ),
        (
            'L',
            bitmap!(
                [0 . . . .]
                [0 . . . .]
                [0 . . . .]
                [0 . . . .]
                [0 0 0 0 .]
            ),
        ),
        (
            'M',
            bitmap!(
                [0 . . . 0]
                [0 0 . 0 0]
                [0 . 0 . 0]
                [0 . . . 0]
                [0 . . . 0]
            ),
        ),
        (
            'N',
            bitmap!(
                [0 . . . 0]
                [0 0 . . 0]
                [0 . 0 . 0]
                [0 . . 0 0]
                [0 . . . 0]
            ),
        ),
        (
            'O',
            bitmap!(
                [. 0 0 0 .]
                [0 . . . 0]
                [0 . . . 0]
                [0 . . . 0]
                [. 0 0 0 .]
            ),
        ),
        (
            'P',
            bitmap!(
                [0 0 0 . .]
                [0 . . 0 .]
                [0 0 0 . .]
                [0 . . . .]
                [0 . . . .]
            ),
        ),
        (
            'R',
            bitmap!(
                [0 0 0 . .]
                [0 . . 0 .]
                [0 0 0 . .]
                [0 . . 0 .]
                [0 . . 0 .]
            ),
        ),
        (
            'S',
            bitmap!(
                [. 0 0 0 0]
                [0 . . . .]
                [. 0 0 0 .]
                [. . . . 0]
                [0 0 0 0 .]
            ),
        ),
        (
            'T',
            bitmap!(
                [0 0 0 0 0]
                [. . 0 . .]
                [. . 0 . .]
                [. . 0 . .]
                [. . 0 . .]
            ),
        ),
        (
            'U',
            bitmap!(
                [0 . . . 0]
                [0 . . . 0]
                [0 . . . 0]
                [0 . . . 0]
                [. 0 0 0 .]
            ),
        ),
        (
            'V',
            bitmap!(
                [0 . . . 0]
                [0 . . . 0]
                [0 . . . 0]
                [. 0 . 0 .]
                [. . 0 . .]
            ),
        ),
        (
            'W',
            bitmap!(
                [0 . . . 0]
                [0 . . . 0]
                [0 . 0 . 0]
                [0 0 . 0 0]
                [0 . . . 0]
            ),
        ),
        (
            'X',
            bitmap!(
                [0 . . . 0]
                [. 0 . 0 .]
                [. . 0 . .]
                [. 0 . 0 .]
                [0 . . . 0]
            ),
        ),
        (
            'Y',
            bitmap!(
                [0 . . . 0]
                [. 0 . 0 .]
                [. . 0 . .]
                [. . 0 . .]
                [. . 0 . .]
            ),
        ),
        (
            'Z',
            bitmap!(
                [0 0 0 0 0]
                [. . . 0 .]
                [. . 0 . .]
                [. 0 . . .]
                [0 0 0 0 0]
            ),
        ),
        (
            '0',
            bitmap!(
                [. 0 0 . .]
                [0 . . 0 .]
                [0 . . 0 .]
                [0 . . 0 .]
                [. 0 0 . .]
            ),
        ),
        (
            '1',
            bitmap!(
                [. 0 . . .]
                [0 0 . . .]
                [. 0 . . .]
                [. 0 . . .]
                [0 0 0 . .]
            ),
        ),
        (
            '2',
            bitmap!(
                [0 0 0 . .]
                [. . . 0 .]
                [. 0 0 . .]
                [0 . . . .]
                [0 0 0 0 .]
            ),
        ),
        (
            '3',
            bitmap!(
                [0 0 0 . .]
                [. . . 0 .]
                [. 0 0 . .]
                [. . . 0 .]
                [0 0 0 . .]
            ),
        ),
        (
            '4',
            bitmap!(
                [0 . . 0 .]
                [0 . . 0 .]
                [0 0 0 0 .]
                [. . . 0 .]
                [. . . 0 .]
            ),
        ),
        (
            '5',
            bitmap!(
                [0 0 0 0 .]
                [0 . . . .]
                [0 0 0 . .]
                [. . . 0 .]
                [0 0 0 . .]
            ),
        ),
        (
            '6',
            bitmap!(
                [. 0 0 . .]
                [0 . . . .]
                [0 0 0 . .]
                [0 . . 0 .]
                [. 0 0 . .]
            ),
        ),
        (
            '7',
            bitmap!(
                [0 0 0 0 .]
                [. . . 0 .]
                [. . 0 . .]
                [. 0 . . .]
                [0 . . . .]
            ),
        ),
        (
            '8',
            bitmap!(
                [. 0 0 . .]
                [0 . . 0 .]
                [. 0 0 . .]
                [0 . . 0 .]
                [. 0 0 . .]
            ),
        ),
        (
            '9',
            bitmap!(
                [. 0 0 . .]
                [0 . . 0 .]
                [. 0 0 0 .]
                [. . . 0 .]
                [. 0 0 . .]
            ),
        ),
        (
            '-',
            bitmap!(
                [. . . . .]
                [. . . . .]
                [0 0 0 . .]
                [. . . . .]
                [. . . . .]
            ),
        ),
        (
            '+',
            bitmap!(
                [. . . . .]
                [. 0 . . .]
                [0 0 0 . .]
                [. 0 . . .]
                [. . . . .]
            ),
        ),
        (
            '*',
            bitmap!(
                [. . . . .]
                [0 . 0 . .]
                [. 0 . . .]
                [0 . 0 . .]
                [. . . . .]
            ),
        ),
    ]);

pub const BG_FONT: Font<UI_DIGIT_WIDTH, UI_DIGIT_HEIGHT, 5> = Font::new([
    (
        'L',
        bitmap!(
            [0 . .]
            [0 . .]
            [0 . .]
            [0 . .]
            [0 0 0]
        ),
    ),
    (
        'V',
        bitmap!(
            [0 . 0]
            [0 . 0]
            [0 . 0]
            [0 . 0]
            [. 0 .]
        ),
    ),
    (
        'S',
        bitmap!(
            [0 0 0]
            [0 . .]
            [0 0 0]
            [. . 0]
            [0 0 0]
        ),
    ),
    (
        'C',
        bitmap!(
            [0 0 0]
            [0 . .]
            [0 . .]
            [0 . .]
            [0 0 0]
        ),
    ),
    (
        'O',
        bitmap!(
            [0 0 0]
            [0 . 0]
            [0 . 0]
            [0 . 0]
            [0 0 0]
        ),
    ),
]);

const DIGITS: Digits<UI_DIGIT_WIDTH, UI_DIGIT_HEIGHT> = Digits::new(
    ColorId(3),
    [
        bitmap!(
            [0 0 0]
            [0 . 0]
            [0 . 0]
            [0 . 0]
            [0 0 0]
        ),
        bitmap!(
            [. . 0]
            [. . 0]
            [. . 0]
            [. . 0]
            [. . 0]
        ),
        bitmap!(
            [0 0 0]
            [. . 0]
            [0 0 0]
            [0 . .]
            [0 0 0]
        ),
        bitmap!(
            [0 0 0]
            [. . 0]
            [0 0 0]
            [. . 0]
            [0 0 0]
        ),
        bitmap!(
            [0 . 0]
            [0 . 0]
            [0 0 0]
            [. . 0]
            [. . 0]
        ),
        bitmap!(
            [0 0 0]
            [0 . .]
            [0 0 0]
            [. . 0]
            [0 0 0]
        ),
        bitmap!(
            [0 0 0]
            [0 . .]
            [0 0 0]
            [0 . 0]
            [0 0 0]
        ),
        bitmap!(
            [0 0 0]
            [. . 0]
            [. . 0]
            [. . 0]
            [. . 0]
        ),
        bitmap!(
            [0 0 0]
            [0 . 0]
            [0 0 0]
            [0 . 0]
            [0 0 0]
        ),
        bitmap!(
            [0 0 0]
            [0 . 0]
            [0 0 0]
            [. . 0]
            [0 0 0]
        ),
    ],
);
