use core::time::Duration;
use std::io;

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
pub struct ConsoleEventEmitterImpl<'a, const N: usize> {
    controls: &'a [(KeyCode, GameEvent); N],
}

#[derive(Error, Debug)]
enum ConsoleEventEmitterError {
    #[error(transparent)]
    Io(#[from] io::Error),
}

impl<'a, const N: usize> ConsoleEventEmitterImpl<'a, N> {
    #[must_use]
    pub fn new(controls: &'a [(KeyCode, GameEvent); N]) -> Self {
        enable_raw_mode()
            .map_err(ConsoleEventEmitterError::Io)
            .unwrap();
        Self { controls }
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

impl<const N: usize> Drop for ConsoleEventEmitterImpl<'_, N> {
    fn drop(&mut self) {
        disable_raw_mode()
            .map_err(ConsoleEventEmitterError::Io)
            .unwrap();
    }
}

impl<const N: usize> EventEmitter for ConsoleEventEmitterImpl<'_, N> {
    fn pool(&mut self) -> Option<GameEvent> {
        event::poll(Duration::from_millis(8))
            .map_err(ConsoleEventEmitterError::Io)
            .unwrap()
            .then(Self::read_key)?
            .and_then(|key| {
                self.controls.iter().find(|c| c.0 == key).map(|(_, a)| *a)
            })
    }
}
