use core::time::Duration;

use crate::game::GameState2;

pub trait Ui {
    fn render(&mut self, state: &GameState2, delta: Duration);
    fn lines_anim_active(&self) -> bool;
}
