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

    fn scan_row(&mut self, y: usize) -> Option<InputEvent> {
        let row = &mut self.rows[y];
        row.set_low();

        let columns = self.cols.iter().zip(&mut self.key_states[y]);
        let event = columns.enumerate().find_map(|(x, (col, is_pressed))| {
            let was_pressed = *is_pressed;
            *is_pressed = col.is_low();
            (*is_pressed && !was_pressed)
                .then(|| (self.keymap)(x, y))
                .unwrap_or_default()
        });

        row.set_high();
        event
    }
}

impl<const X: usize, const Y: usize> InputSource
    for ButtonMatrixInputSourceImpl<X, Y>
{
    fn read(&mut self) -> Option<InputEvent> {
        (0..Y).find_map(|y| self.scan_row(y))
    }
}
