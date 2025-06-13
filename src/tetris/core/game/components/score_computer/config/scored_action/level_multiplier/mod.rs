#[derive(Debug, PartialEq, Eq, Clone)]
pub enum LevelMultiplier {
    Apply(fn(u64, u64) -> u64),
    Ignore,
}
