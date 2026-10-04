use esp_hal::gpio::{
    AnyPin,
    Input,
    InputConfig,
    Level,
    Output,
    OutputConfig,
    Pull,
};
use tetris_v3::input_source::{InputEvent, InputSource};

pub struct PinMatrix<const X: usize, const Y: usize> {
    pub rows: [AnyPin<'static>; Y],
    pub cols: [AnyPin<'static>; X],
}

pub struct ButtonMatrixInputSourceImpl<const X: usize, const Y: usize> {
    rows: [Output<'static>; Y],
    cols: [Input<'static>; X],
    key_events: fn(usize) -> Option<InputEvent>,
    key_states: [[bool; X]; Y],
}

impl<const X: usize, const Y: usize> ButtonMatrixInputSourceImpl<X, Y> {
    pub fn new(
        pins: PinMatrix<X, Y>,
        key_events: fn(usize) -> Option<InputEvent>,
    ) -> Self {
        let o_config = OutputConfig::default();
        let i_config = InputConfig::with_pull(InputConfig::default(), Pull::Up);
        let level = Level::High;

        let mut rows = pins.rows.map(|pin| Output::new(pin, level, o_config));
        rows.iter_mut().for_each(|row| row.set_high());

        Self {
            rows,
            cols: pins.cols.map(|pin| Input::new(pin, i_config)),
            key_events,
            key_states: [[false; _]; _],
        }
    }
}

impl<const X: usize, const Y: usize> InputSource
    for ButtonMatrixInputSourceImpl<X, Y>
{
    fn read(&mut self) -> Option<InputEvent> {
        for (y, row) in self.rows.iter_mut().enumerate() {
            row.set_low();
            for (x, column) in self.cols.iter().enumerate() {
                let key_state = &mut self.key_states[y][x];
                let previous_state = *key_state;
                *key_state = column.is_low();
                if *key_state && !previous_state {
                    row.set_high();
                    let key_id = y * X + x;
                    return (self.key_events)(key_id);
                }
            }
            row.set_high();
        }
        None
    }
}
