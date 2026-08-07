use config::frontend::{DISPLAY_X, DISPLAY_Y};
use esp_hub75::framebuffer::bitplane::plain::DmaFrameBuffer;
use esp_hub75::framebuffer::compute_rows;
use esp_hub75::static_cell::StaticCell;

pub type FBType = DmaFrameBuffer<{ compute_rows(DISPLAY_Y) }, DISPLAY_X, 7>;
pub static BUF1: StaticCell<FBType> = StaticCell::new();
pub static BUF2: StaticCell<FBType> = StaticCell::new();
