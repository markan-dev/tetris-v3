#[derive(Clone)]
pub enum LevelMultiplier {
    Apply(fn(usize, usize) -> usize),
    Ignore,
}
