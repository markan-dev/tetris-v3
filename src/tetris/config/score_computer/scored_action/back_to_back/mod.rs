#[derive(Debug, PartialEq, Eq, Clone)]
pub enum BackToBack {
    Apply(fn(u32) -> u32),
    Ignore,
    Break,
}
