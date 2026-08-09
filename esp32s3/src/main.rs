#![no_std]
#![no_main]

mod event_emitter;
mod hardware_config;
mod matrix_display;
mod time;

use config::app::run_tetris;
use config::backend::POOL_DURATION;
use esp_hal::clock::CpuClock;
use esp_hal::gpio::Pin;
use esp_hal::main;
use esp_hal::rng::Rng;
use esp_hal::time::Rate;
use esp_hub75::{Hub75, Hub75Pins16};

use crate::event_emitter::GpioMatrixEventEmitterImpl;
use crate::hardware_config::{BUF1, BUF2, FBType};
use crate::matrix_display::Hub75MatrixDisplayImpl;
use crate::time::Esp32TimeImpl;

esp_bootloader_esp_idf::esp_app_desc!();

#[cfg(debug_assertions)]
extern crate panic_semihosting;

#[cfg(not(debug_assertions))]
extern crate panic_halt;

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(
        esp_hal::Config::default().with_cpu_clock(CpuClock::max()),
    );

    let tx_descriptors = esp_hub75::hub75_dma_descriptors!(FBType);

    let pins = Hub75Pins16 {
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

    let hub75 = Hub75::new(
        peripherals.LCD_CAM,
        pins,
        peripherals.DMA_CH0,
        tx_descriptors,
        Rate::from_mhz(20),
        buf1,
    )
    .unwrap();

    let time = Esp32TimeImpl::new();
    let emitter = GpioMatrixEventEmitterImpl::new(POOL_DURATION);
    let rng = Rng::new();
    let display = Hub75MatrixDisplayImpl::new(buf2, hub75);

    run_tetris(rng, time, emitter, display);

    loop {}
}
