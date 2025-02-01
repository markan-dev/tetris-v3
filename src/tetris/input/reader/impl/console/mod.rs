use std::time::Duration;

use crossterm::event::{Event, KeyCode, poll, read};
use crossterm::terminal::enable_raw_mode;

use crate::input::reader::InputReader;

pub struct ConsoleInputReaderImpl {}

impl ConsoleInputReaderImpl {
    #[must_use]
    pub fn new() -> Self {
        enable_raw_mode().unwrap();
        Self {}
    }

    fn read() -> Option<KeyCode> {
        if let Event::Key(key) = read().unwrap() {
            return Some(key.code);
        }
        None
    }
}

impl Default for ConsoleInputReaderImpl {
    fn default() -> Self {
        Self::new()
    }
}

impl InputReader for ConsoleInputReaderImpl {
    type KeyId = KeyCode;

    fn get_char(&mut self) -> Option<Self::KeyId> {
        poll(Duration::from_millis(8)).unwrap().then(Self::read)?
    }
}
