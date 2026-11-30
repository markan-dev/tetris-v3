use core::time::Duration;

pub trait Timer {
    #[must_use]
    fn elapsed_time(&mut self) -> Duration;
}
