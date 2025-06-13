use std::collections::HashMap;
use std::{
    io,
    print,
    println,
};

use crossterm::ExecutableCommand;
use crossterm::cursor::{
    Hide,
    MoveTo,
};
use crossterm::style::{
    Color,
    StyledContent,
    Stylize,
};
use crossterm::terminal::{
    Clear,
    ClearType,
};
use thiserror::Error;

use crate::ui::color::ColorId;
use crate::ui::matrix::MatrixDisplay;

pub struct ConsoleMatrixDisplayImpl<'a, const X: usize, const Y: usize> {
    colors: &'a HashMap<ColorId, Color>,
}

#[derive(Error, Debug)]
enum ConsoleMatrixDisplayError {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("Color with id {0:?} not found")]
    ColorNotFound(ColorId),
}

impl<'a, const X: usize, const Y: usize> ConsoleMatrixDisplayImpl<'a, X, Y> {
    const PIXEL: &'static str = "●";

    #[must_use]
    pub fn new(colors: &'a HashMap<ColorId, Color>) -> Self {
        io::stdout()
            .execute(Hide)
            .map_err(ConsoleMatrixDisplayError::Io)
            .unwrap();
        Self { colors }
    }

    fn pixel(&self, id: ColorId) -> StyledContent<&str> {
        self.colors
            .get(&id)
            .copied()
            .map(|c| Self::PIXEL.with(c))
            .ok_or(ConsoleMatrixDisplayError::ColorNotFound(id))
            .unwrap()
    }
}

impl<const X: usize, const Y: usize> MatrixDisplay<X, Y>
    for ConsoleMatrixDisplayImpl<'_, X, Y>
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

impl<const X: usize, const Y: usize> Drop
    for ConsoleMatrixDisplayImpl<'_, X, Y>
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
