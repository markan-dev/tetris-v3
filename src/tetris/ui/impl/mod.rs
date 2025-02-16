use std::io::stdout;

use crossterm::ExecutableCommand;
use crossterm::style::{Color, StyledContent, Stylize};
use crossterm::terminal::{Clear, ClearType};

use crate::core::Vector2I;
use crate::core::game::block::BlockName;
use crate::core::game::score_computer::{Points, PointsLabel};
use crate::ui::Ui;

pub struct ConsoleUiImpl<
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_SIZE: usize,
> {
    fields_buffer: [[Option<BlockName>; BOARD_WIDTH]; BOARD_HEIGHT],
    next_blocks_buffer: [Option<BlockName>; BLOCK_QUEUE_SIZE],
    level_buffer: usize,
    score_buffer: usize,
}

impl<
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_SIZE: usize,
> ConsoleUiImpl<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_SIZE>
{
    const EMPTY_PIXEL: &'static str = " ⚬";
    const FILLED_PIXEL: &'static str = " ●";
    const SQUARE_SIZE: usize = 3;

    #[must_use]
    pub fn new() -> Self {
        println!("Press enter to start...\r");
        Self {
            fields_buffer: [[None; BOARD_WIDTH]; BOARD_HEIGHT],
            next_blocks_buffer: [None; BLOCK_QUEUE_SIZE],
            level_buffer: 0,
            score_buffer: 0,
        }
    }

    fn render_blocks<const N: usize>(
        block_names: &[Option<BlockName>; N],
    ) -> String {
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

    const fn get_pixel_color(name: BlockName) -> Color {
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

    fn at_mut(&mut self, position: Vector2I) -> Option<&mut Option<BlockName>> {
        #[allow(clippy::cast_sign_loss)]
        self.fields_buffer
            .get_mut(position.y as usize)?
            .get_mut(position.x as usize)
    }

    fn clear_screen() -> std::io::Result<()> {
        stdout()
            .execute(Clear(ClearType::Purge))?
            .execute(Clear(ClearType::All))?;
        Ok(())
    }
}

impl<
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_SIZE: usize,
> Default for ConsoleUiImpl<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_SIZE>
{
    fn default() -> Self {
        Self::new()
    }
}

impl<
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_SIZE: usize,
> Ui<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_SIZE>
    for ConsoleUiImpl<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_SIZE>
{
    type PointsLabel = PointsLabel;

    fn draw_board(
        &mut self,
        fields: &[[Option<BlockName>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) {
        self.fields_buffer = *fields;
    }

    fn draw_falling_block(
        &mut self,
        points: &[Vector2I],
        name: Option<BlockName>,
    ) {
        points.iter().for_each(|p| *self.at_mut(*p).unwrap() = name);
    }

    fn draw_level(&mut self, level: usize) {
        self.level_buffer = level;
    }

    fn draw_score(&mut self, score: usize, _points: &[Points<PointsLabel>]) {
        self.score_buffer = score;
    }

    fn draw_next_blocks(&mut self, blocks: &[BlockName; BLOCK_QUEUE_SIZE]) {
        self.next_blocks_buffer = blocks.map(Some);
    }

    fn render(&self) {
        Self::clear_screen().unwrap();
        self.fields_buffer
            .iter()
            .map(Self::render_blocks)
            .for_each(|s| print!("{s}"));
        println!(
            "Level: {}\r\nScore: {}\r",
            self.level_buffer, self.score_buffer
        );
    }
}
