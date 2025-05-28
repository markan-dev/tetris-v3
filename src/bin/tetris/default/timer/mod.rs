use std::time::SystemTime;

use tetris::core::game::components::timer::{Timer, TimerImpl};

use super::create_duration_computer;

pub fn create_timer() -> impl Timer {
    let time_getter = SystemTime::now;
    let duration_computer = create_duration_computer();

    TimerImpl::new(Box::new(time_getter), Box::new(duration_computer))
}
