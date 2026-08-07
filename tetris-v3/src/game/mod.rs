use core::time::Duration;

pub trait Game<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
>
{
    type State;
    #[must_use]
    fn state(&self) -> &Self::State;
    fn clear_state(&mut self);
    fn move_x(&mut self, by: i32);
    fn rotate(&mut self, by: i32);
    fn hard_drop(&mut self, lock: bool);
    fn soft_drop(&mut self);
    fn hold(&mut self);
    fn play(&mut self);
    fn pause(&mut self);
    fn resume(&mut self);
    fn process(&mut self, delta: Duration);
}
