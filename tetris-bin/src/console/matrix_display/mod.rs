use std::{io, print, println};

use crossterm::ExecutableCommand;
use crossterm::cursor::{Hide, MoveTo};
use crossterm::style::{Color, StyledContent, Stylize};
use crossterm::terminal::{Clear, ClearType};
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
        io::stdout()
            .execute(Hide)
            .map_err(ConsoleMatrixDisplayError::Io)
            .unwrap();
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
        io::stdout()
            .execute(MoveTo(0, 0))
            .map_err(ConsoleMatrixDisplayError::Io)
            .unwrap();
        for row in pixels {
            for c in row {
                print!("{} ", self.pixel(*c));
            }
            print!("\r\n");
        }
        println!();
    }
}

impl<const X: usize, const Y: usize, const N: usize> Drop
    for ConsoleMatrixDisplayImpl<'_, X, Y, N>
{
    fn drop(&mut self) {
        io::stdout()
            .execute(Clear(ClearType::All))
            .map_err(ConsoleMatrixDisplayError::Io)
            .unwrap()
            .execute(MoveTo(0, 0))
            .map_err(ConsoleMatrixDisplayError::Io)
            .unwrap();
    }
}
