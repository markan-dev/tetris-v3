#[derive(Debug, PartialEq, Eq, Clone)]
pub enum BackToBack {
    Apply(fn(u64) -> u64),
    Ignore,
    Break,
}
