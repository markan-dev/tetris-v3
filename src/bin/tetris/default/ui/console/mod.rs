use tetris::config::UiConfig;
use tetris::ui::{ConsoleMatrixDisplayImpl, Ui, UiImpl};

pub fn create_console_ui<
    const DISPLAY_WITDH: usize,
    const DISPLAY_HEIGHT: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_SIZE: usize,
>(
    config: &'static UiConfig,
) -> impl Ui<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_SIZE> {
    let matrix_display =
        ConsoleMatrixDisplayImpl::<DISPLAY_WITDH, DISPLAY_HEIGHT>::new();

    UiImpl::new(config, Box::new(matrix_display))
}
