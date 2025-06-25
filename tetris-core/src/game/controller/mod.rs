use crate::game::GameStats;

pub trait GameController {
    type Action;

    fn play(&mut self) -> GameStats;
}
