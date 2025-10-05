pub trait LevelComputer {
    #[must_use]
    fn compute(&mut self, lines: u64) -> u64;
}
