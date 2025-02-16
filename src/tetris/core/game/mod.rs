pub mod block;

mod components;
mod r#impl;
mod state;

pub use components::*;
pub use r#impl::*;
pub use state::*;

pub trait Game {
    fn get_state_name(&self) -> &GameStateName;
    fn get_stats(&self) -> &GameStats;
    fn update(&mut self);
    fn move_by(&mut self, by: i32);
    fn rotate(&mut self, left: bool);
    fn hard_drop(&mut self, lock: bool);
    fn soft_drop(&mut self);
    fn hold(&mut self);
    fn play(&mut self);
    fn pause(&mut self);
    fn resume(&mut self);
}
