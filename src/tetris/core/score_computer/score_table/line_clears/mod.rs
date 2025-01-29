pub struct LineClearsScoreTable {
    pub single: usize,
    pub double: usize,
    pub triple: usize,
    pub tetris: usize,
}

impl LineClearsScoreTable {
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            single: 0,
            double: 0,
            triple: 0,
            tetris: 0,
        }
    }
}
