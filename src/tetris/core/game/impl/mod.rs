use std::time::Duration;

use super::Game;
use super::components::GameComponents;
use super::components::score_computer::ScoredAction;
use super::state::GameState;
use crate::core::Vec2I;
use crate::core::block::{BlockId, BlockRange, FallingBlock};
use crate::core::game::state::{GameBlocks, GameStatus};
use crate::core::game::{GameConfig, GameOptions, MAX_BLOCK_ROTATION};
use crate::core::utils::Translate;
use crate::ui::UiBlock;

pub struct GameImpl<
    'a,
    const BLOCK_SIZE: usize,
    const BLOCK_COUNT: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
> {
    config: &'a GameConfig<BLOCK_SIZE, BLOCK_COUNT>,
    cp: GameComponents<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_SIZE, BLOCK_QUEUE_SIZE>,
    blocks: GameBlocks<BLOCK_QUEUE_SIZE, BLOCK_SIZE>,
    state: GameState,
}

#[must_use]
#[allow(
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    clippy::cast_possible_truncation
)]
const fn next_rotation(initial_rotation: usize, by: i16) -> usize {
    ((initial_rotation + MAX_BLOCK_ROTATION) as i16 + by) as usize
        % MAX_BLOCK_ROTATION
}

impl<
    'a,
    const BLOCK_SIZE: usize,
    const BLOCK_COUNT: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
