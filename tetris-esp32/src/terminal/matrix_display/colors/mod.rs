use core::ops::Index;

use tetris_backend::core::ui::ColorId;
use tetris_backend::crossterm::style::Color;

#[derive(Clone, Debug)]
pub struct Colors<const N: usize> {
    colors: [Color; N],
}

impl<const N: usize> Colors<N> {
    #[must_use]
    pub const fn new(colors: [Color; N]) -> Self {
        Self { colors }
    }
}

impl<const N: usize> Index<ColorId> for Colors<N> {
    type Output = Color;

    fn index(&self, index: ColorId) -> &Self::Output {
        &self.colors[index.0 as usize]
    }
}
