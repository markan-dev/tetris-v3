#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
pub struct ColorId(pub usize);

impl ColorId {
    pub const BLACK: Self = Self(0);
}

impl Default for ColorId {
    fn default() -> Self {
        Self::BLACK
    }
}
