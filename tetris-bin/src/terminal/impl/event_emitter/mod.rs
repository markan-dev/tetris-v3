use std::io;

use tetris_backend::core::app::event_emitter::{EventEmitter, InputEvent};
use tetris_matrix_ui::crossterm::ExecutableCommand;
use tetris_matrix_ui::crossterm::event::{self, Event, KeyCode, KeyEventKind};
use tetris_matrix_ui::crossterm::terminal::{
    Clear,
    ClearType,
    disable_raw_mode,
    enable_raw_mode,
};
use thiserror::Error;

use crate::event_emitter::EventEmitterConfig;

#[derive(Debug, Clone)]
pub struct TerminalEventEmitterImpl<'a> {
    config: &'a EventEmitterConfig,
}

#[derive(Error, Debug)]
enum TerminalEventEmitterError {
    #[error(transparent)]
    Io(#[from] io::Error),
}

impl<'a> TerminalEventEmitterImpl<'a> {
    #[must_use]
    pub fn new(config: &'a EventEmitterConfig) -> Self {
        enable_raw_mode()
            .map_err(TerminalEventEmitterError::Io)
            .unwrap();
        Self { config }
    }

    fn read_key() -> Option<KeyCode> {
        match event::read().unwrap() {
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

impl Drop for TerminalEventEmitterImpl<'_> {
    fn drop(&mut self) {
        disable_raw_mode()
            .map_err(TerminalEventEmitterError::Io)
            .unwrap();
    }
}

impl EventEmitter for TerminalEventEmitterImpl<'_> {
    fn read(&mut self) -> Option<InputEvent> {
        event::poll(self.config.pool_duration)
            .map_err(TerminalEventEmitterError::Io)
            .unwrap()
            .then(Self::read_key)?
            .and_then(|key| (self.config.key_events)(key))
    }
}
