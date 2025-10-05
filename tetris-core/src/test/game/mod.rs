extern crate std;

use core::time::Duration;
use std::borrow::Cow;
use std::format;

use enumset::EnumSet;

use crate::app::game::block::{Block, BlocksBag};
use crate::app::game::state::{GameState, GameStatus};
use crate::app::game::{Game, GameEvent};
use crate::arrayvec::ArrayVec;
use crate::test::BlocksBagMock;
use crate::utils;

#[derive(Debug, Clone)]
pub struct GameMock<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const MAX_POINTS_C: usize,
    const MAX_METHOD_NAME_C: usize,
> {
    pub called_methods: ArrayVec<Cow<'static, str>, MAX_METHOD_NAME_C>,
    end_after: Option<u16>,
    counter: u16,
    state:
        GameState<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, BLOCK_CUBE_C, MAX_POINTS_C>,
}

impl<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const MAX_POINTS_C: usize,
    const MAX_METHOD_NAME_C: usize,
>
    GameMock<
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        BLOCK_CUBE_C,
        MAX_POINTS_C,
        MAX_METHOD_NAME_C,
    >
{
    #[must_use]
    pub fn new(end_after: Option<u16>) -> Self {
        let mut blocks_bag = BlocksBagMock::new(0);
        let block_queue = utils::from_fn(|| blocks_bag.next());
        Self {
            called_methods: ArrayVec::new(),
            end_after,
            counter: 0,
            state: GameState::new(
                Block::default(),
                block_queue,
                1,
                Duration::ZERO,
            ),
        }
    }

    fn add_method_name(&mut self, name: Cow<'static, str>) {
        self.called_methods.push(name);
        self.counter += 1;
        if self.end_after.is_some_and(|max| self.counter >= max) {
            self.state.status = GameStatus::Ended;
        }
    }
}

impl<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const MAX_POINTS_C: usize,
    const MAX_METHOD_NAME_C: usize,
> Game<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, BLOCK_CUBE_C, MAX_POINTS_C>
    for GameMock<
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        BLOCK_CUBE_C,
        MAX_POINTS_C,
        MAX_METHOD_NAME_C,
    >
{
    fn state(
        &self,
    ) -> &GameState<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, BLOCK_CUBE_C, MAX_POINTS_C>
    {
        &self.state
    }

    fn read_events(&mut self) -> EnumSet<GameEvent> {
        EnumSet::new()
    }

    fn move_x(&mut self, by: i16) {
        self.add_method_name(format!("move_by({by:?})").into());
    }

    fn rotate(&mut self, by: i16) {
        self.add_method_name(format!("rotate({by:?})").into());
    }

    fn hard_drop(&mut self, lock: bool) {
        self.add_method_name(format!("hard_drop({lock:?})").into());
    }

    fn soft_drop(&mut self) {
        self.add_method_name("soft_drop()".into());
    }

    fn hold(&mut self) {
        self.add_method_name("hold()".into());
    }

    fn play(&mut self) {
        self.state.status = GameStatus::Active;
        self.add_method_name("play()".into());
    }

    fn pause(&mut self) {
        self.state.status = GameStatus::Paused;
        self.add_method_name("pause()".into());
    }

    fn resume(&mut self) {
        self.state.status = GameStatus::Active;
        self.add_method_name("resume()".into());
    }

    fn process(&mut self, delta: Duration) {
        self.add_method_name(format!("process({delta:?})").into());
    }
}
