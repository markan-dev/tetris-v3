#[derive(Debug, PartialEq, Eq, Clone, Copy, Default, Hash)]
pub struct ColorId(pub usize);

impl ColorId {
    pub const BLACK: Self = Self(0);
}
