use std::time::Duration;

use crate::core::tick_timer::TickTimer;
use crate::ui::components::renderer::Sprite;

pub struct UiAnimation {
    pub timer: TickTimer,
    pub frames: Vec<Sprite>,
}

impl UiAnimation {
    #[must_use]
    pub const fn new(frame_duration: Duration) -> Self {
        Self {
            timer: TickTimer::new(frame_duration),
            frames: Vec::new(),
        }
    }
}
