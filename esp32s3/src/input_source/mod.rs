use core::time::Duration;

use esp_hal::delay::Delay;
use esp_hal::gpio::{AnyPin, Input, InputConfig, Level, Output, OutputConfig};
use tetris_v3::input_source::{InputEvent, InputSource};

pub struct PinMatrix<const X: usize, const Y: usize> {
    pub rows: [AnyPin<'static>; Y],
    pub cols: [AnyPin<'static>; X],
}

pub struct ButtonMatrixInputSourceImpl<const X: usize, const Y: usize> {
    rows: [Output<'static>; Y],
    cols: [Input<'static>; X],
    pool_duration: u32,
    key_events: fn(usize) -> Option<InputEvent>,
    key_states: [[bool; X]; Y],
    delay: Delay,
}

impl<const X: usize, const Y: usize> ButtonMatrixInputSourceImpl<X, Y> {
    pub fn new(
        pins: PinMatrix<X, Y>,
        key_events: fn(usize) -> Option<InputEvent>,
        pool_duration: Duration,
    ) -> Self {
        let o_config = OutputConfig::default();
        let i_config = InputConfig::default();
        Self {
            rows: pins.rows.map(|pin| Output::new(pin, Level::Low, o_config)),
            cols: pins.cols.map(|pin| Input::new(pin, i_config)),
            pool_duration: pool_duration.as_millis() as u32,
            key_events,
            key_states: [[false; _]; _],
            delay: Delay::new(),
        }
    }
}

impl<const X: usize, const Y: usize> InputSource
    for ButtonMatrixInputSourceImpl<X, Y>
{
    fn read(&mut self) -> Option<InputEvent> {
        self.delay.delay_millis(self.pool_duration);
        for (y, row) in self.rows.iter_mut().enumerate() {
            row.set_high();
            for (x, column) in self.cols.iter().enumerate() {
                let key_state = &mut self.key_states[y][x];
                let previous_state = *key_state;
                *key_state = column.is_high();
                if *key_state && !previous_state {
                    row.set_low();
                    let key_id = y * X + x;
                    return (self.key_events)(key_id);
                }
            }
            row.set_low();
        }
        None
    }
}
