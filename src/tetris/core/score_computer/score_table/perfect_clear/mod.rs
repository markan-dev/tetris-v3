pub struct PerfectClearScoreTable {
    pub single: usize,
    pub double: usize,
    pub triple: usize,
    pub tetris: usize,
    pub back_to_back_tetris: usize,
}

impl PerfectClearScoreTable {
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            single: 0,
            double: 0,
            triple: 0,
            tetris: 0,
            back_to_back_tetris: 0,
        }
    }
}
