use core::time::Duration;

pub trait Time {
    fn now(&self) -> Duration;
}
