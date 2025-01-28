use super::vector2i::Vector2I;

mod blocks;
mod computers;
mod controller;
mod r#impl;
mod options;
mod state;

pub use blocks::*;
pub use computers::*;
pub use controller::*;
pub use r#impl::*;
pub use options::*;
pub use state::*;

pub trait Game {
    fn get_state_name(&self) -> &GameStateName;
    fn get_stats(&self) -> &GameStats;
    fn update(&mut self);
    fn move_by(&mut self, by: Vector2I);
    fn rotate(&mut self, left: bool);
    fn hard_drop(&mut self, lock: bool);
    fn hold_and_render(&mut self);
    fn play(&mut self);
    fn pause(&mut self);
    fn resume(&mut self);
}
