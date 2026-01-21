use tetris_backend::core::ui::Rgba;
use tetris_backend::core::ui::bitmap::Bitmap;
use tetris_backend::core::ui::bitmap::options::Alignment;
use tetris_backend::crossterm::cursor::{Hide, MoveTo};
use tetris_backend::crossterm::style::Color::Rgb;
use tetris_backend::crossterm::style::{StyledContent, Stylize};
use tetris_backend::crossterm::terminal::{self, Clear, ClearType};
use tetris_backend::crossterm::{Command, ExecutableCommand};
use tetris_backend::ui::MatrixDisplay;
#[rustfmt::skip]
#[cfg(not(debug_assertions))]
use tetris_matrix_ui::crossterm::cursor::Show;

use std::io::{self, Write, stdout};

use tetris_backend::core::math::Point;
use thiserror::Error;

#[derive(Debug, Clone)]
pub struct TerminalMatrixDisplayImpl<const X: usize, const Y: usize> {}

#[derive(Error, Debug)]
enum TerminalMatrixDisplayError {
    #[error(transparent)]
    Io(#[from] io::Error),
}

impl<const X: usize, const Y: usize> TerminalMatrixDisplayImpl<X, Y> {
    const PIXEL: &'static str = "● ";

    #[must_use]
    pub fn new() -> Self {
        execute(Clear(ClearType::All));
        execute(Hide);
        Self {}
    }

    fn colored_pixel(color: Rgba) -> StyledContent<&'static str> {
        Self::PIXEL.with(Rgb {
            r: color.r,
            g: color.g,
            b: color.b,
        })
    }

    #[must_use]
    fn center_pos() -> Point {
        let (terminal_x, terminal_y) = terminal::size()
            .map_err(TerminalMatrixDisplayError::Io)
            .unwrap();
        let content_x = X * Self::PIXEL.chars().count();
        let centered_x =
            Alignment::Center.position(terminal_x as usize, content_x, false);
        let centered_y =
            Alignment::Center.position(terminal_y as usize, Y, true);
        Point::new(centered_x, centered_y)
    }
}

impl<const X: usize, const Y: usize> MatrixDisplay<X, Y>
    for TerminalMatrixDisplayImpl<X, Y>
{
    fn draw(&mut self, bitmap: &Bitmap<X, Y>) {
        let centered_pos = Self::center_pos();
        let display_pos = centered_pos - centered_pos.negative_part();
        let mut lock = stdout().lock();
        for y in 0..Y {
            let offset = Point::new(0, y as i32);
            let position = display_pos + offset;
            execute(MoveTo(position.x as u16, position.y as u16));
            for x in 0..X {
                let position = Point::new(x as i32, y as i32);
                let color = bitmap[position];
                write!(lock, "{}", Self::colored_pixel(color))
                    .map_err(TerminalMatrixDisplayError::Io)
                    .unwrap();
            }
        }
        writeln!(lock, "\r")
            .map_err(TerminalMatrixDisplayError::Io)
            .unwrap();
    }
}

#[cfg(not(debug_assertions))]
impl<const X: usize, const Y: usize> Drop
    for TerminalMatrixDisplayImpl<'_, X, Y>
{
    fn drop(&mut self) {
        execute(Clear(ClearType::All));
        execute(MoveTo(0, 0));
        execute(Show);
    }
}

fn execute(command: impl Command) {
    io::stdout()
        .execute(command)
        .map_err(TerminalMatrixDisplayError::Io)
        .unwrap();
}
