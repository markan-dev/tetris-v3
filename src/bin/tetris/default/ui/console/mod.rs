use std::collections::HashMap;

use crossterm::style::Color;
use tetris::config::ui::UiConfig;
use tetris::ui::color::ColorId;
use tetris::ui::matrix::r#impl::ConsoleMatrixDisplayImpl;
use tetris::ui::sprite::SpriteRendererImpl;
use tetris::ui::{Ui, UiImpl};

pub fn create_console_ui<
    const DISPLAY_WITDH: usize,
    const DISPLAY_HEIGHT: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_SIZE: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const BORDERS: usize,
>(
    config: &'static UiConfig<BORDERS>,
) -> impl Ui<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_SIZE, BLOCK_QUEUE_SIZE> {
    let colors = HashMap::from([
        (ColorId(1), Color::Cyan),
        (ColorId(2), Color::Yellow),
        (ColorId(3), Color::Red),
        (ColorId(4), Color::Green),
        (ColorId(5), Color::Magenta),
        (ColorId(6), Color::DarkBlue),
        (ColorId(7), Color::DarkYellow),
        (ColorId(8), Color::White),
    ]);

    let matrix_display =
        ConsoleMatrixDisplayImpl::<DISPLAY_WITDH, DISPLAY_HEIGHT>::new(colors);
    let renderer =
        SpriteRendererImpl::<DISPLAY_WITDH, DISPLAY_HEIGHT, BORDERS>::new(
            config,
        );

    UiImpl::new(Box::new(matrix_display), Box::new(renderer))
}
