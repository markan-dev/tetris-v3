#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ColorId(pub u8);

impl ColorId {
    pub const BLACK: Self = Self(0);
}

impl Default for ColorId {
    fn default() -> Self {
        Self::BLACK
    }
}
