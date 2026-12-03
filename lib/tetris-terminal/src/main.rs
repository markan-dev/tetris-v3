mod system_time;
mod terminal_display;
mod terminal_keyboard;

use core::time::Duration;

use crossterm::event::KeyCode;
use tetris::DeltaTimer;
use tetris::config::{DISPLAY_S, run_tetris};
use tetris::core::InputEvent;

use crate::system_time::SystemTime;
use crate::terminal_display::TerminalDisplay;
use crate::terminal_keyboard::TerminalKeyboard;

const fn keymap(key_code: KeyCode) -> Option<InputEvent> {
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
}

fn main() {
    let poll_duration = Duration::from_millis(6);

    let rng = rand::rng();
    let timer = DeltaTimer::new(SystemTime::new());
    let input = TerminalKeyboard::new(poll_duration, keymap);
    let display = TerminalDisplay::new(DISPLAY_S);

    run_tetris(rng, timer, input, display);
}
