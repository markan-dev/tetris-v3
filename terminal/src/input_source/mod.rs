use core::time::Duration;
use std::io;

use crossterm::event::{Event, KeyCode, KeyEventKind};
use crossterm::terminal::{
    Clear,
    ClearType,
    disable_raw_mode,
    enable_raw_mode,
};
use crossterm::{ExecutableCommand, event};
use tetris_v3::input_source::{InputEvent, InputSource};
use thiserror::Error;

#[derive(Debug, Clone)]
pub struct TerminalInputSourceImpl {
    key_events: fn(KeyCode) -> Option<InputEvent>,
    pool_duration: Duration,
}

#[derive(Error, Debug)]
enum TerminalInputSourceError {
    #[error(transparent)]
    Io(#[from] io::Error),
}

impl TerminalInputSourceImpl {
    #[must_use]
    pub fn new(
        key_events: fn(KeyCode) -> Option<InputEvent>,
        pool_duration: Duration,
    ) -> Self {
        enable_raw_mode()
            .map_err(TerminalInputSourceError::Io)
            .unwrap();
        Self {
            key_events,
            pool_duration,
        }
    }

    fn read_key() -> Option<KeyCode> {
        let event =
            event::read().map_err(TerminalInputSourceError::Io).unwrap();
        match event {
            Event::Key(key) if key.kind == KeyEventKind::Press => {
                return Some(key.code);
            }
            Event::Resize(..) => {
                io::stdout()
                    .execute(Clear(ClearType::All))
                    .map_err(TerminalInputSourceError::Io)
                    .unwrap();
            }
            _ => (),
        }
        None
    }
}

impl Drop for TerminalInputSourceImpl {
    fn drop(&mut self) {
        disable_raw_mode()
            .map_err(TerminalInputSourceError::Io)
            .unwrap();
    }
}

impl InputSource for TerminalInputSourceImpl {
    fn read(&mut self) -> Option<InputEvent> {
        event::poll(self.pool_duration)
            .map_err(TerminalInputSourceError::Io)
            .unwrap()
            .then(Self::read_key)?
            .and_then(|key| (self.key_events)(key))
    }
}
