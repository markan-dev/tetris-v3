#[derive(Debug, PartialEq, Eq, Clone)]
pub enum InputAction {
    Move(i32),
    Rotate(i32),
    HardDrop(bool),
    SoftDrop,
    Hold,
    Pause,
    Play,
    Quit,
}
