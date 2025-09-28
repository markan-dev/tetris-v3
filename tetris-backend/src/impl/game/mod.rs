use core::mem;
use core::time::Duration;

use tetris_core::app::game::block::BlockId;
use tetris_core::app::game::state::{
    BlockState,
    GameState,
    GameStateEvent,
    GameStatus,
};
use tetris_core::app::game::{Game, GameOptions, ScoredAction};
use tetris_core::arrayvec::ArrayVec;
use tetris_core::constants::ROTATION_C;
use tetris_core::enumset::EnumSet;
use tetris_core::math::{Vec2I, Vec2U};
use tetris_core::utils::{self, Translate};

use crate::game::{GameComponents, GameConfig};

pub struct GameImpl<
    'a,
    'b,
    const BLOCK_CUBE_C: usize,
    const BLOCK_C: usize,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_SCORED_ACTION_C: usize,
    const MAX_POINTS_C: usize,
> {
    config: &'a GameConfig<BLOCK_CUBE_C, BLOCK_C>,
    cp: GameComponents<'b, BOARD_X, BOARD_Y, MAX_SCORED_ACTION_C, MAX_POINTS_C>,
    state:
        GameState<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, BLOCK_CUBE_C, MAX_POINTS_C>,
    state_change_events: EnumSet<GameStateEvent>,
}

#[must_use]
const fn next_rotation(initial_rotation: usize, by: i16) -> usize {
    ((initial_rotation + ROTATION_C) as i16 + by) as usize % ROTATION_C
}

impl<
    'a,
    'b,
    const BLOCK_CUBE_C: usize,
    const BLOCK_C: usize,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_SCORED_ACTION_C: usize,
    const MAX_POINTS_C: usize,
