use std::collections::HashMap;
use std::io::stdout;

use crossterm::ExecutableCommand;
use crossterm::style::{Color, Stylize};
use crossterm::terminal::{Clear, ClearType};

use crate::ui::color::ColorId;
use crate::ui::matrix::MatixDisplay;

pub struct ConsoleMatrixDisplayImpl<const X: usize, const Y: usize> {
    colors: HashMap<ColorId, Color>,
}

impl<const X: usize, const Y: usize> ConsoleMatrixDisplayImpl<X, Y> {
    const PIXEL: &'static str = "● ";

    #[must_use]
    pub const fn new(colors: HashMap<ColorId, Color>) -> Self {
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
        println!("\r{buffer}");
    }
}

fn clear_screen() {
    _ = stdout()
        .execute(Clear(ClearType::Purge))
        .unwrap()
        .execute(Clear(ClearType::All));
}

impl<const X: usize, const Y: usize> MatixDisplay<X, Y>
    for ConsoleMatrixDisplayImpl<X, Y>
{
    #[allow(clippy::cast_sign_loss)]
    fn draw(&mut self, pixels: &[[ColorId; X]; Y]) {
        clear_screen();
        self.print_pixels(pixels);
    }
}
