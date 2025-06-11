use std::collections::HashMap;
use std::io;

use crossterm::ExecutableCommand;
use crossterm::cursor::{Hide, MoveTo};
use crossterm::style::{Color, Stylize};
use crossterm::terminal::{Clear, ClearType};

use crate::ui::color::ColorId;
use crate::ui::components::matrix::MatrixDisplay;

pub struct ConsoleMatrixDisplayImpl<'a, const X: usize, const Y: usize> {
    colors: &'a HashMap<ColorId, Color>,
}

impl<'a, const X: usize, const Y: usize> ConsoleMatrixDisplayImpl<'a, X, Y> {
    const PIXEL: &'static str = "● ";

    #[allow(clippy::cast_possible_truncation)]
    #[must_use]
    pub fn new(colors: &'a HashMap<ColorId, Color>) -> Self {
        io::stdout().execute(Hide).unwrap();
        Self { colors }
    }

    fn pixel(&self, id: ColorId) -> String {
        Self::PIXEL
            .with(self.colors.get(&id).copied().unwrap_or(Color::Black))
            .to_string()
    }

    fn print_pixels(&self, pixels: &[[ColorId; X]; Y]) {
        let buffer = pixels
            .map(|r| r.map(|c| self.pixel(c)).concat())
            .join("\r\n");
        println!("{buffer}");
    }
}

impl<const X: usize, const Y: usize> MatrixDisplay<X, Y>
    for ConsoleMatrixDisplayImpl<'_, X, Y>
{
    #[allow(clippy::cast_sign_loss)]
    fn draw(&mut self, pixels: &[[ColorId; X]; Y]) {
        io::stdout().execute(MoveTo(0, 0)).unwrap();
        self.print_pixels(pixels);
    }
}

impl<const X: usize, const Y: usize> Drop
    for ConsoleMatrixDisplayImpl<'_, X, Y>
{
    fn drop(&mut self) {
        io::stdout()
            .execute(Clear(ClearType::All))
            .unwrap()
            .execute(MoveTo(0, 0))
            .unwrap();
    }
}
