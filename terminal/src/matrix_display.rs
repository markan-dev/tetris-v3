use core::ops::{Index, IndexMut};
use std::io::{Write, stdout};

#[cfg(not(debug_assertions))]
use crossterm::cursor::Show;
use crossterm::cursor::{Hide, MoveTo};
use crossterm::style::Color::Rgb;
use crossterm::style::{StyledContent, Stylize};
use crossterm::terminal::{self, Clear, ClearType};
use crossterm::{Command, ExecutableCommand};
use tetris_v3::core::math::{Point, Size};
use tetris_v3::matrix_ui::MatrixDisplay;
use tetris_v3::matrix_ui::bitmap::layout::Alignment;
use tetris_v3::matrix_ui::color::Color;

#[derive(Debug, Clone)]
pub struct TerminalMatrixDisplayImpl {
    display_pos: Point,
    buf: DisplayBuffer,
}

#[derive(Debug, Clone)]
pub struct DisplayBuffer {
    size: Size,
    buf: Vec<Option<Color>>,
}

impl DisplayBuffer {
    pub fn new(size: Size) -> Self {
        Self {
            size,
            buf: vec![None; size.width * size.height],
        }
    }

    pub fn clear(&mut self) {
        self.buf.fill(None);
    }
}

impl Index<Point> for DisplayBuffer {
    type Output = Option<Color>;

    fn index(&self, index: Point) -> &Self::Output {
        &self.buf[index.y as usize * self.size.width + index.x as usize]
    }
}
impl IndexMut<Point> for DisplayBuffer {
    fn index_mut(&mut self, index: Point) -> &mut Self::Output {
        &mut self.buf[index.y as usize * self.size.width + index.x as usize]
    }
}

impl TerminalMatrixDisplayImpl {
    const PIXEL: &'static str = "● ";

    #[must_use]
    pub fn new(size: Size) -> Self {
        execute(Clear(ClearType::All));
        execute(Hide);
        Self {
            display_pos: Point::ZERO,
            buf: DisplayBuffer::new(size),
        }
    }

    fn pixel(color: Color) -> StyledContent<&'static str> {
        let fg = Rgb {
            r: color.r,
            g: color.g,
            b: color.b,
        };
        let bg = Rgb { r: 0, g: 0, b: 0 };
        Self::PIXEL.with(fg).on(bg)
    }

    #[must_use]
    fn centered_pos(&self) -> Point {
        let (terminal_x, terminal_y) = terminal::size().unwrap();
        let terminal_size = Size::new(terminal_x as usize, terminal_y as usize);
        let matrix_x = self.buf.size.width * Self::PIXEL.chars().count();
        let matrix_size = Size::new(matrix_x, self.buf.size.height);
        let position =
            Alignment::center().compute_offset(terminal_size, matrix_size);
        position.max(Point::ZERO)
    }
}

impl MatrixDisplay for TerminalMatrixDisplayImpl {
    fn draw(&mut self, mut position: Point, color: Color) {
        let centered_pos = self.centered_pos();
        if centered_pos != self.display_pos {
            execute(Clear(ClearType::All));
            self.buf.clear();
            self.display_pos = centered_pos;
        }

        if self.buf[position] == Some(color) {
            return;
        }
        self.buf[position] = Some(color);

        position.x *= Self::PIXEL.chars().count() as i32;
        let pixel_pos = self.display_pos + position;

        execute(MoveTo(pixel_pos.x as u16, pixel_pos.y as u16));

        let pixel = Self::pixel(color);
        print!("{pixel}");
    }

    fn flush(&mut self) {
        stdout().flush().unwrap();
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
    stdout().execute(command).unwrap();
}
