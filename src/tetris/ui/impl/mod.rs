use super::color::ColorId;
use super::matrix::MatixDisplay;
use super::sprite::{ColoredSprite, Sprite};
use super::{Bitmap, Ui};
use crate::config::ui::UiConfig;
use crate::core::block::BlockId;
use crate::core::game::components::score_computer::Points;
use crate::core::utils::Translate;
use crate::core::{Vec2I, Vec2U};

pub struct UiImpl<
    'a,
    const X: usize,
    const Y: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_SIZE: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const BORDERS: usize,
> {
    config: &'a UiConfig<BORDERS>,
    matrix: Box<dyn MatixDisplay<X, Y>>,
    buffer: [[ColorId; X]; Y],
    falling_block: ColoredSprite,
    ghost_block_position: Option<Vec2I>,
    modal: Option<ColoredSprite>,
}

impl<
    'a,
    const X: usize,
    const Y: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_SIZE: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const BORDERS: usize,
>
    UiImpl<
        'a,
        X,
        Y,
        BOARD_WIDTH,
        BOARD_HEIGHT,
        BLOCK_SIZE,
        BLOCK_QUEUE_SIZE,
        BORDERS,
    >
{
    #[must_use]
    pub fn new(
        config: &'a UiConfig<BORDERS>,
        matrix: Box<dyn MatixDisplay<X, Y>>,
    ) -> Self {
        let mut ui = Self {
            config,
            matrix,
            buffer: [[ColorId::BLACK; X]; Y],
            falling_block: ColoredSprite::default(),
            ghost_block_position: None,
            modal: None,
        };
        ui.render_background();
        ui.render_border();
        ui
    }

    #[allow(clippy::cast_possible_truncation)]
    fn render_background(&mut self) {
        let sprite = Sprite::from(Vec2U::new(X as u32, Y as u32));
        let colored = ColoredSprite::new(self.config.background.color, sprite);
        Self::draw(&mut self.buffer, colored);
    }

    fn render_border(&mut self) {
        for rectangle in &self.config.border.rectangles {
            let sprite = Sprite::from(rectangle.clone());
            let colored = ColoredSprite::new(self.config.border.color, sprite);
            Self::draw(&mut self.buffer, colored);
        }
    }

    #[allow(clippy::cast_sign_loss)]
    fn position_is_valid(position: Vec2I) -> bool {
        (0..X).contains(&(position.x as usize))
            && (0..Y).contains(&(position.y as usize))
    }

    #[allow(clippy::cast_sign_loss)]
    fn draw(buffer: &mut [[ColorId; X]; Y], sprite: ColoredSprite) {
        let color_id = sprite.color_id;
        for pos in sprite.pixels() {
            if Self::position_is_valid(pos) {
                buffer[pos.y as usize][pos.x as usize] = color_id;
            }
        }
    }

    #[allow(clippy::cast_possible_wrap)]
    fn compute_cube_position(&self, point: Vec2I) -> Vec2I {
        point.scaled(Vec2I::from(self.config.block.cube_size as i32))
    }

    #[allow(clippy::cast_possible_wrap)]
    #[allow(clippy::cast_possible_truncation)]
    fn render_board(
        &self,
        fields: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) -> Vec<ColoredSprite> {
        let bitmap = &Bitmap::from(Vec2U::from(self.config.block.cube_size));
        fields
            .iter()
            .enumerate()
            .flat_map(|(y, e)| {
                e.iter().enumerate().map(move |(x, c)| {
                    let point = Vec2I::new(x as i32, y as i32);
                    let position = self.compute_cube_position(point)
                        + self.config.board.position;
                    let color_id = c.map_or(ColorId::BLACK, block_color);
                    let sprite = Sprite::new(position, bitmap.clone());
                    ColoredSprite::new(color_id, sprite)
                })
            })
            .collect()
    }

    fn render_block(
        &self,
        points: &[Vec2I],
        id: BlockId,
        position: Vec2I,
    ) -> ColoredSprite {
        let cube = Bitmap::from(Vec2U::from(self.config.block.cube_size));
        let pixels = points
            .iter()
            .flat_map(|p| {
                let position = self.compute_cube_position(*p);
                cube.pixels.clone().translated(position)
            })
            .collect();
        let bitmap = Bitmap::new(Vec2U::ZERO, pixels);
        ColoredSprite::new(block_color(id), Sprite::new(position, bitmap))
    }

    fn render_blocks_queue(
        &self,
        points: [[Vec2I; BLOCK_SIZE]; BLOCK_QUEUE_SIZE],
    ) -> Vec<ColoredSprite> {
        Vec::new()
    }

    fn render_score(&self, score: u32) -> ColoredSprite {
        ColoredSprite::default()
    }

    fn render_level(&self, level: u32) -> ColoredSprite {
        ColoredSprite::default()
    }

    fn render_modal(&self, text: &str) -> ColoredSprite {
        ColoredSprite::default()
    }

    fn render_hold_block(
        &self,
        points: &[Vec2I],
        id: BlockId,
    ) -> ColoredSprite {
        ColoredSprite::default()
    }

    fn points_animation(&mut self, points: &[Points]) {}

    fn remove_lines_animation(&mut self, indices: &[usize]) {}
}

