#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum InputAction {
    Move(i16),
    Rotate(i16),
    HardDrop(bool),
    SoftDrop,
    Hold,
    Pause,
    Play,
    Quit,
}
