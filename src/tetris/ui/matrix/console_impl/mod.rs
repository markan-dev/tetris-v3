use std::io::stdout;

use crossterm::ExecutableCommand;
use crossterm::style::{Color, StyledContent, Stylize};
use crossterm::terminal::{Clear, ClearType};

use super::UiMatrix;
use crate::core::Vector2I;
use crate::ui::color::ColorId;

pub struct ConsoleUIMatrixImpl<const X: usize, const Y: usize> {
    pixels: [[StyledContent<char>; X]; Y],
}

impl<const X: usize, const Y: usize> ConsoleUIMatrixImpl<X, Y> {
    const PIXEL_CHAR: char = '●';

    #[must_use]
    pub fn new() -> Self {
        Self {
            pixels: [[Self::PIXEL_CHAR.with(Color::Black); X]; Y],
        }
    }

    #[must_use]
    #[allow(clippy::cast_sign_loss)]
    fn position_is_valid(position: Vector2I) -> bool {
        (0..X).contains(&(position.x as usize))
            && (0..Y).contains(&(position.y as usize))
    }

    fn print_pixels(&self) {
        let buffer = self
            .pixels
            .map(|r| r.map(|e| e.to_string()).join(" "))
            .join("\r\n");
        println!("{buffer}");
    }

    #[allow(clippy::cast_sign_loss)]
    fn draw_pixels(&mut self, pixels: &[Vector2I], color: Color) {
        for p in pixels {
            if Self::position_is_valid(*p) {
                self.pixels[p.y as usize][p.x as usize] =
                    Self::PIXEL_CHAR.with(color);
            }
        }
    }
}

impl<const X: usize, const Y: usize> Default for ConsoleUIMatrixImpl<X, Y> {
    fn default() -> Self {
        Self::new()
    }
}

const fn pixel_color(ColorId(id): ColorId) -> Color {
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

impl<const X: usize, const Y: usize> UiMatrix<X, Y>
    for ConsoleUIMatrixImpl<X, Y>
{
    #[allow(clippy::cast_sign_loss)]
    fn draw(&mut self, pixels: &[Vector2I], color_id: ColorId) {
        clear_screen();
        let color = pixel_color(color_id);
        self.draw_pixels(pixels, color);
        self.print_pixels();
    }
}
