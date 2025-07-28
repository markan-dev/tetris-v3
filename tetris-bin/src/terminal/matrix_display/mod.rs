#[rustfmt::skip]
#[cfg(not(debug_assertions))]
use tetris_matrix_ui::crossterm::cursor::Show;

use std::io::{self, Write, stdout};

use tetris_backend::core::{ColorId, Vec2U};
use tetris_matrix_ui::MatrixDisplay;
use tetris_matrix_ui::crossterm::cursor::{Hide, MoveTo};
use tetris_matrix_ui::crossterm::style::{Color, StyledContent, Stylize};
use tetris_matrix_ui::crossterm::terminal::{self, Clear, ClearType};
use tetris_matrix_ui::crossterm::{Command, ExecutableCommand};
use thiserror::Error;

#[derive(Debug, Clone)]
pub struct TerminalMatrixDisplayImpl<'a, const X: usize, const Y: usize> {
    colors: &'a [Color],
}

#[derive(Error, Debug)]
enum TerminalMatrixDisplayError {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("Color with id {0:?} not found")]
    ColorNotFound(ColorId),
}

impl<'a, const X: usize, const Y: usize> TerminalMatrixDisplayImpl<'a, X, Y> {
    const PIXEL: &'static str = "●";
    const PIXEL_X: usize = 2;

    #[must_use]
    pub fn new(colors: &'a [Color]) -> Self {
        execute(Clear(ClearType::All));
        execute(Hide);
        Self { colors }
    }

    fn colored_pixel(&self, id: ColorId) -> StyledContent<&str> {
        self.colors
            .get(id.0 as usize)
            .map(|c| Self::PIXEL.with(*c))
            .ok_or(TerminalMatrixDisplayError::ColorNotFound(id))
            .unwrap()
    }

    #[must_use]
    fn center_position() -> Vec2U {
        let (x, y) = terminal::size()
            .map_err(TerminalMatrixDisplayError::Io)
            .unwrap();
        let centered_x = Self::centered_position(X * Self::PIXEL_X, x);
        let centered_y = Self::centered_position(Y, y);
        Vec2U::new(centered_x, centered_y)
    }

    #[must_use]
    fn centered_position(size: usize, container_size: u16) -> usize {
        (i32::from(container_size) - size as i32).max(0) as usize / 2
    }
}

impl<const X: usize, const Y: usize> MatrixDisplay<X, Y>
    for TerminalMatrixDisplayImpl<'_, X, Y>
{
    fn draw(&mut self, pixels: &[[ColorId; X]; Y]) {
        let centered_position = Self::center_position();
        let mut lock = stdout().lock();
        for (y, row) in pixels.iter().enumerate() {
            let offset = Vec2U::new(0, y);
            let position = centered_position + offset;
            execute(MoveTo(position.x as u16, position.y as u16));
            for color in row {
                write!(lock, "{} ", self.colored_pixel(*color))
                    .map_err(TerminalMatrixDisplayError::Io)
                    .unwrap();
            }
        }
        #[cfg(not(debug_assertions))]
        writeln!(lock, "\r")
            .map_err(TerminalMatrixDisplayError::Io)
            .unwrap();
        #[cfg(debug_assertions)]
        writeln!(lock, "\r\nDEBUG MODE\r")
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
