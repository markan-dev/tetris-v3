use tetris_64x64_matrix_ui::crossterm::event::KeyCode;
use tetris_backend::core::ui::InputAction;

pub const CONTROLS: [(KeyCode, InputAction); 11] = [
    (KeyCode::Left, InputAction::Move(-1)),
    (KeyCode::Down, InputAction::SoftDrop),
    (KeyCode::Right, InputAction::Move(1)),
    (KeyCode::Up, InputAction::Rotate(1)),
    (KeyCode::Char('z'), InputAction::Rotate(-1)),
    (KeyCode::Char('x'), InputAction::HardDrop(false)),
    (KeyCode::Char(' '), InputAction::HardDrop(true)),
    (KeyCode::Char('c'), InputAction::Hold),
    (KeyCode::Enter, InputAction::Play),
    (KeyCode::Char('p'), InputAction::Pause),
    (KeyCode::Esc, InputAction::Quit),
];
