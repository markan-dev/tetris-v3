use tetris_backend::core::app::game::block::BlockId;
use tetris_backend::core::app::ui::ColorId;
use tetris_backend::core::math::Vec2U;
use tetris_matrix_ui::crossterm::style::Color;
use tetris_matrix_ui::ui::{Theme, UiBoardConfig, UiConfig};

pub const DISPLAY_X: usize = 64;
pub const DISPLAY_Y: usize = 64;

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

pub const UI_CONFIG: UiConfig = UiConfig {
    board: UiBoardConfig {
        position: Vec2U::new(15, 0),
        cube_size: 3,
    },
    theme: Theme {
        block: |id| match id {
            BlockId(0) => ColorId(1),
            BlockId(1) => ColorId(2),
            BlockId(2) => ColorId(3),
            BlockId(3) => ColorId(4),
            BlockId(4) => ColorId(5),
            BlockId(5) => ColorId(6),
            BlockId(6) => ColorId(7),
            BlockId(_) => ColorId(0),
        },
        background: ColorId(0),
        foreground: ColorId(3),
        highlight: ColorId(4),
    },
};
