use core::time::Duration;

use tetris_backend::core::app::event_emitter::InputEvent;
use tetris_matrix_ui::crossterm::event::KeyCode;

#[derive(Debug, Clone)]
pub struct EventEmitterConfig {
    pub key_events: fn(KeyCode) -> Option<InputEvent>,
    pub pool_duration: Duration,
}
