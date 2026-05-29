mod block;

use core::time::Duration;

pub use block::*;
use tetris_core::enumset::EnumSet;
use tetris_core::game::GameEvent;
use tetris_core::ui::bitmap::Bitmap;

pub trait StatefulWidget<const DISPLAY_X: usize, const DISPLAY_Y: usize> {
    type GameState;

    #[must_use]
    fn should_render(&self, events: &EnumSet<GameEvent>) -> bool;

    fn render(
        &mut self,
        state: &Self::GameState,
        events: &EnumSet<GameEvent>,
        delta: Duration,
        display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>,
    );
}
