use super::super::copy::PINNABLE_SITES;
use super::*;
use crate::primitives::site_icons::site_icon;
use crate::sidebar::{pinned_grid::pin_grid, strip_layout as strip};
use ardia_theme::layout::sidebar;

#[derive(Clone, Copy, Debug)]
pub(in crate::onboarding) struct Pins {
    selected: [bool; PINNABLE_SITES.len()],
    balanced: bool,
}

impl Pins {
    pub(in crate::onboarding) fn new(ids: &[String], balanced: bool) -> Self {
        Self {
            selected: PINNABLE_SITES.map(|site| ids.iter().any(|id| id == site.id)),
            balanced,
        }
    }

    pub(in crate::onboarding) fn is_empty(self) -> bool {
        !self.selected.contains(&true)
    }

    fn urls(self) -> impl Iterator<Item = &'static str> {
        PINNABLE_SITES
            .into_iter()
            .zip(self.selected)
            .filter_map(|(site, picked)| picked.then_some(site.url))
    }

    pub(super) fn slots(self, k: Kit, motion: &Values, active: Tab) -> Slots {
        Slots {
            rows: (motion.lay < 1.0).then(|| self.sidebar(k, active)),
            chips: (motion.lay > 0.0).then(|| self.top(k, motion.site, active)),
            ..Slots::default()
        }
    }

    fn sidebar(self, k: Kit, active: Tab) -> AnyElement {
        let count = self.urls().count();
        let cells = if count == 0 { 3 } else { count };
        let (columns, width) = pin_grid(cells, ROW_W, self.balanced);
        let height = sidebar::pinned_tile_height();
        let gap = sidebar::PINNED_TILE_GAP;
        let divider = ROW_TOP + cells.div_ceil(columns) as f32 * (height + gap) + 5.0;
        let top = divider + 11.0;
        let available = Geo {
            h: k.g.h - (top - ROW_TOP),
            ..k.g
        };
        let mut urls = self.urls();
        fill()
            .children((0..cells).map(|i| {
                let x = ROW_X + (i % columns) as f32 * (width + gap);
                let y = ROW_TOP + (i / columns) as f32 * (height + gap);
                let tile = dock(k, x, y, width, height);
                match urls.next() {
                    Some(url) => tile.child(logo(k, url, 20.0)),
                    None => tile
                        .border_dashed()
                        .border(px(1.))
                        .bg(gpui::transparent_black()),
                }
            }))
            .child(at(k.g, ROW_X, divider, ROW_W, 1.0).bg(c(k.look.t.pinned_resting_stroke)))
            .child(rows(k, active, rest_row_count(available), Some(0), top))
            .into_any_element()
    }

    fn top(self, k: Kit, site: f32, active: Tab) -> AnyElement {
        let count = self.urls().count();
        let width = strip::dock_width(count.max(1));
        let offset = width + strip::DOCK_GAP;
        let mut tabs = k;
        tabs.g.w -= offset;
        fill()
            .child(
                dock(k, CHIP_X, strip::ITEM_TOP, width, strip::ITEM_HEIGHT)
                    .when(count == 0, |el| {
                        el.border_dashed()
                            .border(px(1.))
                            .bg(gpui::transparent_black())
                    })
                    .gap(px(strip::PINNED_SPACING * k.g.s))
                    .children(self.urls().map(|url| {
                        div()
                            .w(px(strip::PINNED_CELL * k.g.s))
                            .flex_none()
                            .flex()
                            .justify_center()
                            .child(logo(k, url, strip::FAVICON))
                    })),
            )
            .child(
                fill()
                    .left(px(offset * k.g.s))
                    .child(rest_chips(tabs, site, active)),
            )
            .into_any_element()
    }
}

fn dock(k: Kit, x: f32, y: f32, width: f32, height: f32) -> Div {
    at(k.g, x, y, width, height)
        .rounded(px(sidebar::PINNED_TILE_RADIUS * k.g.s))
        .border(px(sidebar::PINNED_RESTING_HAIRLINE))
        .border_color(c(k.look.t.pinned_resting_stroke))
        .bg(c(k.look.t.pinned_resting))
        .flex()
        .items_center()
        .justify_center()
}

fn logo(k: Kit, url: &str, size: f32) -> AnyElement {
    match site_icon(url) {
        Some(asset) => gpui::img(asset.image(k.look.dark))
            .size(px(size * k.g.s))
            .into_any_element(),
        None => k.glyph("globe", size, k.look.ink, SymbolWeight::Medium, size),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_uses_the_same_site_order_as_pinning() {
        let pins = Pins::new(&["github".into(), "gmail".into(), "github".into()], true);
        assert_eq!(
            pins.urls().collect::<Vec<_>>(),
            ["https://mail.google.com/", "https://github.com/"]
        );
        assert_eq!(Pins::new(&[], false).urls().count(), 0);
    }

    #[test]
    fn all_pins_fit_beside_the_active_tab() {
        let width = strip::dock_width(PINNABLE_SITES.len()) + strip::DOCK_GAP;
        assert!(CHIP_X + width + CHIP_W < DESIGN_W);
    }
}
