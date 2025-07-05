mod font_3_5;
mod font_5_7;
mod metrics;

pub use font_3_5::*;
pub use font_5_7::*;
pub use metrics::*;

use crate::features::bitmap::Bitmap;
use crate::range_for;

#[derive(Debug, Clone)]
pub struct Font<const X: usize, const Y: usize, const N: usize> {
    metrics: FontMetrics,
    bitmaps: [(char, Bitmap<X, Y>); N],
}

impl<const X: usize, const Y: usize, const N: usize> Font<X, Y, N> {
    #[must_use]
    pub const fn new(
        metrics: FontMetrics,
        bitmaps: [(char, Bitmap<X, Y>); N],
    ) -> Self {
        Self { metrics, bitmaps }
    }

    #[must_use]
    pub const fn metrics(&self) -> &FontMetrics {
        &self.metrics
    }

    #[must_use]
    pub const fn get(&self, key: char) -> Option<&Bitmap<X, Y>> {
        range_for!(i in 0..self.bitmaps.len() => {
            if key == self.bitmaps[i].0 {
                return Some(&self.bitmaps[i].1);
            }
        });
        None
    }
}
