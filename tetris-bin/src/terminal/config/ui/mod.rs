use tetris_matrix_ui::crossterm::style::Color;
use tetris_matrix_ui::ui::UiConfig;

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

pub const UI_CONFIG: UiConfig = UiConfig {};
