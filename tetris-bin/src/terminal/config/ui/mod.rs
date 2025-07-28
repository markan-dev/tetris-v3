use tetris_matrix_ui::Widget;
use tetris_matrix_ui::crossterm::style::Color;

use crate::config::backend::{BLOCK_QUEUE_L, BOARD_X, BOARD_Y, MAX_POINTS_C};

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

pub const UI_WIDGETS: [Widget<
    BOARD_X,
    BOARD_Y,
    BLOCK_QUEUE_L,
    MAX_POINTS_C,
    DISPLAY_X,
    DISPLAY_Y,
>; 0] = [];
