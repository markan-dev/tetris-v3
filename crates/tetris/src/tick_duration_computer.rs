use core::time::Duration;

use crate::core::TickDurationComputer;

pub struct DefaultTickDurationComputer;

impl TickDurationComputer for DefaultTickDurationComputer {
    fn compute(&self, level: u64) -> Duration {
        let base = 800 - (level as i32 - 1) * 7;
        let mut result = 1000_i64;

        for _ in 1..level {
            result = result * i64::from(base) / 1000;
        }

        Duration::from_millis(result as u64)
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::*;

    #[test_case(1, Duration::from_secs(1); "level_1")]
    #[test_case(2, Duration::from_millis(793); "level_2")]
    #[test_case(3, Duration::from_millis(617); "level_3")]
    #[test_case(4, Duration::from_millis(472); "level_4")]
    #[test_case(5, Duration::from_millis(354); "level_5")]
    #[test_case(6, Duration::from_millis(260); "level_6")]
    #[test_case(7, Duration::from_millis(188); "level_7")]
    #[test_case(8, Duration::from_millis(133); "level_8")]
    #[test_case(9, Duration::from_millis(92); "level_9")]
    #[test_case(10, Duration::from_millis(63); "level_10")]
    #[test_case(11, Duration::from_millis(41); "level_11")]
    #[test_case(12, Duration::from_millis(26); "level_12")]
    #[test_case(13, Duration::from_millis(17); "level_13")]
    #[test_case(14, Duration::from_millis(9); "level_14")]
    #[test_case(15, Duration::from_millis(6); "level_15")]
    #[test_case(16, Duration::from_millis(2); "level_16")]
    #[test_case(17, Duration::from_millis(1); "level_17")]
    #[test_case(18, Duration::from_millis(0); "level_18")]
    #[test_case(18, Duration::from_millis(0); "level_19")]
    #[test_case(18, Duration::from_millis(0); "level_20")]
    fn test_compute(level: u64, expected_duration: Duration) {
        assert_eq!(
            DefaultTickDurationComputer.compute(level),
            expected_duration
        );
    }
}