>
    GameImpl<
        'a,
        'b,
        BLOCK_CUBE_C,
        BLOCK_C,
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        MAX_SCORED_ACTION_C,
        MAX_POINTS_C,
    >
{
    #[must_use]
    pub fn new(
        config: &'a GameConfig<BLOCK_CUBE_C, BLOCK_C>,
        options: &GameOptions,
        cp: GameComponents<
            'b,
            BOARD_X,
            BOARD_Y,
            MAX_SCORED_ACTION_C,
            MAX_POINTS_C,
        >,
    ) -> Self {
        let state = GameState::new(
            cp.blocks_bag,
            config.initial_block_position,
            options.initial_level,
            (cp.tick_duration_coputer)(options.initial_level),
        );
        let mut game = Self {
            config,
            cp,
            state,
            state_change_events: EnumSet::new(),
        };
        game.refresh_ghost_offset();
        game
    }

    fn refresh_ghost_offset(&mut self) {
        self.state.block.ghost_offset = self.hard_drop_distance();
    }

    fn emit(&mut self, event: GameStateEvent) {
        self.state_change_events.insert(event);
    }

    fn set_status(&mut self, status: GameStatus) {
        self.state.status = status;
        self.emit(GameStateEvent::StatusChanged);
    }

    fn update_tick_duration(&mut self) {
        let level = self.state.level;
        let tick_duration = (self.cp.tick_duration_coputer)(level);
        self.state.timer.duration = tick_duration;
    }

    fn generate_block(&mut self, id: BlockId) {
        let (position, is_valid) = self.initial_position();
        self.state.block =
            BlockState::new(id, position, self.hard_drop_distance());
        self.emit(GameStateEvent::BlockGenerated);
        if !is_valid {
            self.set_status(GameStatus::Ended);
        }
    }

    fn generate_new_block(&mut self) {
        let new_id = self.cp.blocks_bag.next();
        let id = if BLOCK_QUEUE_L == 0 {
            new_id
        } else {
            let next = self.state.block_queue[0];
            self.state.block_queue[0] = new_id;
            self.state.block_queue.rotate_left(1);
            next
        };
        self.generate_block(id);
    }

    const fn block_points(&self) -> &[Vec2I; BLOCK_CUBE_C] {
        let id = self.state.block.id;
        let rotation = self.state.block.rotation;
        self.config.block_points.get(id, rotation)
    }

    fn initial_position(&self) -> (Vec2I, bool) {
        let mut position = self.config.initial_block_position;
        let min_y = self.block_points().iter().map(|p| p.y).min().unwrap_or(0);
        let valid = loop {
            let points = self.block_points().translated(position);
            let valid = self.board_points_valid(&points);
            if !valid && min_y + position.y > 0 {
                position.y -= 1;
            } else {
                break valid;
            }
        };
        (position, valid)
    }

    fn insert_block(&mut self) {
        self.insert_into_board(
            &self.block_points().translated(self.state.block.position),
            self.state.block.id,
        );
    }

    fn is_board_empty(&self) -> bool {
        self.state
            .board
            .iter()
            .all(|r| r.iter().all(Option::is_none))
    }

    fn board_points_valid(&self, points: &[Vec2I]) -> bool {
        points.iter().all(|p| {
            if Vec2U::new(BOARD_X, BOARD_Y).valid_position(*p) {
                let Vec2U { x, y } = p.as_vec2u();
                return self.state.board[y][x].is_none();
            }
            false
        })
    }

    fn insert_into_board(&mut self, points: &[Vec2I], block_id: BlockId) {
        for point in points {
            let Vec2U { x, y } = point.as_vec2u();
            self.state.board[y][x] = Some(block_id);
        }
    }

    fn collapse_board(&mut self) -> ArrayVec<usize, BLOCK_CUBE_C> {
        let line_indices = self
            .state
            .board
            .iter()
            .enumerate()
            .filter_map(|(i, line)| {
                line.iter().all(Option::is_some).then_some(i)
            })
            .collect::<ArrayVec<_, _>>();
        for index in &line_indices {
            self.state.board[*index].fill(None);
        }
        self.collapse(&line_indices);
        line_indices
    }

    fn collapse(&mut self, line_indices: &[usize]) {
        if line_indices.is_empty() || BOARD_X == 0 || BOARD_Y == 0 {
            return;
        }

        let mut indices = line_indices.iter().rev().peekable();
        let mut destination_i = *indices.next().unwrap();

        for src_i in (0..destination_i).rev() {
            if let Some(i) = indices.peek()
                && src_i == **i
            {
                indices.next();
                continue;
            }
            self.state.board[destination_i] = self.state.board[src_i];
            self.state.board[src_i].fill(None);
            destination_i -= 1;
        }
        self.state.board[0].fill(None);
    }

    fn collapse_lines(&mut self) {
        self.state.line_indices = self.collapse_board();
        let line_count = self.state.line_indices.len();
        if line_count > 0 {
            self.state.lines += line_count as u64;
            self.emit(GameStateEvent::LinesChanged);
        }
        let new_level = self.cp.level_computer.compute(line_count);
        if new_level != self.state.level {
            self.state.level = new_level;
            self.emit(GameStateEvent::LevelChanged);
            self.update_tick_duration();
        }
    }

    #[allow(clippy::unused_self)]
    const fn is_t_spin(&self) -> bool {
        false
    }

    #[allow(clippy::unused_self)]
    const fn is_mini_t_spin(&self) -> bool {
        false
    }

    fn can_move_by(&self, by: Vec2I) -> bool {
        let position = self.state.block.position;
        let translated = self.block_points().translated(position + by);
        self.board_points_valid(&translated)
    }

    fn can_rotate(&self, new_rotation: usize) -> bool {
        let id = self.state.block.id;
        let position = self.state.block.position;
        let rotated = self.config.block_points.get(id, new_rotation);
        let translated = rotated.translated(position);
        self.board_points_valid(&translated)
    }

    fn hard_drop_distance(&self) -> u8 {
        let mut distance = 0;
        let position = self.state.block.position + Vec2I::DOWN;
        let points = self.block_points();
        let mut points = points.translated(position);
        while self.board_points_valid(&points) {
            distance += 1;
            points = points.translated(Vec2I::DOWN);
        }
        distance
    }

    fn add_points(
        &mut self,
        placed: bool,
        actions: ArrayVec<ScoredAction, MAX_SCORED_ACTION_C>,
    ) {
        let points = self.cp.score_computer.compute(
            actions,
            self.state.level,
            placed.then_some(self.state.line_indices.len()),
        );
        if !points.is_empty() {
            self.state.score += points.iter().map(|p| p.value).sum::<u64>();
            self.emit(GameStateEvent::ScoreChanged);
            self.state.points = points;
        }
    }

    fn place_block(&mut self) -> ArrayVec<ScoredAction, 3> {
        let scored_actions = [
            (self.is_t_spin(), ScoredAction::TSpin),
            (self.is_mini_t_spin(), ScoredAction::MiniTSpin),
        ]
        .into_iter();
        self.insert_block();
        self.collapse_lines();
        self.generate_new_block();
        self.state.can_hold = true;
        scored_actions
            .chain([(self.is_board_empty(), ScoredAction::PerfectClear)])
            .filter_map(|(predicate, action)| predicate.then_some(action))
            .collect()
    }

    fn perform_soft_drop(
        &mut self,
    ) -> (bool, ArrayVec<ScoredAction, MAX_SCORED_ACTION_C>) {
        let mut scored_actions = utils::vec([ScoredAction::SoftDrop]);
        let can_drop = self.can_move_by(Vec2I::DOWN);
        if can_drop {
            self.state.block.position += Vec2I::DOWN;
        } else {
            scored_actions.extend(self.place_block());
        }
        (!can_drop, scored_actions)
    }
}

