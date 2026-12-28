//! TillyOS colours (images/STYLE-GUIDE.md in TillyOS) and a few room colours.

use macroquad::color::Color;

pub const LAVENDER: Color = Color::from_hex(0x8054AD);
pub const MULBERRY: Color = Color::from_hex(0xBC557D);
pub const TEAL: Color = Color::from_hex(0x348B85);
pub const CORAL: Color = Color::from_hex(0xD87858);
pub const INK: Color = Color::from_hex(0x211A29);
pub const PAPER: Color = Color::from_hex(0xF7F3FA);
pub const GOLD: Color = Color::from_hex(0xFFD166);
pub const LEAF: Color = Color::from_hex(0x62A83C);
pub const WOOD: Color = Color::from_hex(0xA8683F);
pub const DARK_WOOD: Color = Color::from_hex(0x7A4630);

/// Wool colours, bright enough to stay clear once the grey wool shades them.
const YARNS: [Color; 7] = [
    Color::from_hex(0xFF6FB5),
    Color::from_hex(0xFF8A5C),
    Color::from_hex(0xFFD04F),
    Color::from_hex(0x7EDB6A),
    Color::from_hex(0x4FD6CC),
    Color::from_hex(0x6FB4FF),
    Color::from_hex(0xC78BFF),
];

/// The colour of a ball of wool. Any number will do.
pub fn yarn(look: usize) -> Color {
    YARNS[look % YARNS.len()]
}
