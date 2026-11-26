use esp_hal::gpio::{
    AnyPin,
    Input,
    InputConfig,
    Level,
    Output,
    OutputConfig,
    Pull,
};
use tetris_v3::core::{InputEvent, InputSource};

pub struct PinMatrix<const X: usize, const Y: usize> {
    pub rows: [AnyPin<'static>; Y],
    pub cols: [AnyPin<'static>; X],
}

type KeyMap = fn(usize, usize) -> Option<InputEvent>;

pub struct ButtonMatrixInputSourceImpl<const X: usize, const Y: usize> {
    rows: [Output<'static>; Y],
    cols: [Input<'static>; X],
    keymap: KeyMap,
    key_states: [[bool; X]; Y],
}

impl<const X: usize, const Y: usize> ButtonMatrixInputSourceImpl<X, Y> {
    pub fn new(pins: PinMatrix<X, Y>, keymap: KeyMap) -> Self {
        let output = OutputConfig::default();
        let input = InputConfig::default().with_pull(Pull::Up);

        Self {
            rows: pins.rows.map(|pin| Output::new(pin, Level::High, output)),
            cols: pins.cols.map(|pin| Input::new(pin, input)),
            keymap,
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
                let is_pressed = &mut self.key_states[y][x];
                let was_pressed = *is_pressed;
                *is_pressed = column.is_low();
                if *is_pressed && !was_pressed {
                    row.set_high();
                    return (self.keymap)(x, y);
                }
            }
            row.set_high();
        }
        None
    }
}
