use embedded_graphics::geometry::Point as EGPoint;
use esp_hal::Blocking;
use esp_hub75::framebuffer::bitplane::plain::DmaFrameBuffer;
use esp_hub75::{Color as ESPColor, Hub75};
use tetris_v3::core::math::Point;
use tetris_v3::matrix_ui::color::Color;
use tetris_v3::matrix_ui::MatrixDisplay;

pub struct Hub75MatrixDisplayImpl<
    const NROWS: usize,
    const COLS: usize,
    const PLANES: usize,
> {
    buf: Option<&'static mut DmaFrameBuffer<NROWS, COLS, PLANES>>,
    hub75: Hub75<Blocking, DmaFrameBuffer<NROWS, COLS, PLANES>>,
}

impl<const NROWS: usize, const COLS: usize, const PLANES: usize>
    Hub75MatrixDisplayImpl<NROWS, COLS, PLANES>
{
    pub const fn new(
        hub75: Hub75<Blocking, DmaFrameBuffer<NROWS, COLS, PLANES>>,
        buf: &'static mut DmaFrameBuffer<NROWS, COLS, PLANES>,
    ) -> Self {
        Self {
            buf: Some(buf),
            hub75,
        }
    }

    fn buf(&mut self) -> &mut DmaFrameBuffer<NROWS, COLS, PLANES> {
        self.buf.as_deref_mut().unwrap()
    }
}

impl<const NROWS: usize, const COLS: usize, const PLANES: usize> MatrixDisplay
    for Hub75MatrixDisplayImpl<NROWS, COLS, PLANES>
{
    fn draw(&mut self, position: Point, color: Color) {
        let point = EGPoint::new(position.x, position.y);
        let color = ESPColor::new(color.r, color.g, color.b);
        self.buf().set_pixel(point, color);
    }

    fn flush(&mut self) {
        let prev = self.buf.take().unwrap();
        let new = self.hub75.swap(prev).unwrap().wait().unwrap();
        self.buf = Some(new);
        self.buf().erase();
    }
}
