use std::io;
use std::time::Duration;

use crossterm::ExecutableCommand;
use crossterm::event::{Event, KeyCode, poll, read};
use crossterm::terminal::{
    Clear, ClearType, disable_raw_mode, enable_raw_mode,
};

use crate::input::controls::Controls;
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
        match read().unwrap() {
            Event::Key(key) => Some(key.code),
            Event::Resize(_, _) => {
                io::stdout().execute(Clear(ClearType::All)).unwrap();
                None
            }
            _ => None,
        }
    }
}

impl Drop for ConsoleKeyboardImpl {
    fn drop(&mut self) {
        disable_raw_mode().unwrap();
    }
}

impl Keyboard for ConsoleKeyboardImpl {
    type Action = InputActionId;

    fn action(&mut self) -> Option<Self::Action> {
        let pressed_key = poll(Duration::from_millis(8))
            .unwrap()
            .then(Self::read_key)?;
        self.controls.action(pressed_key).copied()
    }
}
