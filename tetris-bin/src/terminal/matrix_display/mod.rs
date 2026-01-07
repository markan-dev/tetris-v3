mod colors;

pub use colors::*;
use tetris_backend::core::ui::ColorId;
#[rustfmt::skip]
#[cfg(not(debug_assertions))]
use tetris_matrix_ui::crossterm::cursor::Show;

use std::io::{self, Write, stdout};

use tetris_backend::core::math::Vec2U;
use tetris_matrix_ui::MatrixDisplay;
use tetris_matrix_ui::crossterm::cursor::{Hide, MoveTo};
use tetris_matrix_ui::crossterm::style::{StyledContent, Stylize};
use tetris_matrix_ui::crossterm::terminal::{self, Clear, ClearType};
use tetris_matrix_ui::crossterm::{Command, ExecutableCommand};
use thiserror::Error;

#[derive(Debug, Clone)]
pub struct TerminalMatrixDisplayImpl<
    'a,
    const X: usize,
    const Y: usize,
    const COLOR_C: usize,
> {
    colors: &'a Colors<COLOR_C>,
}

#[derive(Error, Debug)]
enum TerminalMatrixDisplayError {
    #[error(transparent)]
    Io(#[from] io::Error),
}

impl<'a, const X: usize, const Y: usize, const COLOR_C: usize>
    TerminalMatrixDisplayImpl<'a, X, Y, COLOR_C>
{
    const PIXEL: &'static str = "●";
    const PIXEL_X: usize = 2;

    #[must_use]
    pub fn new(colors: &'a Colors<COLOR_C>) -> Self {
        execute(Clear(ClearType::All));
        execute(Hide);
        Self { colors }
    }

    fn colored_pixel(&self, id: ColorId) -> StyledContent<&str> {
        Self::PIXEL.with(self.colors.get(id))
    }

    #[must_use]
    fn center_pos() -> Vec2U {
        let (x, y) = terminal::size()
            .map_err(TerminalMatrixDisplayError::Io)
            .unwrap();
        let centered_x = Self::centered_pos(X * Self::PIXEL_X, x);
        let centered_y = Self::centered_pos(Y, y);
        Vec2U::new(centered_x, centered_y)
    }

    #[must_use]
    fn centered_pos(size: usize, container_size: u16) -> usize {
        (i32::from(container_size) - size as i32).max(0) as usize / 2
    }
}

impl<const X: usize, const Y: usize, const COLOR_C: usize> MatrixDisplay<X, Y>
    for TerminalMatrixDisplayImpl<'_, X, Y, COLOR_C>
{
    fn draw(&mut self, pixels: &[[ColorId; X]; Y]) {
        let centered_pos = Self::center_pos();
        let mut lock = stdout().lock();
        for (y, row) in pixels.iter().enumerate() {
            let offset = Vec2U::new(0, y);
            let position = centered_pos + offset;
            execute(MoveTo(position.x as u16, position.y as u16));
            for color in row {
                write!(lock, "{} ", self.colored_pixel(*color))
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
