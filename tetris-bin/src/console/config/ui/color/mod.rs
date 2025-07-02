use tetris_64x64_matrix_ui::crossterm::style::Color;
use tetris_backend::core::ui::ColorId;

use crate::config::game::BLOCK_COUNT;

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

pub const BLOCK_COLORS: [ColorId; BLOCK_COUNT] = [
    ColorId(1),
    ColorId(2),
    ColorId(3),
    ColorId(4),
    ColorId(5),
    ColorId(6),
    ColorId(7),
];
