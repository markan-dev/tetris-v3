mod event_emitter;
mod input_config;
mod matrix_display;
mod time;

use config::app::run_tetris;
use config::backend::POOL_DURATION;
use config::frontend::DISPLAY_S;

use crate::event_emitter::TerminalEventEmitterImpl;
use crate::input_config::key_events;
use crate::matrix_display::TerminalMatrixDisplayImpl;
use crate::time::SystemTimeImpl;

fn main() {
    let time = SystemTimeImpl::new();
    let emitter = TerminalEventEmitterImpl::new(key_events, POOL_DURATION);
    let rng = rand::rng();
    let display = TerminalMatrixDisplayImpl::new(DISPLAY_S);

    run_tetris(rng, time, emitter, display);
}
