use std::collections::HashMap;
use std::io;
use std::time::Duration;

use crossterm::ExecutableCommand;
use crossterm::event::{Event, KeyCode, poll, read};
use crossterm::terminal::{
    Clear, ClearType, disable_raw_mode, enable_raw_mode,
};

use crate::input::InputAction;
use crate::input::keyboard::Keyboard;

pub struct ConsoleKeyboardImpl<'a> {
    controls: &'a HashMap<KeyCode, InputAction>,
}

impl<'a> ConsoleKeyboardImpl<'a> {
    #[must_use]
    pub fn new(controls: &'a HashMap<KeyCode, InputAction>) -> Self {
        enable_raw_mode().unwrap();
        Self { controls }
    }

    fn read_key() -> Option<KeyCode> {
        match read().unwrap() {
            Event::Key(key) => Some(key.code),
            Event::Resize(..) => {
                io::stdout().execute(Clear(ClearType::All)).unwrap();
                None
            }
            _ => None,
        }
    }
}

impl Drop for ConsoleKeyboardImpl<'_> {
    fn drop(&mut self) {
        disable_raw_mode().unwrap();
    }
}

impl Keyboard for ConsoleKeyboardImpl<'_> {
    type Action = InputAction;

    fn action(&mut self) -> Option<Self::Action> {
        let pressed_key = poll(Duration::from_millis(8))
            .unwrap()
            .then(Self::read_key)?;
        pressed_key.and_then(|key| self.controls.get(&key).cloned())
    }
}
