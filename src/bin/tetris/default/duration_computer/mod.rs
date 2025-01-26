use std::time::Duration;

pub fn create_default_duration_computer() -> impl Fn(usize) -> Duration {
    |level| {
        #[allow(clippy::cast_possible_truncation)]
        #[allow(clippy::cast_precision_loss)]
        #[allow(clippy::cast_sign_loss)]
        #[allow(clippy::cast_possible_wrap)]
        Duration::from_millis(
            (((level - 1) as f64)
                .mul_add(-0.007, 0.8)
                .powi(level as i32 - 1)
                * 1000f64) as u64,
        )
    }
}
