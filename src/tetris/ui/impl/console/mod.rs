use crate::tetris::{BlockName, Ui, Vector2I};
use clearscreen::clear;
use crossterm::style::{Color, StyledContent, Stylize};

pub struct ConsoleUiImpl<
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_SIZE: usize,
> {
    buffer: [[Option<BlockName>; BOARD_WIDTH]; BOARD_HEIGHT],
    next_blocks_buffer: [Option<BlockName>; BLOCK_QUEUE_SIZE],
}

impl<
        const BOARD_WIDTH: usize,
        const BOARD_HEIGHT: usize,
        const BLOCK_QUEUE_SIZE: usize,
    > ConsoleUiImpl<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_SIZE>
{
    pub fn new() -> Self {
        Self {
            buffer: [[None; BOARD_WIDTH]; BOARD_HEIGHT],
            next_blocks_buffer: [None; BLOCK_QUEUE_SIZE],
        }
    }

    const EMPTY_PIXEL: &'static str = " ⚬";
    const FILLED_PIXEL: &'static str = " ●";
    const SQUARE_SIZE: usize = 3;

    fn render_blocks(block_names: &[Option<BlockName>]) -> String {
        (block_names
            .iter()
            .map(|&point| {
                Self::render_pixel(point)
                    .to_string()
                    .repeat(Self::SQUARE_SIZE)
            })
            .collect::<String>()
            + "\r\n")
            .repeat(Self::SQUARE_SIZE)
    }

    fn render_pixel(point: Option<BlockName>) -> StyledContent<&'static str> {
        point.map_or(Self::EMPTY_PIXEL.with(Color::Black), |name| {
            Self::FILLED_PIXEL.with(Self::get_pixel_color(name))
        })
    }

    fn get_pixel_color(name: BlockName) -> Color {
        match name {
            BlockName::I => Color::Cyan,
            BlockName::O => Color::Yellow,
            BlockName::Z => Color::Red,
            BlockName::S => Color::Green,
            BlockName::T => Color::Magenta,
            BlockName::J => Color::DarkBlue,
            BlockName::L => Color::DarkYellow,
            BlockName::None => Color::Black,
        }
    }

    fn at_mut(
        &mut self,
        position: &Vector2I,
    ) -> Option<&mut Option<BlockName>> {
        self.buffer
            .get_mut(position.y as usize)?
            .get_mut(position.x as usize)
    }
}

impl<
        const BOARD_WIDTH: usize,
        const BOARD_HEIGHT: usize,
        const BLOCK_QUEUE_SIZE: usize,
    > Ui<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_SIZE>
    for ConsoleUiImpl<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_SIZE>
{
    fn draw_board(
        &mut self,
        board: &[[Option<BlockName>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) {
        self.buffer = *board;
    }

    fn draw_falling_block(
        &mut self,
        points: &[Vector2I],
        name: Option<BlockName>,
    ) {
        for point in points {
            *self.at_mut(point).unwrap() = name
        }
    }

    fn draw_next_blocks(&mut self, _blocks: &[BlockName; BLOCK_QUEUE_SIZE]) {}

    fn render(&self) {
        clear().unwrap();
        for row in self.buffer {
            print!("{}", Self::render_blocks(&row));
        }
    }
}
