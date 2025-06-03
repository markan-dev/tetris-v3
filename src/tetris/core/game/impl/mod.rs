use super::Game;
use super::components::GameComponents;
use super::components::score_computer::{Points, ScoredAction};
use super::state::GameState;
use crate::core::Vec2I;
use crate::core::block::{BlockId, BlockYRange, FallingBlock};
use crate::core::game::state::GameBlocks;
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
    blocks: GameBlocks<BLOCK_QUEUE_SIZE, BLOCK_SIZE>,
    cp: GameComponents<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_SIZE, BLOCK_QUEUE_SIZE>,
    state: GameState,
}

#[must_use]
const fn next_rotation(initial_rotation: usize, left: bool) -> usize {
    if left {
        (initial_rotation + MAX_BLOCK_ROTATION - 1) % MAX_BLOCK_ROTATION
    } else {
        (initial_rotation + 1) % MAX_BLOCK_ROTATION
    }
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
        let mut game = GameImpl {
            config,
            blocks: GameBlocks::new(),
            cp,
            state: GameState::new(options),
        };
        game.blocks.queue.fill_with(|| game.cp.blocks_bag.next());
        game.generate_new_block();
        game
    }

    fn translated_falling_block_points(&self) -> [Vec2I; BLOCK_SIZE] {
        let position = self.blocks.falling.position;
        self.blocks.falling.points.translated(position)
    }

    fn generate_block(&mut self, id: BlockId) {
        let (falling_block, is_valid) = self.create_falling_block(id);
        self.blocks.falling = falling_block;
        if !is_valid {
            self.state.is_finished = true;
            self.cp.ui.game_over();
        }
        self.update_block_points();
        self.update_block_position();
        self.update_blocks_queue();
    }

    fn generate_new_block(&mut self) {
        let id = self.next_block();
        self.generate_block(id);
    }

    fn next_block(&mut self) -> BlockId {
        if BLOCK_QUEUE_SIZE == 0 {
            return self.cp.blocks_bag.next();
        }
        let next = *self.blocks.queue.first().unwrap();
        self.blocks.queue.rotate_left(1);
        *self.blocks.queue.last_mut().unwrap() = self.cp.blocks_bag.next();
        next
    }

    fn create_falling_block(
        &self,
        id: BlockId,
    ) -> (FallingBlock<BLOCK_SIZE>, bool) {
        let points = self.points(id, 0);
        let y_range = self.y_range(id);
        let (position, is_valid) = self.initial_position(points, y_range);
        (FallingBlock::new(id, points, position), is_valid)
    }

    fn points(&self, id: BlockId, rotation: usize) -> [Vec2I; BLOCK_SIZE] {
        self.config
            .block_points
            .points(id, rotation)
            .cloned()
            .unwrap_or([Vec2I::ZERO; BLOCK_SIZE])
    }

    fn y_range(&self, id: BlockId) -> BlockYRange {
        self.config
            .block_points
            .y_range(id)
            .cloned()
            .unwrap_or_default()
    }

    fn initial_position(
        &self,
        points: [Vec2I; BLOCK_SIZE],
        y_range: BlockYRange,
    ) -> (Vec2I, bool) {
        let mut position = self.config.initial_block_position;
        let valid = loop {
            let valid =
                self.cp.board.points_valid(&points.translated(position));
            if !valid && self.can_be_moved_up(y_range.translated(position.y)) {
                position.y -= 1;
            } else {
                break valid;
            }
        };
        (position, valid)
    }

    fn can_be_moved_up(&self, y_range: BlockYRange) -> bool {
        y_range.min > 0 && y_range.max > i32::from(self.config.board_offset)
    }

    fn insert_block(&mut self) {
        self.cp
            .board
            .insert_block(
                &self.translated_falling_block_points(),
                self.blocks.falling.id,
            )
            .unwrap();
    }

    fn collapse_lines(&mut self) {
        let line_indices = self.cp.board.collapse_lines();
        let line_count = u32::try_from(line_indices.len()).unwrap();
        self.add_points_for_line_clear(line_count);
        let level_delta = self.cp.level_computer.compute(line_count);
        if level_delta > 0 {
            self.state.level += level_delta;
            self.update_level();
        }
        if !line_indices.is_empty() {
            self.cp.ui.lines_removed(&line_indices);
        }
    }

    fn add_points_for_line_clear(&mut self, lines: u32) {
        let mut actions = vec![];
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
        lines: u32,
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
        let rotated = self.points(self.blocks.falling.id, new_rotation);
        let translated = rotated.translated(self.blocks.falling.position);
        self.cp.board.points_valid(&translated).then_some(rotated)
    }

    fn retrieve_hold_block(&mut self) {
        let id = self.blocks.falling.id;
        let ui_block = UiBlock::new(self.points(id, 0), id);
        self.cp.ui.hold_block_changed(ui_block);
        if let Some(held_block_id) = self.blocks.hold.store(id).unwrap() {
            self.generate_block(held_block_id);
        } else {
            self.generate_new_block();
        }
    }

    #[allow(clippy::cast_sign_loss)]
    fn hard_drop_distance(&self) -> u32 {
        let mut distance = 0;
        while self.cp.board.points_valid(
            &self.blocks.falling.points.translated(
                self.blocks.falling.position + Vec2I::new(0, distance + 1),
            ),
        ) {
            distance += 1;
        }
        distance as u32
    }

    fn add_points(&mut self, actions: &[ScoredAction], lines: Option<u32>) {
        let level = self.state.level;
        let points = self.cp.score_computer.compute(actions, level, lines);
        self.state.score += points.iter().map(|p| p.value).sum::<u32>();
        self.update_score(&points);
    }

    fn place_and_refresh(&mut self) {
        self.insert_block();
        self.collapse_lines();
        self.blocks.hold.reset();
        self.update_board();
        self.generate_new_block();
        self.cp.ui.refresh();
    }

    fn soft_drop_and_refresh(&mut self) {
        if self.can_move_by(Vec2I::DOWN) {
            self.move_and_refresh(Vec2I::DOWN);
        } else {
            self.place_and_refresh();
        }
    }

    fn move_and_refresh(&mut self, by: Vec2I) {
        self.blocks.falling.position += by;
        self.update_block_position();
        self.cp.ui.refresh();
    }

    fn rotate_and_refresh(
        &mut self,
        new_rotation: usize,
        rotated_points: [Vec2I; BLOCK_SIZE],
    ) {
        self.blocks.falling.rotation = new_rotation;
        self.blocks.falling.points = rotated_points;
        self.update_block_points();
        self.update_block_position();
        self.cp.ui.refresh();
    }

    #[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)]
    fn hard_drop_and_refresh(&mut self, distance: u32, lock: bool) {
        self.blocks.falling.position.y += distance as i32;
        self.add_points(&[ScoredAction::HardDrop(distance)], None);
        if lock {
            self.place_and_refresh();
        } else {
            self.update_block_points();
            self.cp.ui.refresh();
        }
    }

    fn update_block_points(&mut self) {
        let falling_block = &self.blocks.falling;
        let ui_block = UiBlock::new(falling_block.points, falling_block.id);
        self.cp.ui.block_points_changed(ui_block);
    }

    fn update_block_position(&mut self) {
        self.cp.ui.block_position_changed(
            self.blocks.falling.position,
            self.state
                .ghost_enabled
                .then_some(self.hard_drop_distance()),
        );
    }

    fn update_board(&mut self) {
        self.cp.ui.board_points_changed(self.cp.board.points());
    }

    fn update_blocks_queue(&mut self) {
        self.cp.ui.blocks_queue_changed(
            self.blocks
                .queue
                .map(|id| UiBlock::new(self.points(id, 0), id)),
        );
    }

    fn update_level(&mut self) {
        self.cp.ui.level_changed(self.state.level);
    }

    fn update_score(&mut self, points: &[Points]) {
        self.cp.ui.score_changed(self.state.score, points);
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

    fn move_by(&mut self, by: i32) {
        let shift_vec = Vec2I::new(by, 0);
        if self.can_move_by(shift_vec) {
            self.move_and_refresh(shift_vec);
        }
    }

    fn rotate(&mut self, left: bool) {
        let new_rotation = next_rotation(self.blocks.falling.rotation, left);
        if let Some(rotated_points) = self.can_rotate(new_rotation) {
            self.rotate_and_refresh(new_rotation, rotated_points);
        }
    }

    fn hard_drop(&mut self, lock: bool) {
        let distance = self.hard_drop_distance();
        if distance == 0 {
            self.place_and_refresh();
        } else {
            self.hard_drop_and_refresh(distance, lock);
        }
    }

    fn soft_drop(&mut self, is_auto: bool) {
        if !is_auto {
            self.add_points(&[ScoredAction::SoftDrop], None);
        }
        self.soft_drop_and_refresh();
    }

    fn hold(&mut self) {
        if self.blocks.hold.can_store() {
            self.retrieve_hold_block();
            self.cp.ui.refresh();
        }
    }

    fn play(&mut self) {
        self.update_board();
        self.update_blocks_queue();
        self.update_level();
        self.update_score(&[]);
        self.cp.ui.refresh();
    }

    fn pause(&mut self) {
        self.cp.ui.pause_pressed();
        self.cp.ui.refresh();
    }

    fn resume(&mut self) {
        self.cp.ui.resume_pressed();
        self.cp.ui.refresh();
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;
    use crate::core::game::components::board::BoardImpl;
    use crate::core::game::{BlockPoints, BlockShape, GameConfig, GameOptions};
    use crate::points;
    use crate::test::mocks::{
        BlocksBagMock, LevelComputerMock, ScoreComputerMock, UiMock,
    };

    fn create_game() -> GameImpl<'static, 2, 1, 2, 3, 4> {
        const CONFIG: GameConfig<2, 1> = GameConfig {
            initial_block_position: Vec2I::new(1, 1),
            block_points: BlockPoints::new(&[BlockShape::new(
                points![(0, 0), (1, 0)],
                None,
            )]),
            board_offset: 0,
        };

        let board = BoardImpl::new();
        let bag = BlocksBagMock::new();
        let level_computer = LevelComputerMock::new();
        let score_computer = ScoreComputerMock::new();
        let ui = UiMock::new();

        let components = GameComponents::<3, 4, 2, 2> {
            board: Box::new(board),
            blocks_bag: Box::new(bag),
            level_computer: Box::new(level_computer),
            score_computer: Box::new(score_computer),
            ui: Box::new(ui),
        };

        GameImpl::new(
            &CONFIG,
            &GameOptions {
                initial_level: 1,
                ghost_enabled: false,
            },
            components,
        )
    }

    #[test]
    fn test_new() {
        let game = create_game();
        let expected_state = &GameState {
            level: 1,
            score: 0,
            is_finished: false,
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
            game.rotate(false);
            assert_eq!(game.blocks.falling.rotation, 1);
            assert_eq!(game.blocks.falling.points, points![(0, 0), (0, 1)]);
        }
        for _ in 0..2 {
            game.rotate(true);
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
        assert_eq!(game.state.is_finished, false);

        game.hard_drop(true);
        assert_eq!(game.state.is_finished, true);
    }

    #[test]
    fn test_non_locking_hard_drop() {
        let mut game = create_game();

        #[allow(clippy::cast_sign_loss)]
        for i in 0..=1 {
            game.hard_drop(false);
            assert_eq!(game.blocks.falling.id, BlockId(i as usize));
            assert_eq!(game.blocks.falling.position, Vec2I::new(1, 3 - i));
            game.hard_drop(false);
            assert_eq!(game.blocks.falling.id, BlockId(i as usize + 1));
            assert_eq!(game.blocks.falling.position, Vec2I::new(1, 1));
        }
        game.hard_drop(false);
        assert_eq!(game.blocks.falling.id, BlockId(3));
        assert_eq!(game.blocks.falling.position, Vec2I::new(1, 0));
        assert_eq!(game.state.is_finished, false);

        game.hard_drop(false);
        assert_eq!(game.state.is_finished, true);
    }

    #[test]
    fn test_soft_drop() {
        let mut game = create_game();

        #[allow(clippy::cast_sign_loss)]
        for i in 0..=1 {
            game.soft_drop(true);
            assert_eq!(game.blocks.falling.id, BlockId(i as usize));
            assert_eq!(game.blocks.falling.position, Vec2I::new(1, 2 - i));
            game.soft_drop(true);
            assert_eq!(game.blocks.falling.position, Vec2I::new(1, 3 - i));
        }
        game.soft_drop(true);
        assert_eq!(game.blocks.falling.id, BlockId(2));
        assert_eq!(game.blocks.falling.position, Vec2I::new(1, 1));

        game.soft_drop(true);
        assert_eq!(game.blocks.falling.id, BlockId(3));
        assert_eq!(game.blocks.falling.position, Vec2I::new(1, 0));
        assert_eq!(game.state.is_finished, false);

        game.soft_drop(true);
        assert_eq!(game.state.is_finished, true);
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
