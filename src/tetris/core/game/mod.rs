pub mod block;

mod components;
mod r#impl;
mod state;

pub use components::*;
pub use r#impl::*;
pub use state::*;

pub trait Game {
    fn state(&self) -> &GameState;
    fn move_by(&mut self, by: i32);
    fn rotate(&mut self, left: bool);
    fn hard_drop(&mut self, lock: bool);
    fn soft_drop(&mut self, is_auto: bool);
    fn hold(&mut self);
    fn play(&mut self);
    fn pause(&mut self);
    fn resume(&mut self);
}
