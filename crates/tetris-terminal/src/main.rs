mod system_time;
mod terminal_keyboard;
mod terminal_matrix_display;

use core::time::Duration;

use crossterm::event::KeyCode;
use tetris::config::{run_tetris, DISPLAY_S};
use tetris::core::InputEvent;

use crate::system_time::SystemTime;
use crate::terminal_keyboard::TerminalKeyboard;
use crate::terminal_matrix_display::TerminalMatrixDisplay;

fn main() {
    let key_events = |key_code: KeyCode| {
        Some(match key_code {
            KeyCode::Char('h') | KeyCode::Left => InputEvent::Move(-1),
            KeyCode::Char('j') | KeyCode::Down => InputEvent::SoftDrop,
            KeyCode::Char('l') | KeyCode::Right => InputEvent::Move(1),
            KeyCode::Char('k') | KeyCode::Up => InputEvent::Rotate(1),
            KeyCode::Char('z') => InputEvent::Rotate(-1),
            KeyCode::Char(' ') => InputEvent::HardDrop,
            KeyCode::Char('c') => InputEvent::Hold,
            KeyCode::Char('s') => InputEvent::Play,
            KeyCode::Char('p') => InputEvent::Pause,
            KeyCode::Char('q') => InputEvent::Quit,
            _ => return None,
        })
    };

    let pool_duration = Duration::from_millis(6);

    let rng = rand::rng();
    let time = SystemTime::new();
    let input = TerminalKeyboard::new(key_events, pool_duration);
    let display = TerminalMatrixDisplay::new(DISPLAY_S);

    run_tetris(rng, time, input, display);
}