impl<
    const BLOCK_CUBE_C: usize,
    const BLOCK_C: usize,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_SCORED_ACTION_C: usize,
    const MAX_POINTS_C: usize,
> Game<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, BLOCK_CUBE_C, MAX_POINTS_C>
    for GameImpl<
        '_,
        '_,
        BLOCK_CUBE_C,
        BLOCK_C,
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        MAX_SCORED_ACTION_C,
        MAX_POINTS_C,
    >
{
    fn state(
        &self,
    ) -> &GameState<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, BLOCK_CUBE_C, MAX_POINTS_C>
    {
        &self.state
    }

    fn state_change_events(&mut self) -> EnumSet<GameStateEvent> {
        mem::take(&mut self.state_change_events)
    }

    fn move_x(&mut self, by: i16) {
        let shift_vec = Vec2I::new(by, 0);
        if self.can_move_by(shift_vec) {
            self.state.block.position += shift_vec;
            self.refresh_ghost_offset();
            self.emit(GameStateEvent::Moved);
        }
    }

    fn rotate(&mut self, by: i16) {
        let next_rotation = next_rotation(self.state.block.rotation, by);
        if self.can_rotate(next_rotation) {
            self.state.block.rotation = next_rotation;
            self.refresh_ghost_offset();
            self.emit(GameStateEvent::Rotated);
        }
    }

    fn hard_drop(&mut self, lock: bool) {
        let (placed, scored_actions) = self.perform_hard_drop(lock);
        self.add_points(placed, scored_actions);
        self.emit(GameStateEvent::HardDropped);
        self.state.timer.reset();
    }

    fn soft_drop(&mut self) {
        let (placed, scored_actions) = self.perform_soft_drop();
        self.add_points(placed, scored_actions);
        self.emit(GameStateEvent::SoftDropped);
        self.state.timer.reset();
    }

    fn hold(&mut self) {
        if self.state.can_hold {
            let block = self.state.block.id;
            if let Some(held_block_id) = self.state.hold_block {
                self.generate_block(held_block_id);
            } else {
                self.generate_new_block();
            }
            self.state.hold_block = Some(block);
            self.emit(GameStateEvent::HoldBlockChanged);
            self.state.timer.reset();
        }
    }

    fn play(&mut self) {
        self.set_status(GameStatus::Active);
    }

    fn pause(&mut self) {
        self.set_status(GameStatus::Paused);
    }

    fn resume(&mut self) {
        self.set_status(GameStatus::Active);
    }

    fn process(&mut self, delta: Duration) {
        self.state.timer.update(delta);
        for _ in 0..self.state.timer.tick_count() {
            if self.state.status != GameStatus::Ended {
                self.perform_soft_drop();
            }
        }
    }
}

