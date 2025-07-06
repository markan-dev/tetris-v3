#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameEvent {
    Move(i16),
    Rotate(i16),
    HardDrop(bool),
    SoftDrop,
    Hold,
    Pause,
    Play,
    Quit,
}
