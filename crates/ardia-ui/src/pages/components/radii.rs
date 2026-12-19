use super::*;
use crate::primitives::tokens::capsule;

const SAMPLE_HEIGHT: f32 = space::HUGE * 2.;

fn specimen(p: &Palette, name: &'static str, usage: String, corner: f32) -> Div {
    let value = if corner == capsule(SAMPLE_HEIGHT) {
        "Pill".to_owned()
    } else {
        format!("{corner} pt")
    };
    stack()
        .flex_1()
        .min_w(px(176.))
        .max_w_full()
        .gap(px(space::L))
        .child(
            div()
                .h(px(SAMPLE_HEIGHT))
                .rounded(px(corner))
                .border_1()
                .border_color(p.control_border)
                .bg(gpui::linear_gradient(
                    45.,
                    gpui::linear_color_stop(p.control, 0.),
                    gpui::linear_color_stop(p.group_fill, 0.75),
                )),
        )
        .child(
            stack()
                .gap(px(space::XXS))
                .child(
                    row()
                        .justify_between()
                        .child(div().font_weight(FontWeight::MEDIUM).child(name))
                        .child(caption(p, value).font_family(crate::look::mono_font())),
                )
                .child(caption(p, usage).text_color(p.panel_text.supporting)),
        )
}

impl Gallery {
    pub(super) fn radii(&self, p: &Palette) -> Div {
        let samples = [
            ("Badge", radius::badge(), "Marks and compact tags"),
            ("Control", radius::control(), "Buttons and fields"),
            ("Toolbar", radius::toolbar(), "Navigation buttons"),
            ("Chrome", radius::chrome(), "Tab rows"),
            ("Card", radius::card(), "Cards and menus"),
            ("Panel", radius::panel(), "Floating panels"),
            ("Sheet", radius::sheet(), "Dialogs and sheets"),
            (
                "Capsule",
                capsule(SAMPLE_HEIGHT),
                "Pills and circular buttons",
            ),
        ];
        use ardia_theme::SidebarTextSize;
        let examples = [
            ("Default", SidebarTextSize::DEFAULT),
            ("Larger", SidebarTextSize::LARGER),
        ]
        .map(|(label, size)| {
            let height = ardia_theme::layout::sidebar::RowMetrics::of(false, size).row_height;
            let side = icon_button::S.box_size;
            let inset = ardia_theme::tokens::centered_inset(height, side);
            let outer = radius::chrome();
            let corner = icon_button::nested_radius(outer, inset, side);
            stack()
                .flex_1()
                .min_w(px(216.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .h(px(height))
                        .pl(px(space::M))
                        .pr(px(inset))
                        .rounded(px(outer))
                        .bg(p.row_hover)
                        .child(caption(p, label))
                        .child(
                            div()
                                .size(px(side))
                                .rounded(px(corner))
                                .bg(p.toolbar_hover)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(crate::primitives::icons::icon(
                                    crate::primitives::icons::Icon::XMark,
                                    icon_button::S.glyph,
                                    p.icon,
                                )),
                        ),
                )
                .child(caption(p, format!("{inset} pt inset · {corner} pt corner")))
        });
        stack()
            .debug_selector(|| "gallery-radius".into())
            .gap(px(space::XXL))
            .child(titled(
                p,
                "Corner radius",
                "Current theme",
                row().items_start().gap(px(space::XXL)).children(
                    samples
                        .map(|(name, corner, usage)| specimen(p, name, usage.to_owned(), corner)),
                ),
            ))
            .child(titled(
                p,
                "Nested icon buttons",
                "Equal top, bottom and right insets",
                row().items_start().children(examples),
            ))
            .child(caption(
                p,
                "Larger rows keep a rounded button. Square rows keep square buttons.",
            ))
    }
}
