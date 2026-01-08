use core::time::Duration;

use tetris_core::game::computers::TickDurationComputer;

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
    use test_case::test_case;

    use super::*;

    #[test_case(1, Duration::from_millis(1000); "level_1")]
    #[test_case(2, Duration::from_millis(793); "level_2")]
    #[test_case(3, Duration::from_millis(617); "level_3")]
    #[test_case(4, Duration::from_millis(472); "level_4")]
    #[test_case(5, Duration::from_millis(355); "level_5")]
    #[test_case(6, Duration::from_millis(262); "level_6")]
    #[test_case(7, Duration::from_millis(189); "level_7")]
    #[test_case(8, Duration::from_millis(134); "level_8")]
    #[test_case(9, Duration::from_millis(93); "level_9")]
    #[test_case(10, Duration::from_millis(64); "level_10")]
    #[test_case(11, Duration::from_millis(42); "level_11")]
    #[test_case(12, Duration::from_millis(28); "level_12")]
    #[test_case(13, Duration::from_millis(18); "level_13")]
    #[test_case(14, Duration::from_millis(11); "level_14")]
    #[test_case(15, Duration::from_millis(7); "level_15")]
    #[test_case(16, Duration::from_millis(4); "level_16")]
    #[test_case(17, Duration::from_millis(2); "level_17")]
    #[test_case(18, Duration::from_millis(1); "level_18")]
    fn test_compute(level: u64, expected_duration: Duration) {
        assert_eq!(TickDurationComputerImpl.compute(level), expected_duration);
    }
}
