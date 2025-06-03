pub mod components;
mod config;
mod r#impl;
pub mod options;
pub mod state;

pub use config::*;
pub use r#impl::*;
pub use options::*;

pub trait Game {
    fn state(&self) -> &state::GameState;
    fn move_by(&mut self, by: i32);
    fn rotate(&mut self, left: bool);
    fn hard_drop(&mut self, lock: bool);
    fn soft_drop(&mut self, is_auto: bool);
    fn hold(&mut self);
    fn play(&mut self);
    fn pause(&mut self);
    fn resume(&mut self);
}
