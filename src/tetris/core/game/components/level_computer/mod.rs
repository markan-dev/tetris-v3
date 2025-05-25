mod r#impl;

pub use r#impl::*;

pub trait LevelComputer {
    fn compute(&mut self, lines: u32) -> u32;
}
