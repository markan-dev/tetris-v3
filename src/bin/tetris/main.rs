mod default;

use std::ops::Mul;

use crossterm::event::KeyCode;
use default::{
    create_console_keyboard, create_console_ui, create_game_controller,
};
use tetris::prelude::*;

const B2B_APPLIER: fn(u32) -> u32 = |p| p + p / 2;

const CONFIG: Config<KeyCode, 4, 7, 2> = Config {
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
        bg: UiBackgroundConfig {
            color: ColorId::BLACK,
            border: UiBorderConfig {
                color: ColorId(8),
                rectangles: [
                    Rectangle::new(Vec2I::new(0, 0), Vec2U::new(64, 1)),
                    Rectangle::new(Vec2I::new(0, 63), Vec2U::new(64, 1)),
                ],
            },
        },
        block: UiBlockConfig {
            cube_size: 3,
            hold: Rectangle::new(Vec2I::new(1, 1), Vec2U::new(15, 10)),
        },
        board: Rectangle::new(Vec2I::new(17, 0), Vec2U::new(30, 63)),
    },
};

fn main() {
    let options = GameOptions {
        initial_level: 1,
        ghost_enabled: true,
    };
    let keyboard = create_console_keyboard(&CONFIG.controls);
    let ui = create_console_ui::<64, 64, 10, 21, 4, 3, 2>(&CONFIG.ui);

    let mut game = create_game_controller(&CONFIG, options, keyboard, ui);
    game.play();
}
