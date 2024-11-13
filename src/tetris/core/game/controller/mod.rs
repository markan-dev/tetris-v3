use crate::tetris::{Controller, Timer};

use super::{Game, GameState};

pub struct GameController {
    game: Box<dyn Game>,
    controller: Box<dyn Controller>,
    timer: Box<dyn Timer>,
}
