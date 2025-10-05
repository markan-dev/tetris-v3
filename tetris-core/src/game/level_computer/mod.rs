pub trait LevelComputer {
    fn compute(&mut self, lines: usize) -> u64;
}
