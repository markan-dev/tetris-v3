use std::{sync::Arc, time::Duration};

use rand::RngCore;

use crate::tetris::{
    config::GameConfig,
    core::{
        get_translated_points, BlockGenerator, BlockName, BlockYRange, Board,
        FallingBlock, HoldBlock,
    },
    ui::Ui,
    Timer,
};

use super::{Game, GameState, Vector2I};

pub struct GameImpl<
    const BLOCK_SIZE: usize,
    const BLOCKS_COUNT: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
> {
    config: &'static GameConfig<BLOCK_SIZE, BLOCKS_COUNT>,
    state: GameState,
    board: Board<BOARD_WIDTH, BOARD_HEIGHT>,
    block_generator: BlockGenerator<BLOCK_QUEUE_SIZE>,
    falling_block: FallingBlock<BLOCK_SIZE>,
    hold_block: HoldBlock,
    timer: Box<dyn Timer>,
    ui: Box<dyn Ui>,
}

impl<
        const BLOCK_SIZE: usize,
        const BLOCKS_COUNT: usize,
        const BLOCK_QUEUE_SIZE: usize,
        const BOARD_WIDTH: usize,
        const BOARD_HEIGHT: usize,
    >
    GameImpl<
        BLOCK_SIZE,
        BLOCKS_COUNT,
        BLOCK_QUEUE_SIZE,
        BOARD_WIDTH,
        BOARD_HEIGHT,
    >
{
    pub fn new(
        config: &'static GameConfig<BLOCK_SIZE, BLOCKS_COUNT>,
        timer: Box<dyn Timer>,
        rng: Box<dyn RngCore>,
        ui: Box<dyn Ui>,
    ) -> Self {
        let mut game = GameImpl {
            config,
            state: GameState::Initialized,
            board: Board::new(),
            block_generator: BlockGenerator::new(&config.block_names, rng),
            falling_block: FallingBlock::default(),
            hold_block: HoldBlock::new(),
            timer,
            ui,
        };
        game.generate_falling_block();
        game
    }

    fn generate_falling_block(&mut self) {
        let name = self.block_generator.next();
        self.falling_block = self.create_falling_block(name);
        if !self
            .board
            .points_are_valid(&self.falling_block.get_points())
        {
            self.game_over();
        }
    }

    fn game_over(&mut self) {
        self.state = GameState::Ended;
    }

    fn create_falling_block(
        &self,
        name: BlockName,
    ) -> FallingBlock<BLOCK_SIZE> {
        let points = self.get_block_points(name, 0);
        let y_range = self.get_block_y_range(name);
        let position =
            self.compute_falling_block_position(name, points, y_range);
        FallingBlock::new(name, points, position)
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

    fn get_block_y_range(&self, name: BlockName) -> BlockYRange {
        self.config.block_points.get_y_range(name as usize).unwrap()
    }

    fn compute_falling_block_position(
        &self,
        name: BlockName,
        points: [Vector2I; BLOCK_SIZE],
        y_range: BlockYRange,
    ) -> Vector2I {
        let mut position = self.config.initial_block_position;
        while (self.should_be_moved_up(points, y_range, position)) {
            position.y -= 1;
        }
        position
    }

    fn should_be_moved_up(
        &self,
        points: [Vector2I; BLOCK_SIZE],
        y_range: BlockYRange,
        position: Vector2I,
    ) -> bool {
        let y_range = y_range.get_translated(position.y);
        !self
            .board
            .points_are_valid(&get_translated_points(points, position))
            && y_range.min > 0
            && y_range.max > self.config.board_offset as i32 + 1
    }

    fn tick(&mut self) {
        self.move_by(Vector2I::DOWN);
    }
}

impl<
        const BLOCK_SIZE: usize,
        const BLOCKS_COUNT: usize,
        const BLOCK_QUEUE_SIZE: usize,
        const BOARD_WIDTH: usize,
        const BOARD_HEIGHT: usize,
    > Game
    for GameImpl<
        BLOCK_SIZE,
        BLOCKS_COUNT,
        BLOCK_QUEUE_SIZE,
        BOARD_WIDTH,
        BOARD_HEIGHT,
    >
{
    fn get_state(&self) -> GameState {
        self.state
    }

    fn update(&mut self) {
        if self.timer.update() {
            self.tick();
        }
    }

    fn move_by(&mut self, by: Vector2I) {
        todo!()
    }

    fn rotate(&mut self, left: bool) {
        todo!()
    }

    fn hard_drop(&mut self, lock: bool) {
        todo!()
    }

    fn hold(&mut self) {
        todo!()
    }

    fn play(&mut self) {
        self.state = GameState::Active;
        self.timer.reset();
    }

    fn pause(&mut self) {
        self.state = GameState::Paused;
    }

    fn resume(&mut self) {
        self.state = GameState::Active;
        self.timer.reset();
    }
}

#[cfg(test)]
mod tests {
    use std::time::SystemTime;

    use super::*;

    use crate::tetris::{
        core::{create_points, BlockPoints, BlockShape},
        test::{TimerMock, UiMock},
        TimerConfig,
    };

    use pretty_assertions::assert_eq;
    use rand::rngs::mock::StepRng;

    #[test]
    fn test_new() {
        const CONFIG: GameConfig<1, 2> = GameConfig {
            block_names: [BlockName::I, BlockName::O],
            block_points: BlockPoints::new([
                BlockShape::new(create_points([(0, 1)]), None),
                BlockShape::new(create_points([(1, 0)]), None),
            ]),
            initial_block_position: Vector2I::ZERO,
            board_offset: 0,
        };
        const TIMER_CONFIG: TimerConfig = TimerConfig {
            tick_duration: Duration::from_millis(1000),
            min_duration: Duration::from_millis(100),
        };

        let timer: Box<dyn Timer> = Box::new(TimerMock::new());
        let rng: Box<dyn RngCore> = Box::new(StepRng::new(0, 0));
        let ui: Box<dyn Ui> = Box::new(UiMock::new());
        let time_getter: Box<dyn Fn() -> Duration> =
            Box::new(|| Duration::from_millis(100));

        let game = GameImpl::<1, 2, 3, 3, 3>::new(&CONFIG, timer, rng, ui);

        let expected_points =
            &[[None, None, None], [None, None, None], [None, None, None]];
        let expected_falling_block = FallingBlock::new(
            BlockName::O,
            create_points([(1, 0)]),
            Vector2I::ZERO,
        );
        let expected_queue = [BlockName::I, BlockName::I, BlockName::O];

        assert_eq!(game.board.get_points(), expected_points);
        assert_eq!(game.falling_block, expected_falling_block);
        assert_eq!(game.block_generator.get_queue(), expected_queue);
        assert_eq!(game.hold_block.get(), None);
        assert_eq!(game.hold_block.can_store(), true);
    }

    #[test]
    fn test_get_state() {
        todo!()
    }

    #[test]
    fn test_update() {
        todo!()
    }

    #[test]
    fn test_tick() {
        todo!()
    }

    #[test]
    fn test_move_by() {
        todo!()
    }

    #[test]
    fn test_rotate() {
        todo!()
    }

    #[test]
    fn test_hard_drop() {
        todo!()
    }

    #[test]
    fn test_hold() {
        todo!()
    }

    #[test]
    fn test_play() {
        todo!()
    }

    #[test]
    fn test_pause() {
        todo!()
    }

    #[test]
    fn test_resume() {
        todo!()
    }
}
