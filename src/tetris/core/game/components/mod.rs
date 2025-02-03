use rand::RngCore;

use crate::{
    core::{
        LevelComputer, board::Board, score_computer::ScoreComputer,
        timer::Timer,
    },
    ui::Ui,
};

pub struct GameComponents<
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_SIZE: usize,
    PointsLabel,
> {
    pub board: Box<dyn Board<BOARD_WIDTH, BOARD_HEIGHT>>,
    pub level_computer: Box<dyn LevelComputer>,
    pub score_computer: Box<dyn ScoreComputer<PointsLabel = PointsLabel>>,
    pub timer: Box<dyn Timer>,
    pub rng: Box<dyn RngCore>,
    pub ui: Box<
        dyn Ui<
                BOARD_WIDTH,
                BOARD_HEIGHT,
                BLOCK_QUEUE_SIZE,
                PointsLabel = PointsLabel,
            >,
    >,
}
