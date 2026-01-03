use crate::widget::stateful::StatefulWidget;
use crate::widget::stateless::StatelessWidget;

pub mod stateful;
pub mod stateless;
pub mod block_renderer;

pub enum Widget<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> {
    Stateless(
        &'a dyn StatelessWidget<
            BOARD_X,
            BOARD_Y,
            BLOCK_QUEUE_L,
            BLOCK_CUBE_C,
            MAX_POINTS_C,
            DISPLAY_X,
            DISPLAY_Y,
        >,
    ),
    Stateful(
        &'a mut dyn StatefulWidget<
            BOARD_X,
            BOARD_Y,
            BLOCK_QUEUE_L,
            BLOCK_CUBE_C,
            MAX_POINTS_C,
            DISPLAY_X,
            DISPLAY_Y,
        >,
    ),
}
