use core::time::Duration;

#[must_use]
pub const fn tick_duration_computer_mock(level: u64) -> Duration {
    Duration::from_millis(level)
}
