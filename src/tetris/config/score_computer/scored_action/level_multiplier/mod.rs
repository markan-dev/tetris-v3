#[derive(Debug, PartialEq, Eq, Clone)]
pub enum LevelMultiplier {
    Apply(fn(u32, u32) -> u32),
    Ignore,
}
