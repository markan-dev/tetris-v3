pub struct DropsScoreTable {
    pub soft: usize,
    pub hard: usize,
}

impl DropsScoreTable {
    #[must_use]
    pub const fn empty() -> Self {
        Self { soft: 0, hard: 0 }
    }
}
