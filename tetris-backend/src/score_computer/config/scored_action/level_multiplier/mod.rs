#[derive(Debug, Clone)]
pub enum LevelMultiplier {
    Apply(fn(u64, u64) -> u64),
    Ignore,
}
