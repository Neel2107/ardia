use ardia_theme::tokens::{IconButtonSize, icon_button, space};
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, prelude::*};

use crate::msg::Msg;
use crate::primitives::a11y::{Accessible, Role};
use crate::primitives::controls::{IconButton, PillButton, glass_panel};
use crate::primitives::icons::Icon;
use crate::primitives::tokens::capsule;
use crate::scale::px;
use crate::window::chrome::Chrome;
use crate::window::layout::Rect;
use crate::window::page_overlays::{
    CONTROL_PILL_BOTTOM, CONTROL_PILL_HEIGHT, CONTROL_STOP_HEIGHT, PaneOverlayMsg, ProgramControl,
    control_line, control_pill_badge,
};

const HIDE_SIZE: IconButtonSize = icon_button::M;
const HIDE_SLOT: f32 = space::XS + HIDE_SIZE.box_size;

pub(super) fn control_pill(
    c: &Chrome,
    page: Rect,
    control: &ProgramControl,
    appear: f32,
    live: bool,
    hide_shown: f32,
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
    let dismiss = Msg::PaneOverlay(PaneOverlayMsg::DismissControlPill);
    let hide_button = if live && hide_shown <= 0.0 {
        let emit = c.emit.clone();
        div()
            .id("control-pill-hide")
            .a11y_button("Hide control pill")
            .size(px(HIDE_SIZE.box_size))
            .on_a11y_action(gpui::accesskit::Action::Click, move |_, window, cx| {
                emit.send(dismiss.clone(), window, cx)
            })
            .into_any_element()
    } else {
        IconButton::new("control-pill-hide", Icon::XMark, c.p)
            .size(HIDE_SIZE)
            .capsule()
            .color(p.text_secondary)
            .disabled(!live)
            .tooltip("Hide control pill", c.p)
            .on_click(c.emit.click(dismiss))
            .into_any_element()
    };
    let hide_width = HIDE_SLOT * hide_shown;
    let hide = div()
        .debug_selector(|| "control-pill-hide".into())
        .relative()
        .flex_none()
        .w(px(hide_width))
        .h(px(HIDE_SIZE.box_size))
        .overflow_hidden()
        .opacity(hide_shown)
        .child(div().absolute().top_0().right_0().child(hide_button));
    let hover = c.emit.clone();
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
                .child(
                    div()
                        .debug_selector(|| "control-pill-stop".into())
                        .child(stop_button),
                )
                .child(hide),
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
            glass_panel(
                "control-pill-shell",
                c.look.glass,
                capsule(CONTROL_PILL_HEIGHT),
                c.p,
            )
            .debug_selector(|| "control-pill-shell".into())
            .on_hover(move |hovered, window, cx| {
                hover.send(
                    Msg::PaneOverlay(PaneOverlayMsg::ControlPillHover(*hovered)),
                    window,
                    cx,
                )
            })
            .mr(px(-hide_width))
            .min_w_0()
            .max_w_full()
            .flex()
            .child(row),
        )
        .into_any_element()
}
