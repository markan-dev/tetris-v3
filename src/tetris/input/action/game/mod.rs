#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum GameInputAction {
    Move(i32),
    Rotate(bool),
    HardDrop(bool),
    SoftDrop,
    Hold,
}
