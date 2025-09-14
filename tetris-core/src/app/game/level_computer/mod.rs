pub trait LevelComputer {
    fn compute(&mut self, lines: u8) -> u64;
}
