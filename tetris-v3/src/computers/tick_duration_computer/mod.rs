use core::time::Duration;

pub trait TickDurationComputer {
    #[must_use]
    fn compute(&self, level: u64) -> Duration;
}
