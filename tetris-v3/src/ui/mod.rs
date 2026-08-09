use core::time::Duration;

pub trait Ui<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
>
{
    type GameState;
    fn render(&mut self, state: &Self::GameState, delta: Duration) -> bool;
}
