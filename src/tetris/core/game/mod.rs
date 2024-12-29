use state::{name::GameStateName, stats::GameStats};

use super::vector2i::Vector2I;

pub(crate) mod blocks;
pub(crate) mod computers;
pub(crate) mod controller;
pub(crate) mod r#impl;
pub(crate) mod options;
pub(crate) mod state;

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
