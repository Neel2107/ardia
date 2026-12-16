use crate::scale::px;
use gpui::{
    AnyElement, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, prelude::*,
};

use super::rows::{row_description, row_inset};
use crate::look::Palette;
use crate::primitives::icons::{Icon, icon};
use crate::primitives::tokens::{
    THICK_HAIRLINE, empty_state as empty, line_height, space, spacing, type_size,
};

pub fn group_header(
    p: &Palette,
    title: impl Into<SharedString>,
    detail: Option<SharedString>,
) -> gpui::Div {
    div()
        .mt(px(spacing(space::XXXL)))
        .mb(px(spacing(space::M)))
        .px(px(row_inset() + THICK_HAIRLINE))
        .flex()
        .items_center()
        .gap(px(spacing(space::M)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_size(px(type_size::body()))
                        .line_height(px(line_height::body()))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(crate::i18n::shared(title.into())),
                )
                .when_some(detail, |this, text| this.child(row_description(text, p))),
        )
}

pub fn divider(p: &Palette, thick: bool, inset: f32) -> gpui::Div {
    div()
        .h(px(if thick {
            THICK_HAIRLINE
        } else {
            crate::primitives::tokens::HAIRLINE
        }))
        .mx(px(inset))
        .bg(p.divider)
}

pub(crate) fn group_frame(p: &Palette, first: bool, last: bool) -> gpui::Div {
    let frame = div()
        .flex_none()
        .flex()
        .flex_col()
        .bg(p.group_fill)
        .border_color(p.group_border)
        .border_l(px(THICK_HAIRLINE))
        .border_r(px(THICK_HAIRLINE))
        .overflow_hidden()
        .when(first, |this| this.border_t(px(THICK_HAIRLINE)))
        .when(last, |this| this.border_b(px(THICK_HAIRLINE)));
    super::group_corners(frame, first, last)
}

pub fn group(p: &Palette, rows: impl IntoIterator<Item = AnyElement>) -> gpui::Div {
    group_frame(p, true, true).children(rows.into_iter().enumerate().map(|(index, row)| {
        div()
            .when(index > 0, |this| this.child(divider(p, true, row_inset())))
            .child(row)
    }))
}

pub fn empty_state(
    glyph: Icon,
    title: impl Into<SharedString>,
    subtitle: Option<SharedString>,
    p: &Palette,
) -> gpui::Div {
    empty_state_with(
        icon(glyph, empty::ICON, p.text_tertiary),
        title,
        subtitle,
        p,
    )
}

pub fn empty_state_with(
    glyph: impl IntoElement,
    title: impl Into<SharedString>,
    subtitle: Option<SharedString>,
    p: &Palette,
) -> gpui::Div {
    div()
        .flex_1()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(spacing(space::M)))
        .pb(px(empty::LIFT_BOTTOM))
        .child(
            div()
                .size(px(empty::ICON_BOX))
                .flex()
                .items_center()
                .justify_center()
                .child(glyph),
        )
        .child(
            div()
                .text_size(px(type_size::title()))
                .line_height(px(line_height::title()))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.text_secondary)
                .child(title.into()),
        )
        .when_some(subtitle, |this, subtitle| {
            this.child(
                div()
                    .max_w(px(empty::SUBTITLE_MAX_WIDTH))
                    .text_center()
                    .text_size(px(type_size::body()))
                    .line_height(px(line_height::body()))
                    .text_color(p.text_tertiary)
                    .child(subtitle),
            )
        })
}
