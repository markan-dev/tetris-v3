pub trait LevelComputer {
    #[must_use]
    fn compute(&self, lines: u64) -> u64;
}
