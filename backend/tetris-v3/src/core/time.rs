use core::time::Duration;

pub trait Time {
    #[must_use]
    fn elapsed_time(&mut self) -> Duration;
}
