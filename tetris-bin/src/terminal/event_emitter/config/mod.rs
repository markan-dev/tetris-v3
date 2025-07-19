use std::time::Duration;

use tetris_backend::core::GameEvent;
use tetris_matrix_ui::crossterm::event::KeyCode;

#[derive(Debug, Clone)]
pub struct EventEmitterConfig {
    pub controls: fn(KeyCode) -> Option<GameEvent>,
    pub pool_duration: Duration,
}
