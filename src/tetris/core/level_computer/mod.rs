pub(crate) use r#impl::*;

mod r#impl;

pub trait LevelComputer {
    fn compute_level_delta(&mut self, lines: usize) -> usize;
}