>
    GameImpl<
        'a,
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
            BLOCK_SIZE,
            BLOCK_QUEUE_SIZE,
        >,
    ) -> Self {
        let mut game = Self {
            config,
            cp,
            blocks: GameBlocks::new(),
            state: GameState::new(options),
        };
        game.initialize();
        game
    }

    fn initialize(&mut self) {
        let id = self.cp.blocks_bag.next();
        self.generate_block(id);
        self.blocks.queue.fill_with(|| self.cp.blocks_bag.next());
        self.update_tick_duration();
        self.cp.ui.level_changed(self.state.level);
        self.cp.ui.score_changed(self.state.score, &[]);
    }

    fn update_tick_duration(&mut self) {
        let tick_duration = (self.cp.tick_duration_coputer)(self.state.level);
        self.state.tick_timer.duration = tick_duration;
    }

    fn generate_block(&mut self, id: BlockId) {
        let (falling_block, is_valid) = self.create_falling_block(id);
        self.blocks.falling = falling_block;
        if !is_valid {
            self.state.status = GameStatus::Ended;
            self.cp.ui.show_modal(self.config.messages.game_over);
        }
    }

    fn generate_new_block(&mut self) {
        let new_id = self.cp.blocks_bag.next();
        let id = if BLOCK_QUEUE_SIZE == 0 {
            new_id
        } else {
            let next = self.blocks.queue[0];
            self.blocks.queue.rotate_left(1);
            *self.blocks.queue.last_mut().unwrap() = new_id;
            self.blocks_queue_changed();
            next
        };
        self.generate_block(id);
    }

    fn create_falling_block(
        &self,
        id: BlockId,
    ) -> (FallingBlock<BLOCK_SIZE>, bool) {
        let points = self.block_points(id, 0);
        let range = self.config.block_points.range(id).unwrap();
        let (position, is_valid) =
            self.initial_position(points, range.min.y, range.max.y);
        (FallingBlock::new(id, points, position), is_valid)
    }

    fn block_points(
        &self,
        id: BlockId,
        rotation: usize,
    ) -> [Vec2I; BLOCK_SIZE] {
        self.config
            .block_points
            .points(id, rotation)
            .cloned()
            .unwrap()
    }

    fn block_range(&self, id: BlockId) -> BlockRange {
        self.config.block_points.range(id).cloned().unwrap()
    }

    fn initial_position(
        &self,
        points: [Vec2I; BLOCK_SIZE],
        min_y: i16,
        max_y: i16,
    ) -> (Vec2I, bool) {
        let mut pos = self.config.initial_block_position;
        let valid = loop {
            let valid = self.cp.board.points_valid(&points.translated(pos));
            if !valid && self.should_be_moved_up(min_y + pos.y, max_y + pos.y) {
                pos.y -= 1;
            } else {
                break valid;
            }
        };
        (pos, valid)
    }

    #[allow(clippy::cast_possible_wrap)]
    const fn should_be_moved_up(&self, min_y: i16, max_y: i16) -> bool {
        min_y > 0 && max_y > self.config.board_offset as i16
    }

    fn insert_block(&mut self) {
        let falling_block = self
            .blocks
            .falling
            .points
            .translated(self.blocks.falling.position);
        self.cp
            .board
            .insert_block(&falling_block, self.blocks.falling.id)
            .unwrap();
    }

    #[allow(clippy::cast_possible_truncation)]
    fn collapse_lines(&mut self) {
        let line_indices = self.cp.board.collapse_lines();
        let line_count = line_indices.len() as u8;
        self.add_points_for_line_clear(line_count);
        self.state.lines += u64::from(line_count);
        let level = (self.cp.level_computer)(
            self.state.initial_level,
            self.state.lines,
        );
        if level != self.state.level {
            self.state.level = level;
            self.update_tick_duration();
            self.cp.ui.level_changed(self.state.level);
        }
        if !line_indices.is_empty() {
            self.cp.ui.lines_changed(&line_indices, self.state.lines);
        }
        self.cp.ui.board_changed(self.cp.board.points());
    }

    fn add_points_for_line_clear(&mut self, lines: u8) {
        let mut actions = Vec::new();
        if let Some(action) = self.line_clear_scored_action(lines) {
            actions.push(action);
        }
        if self.cp.board.is_empty() {
            actions.push(ScoredAction::PerfectClear);
        }
        self.add_points(&actions, Some(lines));
    }

    const fn line_clear_scored_action(
        &self,
        lines: u8,
    ) -> Option<ScoredAction> {
        if self.is_t_spin() {
            Some(ScoredAction::TSpin)
        } else if self.is_mini_t_spin() {
            Some(ScoredAction::MiniTSpin)
        } else if lines > 0 {
            Some(ScoredAction::LineClear)
        } else {
            None
        }
    }

    const fn is_t_spin(&self) -> bool {
        false
    }

    const fn is_mini_t_spin(&self) -> bool {
        false
    }

    fn can_move_by(&self, by: Vec2I) -> bool {
        let position = self.blocks.falling.position + by;
        let translated = self.blocks.falling.points.translated(position);
        self.cp.board.points_valid(&translated)
    }

    fn can_rotate(&self, new_rotation: usize) -> Option<[Vec2I; BLOCK_SIZE]> {
        let rotated = self.block_points(self.blocks.falling.id, new_rotation);
        let translated = rotated.translated(self.blocks.falling.position);
        self.cp.board.points_valid(&translated).then_some(rotated)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn hard_drop_distance(&self) -> u8 {
        let mut distance = 0;
        while self.cp.board.points_valid(
            &self.blocks.falling.points.translated(
                self.blocks.falling.position + Vec2I::new(0, distance + 1),
            ),
        ) {
            distance += 1;
        }
        distance as u8
    }

    fn add_points(&mut self, actions: &[ScoredAction], lines: Option<u8>) {
        let level = self.state.level;
        let points = self.cp.score_computer.compute(actions, level, lines);
        self.state.score += points.iter().map(|p| p.value).sum::<u64>();
        self.cp.ui.score_changed(self.state.score, &points);
    }

    fn place_falling_block(&mut self) {
        self.insert_block();
        self.collapse_lines();
        self.blocks.hold.reset();
        self.generate_new_block();
        self.falling_block_changed(false);
    }

    fn perform_soft_drop(&mut self) {
        if self.can_move_by(Vec2I::DOWN) {
            self.blocks.falling.position.y += 1;
            self.falling_block_changed(true);
        } else {
            self.place_falling_block();
        }
    }

    fn falling_block_changed(&mut self, cover_previous: bool) {
        let ui_block = UiBlock::new(
            self.blocks.falling.id,
            self.blocks
                .falling
                .points
                .translated(self.blocks.falling.position),
            BlockRange::ZERO,
        );
        let ghost_y_offset = self
            .state
            .ghost_enabled
            .then_some(self.hard_drop_distance());
        self.cp.ui.falling_block_changed(
            ui_block,
            ghost_y_offset,
            cover_previous,
        );
    }

    fn blocks_queue_changed(&mut self) {
        self.cp.ui.blocks_queue_changed(self.blocks.queue.map(|id| {
            UiBlock::new(id, self.block_points(id, 0), self.block_range(id))
        }));
    }
}

impl<
    const BLOCK_SIZE: usize,
    const BLOCK_COUNT: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
