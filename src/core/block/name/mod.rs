#[derive(Debug, PartialEq, Eq, Clone, Copy, Default)]
pub enum BlockName {
    I = 0,
    O = 1,
    Z = 2,
    S = 3,
    T = 4,
    J = 5,
    L = 6,
    #[default]
    None,
}