const fn block_color(BlockId(id): BlockId) -> ColorId {
    ColorId(id + 1)
}

impl<
    const X: usize,
    const Y: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_SIZE: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const BORDERS: usize,
> Ui<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_SIZE, BLOCK_QUEUE_SIZE>
    for UiImpl<
        '_,
        X,
        Y,
        BOARD_WIDTH,
        BOARD_HEIGHT,
        BLOCK_SIZE,
        BLOCK_QUEUE_SIZE,
        BORDERS,
    >
{
    fn update_hold_block(&mut self, points: &[Vec2I], id: BlockId) {
        let sprite = self.render_hold_block(points, id);
        Self::draw(&mut self.buffer, sprite);
    }

    fn update_board(
        &mut self,
        fields: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) {
        for sprite in self.render_board(fields) {
            Self::draw(&mut self.buffer, sprite);
        }
    }

    fn update_block_points(&mut self, points: &[Vec2I], id: BlockId) {
        let position = self.falling_block.sprite.position;
        self.falling_block = self.render_block(points, id, position);
    }

    #[allow(clippy::cast_possible_wrap)]
    #[allow(clippy::cast_possible_truncation)]
    fn update_block_position(
        &mut self,
        position: Vec2I,
        ghost_y_offset: Option<u32>,
    ) {
        self.falling_block.sprite.position =
            self.config.board.position + self.compute_cube_position(position);
        self.ghost_block_position = ghost_y_offset.map(|o| {
            let offset = self.compute_cube_position(Vec2I::new(0, o as i32));
            self.falling_block.sprite.position + offset
        });
    }

    fn update_blocks_queue(
        &mut self,
        blocks: [[Vec2I; BLOCK_SIZE]; BLOCK_QUEUE_SIZE],
    ) {
        for sprite in self.render_blocks_queue(blocks) {
            Self::draw(&mut self.buffer, sprite);
        }
    }

    fn update_score(&mut self, score: u32, points: &[Points]) {
        let sprite = self.render_score(score);
        Self::draw(&mut self.buffer, sprite);
        self.points_animation(points);
    }

    fn update_level(&mut self, level: u32) {
        let sprite = self.render_level(level);
        Self::draw(&mut self.buffer, sprite);
    }

    fn remove_lines(&mut self, indices: &[usize]) {
        self.remove_lines_animation(indices);
    }

    fn play(&mut self) {
        self.modal = None;
    }

    fn pause(&mut self) {
        self.modal = Some(self.render_modal("PAUSED"));
    }

    fn resume(&mut self) {
        self.modal = None;
    }

    fn game_over(&mut self) {
        self.modal = Some(self.render_modal("GAME OVER"));
    }

    fn refresh(&mut self) {
        let mut buffer = self.buffer;
        Self::draw(&mut buffer, self.falling_block.clone());
        if let Some(position) = self.ghost_block_position {
            let ghost_block = self.falling_block.clone().positioned(position);
            Self::draw(&mut buffer, ghost_block);
        }
        if let Some(modal) = self.modal.clone() {
            Self::draw(&mut buffer, modal);
        }
        self.matrix.draw(&buffer);
    }
}
