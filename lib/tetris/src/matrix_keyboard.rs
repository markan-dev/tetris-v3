use embedded_hal::digital::{InputPin, OutputPin};
use tetris_core::{InputEvent, Keyboard};

pub type KeyMap = fn((usize, usize)) -> Option<InputEvent>;

pub struct MatrixKeyboard<R, C, const X: usize, const Y: usize> {
    row_pins: [R; Y],
    col_pins: [C; X],
    keymap: KeyMap,
    key_states: [[bool; X]; Y],
}

impl<R, C, const X: usize, const Y: usize> MatrixKeyboard<R, C, X, Y>
where
    R: OutputPin,
    C: InputPin,
{
    pub const fn new(
        row_pins: [R; Y],
        col_pins: [C; X],
        keymap: KeyMap,
    ) -> Self {
        Self {
            row_pins,
            col_pins,
            keymap,
            key_states: [[false; _]; _],
        }
    }

    fn scan_row(&mut self, y: usize) -> Option<InputEvent> {
        let row = &mut self.row_pins[y];
        let _ = row.set_low();

        let columns = self.col_pins.iter_mut().zip(&mut self.key_states[y]);
        let event = columns.enumerate().find_map(|(x, (col, is_pressed))| {
            let was_pressed = *is_pressed;
            *is_pressed = col.is_low().unwrap_or_default();
            if *is_pressed && !was_pressed {
                (self.keymap)((x, y))
            } else {
                None
            }
        });

        let _ = row.set_high();
        event
    }
}

impl<R, C, const X: usize, const Y: usize> Keyboard
    for MatrixKeyboard<R, C, X, Y>
where
    R: OutputPin,
    C: InputPin,
{
    fn poll_event(&mut self) -> Option<InputEvent> {
        (0..Y).find_map(|y| self.scan_row(y))
    }
}
