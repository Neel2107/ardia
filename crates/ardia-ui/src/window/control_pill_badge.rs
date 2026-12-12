use gpui::{
    AnyElement, IntoElement, ParentElement, SharedString, Styled, StyledImage, div, prelude::*,
};

use crate::icon_picker::symbols::SymbolWeight;
use crate::primitives::agent_marks::agent_mark;
use crate::primitives::icons::{Icon, icon};
use crate::scale::px;
use crate::window::chrome::Chrome;
use crate::window::page_overlays::ProgramControl;

const BADGE: f32 = 20.0;
const MARK: f32 = 18.0;

pub(super) fn control_pill_badge(c: &Chrome, control: &ProgramControl, line: &str) -> AnyElement {
    let p = *c.p;
    let caller = control.caller.as_ref();
    let app_icon = caller
        .and_then(|caller| caller.app.as_deref())
        .and_then(|app| c.host.file_icon(app, BADGE));
    let mark = caller.and_then(|caller| agent_mark(&caller.name, MARK, p.text));
    let badge: AnyElement = match (app_icon, mark) {
        (Some(image), _) => div()
            .debug_selector(|| "control-pill-app-icon".into())
            .size(px(BADGE))
            .rounded(px(4.0))
            .overflow_hidden()
            .child(
                gpui::img(image)
                    .size(px(BADGE))
                    .object_fit(gpui::ObjectFit::Contain),
            )
            .into_any_element(),
        (None, Some(mark)) => div()
            .debug_selector(|| "control-pill-agent-mark".into())
            .child(mark)
            .into_any_element(),
        (None, None) => div()
            .debug_selector(|| "control-pill-program-glyph".into())
            .size(px(BADGE))
            .rounded_full()
            .bg(p.text)
            .flex()
            .items_center()
            .justify_center()
            .child(
                icon(Icon::Terminal, 10.5, p.on_go)
                    .weight(SymbolWeight::Bold)
                    .centres_ink(),
            )
            .into_any_element(),
    };
    div()
        .id("control-pill-icon")
        .debug_selector(|| "control-pill-icon".into())
        .relative()
        .size(px(BADGE))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .tooltip(crate::primitives::controls::tooltip(
            SharedString::from(line.to_owned()),
            &p,
        ))
        .child(badge)
        .into_any_element()
}
