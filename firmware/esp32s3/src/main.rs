#![no_std]
#![no_main]

mod button_matrix_keyboard;
mod esp32s3_time;
mod hub75_matrix_display;

use esp_hal::clock::CpuClock;
use esp_hal::gpio::Pin;
use esp_hal::main;
use esp_hal::rng::Rng;
use esp_hal::system::software_reset;
use esp_hal::time::Rate;
use esp_hub75::framebuffer::bitplane::plain::DmaFrameBuffer;
use esp_hub75::framebuffer::compute_rows;
use esp_hub75::static_cell::StaticCell;
use esp_hub75::{Hub75, Hub75Config, Hub75Pins16};
use tetris::config::{DISPLAY_X, DISPLAY_Y, run_tetris};
use tetris::core::InputEvent;

use crate::button_matrix_keyboard::{ButtonMatrixKeyboard, PinMatrix};
use crate::esp32s3_time::Esp32s3Time;
use crate::hub75_matrix_display::Hub75MatrixDisplay;

esp_bootloader_esp_idf::esp_app_desc!();
extern crate panic_halt;

pub type FBType = DmaFrameBuffer<{ compute_rows(DISPLAY_Y) }, DISPLAY_X, 7>;
pub static BUF1: StaticCell<FBType> = StaticCell::new();
pub static BUF2: StaticCell<FBType> = StaticCell::new();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(
        esp_hal::Config::default().with_cpu_clock(CpuClock::max()),
    );

    let tx_descriptors = esp_hub75::hub75_dma_descriptors!(FBType);

    let keymap = |x: usize, y: usize| {
        Some(match (x, y) {
            (1, 1) => InputEvent::Move(-1),
            (2, 1) => InputEvent::SoftDrop,
            (3, 1) => InputEvent::Move(1),
            (2, 0) => InputEvent::Rotate(1),
            (1, 2) => InputEvent::Rotate(-1),
            (4, 2) => InputEvent::HardDrop,
            (3, 2) => InputEvent::Hold,
            (1, 4) => InputEvent::Play,
            (2, 4) => InputEvent::Pause,
            (0, 1) => InputEvent::Quit,
            _ => return None,
        })
    };

    let input_pins = PinMatrix {
        rows: [
            peripherals.GPIO19.degrade(),
            peripherals.GPIO20.degrade(),
            peripherals.GPIO4.degrade(),
            peripherals.GPIO5.degrade(),
            peripherals.GPIO6.degrade(),
            peripherals.GPIO7.degrade(),
        ],
        cols: [
            peripherals.GPIO8.degrade(),
            peripherals.GPIO15.degrade(),
            peripherals.GPIO16.degrade(),
            peripherals.GPIO17.degrade(),
            peripherals.GPIO18.degrade(),
        ],
    };

    let display_pins = Hub75Pins16 {
        red1: peripherals.GPIO38.degrade(),
        grn1: peripherals.GPIO42.degrade(),
        blu1: peripherals.GPIO48.degrade(),
        red2: peripherals.GPIO47.degrade(),
        grn2: peripherals.GPIO2.degrade(),
        blu2: peripherals.GPIO21.degrade(),
        addr0: peripherals.GPIO14.degrade(),
        addr1: peripherals.GPIO46.degrade(),
        addr2: peripherals.GPIO13.degrade(),
        addr3: peripherals.GPIO9.degrade(),
        addr4: peripherals.GPIO3.degrade(),
        blank: peripherals.GPIO11.degrade(),
        clock: peripherals.GPIO12.degrade(),
        latch: peripherals.GPIO10.degrade(),
    };

    let buf1 = BUF1.init(FBType::new());
    let buf2 = BUF2.init(FBType::new());

    let hub75_config = Hub75Config::new().with_frequency(Rate::from_mhz(20));

    let hub75 = Hub75::new(
        peripherals.LCD_CAM,
        display_pins,
        peripherals.DMA_CH0,
        tx_descriptors,
        hub75_config,
        buf1,
    )
    .unwrap();

    let rng = Rng::new();
    let time = Esp32s3Time::new();
    let input = ButtonMatrixKeyboard::new(input_pins, keymap);
    let display = Hub75MatrixDisplay::new(hub75, buf2);

    run_tetris(rng, time, input, display);

    software_reset();
}
