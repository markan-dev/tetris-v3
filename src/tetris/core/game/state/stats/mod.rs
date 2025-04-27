#[derive(Debug, PartialEq, Eq)]
pub struct GameStats {
    pub level: usize,
    pub score: usize,
}

impl GameStats {
    #[must_use]
    pub const fn new(level: usize, score: usize) -> Self {
        Self { level, score }
    }
}
