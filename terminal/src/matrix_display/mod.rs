use std::io::{self, Write, stdout};

#[cfg(not(debug_assertions))]
use crossterm::cursor::Show;
use crossterm::cursor::{Hide, MoveTo};
use crossterm::style::Color::Rgb;
use crossterm::style::{StyledContent, Stylize};
use crossterm::terminal::{self, Clear, ClearType};
use crossterm::{Command, ExecutableCommand};
use tetris_v3::math::{Point, Size};
use tetris_v3::matrix_ui::MatrixDisplay;
use tetris_v3::ui::Color;
use tetris_v3::ui::bitmap::layout::AlignmentAxis;
use thiserror::Error;

#[derive(Debug, Clone)]
pub struct TerminalMatrixDisplayImpl {
    position: Point,
}

#[derive(Error, Debug)]
enum TerminalMatrixDisplayError {
    #[error(transparent)]
    Io(#[from] io::Error),
}

impl TerminalMatrixDisplayImpl {
    const PIXEL: &'static str = "● ";

    #[must_use]
    pub fn new(size: Size) -> Self {
        execute(Clear(ClearType::All));
        execute(Hide);
        Self {
            position: Self::centered_pos(size),
        }
    }

    fn new_pixel(color: Color) -> StyledContent<&'static str> {
        let fg = Rgb {
            r: color.r,
            g: color.g,
            b: color.b,
        };
        let bg = Rgb { r: 0, g: 0, b: 0 };
        Self::PIXEL.with(fg).on(bg)
    }

    #[must_use]
    fn centered_pos(size: Size) -> Point {
        let (terminal_x, terminal_y) = terminal::size()
            .map_err(TerminalMatrixDisplayError::Io)
            .unwrap();
        let content_x = size.width * Self::PIXEL.chars().count();
        let centered_x = AlignmentAxis::Center.position(
            terminal_x as usize,
            content_x,
            false,
        );
        let centered_y = AlignmentAxis::Center.position(
            terminal_y as usize,
            size.height,
            true,
        );
        Point::new(centered_x, centered_y).max(Point::ZERO)
    }
}

impl MatrixDisplay for TerminalMatrixDisplayImpl {
    fn draw(&mut self, mut position: Point, color: Color) {
        position.x *= Self::PIXEL.chars().count() as i32;
        let pixel_pos = self.position + position;
        execute(MoveTo(pixel_pos.x as u16, pixel_pos.y as u16));
        let pixel = Self::new_pixel(color);
        print!("{pixel}");
    }

    fn flush(&mut self) {
        stdout()
            .flush()
            .map_err(TerminalMatrixDisplayError::Io)
            .unwrap();
    }
}

#[cfg(not(debug_assertions))]
impl Drop for TerminalMatrixDisplayImpl {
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
