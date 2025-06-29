#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Forward,
    Backward,
}

impl Direction {
    #[must_use]
    pub const fn i16(self) -> i16 {
        match self {
            Self::Forward => 1,
            Self::Backward => -1,
        }
    }
}
