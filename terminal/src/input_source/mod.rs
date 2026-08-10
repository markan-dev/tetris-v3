use core::time::Duration;

use crossterm::event;
use crossterm::event::{Event, KeyCode, KeyEventKind};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use tetris_v3::input_source::{InputEvent, InputSource};

#[derive(Debug, Clone)]
pub struct TerminalInputSourceImpl {
    key_events: fn(KeyCode) -> Option<InputEvent>,
    pool_duration: Duration,
}

impl TerminalInputSourceImpl {
    #[must_use]
    pub fn new(
        key_events: fn(KeyCode) -> Option<InputEvent>,
        pool_duration: Duration,
    ) -> Self {
        enable_raw_mode().unwrap();
        Self {
            key_events,
            pool_duration,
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

impl Drop for TerminalInputSourceImpl {
    fn drop(&mut self) {
        disable_raw_mode().unwrap();
    }
}

impl InputSource for TerminalInputSourceImpl {
    fn read(&mut self) -> Option<InputEvent> {
        event::poll(self.pool_duration)
            .unwrap()
            .then(Self::read_key)?
            .and_then(|key| (self.key_events)(key))
    }
}
