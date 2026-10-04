mod input_source;
mod matrix_display;
mod time;

use core::time::Duration;

use config::app::run_tetris;
use config::frontend::DISPLAY_S;
use crossterm::event::KeyCode;
use tetris_v3::input_source::InputEvent;

use crate::input_source::TerminalInputSourceImpl;
use crate::matrix_display::TerminalMatrixDisplayImpl;
use crate::time::SystemTimeImpl;

fn main() {
    let key_events = |key_code: KeyCode| {
        Some(match key_code {
            KeyCode::Char('h') | KeyCode::Left => InputEvent::Move(-1),
            KeyCode::Char('j') | KeyCode::Down => InputEvent::SoftDrop,
            KeyCode::Char('l') | KeyCode::Right => InputEvent::Move(1),
            KeyCode::Char('k') | KeyCode::Up => InputEvent::Rotate(1),
            KeyCode::Char('z') => InputEvent::Rotate(-1),
            KeyCode::Char('x') => InputEvent::HardDrop(false),
            KeyCode::Char(' ') => InputEvent::HardDrop(true),
            KeyCode::Char('c') => InputEvent::Hold,
            KeyCode::Char('s') => InputEvent::Play,
            KeyCode::Char('p') => InputEvent::Pause,
            KeyCode::Char('q') => InputEvent::Quit,
            _ => return None,
        })
    };

    let pool_duration = Duration::from_millis(8);

    let rng = rand::rng();
    let time = SystemTimeImpl::new();
    let input = TerminalInputSourceImpl::new(key_events, pool_duration);
    let display = TerminalMatrixDisplayImpl::new(DISPLAY_S);

    run_tetris(rng, time, input, display);
}
