pub const NONE: f32 = 0.;
pub const BADGE: f32 = 4.;
pub const CONTROL: f32 = 8.;
pub const CARD: f32 = 12.;
pub const PANEL: f32 = 16.;
pub const SHEET: f32 = PANEL;

pub const fn capsule(height: f32) -> f32 {
    height / 2.
}

pub const TOOLBAR: f32 = CONTROL;

fn themed(name: &str, base: f32) -> f32 {
    crate::theme_look::themed_radius(name).unwrap_or(base)
}

pub fn badge() -> f32 {
    themed("control", BADGE)
}

pub fn control() -> f32 {
    themed("tile", CONTROL)
}

pub fn field() -> f32 {
    control()
}

pub fn card() -> f32 {
    themed("panel", CARD)
}

pub fn sheet() -> f32 {
    themed("sheet", SHEET)
}

pub fn toolbar() -> f32 {
    themed("toolbar", TOOLBAR)
}

pub fn chrome() -> f32 {
    themed("row", crate::layout::sidebar::ROW_RADIUS)
}

pub fn pinned() -> f32 {
    themed("pinned", crate::layout::sidebar::PINNED_TILE_RADIUS)
}
