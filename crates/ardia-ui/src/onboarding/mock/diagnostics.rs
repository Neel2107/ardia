use super::super::anon::identity;
use super::*;
use crate::primitives::a11y::Accessible;

pub(super) const TAB: Tab = Tab {
    title: "Ardia",
    host: "ardia://settings",
    color: 0x4078DB,
    icon: "shield.fill",
};

pub(super) fn page(k: Kit, sharing: bool) -> AnyElement {
    let look = k.look;
    let s = k.g.s;
    let me = identity(&k.host.install_id());
    let accent = if sharing {
        RgbaColor::hex(if look.dark { 0x65DDA9 } else { 0x147754 })
    } else {
        look.ink_dim
    };
    let line = c(look.ink.with_alpha(0.11));
    let surface = c(look.ink.with_alpha(if look.dark { 0.045 } else { 0.026 }));
    let size = |v: f32| px(v * s);
    let icon =
        |name: &str, color: RgbaColor| k.glyph(name, 17.0, color, SymbolWeight::Medium, 22.0);
    let header = div()
        .flex()
        .items_center()
        .gap(size(12.0))
        .child(gpui::img(crate::ntp::mark_image()).size(size(34.0)))
        .child(k.label(26.0, look.ink, FontWeight::BOLD, "Diagnostics"));
    let badge = div()
        .id("onboarding-anon-card")
        .a11y(
            crate::primitives::a11y::Role::Group,
            format!("Anonymous ID card for {}", me.name),
        )
        .debug_selector(|| "onboarding-anon-card".into())
        .flex()
        .items_center()
        .gap(size(13.0))
        .px(size(18.0))
        .h(size(80.0))
        .rounded(size(16.0))
        .border(px(0.5))
        .border_color(line)
        .bg(gpui::linear_gradient(
            100.0,
            gpui::linear_color_stop(c(look.t.accent.with_alpha(0.15)), 0.0),
            gpui::linear_color_stop(surface, 1.0),
        ))
        .child(
            div()
                .size(size(46.0))
                .rounded_full()
                .bg(c(look.page))
                .flex()
                .items_center()
                .justify_center()
                .child(k.label(26.0, look.ink, FontWeight::NORMAL, me.art)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(size(2.0))
                .child(k.label(13.0, look.ink_dim, FontWeight::MEDIUM, "Anonymous ID"))
                .child(k.label(17.0, look.ink, FontWeight::SEMIBOLD, me.name)),
        )
        .child(div().flex_1())
        .child(icon("person.crop.circle", look.ink_dim));
    let rows = [
        (
            "waveform.path.ecg",
            "Crash reports",
            "App crashes and errors",
        ),
        (
            "chart.bar.fill",
            "Usage and performance",
            "Feature counts and speed",
        ),
        (
            "lock.fill",
            "Browsing activity",
            "Sites, tabs and what you type",
        ),
    ];
    let table = div()
        .rounded(size(16.0))
        .bg(surface)
        .border(px(0.5))
        .border_color(line)
        .px(size(18.0))
        .children(
            rows.into_iter()
                .enumerate()
                .map(|(i, (symbol, title, detail))| {
                    let private = i == 2;
                    let color = if private { look.ink_dim } else { accent };
                    let value = if private {
                        "Never shared"
                    } else if sharing {
                        "Shared"
                    } else {
                        "Off"
                    };
                    div()
                        .flex()
                        .items_center()
                        .h(size(70.0))
                        .gap(size(15.0))
                        .when(i > 0, |el| el.border_t(px(0.5)).border_color(line))
                        .child(icon(symbol, look.ink_dim))
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap(size(2.0))
                                .child(k.label(15.0, look.ink, FontWeight::SEMIBOLD, title))
                                .child(k.label(13.0, look.ink_dim, FontWeight::NORMAL, detail)),
                        )
                        .child(k.label(13.0, color, FontWeight::MEDIUM, value))
                }),
        );
    k.page_fill(TOOLBAR_H, look.page)
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .flex()
                .flex_col()
                .w(size(504.0))
                .gap(size(18.0))
                .child(header)
                .child(badge)
                .child(table)
                .child(k.label(
                    13.0,
                    look.ink_dim,
                    FontWeight::NORMAL,
                    "Ardia sends one anonymous daily open count even when sharing is off.",
                )),
        )
        .into_any_element()
}
