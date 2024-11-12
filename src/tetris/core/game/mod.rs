use crate::tetris::{Controller, GameConfig, Ui};
use rand::RngCore;

use super::{
    block, get_translated_points, Bag, BlockGenerator, BlockName, Board,
    FallingBlock, HoldBlock, Vector2I, YRange,
};

pub struct Game<
    const BLOCK_SIZE: usize,
    const BLOCKS_COUNT: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BOARD_OFFSET: usize,
    const NEXT_BLOCKS_COUNT: usize,
> {
    config: &'static GameConfig<BLOCK_SIZE, BLOCKS_COUNT>,
    board: Board<BOARD_WIDTH, BOARD_HEIGHT>,
    block_generator: BlockGenerator<NEXT_BLOCKS_COUNT>,
    falling_block: FallingBlock<BLOCK_SIZE>,
    hold_brick: HoldBlock,
    ui: Box<dyn Ui>,
}

impl<
        const BLOCK_SIZE: usize,
        const BLOCKS_COUNT: usize,
        const BOARD_WIDTH: usize,
        const BOARD_HEIGHT: usize,
        const BOARD_OFFSET: usize,
        const NEXT_BLOCKS_COUNT: usize,
    >
    Game<
        BLOCK_SIZE,
        BLOCKS_COUNT,
        BOARD_WIDTH,
        BOARD_HEIGHT,
        BOARD_OFFSET,
        NEXT_BLOCKS_COUNT,
    >
{
    pub fn new(
        config: &'static GameConfig<BLOCK_SIZE, BLOCKS_COUNT>,
        rng: Box<dyn RngCore>,
        ui: Box<dyn Ui>,
    ) -> Self {
        let mut block_generator = BlockGenerator::new(&config.block_names, rng);
        let mut game = Game {
            config,
            board: Board::new(),
            block_generator,
            falling_block: FallingBlock::default(),
            hold_brick: HoldBlock::new(),
            ui,
        };
        game.generate_falling_block();
        game
    }

    fn generate_falling_block(&mut self) {
        let name = self.block_generator.next();
        let points = self.get_block_points(name, 0);
        let y_range = self.get_block_y_range(name);
        self.falling_block = self.create_falling_block(name, points, y_range);
    }

    fn get_block_points(
        &self,
        name: BlockName,
        rotation: usize,
    ) -> [Vector2I; BLOCK_SIZE] {
        self.config
            .block_points
            .get_points(name as usize, rotation)
            .unwrap()
    }

    fn get_block_y_range(&self, name: BlockName) -> YRange {
        self.config.block_points.get_y_range(name as usize).unwrap()
    }

    fn create_falling_block(
        &mut self,
        name: BlockName,
        points: [Vector2I; BLOCK_SIZE],
        y_range: YRange,
    ) -> FallingBlock<BLOCK_SIZE> {
        let mut position = self.config.initial_block_position;
        while (self.should_be_moved_up(points, y_range, position)) {
            position.y -= 1;
        }

        FallingBlock {
            name,
            points,
            position,
            rotation: 0,
        }
    }

    fn should_be_moved_up(
        &self,
        points: [Vector2I; BLOCK_SIZE],
        y_range: YRange,
        position: Vector2I,
    ) -> bool {
        !self
            .board
            .points_are_valid(&get_translated_points(points, position))
            && y_range.min + position.y > 0
            && y_range.max + position.y > BOARD_OFFSET as i32 + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::tetris::{
        BlockPoints, BlockShape, ControllerMock, UiMock, Vector2I,
    };

    use pretty_assertions::assert_eq;
    use rand::rngs::mock::StepRng;

    #[test]
    fn test_create_game() {
        const CONFIG: GameConfig<1, 2> = GameConfig {
            block_names: [BlockName::I, BlockName::O],
            block_points: BlockPoints::new([
                BlockShape::new([Vector2I::new(0, 1)], None),
                BlockShape::new([Vector2I::new(1, 0)], None),
            ]),
            initial_block_position: Vector2I::ZERO,
        };

        let rng: Box<dyn RngCore> = Box::new(StepRng::new(0, 0));
        let ui: Box<dyn Ui> = Box::new(UiMock::new());

        let game = Game::<1, 2, 3, 3, 0, 3>::new(&CONFIG, rng, ui);

        let expected_points =
            &[[None, None, None], [None, None, None], [None, None, None]];
        let expected_falling_block = FallingBlock {
            name: BlockName::O,
            points: [Vector2I::new(1, 0)],
            position: Vector2I::ZERO,
            rotation: 0,
        };
        let expected_queue = [BlockName::I, BlockName::I, BlockName::O];

        assert_eq!(game.board.get_points(), expected_points);
        assert_eq!(game.falling_block, expected_falling_block);
        assert_eq!(game.block_generator.get_queue(), expected_queue);
        assert_eq!(game.hold_brick.get(), None);
        assert_eq!(game.hold_brick.can_store(), true);
    }
}
