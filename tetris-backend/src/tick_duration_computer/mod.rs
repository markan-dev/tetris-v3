use core::time::Duration;

use tetris_core::game::TickDurationComputer;

pub struct TickDurationComputerImpl;

impl TickDurationComputer for TickDurationComputerImpl {
    fn compute(&self, level: u64) -> Duration {
        Duration::from_millis(
            ((level as f64 - 1.0)
                .mul_add(-0.007, 0.8)
                .powi(level as i32 - 1)
                * 1000.0) as u64,
        )
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn test_compute() {
        todo!()
    }
}
