use std::io::stdout;

use crossterm::ExecutableCommand;
use crossterm::style::{Color, Stylize};
use crossterm::terminal::{Clear, ClearType};

use crate::ui::MatixDisplay;
use crate::ui::color::ColorId;

pub struct ConsoleMatrixDisplayImpl<const X: usize, const Y: usize> {}

impl<const X: usize, const Y: usize> ConsoleMatrixDisplayImpl<X, Y> {
    const PIXEL: &'static str = "● ";

    #[must_use]
    pub const fn new() -> Self {
        Self {}
    }

    fn print_pixels(pixels: &[[ColorId; X]; Y]) {
        let buffer = pixels
            .map(|r| r.map(|c| Self::PIXEL.with(color(c)).to_string()))
            .concat()
            .join("\r\n");
        println!("{buffer}");
    }
}

impl<const X: usize, const Y: usize> Default
    for ConsoleMatrixDisplayImpl<X, Y>
{
    fn default() -> Self {
        Self::new()
    }
}

const fn color(ColorId(id): ColorId) -> Color {
    match id {
        1 => Color::Cyan,
        2 => Color::Yellow,
        3 => Color::Red,
        4 => Color::Green,
        5 => Color::Magenta,
        6 => Color::DarkBlue,
        7 => Color::DarkYellow,
        _ => Color::Black,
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
        Self::print_pixels(pixels);
    }
}
