use std::time::Duration;

use crossterm::{
    event::{poll, read, Event, KeyCode},
    terminal::enable_raw_mode,
};

use crate::tetris::InputReader;

#[derive(Debug, PartialEq, Eq)]
enum ConsoleInputReaderError {
    EnableRawMode,
    Pool,
    Read,
}

pub struct ConsoleInputReaderImpl {}

impl ConsoleInputReaderImpl {
    pub fn new() -> Self {
        enable_raw_mode()
            .map_err(|_| ConsoleInputReaderError::EnableRawMode)
            .unwrap();
        Self {}
    }

    fn read() -> Option<KeyCode> {
        if let Event::Key(key) =
            read().map_err(|_| ConsoleInputReaderError::Read).unwrap()
        {
            return Some(key.code);
        }
        None
    }
}

impl InputReader<KeyCode> for ConsoleInputReaderImpl {
    fn get_char(&mut self) -> Option<KeyCode> {
        if poll(Duration::from_millis(8))
            .map_err(|_| ConsoleInputReaderError::Pool)
            .unwrap()
        {
            Self::read()
        } else {
            None
        }
    }
}
