use std::time::Duration;

use crossterm::{
    event::{poll, read, Event, KeyCode},
    terminal::enable_raw_mode,
};

use crate::tetris::InputReader;

pub struct ConsoleInputReaderImpl {}

impl ConsoleInputReaderImpl {
    pub fn new() -> Self {
        enable_raw_mode().unwrap();
        Self {}
    }
}

impl InputReader<KeyCode> for ConsoleInputReaderImpl {
    fn get_char(&mut self) -> Option<KeyCode> {
        if poll(Duration::from_millis(8)).unwrap() {
            if let Event::Key(key) = read().unwrap() {
                return Some(key.code);
            }
        }
        return None;
    }
}
