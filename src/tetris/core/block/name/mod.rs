#[derive(Debug, PartialEq, Eq, Clone, Copy, Default)]
pub enum BlockName {
    I,
    O,
    Z,
    S,
    T,
    J,
    L,
    #[default]
    None,
}
