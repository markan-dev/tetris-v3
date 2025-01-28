use std::time::SystemTime;

use tetris::core::timer::{Timer, TimerImpl};

use super::create_default_duration_computer;

pub fn create_default_timer(initial_level: usize) -> impl Timer {
    let time_getter = SystemTime::now;
    let tick_duration_computer = create_default_duration_computer();
    TimerImpl::new(
        initial_level,
        Box::new(time_getter),
        Box::new(tick_duration_computer),
    )
}
