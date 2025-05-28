use crossterm::event::KeyCode;
use tetris::config::controls::ControlsConfig;
use tetris::input::input_action_id::InputActionId;
use tetris::input::{ConsoleKeyboardImpl, ControlsImpl, Keyboard};

pub fn create_console_keyboard(
    config: &ControlsConfig<KeyCode>,
) -> impl Keyboard<Action = InputActionId> {
    let controls = ControlsImpl::new(config);

    ConsoleKeyboardImpl::new(Box::new(controls))
}
