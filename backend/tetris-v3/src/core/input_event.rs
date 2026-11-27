#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputEvent {
    Move(i32),
    Rotate(i32),
    HardDrop,
    SoftDrop,
    Hold,
    Pause,
    Play,
    Quit,
}
