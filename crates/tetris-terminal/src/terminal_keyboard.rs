use core::time::Duration;

use crossterm::event;
use crossterm::event::{Event, KeyCode, KeyEventKind};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use tetris::core::{InputEvent, Keyboard};

#[derive(Debug, Clone)]
pub struct TerminalKeyboard {
    poll_duration: Duration,
    keymap: fn(KeyCode) -> Option<InputEvent>,
}

impl TerminalKeyboard {
    #[must_use]
    pub fn new(
        poll_duration: Duration,
        keymap: fn(KeyCode) -> Option<InputEvent>,
    ) -> Self {
        enable_raw_mode().unwrap();
        Self {
            poll_duration,
            keymap,
        }
    }

    fn read_key() -> Option<KeyCode> {
        let key = event::read().unwrap();
        if let Event::Key(key) = key
            && key.kind == KeyEventKind::Press
        {
            return Some(key.code);
        }
        None
    }
}

impl Drop for TerminalKeyboard {
    fn drop(&mut self) {
        disable_raw_mode().unwrap();
    }
}

impl Keyboard for TerminalKeyboard {
    fn poll_event(&mut self) -> Option<InputEvent> {
        event::poll(self.poll_duration)
            .unwrap()
            .then(Self::read_key)?
            .and_then(|key| (self.keymap)(key))
    }
}
