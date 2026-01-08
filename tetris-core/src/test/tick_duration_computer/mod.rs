use core::time::Duration;

use crate::game::computers::TickDurationComputer;

pub struct TickDurationComputerMock;

impl TickDurationComputer for TickDurationComputerMock {
    fn compute(&self, level: u64) -> Duration {
        Duration::from_millis(level)
    }
}