> Game
    for GameImpl<
        '_,
        BLOCK_SIZE,
        BLOCK_COUNT,
        BLOCK_QUEUE_SIZE,
        BOARD_WIDTH,
        BOARD_HEIGHT,
    >
{
    fn state(&self) -> &GameState {
        &self.state
    }

    fn move_by(&mut self, by: i16) {
        let shift_vec = Vec2I::new(by, 0);
        if self.can_move_by(shift_vec) {
            self.blocks.falling.position += shift_vec;
            self.falling_block_changed(true);
        }
    }

    fn rotate(&mut self, by: i16) {
        let new_rotation = next_rotation(self.blocks.falling.rotation, by);
        if let Some(rotated_points) = self.can_rotate(new_rotation) {
            self.blocks.falling.rotation = new_rotation;
            self.blocks.falling.points = rotated_points;
            self.falling_block_changed(true);
        }
    }

    #[allow(clippy::cast_possible_wrap)]
    fn hard_drop(&mut self, lock: bool) {
        let distance = self.hard_drop_distance();
        if distance == 0 {
            self.place_falling_block();
        } else {
            self.blocks.falling.position.y += i16::from(distance);
            self.falling_block_changed(true);
            self.add_points(&[ScoredAction::HardDrop(distance)], None);
            if lock {
                self.place_falling_block();
            }
        }
        self.state.tick_timer.reset();
    }

    fn soft_drop(&mut self) {
        self.add_points(&[ScoredAction::SoftDrop], None);
        self.perform_soft_drop();
        self.state.tick_timer.reset();
    }

    fn hold(&mut self) {
        if self.blocks.hold.can_store() {
            let id = self.blocks.falling.id;
            let ui_block = UiBlock::new(
                id,
                self.block_points(id, 0),
                self.block_range(id),
            );
            self.cp.ui.hold_block_changed(ui_block);
            if let Some(held_block_id) = self.blocks.hold.store(id).unwrap() {
                self.generate_block(held_block_id);
            } else {
                self.generate_new_block();
            }
            self.falling_block_changed(true);
            self.state.tick_timer.reset();
        }
    }

    fn play(&mut self) {
        self.state.status = GameStatus::Active;
        self.cp.ui.board_changed(self.cp.board.points());
        self.cp.ui.lines_changed(&[], self.state.lines);
        self.blocks_queue_changed();
        self.falling_block_changed(false);
    }

    fn pause(&mut self) {
        self.state.status = GameStatus::Paused;
        self.cp.ui.show_modal(self.config.messages.paused);
    }

    fn resume(&mut self) {
        self.state.status = GameStatus::Active;
        self.cp.ui.hide_modal();
    }

    fn process(&mut self, delta: Duration) {
        if self.state.status == GameStatus::Active {
            for _ in 0..self.state.tick_timer.tick_count(delta) {
                self.perform_soft_drop();
            }
            self.cp.ui.animation_frame(delta);
        }
        self.cp.ui.process(delta);
    }

    fn lines_animation(&self) -> bool {
        self.cp.ui.lines_animation()
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;
    use crate::core::game::components::board::BoardImpl;
    use crate::core::game::{
        BlockShape, GameBlockPointsConfig, GameConfig, GameOptions,
        GameStateMessagesConfig,
    };
    use crate::core::tick_timer::TickTimer;
    use crate::points;
    use crate::test::mocks::{BlocksBagMock, ScoreComputerMock, UiMock};

    fn create_game() -> GameImpl<'static, 2, 7, 2, 3, 4> {
        const SHAPE: BlockShape<2> =
            BlockShape::new(points![(0, 0), (1, 0)], None);
        const CONFIG: GameConfig<2, 7> = GameConfig {
            block_points: GameBlockPointsConfig::new(&[SHAPE; 7]),
            messages: GameStateMessagesConfig {
                paused: "",
                game_over: "",
            },
            initial_block_position: Vec2I::new(1, 1),
            board_offset: 0,
        };

        let options = GameOptions {
            initial_level: 1,
            ghost_enabled: false,
        };

        let board = BoardImpl::new();
        let bag = BlocksBagMock::new();
        let level_computer = |_, _| 0;
        let score_computer = ScoreComputerMock::new();
        let tick_duration_computer = |l| Duration::from_millis(l);
        let ui = UiMock::new();

        let components = GameComponents::<3, 4, 2, 2> {
            board: Box::new(board),
            blocks_bag: Box::new(bag),
            level_computer: Box::new(level_computer),
            score_computer: Box::new(score_computer),
            tick_duration_coputer: Box::new(tick_duration_computer),
            ui: Box::new(ui),
        };

        GameImpl::new(&CONFIG, &options, components)
    }

    #[test]
    fn test_new() {
        let game = create_game();
        let expected_state = &GameState {
            status: GameStatus::Initialized,
            level: 1,
            initial_level: 1,
            score: 0,
            lines: 0,
            tick_timer: TickTimer::new(Duration::from_millis(1)),
            ghost_enabled: false,
        };
        let expected_falling_block = FallingBlock::new(
            BlockId(0),
            points![(0, 0), (1, 0)],
            Vec2I::new(1, 1),
        );

        assert_eq!(game.blocks.falling, expected_falling_block);
        assert_eq!(game.blocks.hold.can_store(), true);
        assert_eq!(game.cp.board.is_empty(), true);
        assert_eq!(game.state(), expected_state);
    }

    #[test]
    fn test_state() {
        let game = create_game();
        assert_eq!(game.state(), &game.state);
    }

    #[test]
    fn test_play() {
        let mut game = create_game();
        game.play();

        assert_eq!(game.state.status, GameStatus::Active);
    }

    #[test]
    fn test_pause() {
        let mut game = create_game();
        game.pause();

        assert_eq!(game.state.status, GameStatus::Paused);
    }

    #[test]
    fn test_resume() {
        let mut game = create_game();
        game.resume();

        assert_eq!(game.state.status, GameStatus::Active);
    }

    #[test]
    fn test_move_by() {
        let mut game = create_game();
        game.blocks.falling.position = Vec2I::new(1, 0);
        for _ in 0..2 {
            game.move_by(-1);
            assert_eq!(game.blocks.falling.position, Vec2I::new(0, 0));
        }
        for _ in 0..2 {
            game.move_by(1);
            assert_eq!(game.blocks.falling.position, Vec2I::new(1, 0));
        }
    }

    #[test]
    fn test_rotate() {
        let mut game = create_game();
        game.blocks.falling.position = Vec2I::ZERO;
        for _ in 0..2 {
            game.rotate(1);
            assert_eq!(game.blocks.falling.rotation, 1);
            assert_eq!(game.blocks.falling.points, points![(0, 0), (0, 1)]);
        }
        for _ in 0..2 {
            game.rotate(-1);
            assert_eq!(game.blocks.falling.rotation, 0);
            assert_eq!(game.blocks.falling.points, points![(0, 0), (1, 0)]);
        }
    }

    #[test]
    fn test_locking_hard_drop() {
        let mut game = create_game();

        for i in 1..=2 {
            game.hard_drop(true);
            assert_eq!(game.blocks.falling.id, BlockId(i));
            assert_eq!(game.blocks.falling.position, Vec2I::new(1, 1));
        }

        game.hard_drop(true);
        assert_eq!(game.blocks.falling.id, BlockId(3));
        assert_eq!(game.blocks.falling.position, Vec2I::new(1, 0));
        assert_eq!(game.state.status, GameStatus::Initialized);

        game.hard_drop(true);
        assert_eq!(game.state.status, GameStatus::Ended);
    }

    #[test]
    fn test_non_locking_hard_drop() {
        let mut game = create_game();

        #[allow(clippy::cast_sign_loss)]
        for i in 0..=1u8 {
            game.hard_drop(false);
            assert_eq!(game.blocks.falling.id, BlockId(i));
            assert_eq!(
                game.blocks.falling.position,
                Vec2I::new(1, 3 - i16::from(i))
            );
            game.hard_drop(false);
            assert_eq!(game.blocks.falling.id, BlockId(i + 1));
            assert_eq!(game.blocks.falling.position, Vec2I::new(1, 1));
        }
        game.hard_drop(false);
        assert_eq!(game.blocks.falling.id, BlockId(3));
        assert_eq!(game.blocks.falling.position, Vec2I::new(1, 0));
        assert_eq!(game.state.status, GameStatus::Initialized);

        game.hard_drop(false);
        assert_eq!(game.state.status, GameStatus::Ended);
    }

    #[test]
    fn test_soft_drop() {
        let mut game = create_game();

        #[allow(clippy::cast_sign_loss)]
        for i in 0..=1 {
            game.soft_drop();
            assert_eq!(game.blocks.falling.id, BlockId(i));
            assert_eq!(
                game.blocks.falling.position,
                Vec2I::new(1, 2 - i16::from(i))
            );
            game.soft_drop();
            assert_eq!(
                game.blocks.falling.position,
                Vec2I::new(1, 3 - i16::from(i))
            );
        }
        game.soft_drop();
        assert_eq!(game.blocks.falling.id, BlockId(2));
        assert_eq!(game.blocks.falling.position, Vec2I::new(1, 1));

        game.soft_drop();
        assert_eq!(game.blocks.falling.id, BlockId(3));
        assert_eq!(game.blocks.falling.position, Vec2I::new(1, 0));
        assert_eq!(game.state.status, GameStatus::Initialized);

        game.soft_drop();
        assert_eq!(game.state.status, GameStatus::Ended);
    }

    #[test]
    fn test_hold() {
        let mut game = create_game();

        game.hold();
        assert_eq!(game.blocks.falling.id, BlockId(1));
        game.hold();
        assert_eq!(game.blocks.falling.id, BlockId(1));

        game.hard_drop(true);
        assert_eq!(game.blocks.falling.id, BlockId(2));
        game.hold();
        assert_eq!(game.blocks.falling.id, BlockId(0));
    }
}
