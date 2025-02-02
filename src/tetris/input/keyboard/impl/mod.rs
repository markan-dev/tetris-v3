use std::time::Duration;

use crossterm::event::{Event, KeyCode, poll, read};
use crossterm::terminal::enable_raw_mode;

use crate::input::keyboard::Keyboard;

pub struct ConsoleKeyboardImpl {}

impl ConsoleKeyboardImpl {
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

impl Default for ConsoleKeyboardImpl {
    fn default() -> Self {
        Self::new()
    }
}

impl Keyboard for ConsoleKeyboardImpl {
    type KeyId = KeyCode;

    fn get_pressed_key(&mut self) -> Option<Self::KeyId> {
        poll(Duration::from_millis(8)).unwrap().then(Self::read)?
    }
}
