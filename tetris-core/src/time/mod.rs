use core::time::Duration;

pub trait Time {
    fn elapsed_time(&mut self) -> Duration;
}
