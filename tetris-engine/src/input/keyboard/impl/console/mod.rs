use core::time::Duration;
use std::io;

use crossterm::ExecutableCommand;
use crossterm::event::{Event, KeyCode, poll, read};
use crossterm::terminal::{
    Clear,
    ClearType,
    disable_raw_mode,
    enable_raw_mode,
};
use thiserror::Error;

use crate::input::InputAction;
use crate::input::keyboard::Keyboard;

pub struct ConsoleKeyboardImpl<'a, const N: usize> {
    controls: &'a [(KeyCode, InputAction); N],
}

#[derive(Error, Debug)]
enum ConsoleKeyboardError {
    #[error(transparent)]
    Io(#[from] io::Error),
}

impl<'a, const N: usize> ConsoleKeyboardImpl<'a, N> {
    #[must_use]
    pub fn new(controls: &'a [(KeyCode, InputAction); N]) -> Self {
        enable_raw_mode().map_err(ConsoleKeyboardError::Io).unwrap();
        Self { controls }
    }

    fn read_key() -> Option<KeyCode> {
        match read().unwrap() {
            Event::Key(key) => return Some(key.code),
            Event::Resize(..) => {
                io::stdout()
                    .execute(Clear(ClearType::All))
                    .map_err(ConsoleKeyboardError::Io)
                    .unwrap();
            }
            _ => (),
        }
        None
    }
}

impl<const N: usize> Drop for ConsoleKeyboardImpl<'_, N> {
    fn drop(&mut self) {
        disable_raw_mode()
            .map_err(ConsoleKeyboardError::Io)
            .unwrap();
    }
}

impl<const N: usize> Keyboard for ConsoleKeyboardImpl<'_, N> {
    type Action = InputAction;

    fn action(&mut self) -> Option<Self::Action> {
        poll(Duration::from_millis(8))
            .map_err(ConsoleKeyboardError::Io)
            .unwrap()
            .then(Self::read_key)?
            .and_then(|key| {
                self.controls.iter().find(|c| c.0 == key).map(|(_, a)| *a)
            })
    }
}
