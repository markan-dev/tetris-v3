use crate::constants::{MATRIX_HEIGHT, MATRIX_WIDTH};
use crate::ui::components::matrix::MatrixDisplay;
use crate::ui::components::renderer::SpriteRenderer;

pub mod matrix;
pub mod renderer;

pub struct UiComponents {
    pub display: Box<dyn MatrixDisplay<MATRIX_WIDTH, MATRIX_HEIGHT>>,
    pub renderer: Box<dyn SpriteRenderer>,
}
