use ardia_theme::layout::panel;
use ardia_theme::tokens::{TypeSize, radius};
use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, ParentElement,
    SharedString, Styled, Window, div,
};

use crate::look::Palette;
use crate::primitives::controls::{ButtonKind, PUSH_HEIGHT, PopUp, PushButton, shadow};
use crate::primitives::icons::{Icon, icon};
use crate::scale::px;

pub const PILL_HEIGHT: f32 = PUSH_HEIGHT;
pub const VALUE_HEIGHT: f32 = crate::primitives::controls::pop_up_metrics::HEIGHT;

pub fn surface(
    id: impl Into<ElementId>,
    width: f32,
    p: &Palette,
) -> crate::primitives::controls::PagePanel {
    p.popover_panel(id, radius::card())
        .w(px(width))
        .flex()
        .flex_col()
        .text_color(p.text)
}

pub fn header(
    glyph: AnyElement,
    title: impl Into<SharedString>,
    accessory: Option<AnyElement>,
    p: &Palette,
) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(panel::ICON_GAP))
        .px(px(panel::INSET))
        .pt(px(panel::INSET))
        .pb(px(panel::HEADER_GAP))
        .child(
            div()
                .flex_none()
                .size(px(panel::ICON_SLOT))
                .flex()
                .items_center()
                .justify_center()
                .child(glyph),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(TypeSize::Body.points()))
                .line_height(px(TypeSize::Body.line_height()))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text)
                .child(title.into()),
        )
        .children(accessory)
        .into_any_element()
}

pub fn pill(
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    p: &Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    PushButton::new(id, title, p)
        .on_click(on_click)
        .into_any_element()
}

pub fn primary_pill(
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    p: &Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    PushButton::new(id, title, p)
        .kind(ButtonKind::Primary)
        .on_click(on_click)
        .into_any_element()
}

pub fn value_button(
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    _chevron: Icon,
    p: &Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let title = crate::i18n::shared(title.into());
    PopUp::raw(id, title.clone(), p)
        .native(true)
        .label(title)
        .on_click(on_click)
        .into_any_element()
}

pub fn icon_tile(glyph: Icon, fill: Hsla, ink: Hsla) -> AnyElement {
    let (side, size) = crate::primitives::shapes::IconTileSize::M.metrics();
    div()
        .flex_none()
        .size(px(side))
        .rounded(px(radius::control()))
        .bg(fill)
        .flex()
        .items_center()
        .justify_center()
        .child(icon(glyph, size, ink))
        .into_any_element()
}

pub fn card_shadow(p: &Palette) -> Vec<gpui::BoxShadow> {
    vec![shadow(p.shadow.opacity(0.8), 6., 16.)]
}
