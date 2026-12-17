use super::RgbaColor;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwitcherRoles {
    pub card_receded: RgbaColor,
    pub card_active: RgbaColor,
    pub card_edge_glass: RgbaColor,
    pub card_edge_solid: RgbaColor,
    pub shoulder_badge_fill: RgbaColor,
    pub shoulder_badge_edge: RgbaColor,
    pub page_dot: RgbaColor,
    pub veil: RgbaColor,
    pub focus_ring_glass_alpha: f32,
    pub active_shadow_alpha: f32,
    pub contact_shadow_alpha: f32,
    pub receded_shadow_alpha: f32,
}

pub const DARK: SwitcherRoles = SwitcherRoles {
    card_receded: RgbaColor::hexa(0x1A1B_20F2),
    card_active: RgbaColor::hexa(0x191A_20F2),
    card_edge_glass: RgbaColor::hexa(0xFFFF_FF12),
    card_edge_solid: RgbaColor::hexa(0xFFFF_FF22),
    shoulder_badge_fill: RgbaColor::hexa(0x1616_1ACC),
    shoulder_badge_edge: RgbaColor::hexa(0xFFFF_FF24),
    page_dot: RgbaColor::hexa(0xFFFF_FF44),
    veil: super::SHADE.with_alpha(0.2),
    focus_ring_glass_alpha: 0.76,
    active_shadow_alpha: 0.32,
    contact_shadow_alpha: 0.22,
    receded_shadow_alpha: 0.24,
};

pub const LIGHT: SwitcherRoles = SwitcherRoles {
    card_receded: RgbaColor::hexa(0xF5F6_FAF2),
    card_active: RgbaColor::hexa(0xF7F8_FCF2),
    card_edge_glass: RgbaColor::hexa(0x0000_0010),
    card_edge_solid: RgbaColor::hexa(0x0000_0016),
    shoulder_badge_fill: RgbaColor::hexa(0xFFFF_FFDE),
    shoulder_badge_edge: RgbaColor::hexa(0x0000_0018),
    page_dot: RgbaColor::hexa(0x0000_0038),
    veil: super::PREVIEW_HAZE_LIGHT.with_alpha(0.14),
    focus_ring_glass_alpha: 0.76,
    active_shadow_alpha: 0.18,
    contact_shadow_alpha: 0.11,
    receded_shadow_alpha: 0.11,
};

pub const fn switcher_roles(dark: bool) -> &'static SwitcherRoles {
    if dark { &DARK } else { &LIGHT }
}

impl SwitcherRoles {
    pub const fn card_edge(&self, glass: bool) -> RgbaColor {
        if glass {
            self.card_edge_glass
        } else {
            self.card_edge_solid
        }
    }
}
