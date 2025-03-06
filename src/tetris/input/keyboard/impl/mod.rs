use std::time::Duration;

use crossterm::event::{Event, KeyCode, poll, read};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};

use crate::input::Controls;
use crate::input::input_action_id::InputActionId;
use crate::input::keyboard::Keyboard;

pub struct ConsoleKeyboardImpl {
    controls: Box<dyn Controls<KeyId = KeyCode>>,
}

impl ConsoleKeyboardImpl {
    #[must_use]
    pub fn new(controls: Box<dyn Controls<KeyId = KeyCode>>) -> Self {
        enable_raw_mode().unwrap();
        Self { controls }
    }

    fn read_key() -> Option<KeyCode> {
        if let Event::Key(key) = read().unwrap() {
            return Some(key.code);
        }
        None
    }
}

impl Drop for ConsoleKeyboardImpl {
    fn drop(&mut self) {
        disable_raw_mode().unwrap();
    }
}

impl Keyboard for ConsoleKeyboardImpl {
    type Action = InputActionId;

    fn get_input_action(&mut self) -> Option<Self::Action> {
        let pressed_key = poll(Duration::from_millis(8))
            .unwrap()
            .then(Self::read_key)?;
        self.controls.get_action(pressed_key).copied()
    }
}