impl<
    const BLOCK_CUBE_C: usize,
    const BLOCK_C: usize,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_SCORED_ACTION_C: usize,
    const MAX_POINTS_C: usize,
>
    GameImpl<
        '_,
        '_,
        BLOCK_CUBE_C,
        BLOCK_C,
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        MAX_SCORED_ACTION_C,
        MAX_POINTS_C,
    >
{
    fn perform_hard_drop(
        &mut self,
        lock: bool,
    ) -> (bool, ArrayVec<ScoredAction, MAX_SCORED_ACTION_C>) {
        let distance = self.hard_drop_distance();
        self.state.block.position += Vec2I::new(0, i16::from(distance));
        self.state.block.ghost_offset -= distance;
        let mut scored_actions = utils::vec([ScoredAction::HardDrop(distance)]);
        let place = distance == 0 || lock;
        if place {
            scored_actions.extend(self.place_block());
        }
        (place, scored_actions)
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;
    use tetris_core::app::game::block::{BlockPoints, BlockShape};
    use tetris_core::points;
    use tetris_core::test::{
        BlocksBagMock,
        LevelComputerMock,
        ScoreComputerMock,
        tick_duration_computer_mock,
    };

    use super::*;
    use crate::game::GameConfig;

    const BLOCK_CUBE_C: usize = 2;
    const BLOCK_C: usize = 7;
    type TestGame<'a, 'b> =
        GameImpl<'a, 'b, BLOCK_CUBE_C, BLOCK_C, 10, 21, 3, 4, 0>;

    const POINTS: [Vec2I; BLOCK_CUBE_C] = points![(0, 0), (1, 0)];
    const SHAPE: BlockShape<BLOCK_CUBE_C> =
        BlockShape::new(POINTS, Vec2I::ZERO);

    const GAME_CONFIG: GameConfig<BLOCK_CUBE_C, BLOCK_C> = GameConfig {
        block_points: BlockPoints::new(&[SHAPE; _]),
        initial_block_position: Vec2I::new(1, 1),
    };

    fn with_game(action: impl FnOnce(&mut TestGame)) {
        let options = GameOptions {
            initial_level: 1,
            ghost_block: false,
        };

        let mut bag = BlocksBagMock::new(BLOCK_C);
        let mut level_computer = LevelComputerMock;
        let mut score_computer = ScoreComputerMock;

        let components = GameComponents {
            blocks_bag: &mut bag,
            level_computer: &mut level_computer,
            score_computer: &mut score_computer,
            tick_duration_coputer: tick_duration_computer_mock,
        };

        let mut game = GameImpl::new(&GAME_CONFIG, &options, components);

        action(&mut game);
    }

    #[test]
    fn test_new() {
        let expected_id = BlockId(0);
        let expected_pos = Vec2I::new(1, 1);
        let expected_rotation = 0;
        with_game(|game| {
            assert_eq!(game.state.block.id, expected_id);
            assert_eq!(game.state.block.position, expected_pos);
            assert_eq!(game.state.block.rotation, expected_rotation);
            assert_eq!(game.state.can_hold, true);
            assert_eq!(game.is_board_empty(), true);
        });
    }

    #[test_case(|_| {}, GameStatus::Initialized; "initial")]
    #[test_case(|game| game.play(), GameStatus::Active; "play")]
    #[test_case(|game| game.pause(), GameStatus::Paused; "pause")]
    #[test_case(|game| game.resume(), GameStatus::Active; "resume")]
    fn test_status(action: impl Fn(&mut TestGame), expected: GameStatus) {
        with_game(|game| {
            action(game);

            assert_eq!(game.state.status, expected);
        });
    }

    #[test_case(Vec2I::ZERO, 0, Vec2I::ZERO; "zero")]
    #[test_case(Vec2I::new(5, 0), -2, Vec2I::new(3, 0); "left_valid")]
    #[test_case(Vec2I::new(0, 0), -2, Vec2I::new(0, 0); "left_invalid")]
    #[test_case(Vec2I::new(5, 0), 2, Vec2I::new(7, 0); "right_valid")]
    #[test_case(Vec2I::new(8, 0), 2, Vec2I::new(8, 0); "right_invalid")]
    fn test_move_by(position: Vec2I, by: i16, expected_position: Vec2I) {
        with_game(|game| {
            game.state.block.position = position;
            game.move_x(by);

            let actual_position = game.state.block.position;

            assert_eq!(actual_position, expected_position);
        });
    }

    #[test_case(Vec2I::ZERO, 0, 0, 0; "zero")]
    #[test_case(Vec2I::new(5, 10), 0, 1, 1; "right_1_valid")]
    #[test_case(Vec2I::new(5, 10), 0, 2, 2; "right_2_valid")]
    #[test_case(Vec2I::new(5, 10), 0, 3, 3; "right_3_valid")]
    #[test_case(Vec2I::ZERO, 1, 1, 1; "right_1_invalid")]
    #[test_case(Vec2I::ZERO, 0, 2, 0; "right_2_invalid")]
    #[test_case(Vec2I::new(9, 0), 1, 3, 1; "right_3_invalid")]
    #[test_case(Vec2I::ZERO, 0, 4, 0; "right_overflow")]
    #[test_case(Vec2I::new(5, 10), 0, -1, 3; "left_1_valid")]
    #[test_case(Vec2I::new(5, 10), 0, -2, 2; "left_2_valid")]
    #[test_case(Vec2I::new(5, 10), 0, -3, 1; "left_3_valid")]
    #[test_case(Vec2I::ZERO, 0, -1, 0; "left_1_invalid")]
    #[test_case(Vec2I::ZERO, 0, -2, 0; "left_2_invalid")]
    #[test_case(Vec2I::new(0, 20), 0, -3, 0; "left_3_invalid")]
    #[test_case(Vec2I::ZERO, 0, -4, 0; "left_overflow")]
    fn test_rotate(
        position: Vec2I,
        rotation: usize,
        by: i16,
        expected_rotation: usize,
    ) {
        with_game(|game| {
            game.state.block.position = position;
            game.state.block.rotation = rotation;
            game.rotate(by);

            let actual_rotation = game.state.block.rotation;

            assert_eq!(actual_rotation, expected_rotation);
        });
    }

    #[test_case(
        &[],
        true,
        BlockId(1),
        Vec2I::new(1, 1),
        GameStatus::Initialized;
        "locked_empty"
    )]
    #[test_case(
        &[Vec2I::new(1, 11)],
        true,
        BlockId(1),
        Vec2I::new(1, 1),
        GameStatus::Initialized;
        "locked_center"
    )]
    #[test_case(
        &[Vec2I::new(1, 2)],
        true,
        BlockId(1),
        Vec2I::new(1, 0),
        GameStatus::Initialized;
        "locked_top"
    )]
    #[test_case(
        &[Vec2I::new(1, 0), Vec2I::new(1, 2)],
        true,
        BlockId(1),
        Vec2I::new(1, 0),
        GameStatus::Ended;
        "locked_game_end"
    )]
    #[test_case(
        &[],
        false,
        BlockId(0),
        Vec2I::new(1, 20),
        GameStatus::Initialized;
        "empty"
    )]
    #[test_case(
        &[Vec2I::new(1, 11)],
        false,
        BlockId(0),
        Vec2I::new(1, 10),
        GameStatus::Initialized;
        "center"
    )]
    #[test_case(
        &[Vec2I::new(1, 2)],
        false,
        BlockId(1),
        Vec2I::new(1, 0),
        GameStatus::Initialized;
        "new_block"
    )]
    #[test_case(
        &[Vec2I::new(1, 0), Vec2I::new(1, 2)],
        false,
        BlockId(1),
        Vec2I::new(1, 0),
        GameStatus::Ended;
        "game_end"
    )]
    fn test_hard_drop(
        insert_block: &[Vec2I],
        lock: bool,
        expected_id: BlockId,
        expected_position: Vec2I,
        expected_status: GameStatus,
    ) {
        with_game(|game| {
            game.insert_into_board(insert_block, BlockId::default());
            game.hard_drop(lock);

            assert_eq!(game.state.block.id, expected_id);
            assert_eq!(game.state.block.position, expected_position);
            assert_eq!(game.state.status, expected_status);
        });
    }

    #[test_case(
        &[],
        Vec2I::new(1, 2),
        GameStatus::Initialized;
        "empty"
    )]
    #[test_case(
        &[Vec2I::new(1, 2)],
        Vec2I::new(1, 0),
        GameStatus::Initialized;
        "new_block"
    )]
    #[test_case(
        &[Vec2I::new(1, 0), Vec2I::new(1, 2)],
        Vec2I::new(1, 0),
        GameStatus::Ended;
        "game_end"
    )]
    fn test_soft_drop(
        insert_block: &[Vec2I],
        expected_position: Vec2I,
        expected_status: GameStatus,
    ) {
        with_game(|game| {
            game.insert_into_board(insert_block, BlockId::default());
            game.soft_drop();

            let actual_position = game.state.block.position;

            assert_eq!(actual_position, expected_position);
            assert_eq!(game.state.status, expected_status);
        });
    }

    #[test_case(true, BlockId(1), Some(BlockId(0)); "can_store")]
    #[test_case(false, BlockId(0), None; "store_blocked")]
    fn test_hold(
        can_hold: bool,
        expected_id: BlockId,
        expected_stored_id: Option<BlockId>,
    ) {
        with_game(|game| {
            game.state.can_hold = can_hold;
            game.hold();

            let stored_id = game.state.hold_block;

            assert_eq!(stored_id, expected_stored_id);
            assert_eq!(game.state.block.id, expected_id);
        });
    }

    #[test_case(
        Duration::from_millis(5),
        BlockId(0),
        Vec2I::new(1, 6),
        GameStatus::Active;
        "delta_5ms"
    )]
    #[test_case(
        Duration::from_millis(50),
        BlockId(2),
        Vec2I::new(1, 12),
        GameStatus::Active;
        "delta_50ms"
    )]
    #[test_case(
        Duration::from_millis(211),
        BlockId(0),
        Vec2I::new(1, 0),
        GameStatus::Ended;
        "delta_211ms"
    )]
    #[test_case(
        Duration::from_millis(500),
        BlockId(0),
        Vec2I::new(1, 0),
        GameStatus::Ended;
        "delta_500ms"
    )]
    fn test_process(
        delta: Duration,
        expected_id: BlockId,
        expected_position: Vec2I,
        expected_status: GameStatus,
    ) {
        with_game(|game| {
            game.play();
            game.process(delta);

            assert_eq!(game.state.block.id, expected_id);
            assert_eq!(game.state.block.position, expected_position);
            assert_eq!(game.state.status, expected_status);
        });
    }
}
