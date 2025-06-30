use std::io::{self, Write, stdout};

use crossterm::cursor::{Hide, MoveTo};
use crossterm::style::{Color, StyledContent, Stylize};
use crossterm::terminal::{Clear, ClearType};
use crossterm::{Command, ExecutableCommand};
use tetris_backend::core::ui::ColorId;
use tetris_matrix_ui::MatrixDisplay;
use thiserror::Error;

pub struct ConsoleMatrixDisplayImpl<
    'a,
    const X: usize,
    const Y: usize,
    const N: usize,
> {
    colors: &'a [Color; N],
}

#[derive(Error, Debug)]
enum ConsoleMatrixDisplayError {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("Color with id {0:?} not found")]
    ColorNotFound(ColorId),
}

impl<'a, const X: usize, const Y: usize, const N: usize>
    ConsoleMatrixDisplayImpl<'a, X, Y, N>
{
    const PIXEL: &'static str = "●";

    #[must_use]
    pub fn new(colors: &'a [Color; N]) -> Self {
        clear_screen();
        execute(Hide);
        Self { colors }
    }

    fn pixel(&self, id: ColorId) -> StyledContent<&str> {
        self.colors
            .get(id.0 as usize)
            .map(|c| Self::PIXEL.with(*c))
            .ok_or(ConsoleMatrixDisplayError::ColorNotFound(id))
            .unwrap()
    }
}

impl<const X: usize, const Y: usize, const N: usize> MatrixDisplay<X, Y>
    for ConsoleMatrixDisplayImpl<'_, X, Y, N>
{
    fn draw(&mut self, pixels: &[[ColorId; X]; Y]) {
        execute(MoveTo(0, 0));
        let mut lock = stdout().lock();
        for row in pixels {
            for c in row {
                write!(lock, "{} ", self.pixel(*c)).unwrap();
            }
            writeln!(lock, "\r").unwrap();
        }
    }
}

#[cfg(not(debug_assertions))]
impl<const X: usize, const Y: usize, const N: usize> Drop
    for ConsoleMatrixDisplayImpl<'_, X, Y, N>
{
    fn drop(&mut self) {
        clear_screen();
        execute(Show);
    }
}

fn clear_screen() {
    execute(Clear(ClearType::All));
    execute(MoveTo(0, 0));
}

fn execute(command: impl Command) {
    io::stdout()
        .execute(command)
        .map_err(ConsoleMatrixDisplayError::Io)
        .unwrap();
}
