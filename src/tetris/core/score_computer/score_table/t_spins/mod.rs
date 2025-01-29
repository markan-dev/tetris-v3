pub struct TSpinsScoreTable {
    pub no_lines: usize,
    pub single: usize,
    pub double: usize,
    pub triple: usize,
}

impl TSpinsScoreTable {
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            no_lines: 0,
            single: 0,
            double: 0,
            triple: 0,
        }
    }
}
