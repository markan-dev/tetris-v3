use tetris_backend::core::ui::ColorId;
use tetris_matrix_ui::crossterm::style::Color;

#[derive(Clone, Debug)]
pub struct Colors<const N: usize> {
    colors: [Color; N],
}

impl<const N: usize> Colors<N> {
    #[must_use]
    pub const fn new(colors: [Color; N]) -> Self {
        Self { colors }
    }

    #[must_use]
    pub const fn get(&self, id: ColorId) -> Color {
        self.colors[id.0 as usize]
    }
}
