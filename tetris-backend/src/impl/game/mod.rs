use core::mem;
use core::time::Duration;

use tetris_core::app::game::block::BlockId;
use tetris_core::app::game::state::{BlockState, GameState, GameStatus};
use tetris_core::app::game::{Game, GameEvent, GameOptions, ScoredAction};
use tetris_core::arrayvec::ArrayVec;
use tetris_core::constants::ROTATION_C;
use tetris_core::enumset::EnumSet;
use tetris_core::math::Vec2I;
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
    events: EnumSet<GameEvent>,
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
        let block =
            BlockState::new(cp.blocks_bag.next(), config.initial_block_pos, 0);
        let state = GameState::new(
            cp.blocks_bag,
            block,
            options.initial_level,
            (cp.tick_duration_coputer)(options.initial_level),
        );
        Self {
            config,
            cp,
            state,
            events: EnumSet::new(),
        }
    }

    fn refresh_hard_drop_distance(&mut self) {
        let block = &self.state.block;
        self.state.hard_drop_distance = self.hard_drop_distance(block);
    }

    fn emit(&mut self, event: GameEvent) {
        self.events.insert(event);
    }

    fn set_status(&mut self, status: GameStatus) {
        self.state.status = status;
        self.emit(GameEvent::StatusChanged);
    }

    fn update_tick_duration(&mut self) {
        let duration = (self.cp.tick_duration_coputer)(self.state.level);
        self.state.timer.duration = duration;
    }

    fn generate_block(&mut self, id: BlockId) -> (BlockState, i16) {
        let (position, is_valid) = self.initial_pos(id);
        self.emit(GameEvent::GeneratedBlock);
        if !is_valid {
            self.set_status(GameStatus::Ended);
        }
        let block = BlockState::new(id, position, 0);
        let hard_drop_distance = self.hard_drop_distance(&block);
        (block, hard_drop_distance)
    }

    fn generate_new_block(&mut self) -> (BlockState, i16) {
        let new_id = self.cp.blocks_bag.next();
        let id = if BLOCK_QUEUE_L == 0 {
            new_id
        } else {
            let next = self.state.block_queue[0];
            self.state.block_queue[0] = new_id;
            self.state.block_queue.rotate_left(1);
            next
        };
        self.generate_block(id)
    }

    fn initial_pos(&self, id: BlockId) -> (Vec2I, bool) {
        let mut position = self.config.initial_block_pos;
        let points = self.config.block_points.get(id, 0);
        let min_y = points.iter().map(|p| p.y).min().unwrap_or(0);
        let valid = loop {
            let points = points.translated(position);
            let valid = self.state.board.points_valid(&points);
            if !valid && (min_y + position.y > 0) {
                position.y -= 1;
            } else {
                break valid;
            }
        };
        (position, valid)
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
        let block = &self.state.block;
        let points = self.config.block_points.get(block.id, block.rotation);
        let position = block.position + by;
        let points = points.translated(position);
        self.state.board.points_valid(&points)
    }

    fn can_rotate(&self, new_rotation: usize) -> bool {
        let pos = self.state.block.position;
        let id = self.state.block.id;
        let points = &self.config.block_points.get(id, new_rotation);
        let translated = points.translated(pos);
        self.state.board.points_valid(&translated)
    }

    fn hard_drop_distance(&self, block: &BlockState) -> i16 {
        let mut distance = 0;
        let position = block.position + Vec2I::DOWN;
        let points = self.config.block_points.get(block.id, block.rotation);
        let mut points = points.translated(position);
        while self.state.board.points_valid(&points) {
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
        let level = self.state.level;
        let lines = placed.then_some(self.state.line_indices.len());
        let points = self.cp.score_computer.compute(actions, level, lines);
        if !points.is_empty() {
            self.state.score += points.iter().map(|p| p.value).sum::<u64>();
            self.emit(GameEvent::ScoreChanged);
            self.state.points = points;
        }
    }

    fn place_block(&mut self) -> ArrayVec<ScoredAction, 3> {
        let scored_actions = [
            (self.is_t_spin(), ScoredAction::TSpin),
            (self.is_mini_t_spin(), ScoredAction::MiniTSpin),
        ]
        .into_iter();
        let block = &self.state.block;
        let points = self.config.block_points.get(block.id, block.rotation);
        let translated = points.translated(block.position);
        let line_indices = self.state.board.insert(translated, block.id);
        let line_count = line_indices.len();
        self.state.line_indices = line_indices;
        if line_count > 0 {
            self.state.lines += line_count as u64;
            self.emit(GameEvent::LinesChanged);
        }
        let new_level = self.cp.level_computer.compute(line_count);
        if new_level != self.state.level {
            self.state.level = new_level;
            self.emit(GameEvent::LevelChanged);
            self.update_tick_duration();
        }
        let (block, hard_drop_distance) = self.generate_new_block();
        self.state.block = block;
        self.state.hard_drop_distance = hard_drop_distance;
        self.state.can_hold = true;
        scored_actions
            .chain([(self.state.board.is_empty(), ScoredAction::PerfectClear)])
            .filter_map(|(predicate, action)| predicate.then_some(action))
            .collect()
    }

    fn perform_hard_drop(
        &mut self,
        lock: bool,
    ) -> (bool, ArrayVec<ScoredAction, MAX_SCORED_ACTION_C>) {
        self.emit(GameEvent::HardDropped);
        let distance = self.state.hard_drop_distance;
        self.state.block.position += Vec2I::new(0, distance);
        self.state.hard_drop_distance -= distance;
        let mut scored_actions =
            utils::vec([ScoredAction::HardDrop(distance as u8)]);
        let place = distance == 0 || lock;
        if place {
            scored_actions.extend(self.place_block());
        }
        (place, scored_actions)
    }

    fn perform_soft_drop(
        &mut self,
    ) -> (bool, ArrayVec<ScoredAction, MAX_SCORED_ACTION_C>) {
        self.emit(GameEvent::SoftDropped);
        let mut scored_actions = utils::vec([ScoredAction::SoftDrop]);
        let can_drop = self.can_move_by(Vec2I::DOWN);
        if can_drop {
            self.state.block.position += Vec2I::DOWN;
            self.state.hard_drop_distance -= 1;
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

    fn read_events(&mut self) -> EnumSet<GameEvent> {
        mem::take(&mut self.events)
    }

    fn move_x(&mut self, by: i16) {
        let shift_vec = Vec2I::new(by, 0);
        if self.can_move_by(shift_vec) {
            self.state.block.position += shift_vec;
            self.refresh_hard_drop_distance();
            self.emit(GameEvent::Moved);
        }
    }

    fn rotate(&mut self, by: i16) {
        let next_rotation = next_rotation(self.state.block.rotation, by);
        if self.can_rotate(next_rotation) {
            self.state.block.rotation = next_rotation;
            self.refresh_hard_drop_distance();
            self.emit(GameEvent::Rotated);
        }
    }

    fn hard_drop(&mut self, lock: bool) {
        let (placed, scored_actions) = self.perform_hard_drop(lock);
        self.add_points(placed, scored_actions);
        self.state.timer.reset();
    }

    fn soft_drop(&mut self) {
        let (placed, scored_actions) = self.perform_soft_drop();
        self.add_points(placed, scored_actions);
        self.state.timer.reset();
    }

    fn hold(&mut self) {
        if self.state.can_hold {
            let previous_block = self.state.block.id;
            if let Some(held_id) = self.state.hold_block {
                let (block, hard_drop_distance) = self.generate_block(held_id);
                self.state.block = block;
                self.state.hard_drop_distance = hard_drop_distance;
            } else {
                let (block, hard_drop_distance) = self.generate_new_block();
                self.state.block = block;
                self.state.hard_drop_distance = hard_drop_distance;
            }
            self.state.hold_block = Some(previous_block);
            self.emit(GameEvent::Held);
            self.state.can_hold = false;
            self.state.timer.reset();
        }
    }

    fn play(&mut self) {
        self.set_status(GameStatus::Active);
        self.refresh_hard_drop_distance();
        self.events = EnumSet::all();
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
        initial_block_pos: Vec2I::new(1, 1),
    };

    fn with_game(
        setup: impl FnOnce(&mut TestGame),
        action: impl FnOnce(&mut TestGame),
    ) {
        let options = GameOptions { initial_level: 1 };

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
        setup(&mut game);
        game.play();
        action(&mut game);
    }

    #[test]
    fn test_new() {
        let expected_id = BlockId(0);
        let expected_pos = Vec2I::new(1, 1);
        let expected_rotation = 0;
        with_game(
            |_| {},
            |game| {
                assert_eq!(game.state.block.id, expected_id);
                assert_eq!(game.state.block.position, expected_pos);
                assert_eq!(game.state.block.rotation, expected_rotation);
                assert_eq!(game.state.can_hold, true);
                assert_eq!(game.state.board.is_empty(), true);
            },
        );
    }

    #[test_case(|_| {}, GameStatus::Initialized; "initial")]
    #[test_case(|game| game.play(), GameStatus::Active; "play")]
    #[test_case(|game| game.pause(), GameStatus::Paused; "pause")]
    #[test_case(|game| game.resume(), GameStatus::Active; "resume")]
    fn test_status(action: impl Fn(&mut TestGame), expected: GameStatus) {
        with_game(
            |game| {
                action(game);
                assert_eq!(game.state.status, expected);
            },
            |_| {},
        );
    }

    #[test_case(Vec2I::ZERO, 0, Vec2I::ZERO; "zero")]
    #[test_case(Vec2I::new(5, 0), -2, Vec2I::new(3, 0); "left_valid")]
    #[test_case(Vec2I::new(0, 0), -2, Vec2I::new(0, 0); "left_invalid")]
    #[test_case(Vec2I::new(5, 0), 2, Vec2I::new(7, 0); "right_valid")]
    #[test_case(Vec2I::new(8, 0), 2, Vec2I::new(8, 0); "right_invalid")]
    fn test_move_by(position: Vec2I, by: i16, expected_pos: Vec2I) {
        with_game(
            |game| {
                game.state.block.position = position;
            },
            |game| {
                game.move_x(by);
                assert_eq!(game.state.block.position, expected_pos);
            },
        );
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
        with_game(
            |game| {
                game.state.block.position = position;
                game.state.block.rotation = rotation;
            },
            |game| {
                game.rotate(by);
                assert_eq!(game.state.block.rotation, expected_rotation);
            },
        );
    }

    #[test_case(
        [],
        true,
        BlockId(1),
        Vec2I::new(1, 1),
        GameStatus::Active;
        "locked_empty"
    )]
    #[test_case(
        [Vec2I::new(1, 11)],
        true,
        BlockId(1),
        Vec2I::new(1, 1),
        GameStatus::Active;
        "locked_center"
    )]
    #[test_case(
        [Vec2I::new(1, 2)],
        true,
        BlockId(1),
        Vec2I::new(1, 0),
        GameStatus::Active;
        "locked_top"
    )]
    #[test_case(
        [Vec2I::new(1, 1), Vec2I::new(1, 0)],
        true,
        BlockId(1),
        Vec2I::new(1, 0),
        GameStatus::Ended;
        "locked_game_end"
    )]
    #[test_case(
        [],
        false,
        BlockId(0),
        Vec2I::new(1, 20),
        GameStatus::Active;
        "empty"
    )]
    #[test_case(
        [Vec2I::new(1, 11)],
        false,
        BlockId(0),
        Vec2I::new(1, 10),
        GameStatus::Active;
        "center"
    )]
    #[test_case(
        [Vec2I::new(1, 2)],
        false,
        BlockId(1),
        Vec2I::new(1, 0),
        GameStatus::Active;
        "new_block"
    )]
    #[test_case(
        [Vec2I::new(1, 0), Vec2I::new(1, 2)],
        false,
        BlockId(1),
        Vec2I::new(1, 0),
        GameStatus::Ended;
        "game_end"
    )]
    fn test_hard_drop<const N: usize>(
        points: [Vec2I; N],
        lock: bool,
        expected_id: BlockId,
        expected_pos: Vec2I,
        expected_status: GameStatus,
    ) {
        with_game(
            |game| {
                game.state.board.insert(points, BlockId::default());
            },
            |game| {
                game.hard_drop(lock);
                assert_eq!(game.state.block.id, expected_id);
                assert_eq!(game.state.block.position, expected_pos);
                assert_eq!(game.state.status, expected_status);
            },
        );
    }

    #[test_case(
        [],
        Vec2I::new(1, 2),
        GameStatus::Active;
        "empty"
    )]
    #[test_case(
        [Vec2I::new(1, 2)],
        Vec2I::new(1, 0),
        GameStatus::Active;
        "new_block"
    )]
    #[test_case(
        [Vec2I::new(1, 0), Vec2I::new(1, 2)],
        Vec2I::new(1, 0),
        GameStatus::Ended;
        "game_end"
    )]
    fn test_soft_drop<const N: usize>(
        points: [Vec2I; N],
        expected_pos: Vec2I,
        expected_status: GameStatus,
    ) {
        with_game(
            |game| {
                game.state.board.insert(points, BlockId::default());
            },
            |game| {
                game.soft_drop();
                assert_eq!(game.state.block.position, expected_pos);
                assert_eq!(game.state.status, expected_status);
            },
        );
    }

    #[test_case(true, BlockId(1), Some(BlockId(0)); "can_store")]
    #[test_case(false, BlockId(0), None; "store_blocked")]
    fn test_hold(
        can_hold: bool,
        expected_id: BlockId,
        expected_stored_id: Option<BlockId>,
    ) {
        with_game(
            |game| {
                game.state.can_hold = can_hold;
            },
            |game| {
                game.hold();
                assert_eq!(game.state.hold_block, expected_stored_id);
                assert_eq!(game.state.block.id, expected_id);
            },
        );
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
        expected_pos: Vec2I,
        expected_status: GameStatus,
    ) {
        with_game(
            |_| {},
            |game| {
                game.process(delta);

                assert_eq!(game.state.block.id, expected_id);
                assert_eq!(game.state.block.position, expected_pos);
                assert_eq!(game.state.status, expected_status);
            },
        );
    }
}
