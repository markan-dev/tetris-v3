mod blocks;
mod components;
mod computers;
mod controller;
mod r#impl;
mod options;
mod state;

pub use blocks::*;
pub use components::*;
pub use computers::*;
pub use controller::*;
pub use r#impl::*;
pub use options::*;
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
