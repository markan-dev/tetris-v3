#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputEvent {
    Move(i32),
    Rotate(i32),
    HardDrop(bool),
    SoftDrop,
    Hold,
    Pause,
    Play,
    Quit,
}
