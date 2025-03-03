#[derive(Clone)]
pub enum BackToBack {
    Apply(fn(usize) -> usize),
    Ignore,
    Break,
}
