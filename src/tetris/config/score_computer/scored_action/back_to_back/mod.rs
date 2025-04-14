#[derive(Debug, PartialEq, Eq, Clone)]
pub enum BackToBack {
    Apply(fn(usize) -> usize),
    Ignore,
    Break,
}
