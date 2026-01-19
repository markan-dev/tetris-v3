use core::time::Duration;
use std::io;

use tetris_backend::core::event_emitter::{EventEmitter, InputEvent};
use tetris_backend::crossterm::event::{Event, KeyCode, KeyEventKind};
use tetris_backend::crossterm::terminal::{
    Clear,
    ClearType,
    disable_raw_mode,
    enable_raw_mode,
};
use tetris_backend::crossterm::{ExecutableCommand, event};
use thiserror::Error;

#[derive(Debug, Clone)]
pub struct TerminalEventEmitterImpl {
    key_events: fn(KeyCode) -> Option<InputEvent>,
    pool_duration: Duration,
}

#[derive(Error, Debug)]
enum TerminalEventEmitterError {
    #[error(transparent)]
    Io(#[from] io::Error),
}

impl TerminalEventEmitterImpl {
    #[must_use]
    pub fn new(
        key_events: fn(KeyCode) -> Option<InputEvent>,
        pool_duration: Duration,
    ) -> Self {
        enable_raw_mode()
            .map_err(TerminalEventEmitterError::Io)
            .unwrap();
        Self {
            key_events,
            pool_duration,
        }
    }

    fn read_key() -> Option<KeyCode> {
        let event = event::read()
            .map_err(TerminalEventEmitterError::Io)
            .unwrap();
        match event {
            Event::Key(key) => {
                if key.kind == KeyEventKind::Press {
                    return Some(key.code);
                }
            }
            Event::Resize(..) => {
                io::stdout()
                    .execute(Clear(ClearType::All))
                    .map_err(TerminalEventEmitterError::Io)
                    .unwrap();
            }
            _ => (),
        }
        None
    }
}

impl Drop for TerminalEventEmitterImpl {
    fn drop(&mut self) {
        disable_raw_mode()
            .map_err(TerminalEventEmitterError::Io)
            .unwrap();
    }
}

impl EventEmitter for TerminalEventEmitterImpl {
    fn read(&mut self) -> Option<InputEvent> {
        event::poll(self.pool_duration)
            .map_err(TerminalEventEmitterError::Io)
            .unwrap()
            .then(Self::read_key)?
            .and_then(|key| (self.key_events)(key))
    }
}
