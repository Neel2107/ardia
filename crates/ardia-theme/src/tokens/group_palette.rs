use super::RgbaColor;

pub const GREY: RgbaColor = RgbaColor::hex(0x8E8E93);
pub const BLUE: RgbaColor = RgbaColor::hex(0x4C8DF6);
pub const RED: RgbaColor = RgbaColor::hex(0xE5534B);
pub const YELLOW: RgbaColor = RgbaColor::hex(0xE3B341);
pub const GREEN: RgbaColor = RgbaColor::hex(0x3FB06C);
pub const PINK: RgbaColor = RgbaColor::hex(0xDB61A2);
pub const PURPLE: RgbaColor = RgbaColor::hex(0x9B6CF0);
pub const CYAN: RgbaColor = RgbaColor::hex(0x35B8C6);
pub const ORANGE: RgbaColor = RgbaColor::hex(0xEE8434);

pub const ALL: [(&str, RgbaColor); 9] = [
    ("grey", GREY),
    ("blue", BLUE),
    ("red", RED),
    ("yellow", YELLOW),
    ("green", GREEN),
    ("pink", PINK),
    ("purple", PURPLE),
    ("cyan", CYAN),
    ("orange", ORANGE),
];

pub fn for_key(key: &str) -> Option<RgbaColor> {
    ALL.iter()
        .find_map(|(name, color)| (*name == key).then_some(*color))
}
