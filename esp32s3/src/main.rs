#![no_std]
#![no_main]

mod input_source;
mod matrix_display;
mod time;

use config::app::run_tetris;
use config::frontend::{DISPLAY_X, DISPLAY_Y};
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
use tetris_v3::input_source::InputEvent;

use crate::input_source::{ButtonMatrixInputSourceImpl, PinMatrix};
use crate::matrix_display::Hub75MatrixDisplayImpl;
use crate::time::Esp32TimeImpl;

esp_bootloader_esp_idf::esp_app_desc!();
extern crate panic_abort;

pub type FBType = DmaFrameBuffer<{ compute_rows(DISPLAY_Y) }, DISPLAY_X, 7>;
pub static BUF1: StaticCell<FBType> = StaticCell::new();
pub static BUF2: StaticCell<FBType> = StaticCell::new();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(
        esp_hal::Config::default().with_cpu_clock(CpuClock::max()),
    );

    let tx_descriptors = esp_hub75::hub75_dma_descriptors!(FBType);

    let key_events = |key_code: usize| {
        Some(match key_code {
            6 => InputEvent::Move(-1),
            7 => InputEvent::SoftDrop,
            8 => InputEvent::Move(1),
            2 => InputEvent::Rotate(1),
            11 => InputEvent::Rotate(-1),
            12 => InputEvent::HardDrop(false),
            14 => InputEvent::HardDrop(true),
            13 => InputEvent::Hold,
            21 => InputEvent::Play,
            22 => InputEvent::Pause,
            5 => InputEvent::Quit,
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
    let time = Esp32TimeImpl::new();
    let input = ButtonMatrixInputSourceImpl::new(input_pins, key_events);
    let display = Hub75MatrixDisplayImpl::new(hub75, buf2);

    run_tetris(rng, time, input, display);

    software_reset();
}
