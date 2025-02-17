use super::block::{BlockName, BlockYRange, FallingBlock, MAX_BLOCK_ROTATION};
use super::score_computer::ScoredAction;
use super::state::{GameState, GameStateName, GameStats};
use super::{Game, GameComponents, GameOptions};
use crate::config::GameConfig;
use crate::core::utils::get_translated_points;
use crate::core::vector2i::Vector2I;

pub struct GameImpl<
    'a,
    PointsLabel,
    const BLOCK_SIZE: usize,
    const BLOCK_COUNT: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
> {
    config: &'a GameConfig<BLOCK_SIZE, BLOCK_COUNT>,
    state: GameState<BLOCK_QUEUE_SIZE, BLOCK_SIZE>,
    cp: GameComponents<
        BOARD_WIDTH,
        BOARD_HEIGHT,
        BLOCK_QUEUE_SIZE,
        PointsLabel,
    >,
}

impl<
    'a,
    PointsLabel,
    const BLOCK_SIZE: usize,
    const BLOCK_COUNT: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
>
    GameImpl<
        'a,
        PointsLabel,
        BLOCK_SIZE,
        BLOCK_COUNT,
        BLOCK_QUEUE_SIZE,
        BOARD_WIDTH,
        BOARD_HEIGHT,
    >
{
    #[must_use]
    pub fn new(
        config: &'a GameConfig<BLOCK_SIZE, BLOCK_COUNT>,
        options: &GameOptions,
        cp: GameComponents<
            BOARD_WIDTH,
            BOARD_HEIGHT,
            BLOCK_QUEUE_SIZE,
            PointsLabel,
        >,
    ) -> Self {
        let mut game = GameImpl {
            config,
            state: GameState::new(options),
            cp,
        };
        game.cp.timer.set_tick_duration(game.state.stats.level);
        game.state
            .blocks
            .queue
            .fill_with(|| game.cp.blocks_bag.next());
        game.generate_new_block();
        game.draw_all();
        game
    }

    fn get_translated_falling_block_points(&self) -> [Vector2I; BLOCK_SIZE] {
        get_translated_points(
            self.state.blocks.falling.points,
            self.state.blocks.falling.position,
        )
    }

    fn generate_block(&mut self, name: BlockName) {
        self.state.blocks.falling = self.create_falling_block(name);
        self.draw_falling_block(true);
        self.draw_next_blocks();
        self.check_game_over();
    }

    fn check_game_over(&mut self) {
        let translated_points = self.get_translated_falling_block_points();
        if !self.cp.board.points_are_valid(&translated_points) {
            self.game_over();
        }
    }

    fn generate_new_block(&mut self) {
        let name = self.push_block_queue();
        self.generate_block(name);
    }

    fn push_block_queue(&mut self) -> BlockName {
        if BLOCK_QUEUE_SIZE == 0 {
            return self.cp.blocks_bag.next();
        }
        let next_name = *self.state.blocks.queue.first().unwrap();
        self.state.blocks.queue.rotate_left(1);
        *self.state.blocks.queue.last_mut().unwrap() =
            self.cp.blocks_bag.next();
        next_name
    }

    const fn game_over(&mut self) {
        self.state.name = GameStateName::Ended;
    }

    fn create_falling_block(
        &self,
        name: BlockName,
    ) -> FallingBlock<BLOCK_SIZE> {
        let points = self.get_points(name, 0);
        let y_range = self.get_y_range(name);
        let position = self.compute_initial_position(points, y_range);
        FallingBlock::new(name, points, position)
    }

    fn get_points(
        &self,
        name: BlockName,
        rotation: usize,
    ) -> [Vector2I; BLOCK_SIZE] {
        self.config
            .block_points
            .get_points(name as usize, rotation)
            .copied()
            .unwrap_or_else(|_| [Vector2I::default(); BLOCK_SIZE])
    }

    fn get_y_range(&self, name: BlockName) -> BlockYRange {
        self.config
            .block_points
            .get_y_range(name as usize)
            .copied()
            .unwrap_or_default()
    }

    fn compute_initial_position(
        &self,
        points: [Vector2I; BLOCK_SIZE],
        y_range: BlockYRange,
    ) -> Vector2I {
        let mut position = self.config.initial_block_position;
        while self.should_be_moved_up(points, y_range, position) {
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
        let translated_points = get_translated_points(points, position);
        !self.cp.board.points_are_valid(&translated_points)
            && y_range.min > 0
            && y_range.max > i32::from(self.config.board_offset)
    }

    fn tick(&mut self) {
        self.soft_drop_and_render();
    }

    fn insert_block(&mut self) {
        self.cp
            .board
            .insert_block(
                &self.get_translated_falling_block_points(),
                self.state.blocks.falling.name,
            )
            .unwrap();
    }

    fn place_and_render(&mut self) {
        self.insert_block();
        self.collapse_lines();
        self.state.blocks.hold.reset();
        self.draw_board();
        self.generate_new_block();
        self.cp.ui.render();
    }

    fn collapse_lines(&mut self) {
        let lines = self.cp.board.collapse_lines().len();
        self.add_score_for_placing_block(lines);
        let level_delta = self.cp.level_computer.compute_level_delta(lines);
        if level_delta > 0 {
            self.increase_level(level_delta);
        }
    }

    fn add_score_for_placing_block(&mut self, lines: usize) {
        let mut actions = Vec::new();
        if lines > 0 {
            actions.push(ScoredAction::LineClear(lines));
            if self.cp.board.is_empty() {
                actions.push(ScoredAction::PerfectClear);
            }
        }
        if Self::is_t_spin() {
            actions.push(ScoredAction::TSpin);
        } else if Self::is_mini_t_spin() {
            actions.push(ScoredAction::MiniTSpin);
        }
        self.add_score(&actions);
    }

    const fn is_t_spin() -> bool {
        false
    }

    const fn is_mini_t_spin() -> bool {
        false
    }

    fn increase_level(&mut self, by: usize) {
        self.state.stats.level += by;
        self.cp.timer.set_tick_duration(self.state.stats.level);
        self.draw_level();
    }

    fn can_move_by(&self, by: Vector2I) -> bool {
        let translated_points = get_translated_points(
            self.state.blocks.falling.points,
            self.state.blocks.falling.position + by,
        );
        self.cp.board.points_are_valid(&translated_points)
    }

    fn can_rotate(
        &self,
        new_rotation: usize,
    ) -> Option<[Vector2I; BLOCK_SIZE]> {
        let rotated_points =
            self.get_points(self.state.blocks.falling.name, new_rotation);
        let translated_points = get_translated_points(
            rotated_points,
            self.state.blocks.falling.position,
        );
        self.cp
            .board
            .points_are_valid(&translated_points)
            .then_some(rotated_points)
    }

    fn soft_drop_and_render(&mut self) {
        if self.can_move_by(Vector2I::DOWN) {
            self.move_and_render(Vector2I::DOWN);
        } else {
            self.place_and_render();
        }
        self.cp.timer.reset();
    }

    const fn compute_next_rotation(
        initial_rotation: usize,
        left: bool,
    ) -> usize {
        if left {
            (initial_rotation + MAX_BLOCK_ROTATION - 1) % MAX_BLOCK_ROTATION
        } else {
            (initial_rotation + 1) % MAX_BLOCK_ROTATION
        }
    }

    fn retrieve_hold_block(&mut self) {
        self.draw_falling_block(false);
        if let Some(held_block_name) = self
            .state
            .blocks
            .hold
            .store(self.state.blocks.falling.name)
            .unwrap()
        {
            self.generate_block(held_block_name);
        } else {
            self.generate_new_block();
        }
    }

    fn compute_lowest_position(&self) -> Vector2I {
        let mut position = self.state.blocks.falling.position;
        while self.cp.board.points_are_valid(&get_translated_points(
            self.state.blocks.falling.points,
            position + Vector2I::DOWN,
        )) {
            position.y += 1;
        }
        position
    }

    fn draw_falling_block(&mut self, use_colors: bool) {
        self.cp.ui.draw_falling_block(
            &self.get_translated_falling_block_points(),
            use_colors.then_some(self.state.blocks.falling.name),
        );
    }

    fn draw_board(&mut self) {
        self.cp.ui.draw_board(self.cp.board.get_fields());
    }

    fn draw_next_blocks(&mut self) {
        self.cp.ui.draw_next_blocks(&self.state.blocks.queue);
    }

    fn draw_level(&mut self) {
        self.cp.ui.draw_level(self.state.stats.level);
    }

    fn draw_all(&mut self) {
        self.draw_level();
        self.draw_board();
        self.draw_falling_block(true);
    }

    fn modify_block(
        &mut self,
        modify_block: impl FnOnce(&mut FallingBlock<BLOCK_SIZE>),
    ) {
        self.draw_falling_block(false);
        modify_block(&mut self.state.blocks.falling);
        self.draw_falling_block(true);
    }

    fn move_and_render(&mut self, by: Vector2I) {
        self.modify_block(|b| b.position += by);
        self.cp.ui.render();
    }

    fn rotate_and_render(
        &mut self,
        new_rotation: usize,
        rotated_points: [Vector2I; BLOCK_SIZE],
    ) {
        self.modify_block(|b| {
            b.rotation = new_rotation;
            b.points = rotated_points;
        });
        self.cp.ui.render();
    }

    fn hard_drop_and_render(&mut self, distance: i32, lock: bool) {
        #[allow(clippy::cast_sign_loss)]
        self.add_score(&[ScoredAction::HardDrop(distance as usize)]);
        self.modify_block(|b| b.position.y += distance);
        if lock {
            self.place_and_render();
        } else {
            self.cp.ui.render();
        }
    }

    fn add_score(&mut self, actions: &[ScoredAction]) {
        let stats = &mut self.state.stats;
        let points = self.cp.score_computer.compute_score(actions, stats.level);
        stats.score += points.iter().map(|p| p.points).sum::<usize>();
        self.cp.ui.draw_score(stats.score, &points);
    }
}

impl<
    PointsLabel,
    const BLOCK_SIZE: usize,
    const BLOCK_COUNT: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
> Game
    for GameImpl<
        '_,
        PointsLabel,
        BLOCK_SIZE,
        BLOCK_COUNT,
        BLOCK_QUEUE_SIZE,
        BOARD_WIDTH,
        BOARD_HEIGHT,
    >
{
    fn get_state_name(&self) -> &GameStateName {
        &self.state.name
    }

    fn get_stats(&self) -> &GameStats {
        &self.state.stats
    }

    fn update(&mut self) {
        if self.cp.timer.update() {
            self.tick();
        }
    }

    fn move_by(&mut self, by: i32) {
        let shift_vec = (by, 0).into();
        if self.can_move_by(shift_vec) {
            self.move_and_render(shift_vec);
        }
    }

    fn rotate(&mut self, left: bool) {
        let new_rotation = Self::compute_next_rotation(
            self.state.blocks.falling.rotation,
            left,
        );
        if let Some(rotated_points) = self.can_rotate(new_rotation) {
            self.rotate_and_render(new_rotation, rotated_points);
        }
    }

    fn hard_drop(&mut self, lock: bool) {
        let new_position = self.compute_lowest_position();
        let distance = new_position.y - self.state.blocks.falling.position.y;
        if distance == 0 {
            self.place_and_render();
        } else {
            self.hard_drop_and_render(distance, lock);
        }
        self.cp.timer.reset();
    }

    fn soft_drop(&mut self) {
        self.add_score(&[ScoredAction::SoftDrop]);
        self.soft_drop_and_render();
    }

    fn hold(&mut self) {
        if self.state.blocks.hold.can_store() {
            self.retrieve_hold_block();
            self.cp.ui.render();
        }
    }

    fn play(&mut self) {
        self.state.name = GameStateName::Active;
        self.cp.timer.reset();
        self.cp.ui.render();
    }

    fn pause(&mut self) {
        self.state.name = GameStateName::Paused;
    }

    fn resume(&mut self) {
        self.state.name = GameStateName::Active;
        self.cp.timer.reset();
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;
    use crate::core::game::block::{BlockPoints, BlockShape};
    use crate::core::game::score_computer::PointsLabel;
    use crate::core::utils::create_points;
    use crate::test::mocks::{
        BlocksBagMock, BoardMock, LevelComputerMock, ScoreComputerMock,
        TimerMock, UiMock,
    };

    const DEFAULT_CONFIG: GameConfig<0, 0> = GameConfig {
        initial_block_position: Vector2I::ZERO,
        block_points: BlockPoints::new(&[]),
        board_offset: 0,
    };

    const DEFAULT_OPTIONS: GameOptions = GameOptions { initial_level: 0 };

    fn create_components<const BLOCK_QUEUE_SIZE: usize>()
    -> GameComponents<0, 0, BLOCK_QUEUE_SIZE, PointsLabel> {
        let board = BoardMock::<0>::new([], [], []);
        let bag = BlocksBagMock::new([]);
        let level_computer = LevelComputerMock::new();
        let score_computer = ScoreComputerMock::new();
        let timer = TimerMock::new(0);
        let ui = UiMock::new();

        GameComponents {
            board: Box::new(board),
            blocks_bag: Box::new(bag),
            level_computer: Box::new(level_computer),
            score_computer: Box::new(score_computer),
            timer: Box::new(timer),
            ui: Box::new(ui),
        }
    }

    #[test]
    fn test_new() {
        let config = GameConfig {
            initial_block_position: (3, 7).into(),
            block_points: BlockPoints::new(&[BlockShape::new(
                create_points([(0, 1), (9, 4)]),
                None,
            )]),
            board_offset: 0,
        };
        let game = GameImpl::new(
            &config,
            &GameOptions { initial_level: 6 },
            GameComponents {
                blocks_bag: Box::new(BlocksBagMock::new([
                    BlockName::I,
                    BlockName::O,
                    BlockName::T,
                ])),
                board: Box::new(BoardMock::new(
                    [],
                    [(create_points([(3, 8), (12, 11)]), &[0, 1])],
                    [],
                )),
                ..create_components::<2>()
            },
        );

        assert_eq!(game.state.name, GameStateName::Initialized);
        assert_eq!(game.state.stats.level, 6);
        assert_eq!(game.state.stats.score, 0);
        assert_eq!(game.state.blocks.falling.name, BlockName::I);
        assert_eq!(
            game.state.blocks.falling.points,
            create_points([(0, 1), (9, 4)])
        );
        assert_eq!(game.state.blocks.falling.position, (3, 7).into());
        assert_eq!(game.state.blocks.falling.rotation, 0);
        assert_eq!(game.state.blocks.hold.can_store(), true);
        assert_eq!(game.state.blocks.queue, [BlockName::O, BlockName::T]);
    }

    #[test]
    fn test_get_state_name() {
        let game = GameImpl::new(
            &DEFAULT_CONFIG,
            &DEFAULT_OPTIONS,
            create_components::<0>(),
        );
        assert_eq!(game.get_state_name(), &game.state.name);
    }

    #[test]
    fn test_get_stats() {
        let game = GameImpl::new(
            &DEFAULT_CONFIG,
            &DEFAULT_OPTIONS,
            create_components::<0>(),
        );
        assert_eq!(game.get_stats(), &game.state.stats);
    }

    #[test]
    const fn test_update() {}

    #[test]
    const fn test_move_by() {}

    #[test]
    const fn test_rotate() {}

    #[test]
    const fn test_hard_drop() {}

    #[test]
    const fn test_soft_drop() {}

    #[test]
    const fn test_hold() {}

    #[test]
    const fn test_play() {}

    #[test]
    const fn test_pause() {}

    #[test]
    const fn test_resume() {}
}
