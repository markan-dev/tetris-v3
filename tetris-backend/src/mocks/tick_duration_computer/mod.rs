use core::time::Duration;

use tetris_core::computers::TickDurationComputer;

pub struct TickDurationComputerMock;

impl TickDurationComputer for TickDurationComputerMock {
    fn compute(&self, level: u64) -> Duration {
        Duration::from_millis(level)
    }
}
