use crate::core::game::state::GameStats;

pub trait GameController {
    type Action;

    fn play(&mut self) -> GameStats;
}
