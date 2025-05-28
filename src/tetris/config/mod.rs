pub mod controls;
pub mod game;
pub mod score_computer;
pub mod ui;

use std::hash::Hash;

use controls::ControlsConfig;
use game::GameConfig;
use score_computer::ScoreComputerConfig;
use ui::UiConfig;

use crate::core::game::block::BlockId;

pub struct Config<KeyId, const S: usize, const N: usize, const BORDERS: usize>
where
    KeyId: Hash + Eq + Copy,
{
    pub controls: ControlsConfig<KeyId>,
    pub block_ids: [BlockId; N],
    pub game: GameConfig<S, N>,
    pub score_computer: ScoreComputerConfig,
    pub ui: UiConfig<BORDERS>,
}
