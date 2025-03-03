use std::time::Duration;

pub fn create_default_duration_computer() -> impl Fn(usize) -> Duration {
    |level| {
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::cast_precision_loss,
            clippy::cast_possible_truncation,
            clippy::cast_possible_wrap
        )]
        Duration::from_millis(
            ((level as f64 - 1.0)
                .mul_add(-0.007, 0.8)
                .powi(level as i32 - 1)
                * 1000.0) as u64,
        )
    }
}
