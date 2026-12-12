use ardia_theme::tokens::space;
use gpui::{AnyElement, App, IntoElement, ParentElement, Styled, Window, div, prelude::*};

use crate::msg::Msg;
use crate::primitives::a11y::{Accessible, Role};
use crate::primitives::controls::{IconButton, PillButton, glass_panel};
use crate::primitives::icons::Icon;
use crate::primitives::tokens::capsule;
use crate::scale::px;
use crate::window::chrome::Chrome;
use crate::window::layout::Rect;
use crate::window::page_overlays::{
    CONTROL_PILL_BOTTOM, CONTROL_PILL_HEIGHT, CONTROL_STOP_HEIGHT, ControlPillPart, PaneOverlayMsg,
    ProgramControl, control_line, control_pill_badge,
};

const HIDE_BOX: f32 = 18.0;
const HIDE_GLYPH: f32 = 8.0;
const HIDE_OVERHANG: f32 = 8.0;

pub(super) fn control_pill(
    c: &Chrome,
    page: Rect,
    control: &ProgramControl,
    appear: f32,
    live: bool,
    hovered: bool,
    reduce_motion: bool,
) -> AnyElement {
    let p = *c.p;
    let (lead, name, rest) = control_line(control.caller.as_ref());
    let line = format!("{lead}{name}{rest}");
    let stop_button = {
        let button = PillButton::new("control-pill-stop", "Stop", c.p)
            .chip()
            .height(CONTROL_STOP_HEIGHT);
        if live {
            button.on_click(
                c.emit
                    .click(Msg::PaneOverlay(PaneOverlayMsg::StopProgramControl)),
            )
        } else {
            button
        }
    };
    let hide_button = {
        let button = IconButton::new("control-pill-hide", Icon::XMark, c.p)
            .square(HIDE_BOX, capsule(HIDE_BOX))
            .glyph(HIDE_GLYPH)
            .color(p.text_secondary)
            .disabled(!live)
            .tooltip("Hide control pill", c.p);
        if live {
            let emit = c.emit.clone();
            button.on_click(move |_, window, cx| {
                emit.send(
                    Msg::PaneOverlay(PaneOverlayMsg::DismissControlPill),
                    window,
                    cx,
                )
            })
        } else {
            button
        }
    };
    let hover = |part| {
        let emit = c.emit.clone();
        move |hovered: &bool, window: &mut Window, cx: &mut App| {
            emit.send(
                Msg::PaneOverlay(PaneOverlayMsg::ControlPillHover {
                    part,
                    hovered: *hovered,
                }),
                window,
                cx,
            )
        }
    };
    let hide_corner = capsule(HIDE_BOX);
    let hide = div()
        .absolute()
        .left(px(-HIDE_OVERHANG))
        .top(px(-HIDE_OVERHANG))
        .debug_selector(|| "control-pill-hide".into())
        .child(if hovered {
            glass_panel("control-pill-hide-plate", c.look.glass, hide_corner, c.p)
                .on_hover(hover(ControlPillPart::Hide))
                .child(hide_button)
                .into_any_element()
        } else {
            div()
                .id("control-pill-hide-plate")
                .opacity(0.0)
                .on_hover(hover(ControlPillPart::Hide))
                .child(hide_button)
                .into_any_element()
        });
    let row = div()
        .id("control-pill-row")
        .a11y(Role::Alert, line.clone())
        .h(px(CONTROL_PILL_HEIGHT))
        .min_w_0()
        .max_w_full()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(space::S))
        .pl(px(space::S))
        .pr(px(space::XS))
        .child(control_pill_badge(c, control, &line))
        .child(
            div()
                .flex_none()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(space::XS))
                .child(
                    div()
                        .debug_selector(|| "control-pill-stop".into())
                        .child(stop_button),
                ),
        );
    let slide = if reduce_motion {
        0.0
    } else {
        8.0 * (1.0 - appear)
    };
    div()
        .absolute()
        .debug_selector(|| "control-pill".into())
        .left(px(page.x + space::L))
        .w(px((page.w - 2.0 * space::L).max(0.0)))
        .top(px(page.y + page.h
            - CONTROL_PILL_BOTTOM
            - CONTROL_PILL_HEIGHT
            + slide))
        .flex()
        .justify_center()
        .opacity(appear)
        .child(
            div()
                .relative()
                .min_w_0()
                .max_w_full()
                .flex()
                .child(
                    glass_panel(
                        "control-pill-shell",
                        c.look.glass,
                        capsule(CONTROL_PILL_HEIGHT),
                        c.p,
                    )
                    .debug_selector(|| "control-pill-shell".into())
                    .on_hover(hover(ControlPillPart::Shell))
                    .min_w_0()
                    .max_w_full()
                    .flex()
                    .child(row),
                )
                .child(hide),
        )
        .into_any_element()
}
