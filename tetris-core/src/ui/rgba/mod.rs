use crate::ui::Transparent;

#[derive(Clone, Debug, Copy, PartialEq, Eq, Hash)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

#[must_use]
pub const fn as_hex(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => 10 + (c - b'a'),
        b'A'..=b'F' => 10 + (c - b'A'),
        _ => 0,
    }
}

#[must_use]
pub const fn parse_byte(msb: u8, lsb: u8) -> u8 {
    (as_hex(msb) << 4) | as_hex(lsb)
}

impl Rgba {
    pub const BLACK: Self = Self::from_rgb(0x2C, 0x30, 0x37);
    pub const BLUE: Self = Self::from_rgb(0x61, 0xAD, 0xEE);
    pub const CYAN: Self = Self::from_rgb(0x57, 0xB5, 0xC0);
    pub const GREEN: Self = Self::from_rgb(0x97, 0xC2, 0x78);
    pub const MAGENTA: Self = Self::from_rgb(0xC5, 0x77, 0xDC);
    pub const ORANGE: Self = Self::from_rgb(0xD0, 0x99, 0x66);
    pub const RED: Self = Self::from_rgb(0xDF, 0x6C, 0x74);
    pub const TRANSPARENT: Self = Self::new(0x00, 0x00, 0x00, 0x00);
    pub const WHITE: Self = Self::from_rgb(0xFF, 0xFF, 0xFF);
    pub const YELLOW: Self = Self::from_rgb(0xE4, 0xBF, 0x7A);

    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    #[must_use]
    pub const fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Self::new(r, g, b, 0xFF)
    }

    #[must_use]
    pub const fn from_str(text: &str) -> Self {
        if text.is_empty() {
            return Self::TRANSPARENT;
        }

        let bytes = text.as_bytes();
        let offset = if bytes[0] == b'#' { 1 } else { 0 };

        let bytes = &bytes[offset..];
        let len = bytes.len();

        if len != 6 && len != 8 {
            return Self::TRANSPARENT;
        }

        let r = parse_byte(bytes[0], bytes[1]);
        let g = parse_byte(bytes[2], bytes[3]);
        let b = parse_byte(bytes[4], bytes[5]);

        let a = if len == 8 {
            parse_byte(bytes[6], bytes[7])
        } else {
            0xFF
        };

        Self::new(r, g, b, a)
    }
}

impl Default for Rgba {
    fn default() -> Self {
        Self::TRANSPARENT
    }
}

const impl Transparent for Rgba {
    fn is_transparent(&self) -> bool {
        self.a == 0
    }
}
