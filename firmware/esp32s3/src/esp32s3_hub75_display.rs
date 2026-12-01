use embedded_graphics::geometry::Point as EGPoint;
use esp_hal::Blocking;
use esp_hal::peripherals::{DMA_CH0, LCD_CAM};
use esp_hal::time::Rate;
use esp_hub75::framebuffer::bitplane::plain::DmaFrameBuffer;
use esp_hub75::framebuffer::compute_rows;
use esp_hub75::static_cell::ConstStaticCell;
use esp_hub75::{Color as ESPColor, Hub75, Hub75Config, Hub75Pins16};
use tetris::config::{DISPLAY_X, DISPLAY_Y};
use tetris::core::math::Point;
use tetris::matrix_ui::MatrixDisplay;
use tetris::matrix_ui::color::Color;

pub type FrameBuffer =
    DmaFrameBuffer<{ compute_rows(DISPLAY_Y) }, DISPLAY_X, 7>;
pub static BUF1: ConstStaticCell<FrameBuffer> =
    ConstStaticCell::new(FrameBuffer::new());
pub static BUF2: ConstStaticCell<FrameBuffer> =
    ConstStaticCell::new(FrameBuffer::new());

pub struct Hub75DisplayPins {
    pub lcd_cam: LCD_CAM<'static>,
    pub dma_ch0: DMA_CH0<'static>,
    pub hub75: Hub75Pins16<'static>,
}

pub struct Esp32s3Hub75Display {
    buf: Option<&'static mut FrameBuffer>,
    hub75: Hub75<Blocking, FrameBuffer>,
}

impl Esp32s3Hub75Display {
    pub fn new(pins: Hub75DisplayPins) -> Self {
        let tx_descriptors = esp_hub75::hub75_dma_descriptors!(FrameBuffer);

        let hub75 = Hub75::new(
            pins.lcd_cam,
            pins.hub75,
            pins.dma_ch0,
            tx_descriptors,
            Hub75Config::new().with_frequency(Rate::from_mhz(20)),
            BUF1.take(),
        )
        .unwrap();

        let buf = Some(BUF2.take());

        Self { buf, hub75 }
    }

    fn buf(&mut self) -> &mut FrameBuffer {
        self.buf.as_deref_mut().unwrap()
    }
}

impl MatrixDisplay for Esp32s3Hub75Display {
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
