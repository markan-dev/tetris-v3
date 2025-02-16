use std::time::SystemTime;

use tetris::core::game::timer::{Timer, TimerImpl};

use super::create_default_duration_computer;

pub fn create_default_timer() -> impl Timer {
    let time_getter = SystemTime::now;
    let tick_duration_computer = create_default_duration_computer();
    TimerImpl::new(Box::new(time_getter), Box::new(tick_duration_computer))
}
