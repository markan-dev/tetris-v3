use super::blocks::GameBlocks;
use super::computers::GameComputers;
use super::options::GameOptions;
use super::state::{GameState, GameStateName, GameStats};
use super::{Game, GameComponents};
use crate::config::GameConfig;
use crate::core::block::{
    BlockName, BlockYRange, FallingBlock, MAX_BLOCK_ROTATION,
};
use crate::core::board::Board;
use crate::core::score_computer::ScoredAction;
use crate::core::timer::Timer;
use crate::core::utils::get_translated_points;
use crate::core::vector2i::Vector2I;
use crate::ui::Ui;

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
    state: GameState,
    board: Box<dyn Board<BOARD_WIDTH, BOARD_HEIGHT>>,
    blocks: GameBlocks<BLOCK_QUEUE_SIZE, BLOCK_SIZE>,
    computers: GameComputers<PointsLabel>,
    timer: Box<dyn Timer>,
    ui: Box<
        dyn Ui<
                BOARD_WIDTH,
                BOARD_HEIGHT,
                BLOCK_QUEUE_SIZE,
                PointsLabel = PointsLabel,
            >,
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
        components: GameComponents<
            BOARD_WIDTH,
            BOARD_HEIGHT,
            BLOCK_QUEUE_SIZE,
            PointsLabel,
        >,
    ) -> Self {
        let mut game = GameImpl {
            config,
            state: GameState::new(options.initial_level),
            computers: GameComputers::new(
                components.level_computer,
                components.score_computer,
            ),
            board: components.board,
            blocks: GameBlocks::new(components.bag),
            timer: components.timer,
            ui: components.ui,
        };
        game.timer.set_tick_duration(game.state.stats.level);
        game.generate_new_block();
        game.draw_all();
        game
    }

    fn get_falling_block_points(&self) -> [Vector2I; BLOCK_SIZE] {
        self.get_points(self.blocks.falling.name, self.blocks.falling.rotation)
    }

    fn get_translated_falling_block_points(&self) -> [Vector2I; BLOCK_SIZE] {
        get_translated_points(
            self.get_falling_block_points(),
            self.blocks.falling.position,
        )
    }

    fn generate_block(&mut self, name: BlockName) {
        self.blocks.falling = self.create_falling_block(name);
        self.draw_falling_block(true);
        self.draw_next_blocks();
        self.check_game_over();
    }

    fn check_game_over(&mut self) {
        if !self
            .board
            .points_are_valid(&self.get_translated_falling_block_points())
        {
            self.game_over();
        }
    }

    fn generate_new_block(&mut self) {
        let name = self.blocks.generator.next_name();
        self.generate_block(name);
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
        *self
            .config
            .block_points
            .get_points(name as usize, rotation)
            .unwrap()
    }

    fn get_y_range(&self, name: BlockName) -> BlockYRange {
        *self.config.block_points.get_y_range(name as usize).unwrap()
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
        !self
            .board
            .points_are_valid(&get_translated_points(points, position))
            && y_range.min > 0
            && y_range.max > i32::from(self.config.board_offset)
    }

    fn tick(&mut self) {
        self.soft_drop_and_render();
    }

    fn insert_block(&mut self) {
        self.board
            .insert_block(
                &self.get_translated_falling_block_points(),
                self.blocks.falling.name,
            )
            .unwrap();
    }

    fn place_and_render(&mut self) {
        self.insert_block();
        self.collapse_lines();
        self.blocks.hold.reset();
        self.draw_board();
        self.generate_new_block();
        self.ui.render();
    }

    fn collapse_lines(&mut self) {
        let lines = self.board.collapse_lines().len();
        self.add_score_for_placing_block(lines);
        let level_delta = self.computers.level.compute_level_delta(lines);
        if level_delta > 0 {
            self.increase_level(level_delta);
        }
    }

    fn add_score_for_placing_block(&mut self, lines: usize) {
        let mut actions = Vec::new();
        if lines > 0 {
            actions.push(ScoredAction::LineClear(lines));
            if self.board.is_empty() {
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
        self.timer.set_tick_duration(self.state.stats.level);
        self.draw_level();
    }

    fn can_move_by(&self, by: Vector2I) -> bool {
        self.board.points_are_valid(&get_translated_points(
            self.get_translated_falling_block_points(),
            by,
        ))
    }

    fn can_rotate(&self, new_rotation: usize) -> bool {
        self.board.points_are_valid(&get_translated_points(
            self.get_points(self.blocks.falling.name, new_rotation),
            self.blocks.falling.position,
        ))
    }

    fn soft_drop_and_render(&mut self) {
        if self.can_move_by(Vector2I::DOWN) {
            self.move_and_render(Vector2I::DOWN);
        } else {
            self.place_and_render();
        }
        self.timer.reset();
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
        if let Some(held_block_name) =
            self.blocks.hold.store(self.blocks.falling.name).unwrap()
        {
            self.generate_block(held_block_name);
        } else {
            self.generate_new_block();
        }
    }

    fn compute_lowest_position(&self) -> Vector2I {
        let points = self.get_falling_block_points();
        let mut position = self.blocks.falling.position;
        while self.board.points_are_valid(&get_translated_points(
            points,
            position + Vector2I::DOWN,
        )) {
            position.y += 1;
        }
        position
    }

    fn draw_falling_block(&mut self, use_colors: bool) {
        self.ui.draw_falling_block(
            &self.get_translated_falling_block_points(),
            use_colors.then_some(self.blocks.falling.name),
        );
    }

    fn draw_board(&mut self) {
        self.ui.draw_board(self.board.get_fields());
    }

    fn draw_next_blocks(&mut self) {
        self.ui.draw_next_blocks(self.blocks.generator.get_queue());
    }

    fn draw_level(&mut self) {
        self.ui.draw_level(self.state.stats.level);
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
        modify_block(&mut self.blocks.falling);
        self.draw_falling_block(true);
    }

    fn move_and_render(&mut self, by: Vector2I) {
        self.modify_block(|b| b.position += by);
        self.ui.render();
    }

    fn rotate_and_render(&mut self, new_rotation: usize) {
        self.modify_block(|b| b.rotation = new_rotation);
        self.ui.render();
    }

    fn hard_drop_and_render(&mut self, distance: i32, lock: bool) {
        #[allow(clippy::cast_sign_loss)]
        self.add_score(&[ScoredAction::HardDrop(distance as usize)]);
        self.modify_block(|b| b.position.y += distance);
        if lock {
            self.place_and_render();
        } else {
            self.ui.render();
        }
    }

    fn add_score(&mut self, actions: &[ScoredAction]) {
        let stats = &mut self.state.stats;
        let points = self.computers.score.compute_score(actions, stats.level);
        stats.score += points.iter().map(|p| p.points).sum::<usize>();
        self.ui.draw_score(stats.score, &points);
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
        if self.timer.update() {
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
        let new_rotation =
            Self::compute_next_rotation(self.blocks.falling.rotation, left);
        if self.can_rotate(new_rotation) {
            self.rotate_and_render(new_rotation);
        }
    }

    fn hard_drop(&mut self, lock: bool) {
        let new_position = self.compute_lowest_position();
        let distance = new_position.y - self.blocks.falling.position.y;
        if distance == 0 {
            self.place_and_render();
        } else {
            self.hard_drop_and_render(distance, lock);
        }
        self.timer.reset();
    }

    fn soft_drop(&mut self) {
        self.add_score(&[ScoredAction::SoftDrop]);
        self.soft_drop_and_render();
    }

    fn hold(&mut self) {
        if self.blocks.hold.can_store() {
            self.retrieve_hold_block();
            self.ui.render();
        }
    }

    fn play(&mut self) {
        self.state.name = GameStateName::Active;
        self.timer.reset();
        self.ui.render();
    }

    fn pause(&mut self) {
        self.state.name = GameStateName::Paused;
    }

    fn resume(&mut self) {
        self.state.name = GameStateName::Active;
        self.timer.reset();
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        core::{block::BlockPoints, score_computer::PointsLabel},
        test::mocks::{
            BagMock, BoardMock, LevelComputerMock, ScoreComputerMock,
            TimerMock, UiMock,
        },
    };

    use super::*;

    use pretty_assertions::assert_eq;

    const CONFIG: GameConfig<0, 0> = GameConfig {
        block_names: [],
        block_points: BlockPoints::new(&[]),
        initial_block_position: Vector2I::ZERO,
        board_offset: 0,
    };

    fn create_game() -> GameImpl<'static, PointsLabel, 0, 0, 0, 0, 0> {
        let board = BoardMock::new(&[], &[], &[]);
        let bag = BagMock::new(&[]);
        let level_computer = LevelComputerMock::new();
        let score_computer = ScoreComputerMock::new();
        let timer = TimerMock::new(0);
        let ui = UiMock::new();

        let components = GameComponents {
            board: Box::new(board),
            bag: Box::new(bag),
            level_computer: Box::new(level_computer),
            score_computer: Box::new(score_computer),
            timer: Box::new(timer),
            ui: Box::new(ui),
        };

        let options = GameOptions { initial_level: 1 };

        GameImpl::new(&CONFIG, &options, components)
    }

    #[test]
    fn test_get_state_name() {
        let game = create_game();
        assert_eq!(game.get_state_name(), &game.state.name);
    }

    #[test]
    fn test_get_stats() {
        let game = create_game();
        assert_eq!(game.get_stats(), &game.state.stats);
    }

    #[test]
    fn test_update() {}

    #[test]
    fn test_move_by() {}

    #[test]
    fn test_rotate() {}

    #[test]
    fn test_hard_drop() {}

    #[test]
    fn test_soft_drop() {}

    #[test]
    fn test_hold() {}

    #[test]
    fn test_play() {}

    #[test]
    fn test_pause() {}

    #[test]
    fn test_resume() {}
}
