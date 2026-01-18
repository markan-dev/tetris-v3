mod block;

use core::time::Duration;

pub use block::*;
use tetris_core::enumset::EnumSet;
use tetris_core::game::GameEvent;
use tetris_core::ui::DisplayBuf;

pub trait StatefulWidget<const DISPLAY_X: usize, const DISPLAY_Y: usize> {
    type GameState;

    fn should_render(&self, events: &EnumSet<GameEvent>) -> bool;

    fn render(
        &mut self,
        state: &Self::GameState,
        events: &EnumSet<GameEvent>,
        delta: Duration,
        buf: &mut DisplayBuf<DISPLAY_X, DISPLAY_Y>,
    );
}
