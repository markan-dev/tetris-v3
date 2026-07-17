use core::time::Duration;

use tetris_core::math::Point;
use tetris_core::time::Timer;
use tetris_core::ui::Rgba;
use tetris_core::ui::bitmap::Bitmap;
use tetris_core::ui::bitmap::layout::Layout;
use tetris_core::ui::font::Font;

use crate::game::GameState;
use crate::matrix_ui::widgets::stateful::StatefulWidget;

pub struct ValueConfig<
    'a,
    F,
    const CHAR_BMP_X: usize,
    const CHAR_BMP_Y: usize,
    const MAX_DIGITS_C: usize,
    const WRAP_AT: usize,
> where
    F: const Font<CHAR_BMP_X, CHAR_BMP_Y>,
{
    pub position: Point,
    pub duration: Duration,
    pub font: &'a F,
    pub color: Rgba,
}

pub struct ValueWidget<
    'a,
    F,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const MAX_DIGITS_C: usize,
    const CHAR_BMP_X: usize,
    const CHAR_BMP_Y: usize,
    const WRAP_AT: usize,
> where
    F: const Font<CHAR_BMP_X, CHAR_BMP_Y>,
{
    get_value: fn(
        &GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>,
    ) -> u64,
    value_digits: [u8; MAX_DIGITS_C],
    timer: Timer,
    first_render: bool,
    cfg: &'a ValueConfig<'a, F, CHAR_BMP_X, CHAR_BMP_Y, MAX_DIGITS_C, WRAP_AT>,
}

impl<
    'a,
    F,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const MAX_DIGITS_C: usize,
    const CHAR_BMP_X: usize,
    const CHAR_BMP_Y: usize,
    const WRAP_AT: usize,
>
    ValueWidget<
        'a,
        F,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
        MAX_DIGITS_C,
        CHAR_BMP_X,
        CHAR_BMP_Y,
        WRAP_AT,
    >
where
    F: const Font<CHAR_BMP_X, CHAR_BMP_Y>,
{
    #[must_use]
    pub fn new(
        get_value: fn(
            &GameState<
                BOARD_X,
                BOARD_Y,
                BLOCK_CUBE_C,
                BLOCK_QUEUE_L,
                MAX_POINTS_C,
            >,
        ) -> u64,
        cfg: &'a ValueConfig<
            'a,
            F,
            CHAR_BMP_X,
            CHAR_BMP_Y,
            MAX_DIGITS_C,
            WRAP_AT,
        >,
    ) -> Self {
        Self {
            get_value,
            value_digits: [0; _],
            first_render: true,
            timer: Timer::new(cfg.duration),
            cfg,
        }
    }

    fn render_value(&self, display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>) {
        for y in 0..MAX_DIGITS_C.div_ceil(WRAP_AT) {
            for x in 0..WRAP_AT {
                let i = y * WRAP_AT + x;
                let digit =
                    self.value_digits.get(i).copied().unwrap_or_default();
                let chr = (b'0' + digit) as char;
                if let Some(glyph) = self.cfg.font.get(chr) {
                    let offset = Point::new(
                        (x.saturating_sub(1) * (CHAR_BMP_X + 1)) as i32,
                        (y.saturating_sub(1) * (CHAR_BMP_Y + 1)) as i32,
                    );
                    let position = self.cfg.position + offset;
                    let layout = Layout::fixed(position);
                    display.draw_glyph(layout, &glyph, self.cfg.color);
                }
            }
        }
    }
}

fn digits<const N: usize>(mut number: u64) -> [u8; N] {
    if number >= 10_u64.pow(N as u32) {
        return [9; _];
    }
    let mut digits = [0; _];
    for i in 0..N {
        digits[N - 1 - i] = (number % 10) as u8;
        number /= 10;
        if number == 0 {
            break;
        }
    }
    digits
}

impl<
    F,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const MAX_DIGITS_C: usize,
    const CHAR_BMP_X: usize,
    const CHAR_BMP_Y: usize,
    const WRAP_AT: usize,
> StatefulWidget<DISPLAY_X, DISPLAY_Y>
    for ValueWidget<
        '_,
        F,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
        MAX_DIGITS_C,
        CHAR_BMP_X,
        CHAR_BMP_Y,
        WRAP_AT,
    >
where
    F: const Font<CHAR_BMP_X, CHAR_BMP_Y>,
{
    type GameState =
        GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>;

    fn render(
        &mut self,
        display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>,
        state: &Self::GameState,
        delta: Duration,
    ) -> bool {
        if self.first_render {
            let value = (self.get_value)(state);
            self.value_digits = digits::<MAX_DIGITS_C>(value);
            self.first_render = false;
        }
        if self.timer.tick_count(delta) > 0 {
            let value = (self.get_value)(state);
            let value_digits = digits::<MAX_DIGITS_C>(value);
            for (screen_digit, state_digit) in
                self.value_digits.iter_mut().zip(value_digits)
            {
                if *screen_digit != state_digit {
                    *screen_digit = (*screen_digit + 1) % 10;
                    break;
                }
            }
        }
        self.render_value(display);
        false
    }
}
