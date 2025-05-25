#[derive(Debug, PartialEq, Eq)]
pub struct GameStats {
    pub level: u32,
    pub score: u32,
}

impl GameStats {
    #[must_use]
    pub const fn new(level: u32, score: u32) -> Self {
        Self { level, score }
    }
}
