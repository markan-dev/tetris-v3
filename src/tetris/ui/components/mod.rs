use crate::ui::components::matrix::MatrixDisplay;
use crate::ui::components::renderer::SpriteRenderer;

pub mod matrix;
pub mod renderer;

pub struct UiComponents<
    const X: usize,
    const Y: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_SIZE: usize,
    const BORDERS: usize,
    const BLOCK_QUEUE_SIZE: usize,
> {
    pub display: Box<dyn MatrixDisplay<X, Y>>,
    pub renderer: Box<
        dyn SpriteRenderer<
                BOARD_WIDTH,
                BOARD_HEIGHT,
                BLOCK_SIZE,
                BORDERS,
                BLOCK_QUEUE_SIZE,
            >,
    >,
}
