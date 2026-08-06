use crate::ui::Transparent;

#[derive(Clone, Debug, Copy, PartialEq, Eq, Hash)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[must_use]
const fn as_hex(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => 10 + (c - b'a'),
        b'A'..=b'F' => 10 + (c - b'A'),
        _ => 0,
    }
}

#[must_use]
const fn parse_byte(msb: u8, lsb: u8) -> u8 {
    (as_hex(msb) << 4) | as_hex(lsb)
}

impl Color {
    pub const BLACK: Self = Self::new(0, 0, 0);

    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    #[must_use]
    pub const fn from_str(text: &str) -> Self {
        if text.is_empty() {
            return Self::BLACK;
        }

        let bytes = text.as_bytes();
        let offset = if bytes[0] == b'#' { 1 } else { 0 };

        let bytes = &bytes[offset..];
        let len = bytes.len();

        if len != 6 {
            return Self::BLACK;
        }

        let r = parse_byte(bytes[0], bytes[1]);
        let g = parse_byte(bytes[2], bytes[3]);
        let b = parse_byte(bytes[4], bytes[5]);

        Self::new(r, g, b)
    }
}

impl Default for Color {
    fn default() -> Self {
        Self::BLACK
    }
}

const impl Transparent for Option<Color> {
    fn is_transparent(&self) -> bool {
        self.is_none()
    }
}
