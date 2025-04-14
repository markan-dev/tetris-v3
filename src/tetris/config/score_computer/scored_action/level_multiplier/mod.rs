#[derive(Debug, PartialEq, Eq, Clone)]
pub enum LevelMultiplier {
    Apply(fn(usize, usize) -> usize),
    Ignore,
}
