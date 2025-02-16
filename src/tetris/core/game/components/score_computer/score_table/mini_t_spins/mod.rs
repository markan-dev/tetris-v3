pub struct MiniTSpinsScoreTable {
    pub no_lines: usize,
    pub single: usize,
    pub double: usize,
}

impl MiniTSpinsScoreTable {
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            no_lines: 0,
            single: 0,
            double: 0,
        }
    }
}
