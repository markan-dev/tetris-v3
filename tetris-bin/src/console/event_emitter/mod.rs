mod config;

use std::io;

pub use config::*;
use tetris_backend::core::{EventEmitter, GameEvent};
use tetris_matrix_ui::crossterm::ExecutableCommand;
use tetris_matrix_ui::crossterm::event::{self, Event, KeyCode, KeyEventKind};
use tetris_matrix_ui::crossterm::terminal::{
    Clear,
    ClearType,
    disable_raw_mode,
    enable_raw_mode,
};
use thiserror::Error;

#[derive(Debug, Clone)]
pub struct ConsoleEventEmitterImpl<'a> {
    config: &'a EventEmitterConfig,
}

#[derive(Error, Debug)]
enum ConsoleEventEmitterError {
    #[error(transparent)]
    Io(#[from] io::Error),
}

impl<'a> ConsoleEventEmitterImpl<'a> {
    #[must_use]
    pub fn new(config: &'a EventEmitterConfig) -> Self {
        enable_raw_mode()
            .map_err(ConsoleEventEmitterError::Io)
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
                    .map_err(ConsoleEventEmitterError::Io)
                    .unwrap();
            }
            _ => (),
        }
        None
    }
}

impl Drop for ConsoleEventEmitterImpl<'_> {
    fn drop(&mut self) {
        disable_raw_mode()
            .map_err(ConsoleEventEmitterError::Io)
            .unwrap();
    }
}

impl EventEmitter for ConsoleEventEmitterImpl<'_> {
    fn pool(&mut self) -> Option<GameEvent> {
        event::poll(self.config.pool_duration)
            .map_err(ConsoleEventEmitterError::Io)
            .unwrap()
            .then(Self::read_key)?
            .and_then(|key| (self.config.controls)(key))
    }
}
