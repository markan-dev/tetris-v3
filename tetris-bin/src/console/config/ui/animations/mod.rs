use std::time::Duration;

use tetris_64x64_matrix_ui::state::animation::config::{
    AnimationDurations,
    AnimationFrames,
    AnimationsConfig,
};
use tetris_backend::core::features::bitmap::Bitmap;
use tetris_backend::core::ui::ColorId;

pub const ANIMATIONS_CONFIG: AnimationsConfig = AnimationsConfig {
    duration: AnimationDurations {
        lines: Duration::from_millis(10),
        lines_bar: Duration::from_millis(50),
        score: Duration::from_millis(50),
    },
    frames: AnimationFrames {
        lines: Bitmap::filled_with(ColorId::BLACK),
        lines_bar: Bitmap::filled_with(ColorId(4)),
    },
};
