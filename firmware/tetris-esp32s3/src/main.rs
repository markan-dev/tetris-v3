#![no_std]
#![no_main]

mod esp32s3_hub75_display;
mod esp32s3_matrix_keyboard;
mod esp32s3_time;

use esp_hal::clock::CpuClock;
use esp_hal::gpio::Pin;
use esp_hal::main;
use esp_hal::rng::Rng;
use esp_hal::system::software_reset;
use esp_hub75::Hub75Pins16;
use tetris::DeltaTimer;
use tetris::config::run_tetris;
use tetris::core::InputEvent;

use crate::esp32s3_hub75_display::{Esp32s3Hub75Display, Hub75DisplayPins};
use crate::esp32s3_matrix_keyboard::init_keyboard;
use crate::esp32s3_time::Esp32s3Time;

esp_bootloader_esp_idf::esp_app_desc!();
extern crate panic_halt;

const fn keymap(key_pos: (usize, usize)) -> Option<InputEvent> {
    match key_pos {
        (1, 1) => Some(InputEvent::Move(-1)),
        (2, 1) => Some(InputEvent::SoftDrop),
        (3, 1) => Some(InputEvent::Move(1)),
        (2, 0) => Some(InputEvent::Rotate(1)),
        (1, 2) => Some(InputEvent::Rotate(-1)),
        (4, 2) => Some(InputEvent::HardDrop),
        (3, 2) => Some(InputEvent::Hold),
        (1, 4) => Some(InputEvent::Play),
        (2, 4) => Some(InputEvent::Pause),
        (0, 1) => Some(InputEvent::Quit),
        _ => None,
    }
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(
        esp_hal::Config::default().with_cpu_clock(CpuClock::max()),
    );

    let row_pins = [
        peripherals.GPIO19.degrade(),
        peripherals.GPIO20.degrade(),
        peripherals.GPIO4.degrade(),
        peripherals.GPIO5.degrade(),
        peripherals.GPIO6.degrade(),
        peripherals.GPIO7.degrade(),
    ];

    let col_pins = [
        peripherals.GPIO8.degrade(),
        peripherals.GPIO15.degrade(),
        peripherals.GPIO16.degrade(),
        peripherals.GPIO17.degrade(),
        peripherals.GPIO18.degrade(),
    ];

    let display_pins = Hub75DisplayPins {
        dma_ch0: peripherals.DMA_CH0,
        lcd_cam: peripherals.LCD_CAM,
        hub75: Hub75Pins16 {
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
        },
    };

    let rng = Rng::new();
    let timer = DeltaTimer::new(Esp32s3Time);
    let keyboard = init_keyboard(row_pins, col_pins, keymap);
    let display = Esp32s3Hub75Display::new(display_pins);

    run_tetris(rng, timer, keyboard, display);

    software_reset();
}
