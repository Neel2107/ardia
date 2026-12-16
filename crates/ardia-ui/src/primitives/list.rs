use std::rc::Rc;
use std::time::Instant;

use crate::scale::px;
use crate::sidebar::motion_clock;
use gpui::{
    AnyElement, App, ClickEvent, ElementId, Hsla, Interactivity, IntoElement, MouseButton,
    MouseDownEvent, ParentElement, RenderOnce, SharedString, StyleRefinement, Styled, Window, div,
    prelude::*,
};
use smallvec::SmallVec;

use crate::look::Palette;
use crate::primitives::a11y::{Accessible, Role};
use crate::primitives::controls::{ClickHandler, hover_fill_tween};
use crate::primitives::tokens::{Tween, radius, space, spacing};

mod groups;
mod rows;

pub(crate) use groups::group_frame;
pub use groups::{divider, empty_state, empty_state_with, group, group_header};
pub use rows::{Row, row_description, row_inset, row_metrics, row_padding};

pub fn wrapped_step(at: Option<usize>, count: usize, delta: i32) -> Option<usize> {
    let count = count as i64;
    match at {
        _ if count == 0 => None,
        Some(at) => Some((at as i64 + i64::from(delta)).rem_euclid(count) as usize),
        None if delta > 0 => Some(0),
        None => Some(count as usize - 1),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListRowState {
    pub hovered: bool,
    pub pressed: bool,
    pub selected: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectedTone {
    #[default]
    Row,
    Accent,
}

impl ListRowState {
    fn interaction_fill(self, p: &Palette) -> Option<Hsla> {
        list_row_fill(self.selected, SelectedTone::Row, p)
            .or_else(|| (self.hovered || self.pressed).then_some(p.row_hover))
    }

    pub(crate) fn grouped(self, p: &Palette, first: bool, last: bool) -> gpui::Div {
        let fill = self.interaction_fill(p).unwrap_or(p.group_fill);
        group_corners(div().flex().items_center().bg(fill), first, last)
    }
}

struct HoverMotion {
    hovered: bool,
    pressed: bool,
    shown: bool,
    instant: bool,
    fill: Tween,
}

impl HoverMotion {
    fn new() -> Self {
        HoverMotion {
            hovered: false,
            pressed: false,
            shown: false,
            instant: false,
            fill: Tween::at(0.0),
        }
    }

    fn sync(&mut self, shown: bool, instant: bool, now: Instant) {
        if self.shown == shown && self.instant == instant {
            return;
        }
        self.shown = shown;
        self.instant = instant;
        hover_fill_tween(&mut self.fill, shown, instant, now);
    }
}

pub fn hover_fill_layer(color: Hsla, radius: f32, opacity: f32) -> impl IntoElement {
    div()
        .absolute()
        .inset_0()
        .rounded(px(radius))
        .bg(color.opacity(opacity))
}

type StateChild = Box<dyn FnOnce(ListRowState) -> AnyElement>;
type HoverHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type PressHandler = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct ListRow {
    id: ElementId,
    root: gpui::Stateful<gpui::Div>,
    selected: bool,
    interactive: bool,
    label: Option<SharedString>,
    tone: SelectedTone,
    expanded: Option<bool>,
    p: Palette,
    on_click: Option<ClickHandler>,
    on_press_in: Option<PressHandler>,
    on_hover: Option<HoverHandler>,
    children: SmallVec<[AnyElement; 4]>,
    with_state: Option<StateChild>,
    hover_accessory: Option<AnyElement>,
}

impl ListRow {
    pub fn surface(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        corner: f32,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> gpui::Stateful<gpui::Div> {
        Self::base(id, corner).a11y_button(label).on_click(click)
    }

    pub(crate) fn base(id: impl Into<ElementId>, corner: f32) -> gpui::Stateful<gpui::Div> {
        div()
            .id(id)
            .flex_none()
            .rounded(px(corner))
            .flex()
            .items_center()
    }

    pub fn new(id: impl Into<ElementId>, p: &Palette) -> Self {
        let id = id.into();
        ListRow {
            root: div()
                .id(id.clone())
                .relative()
                .px(px(spacing(space::M)))
                .rounded(px(radius::control()))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(spacing(space::M))),
            id,
            selected: false,
            interactive: true,
            label: None,
            tone: SelectedTone::Row,
            expanded: None,
            p: *p,
            on_click: None,
            on_press_in: None,
            on_hover: None,
            children: SmallVec::new(),
            with_state: None,
            hover_accessory: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    pub fn hover_accessory(mut self, accessory: impl IntoElement) -> Self {
        self.hover_accessory = Some(accessory.into_any_element());
        self
    }

    pub fn in_sheet(mut self, first: bool, last: bool) -> Self {
        if !self.p.glass {
            self.root = group_corners(self.root.rounded_none().bg(self.p.group_fill), first, last);
        }
        self
    }

    pub fn padding(mut self, horizontal: f32, vertical: f32) -> Self {
        self.root = self.root.px(px(horizontal)).py(px(vertical));
        self
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.root = self.root.h(px(height));
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    pub fn on_press_in(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_press_in = Some(Rc::new(handler));
        self
    }

    pub fn on_hover(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_hover = Some(Rc::new(handler));
        self
    }

    pub fn with_state(mut self, build: impl FnOnce(ListRowState) -> AnyElement + 'static) -> Self {
        self.with_state = Some(Box::new(build));
        self
    }
}

impl ParentElement for ListRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ListRow {
    fn style(&mut self) -> &mut StyleRefinement {
        self.root.style()
    }
}

impl InteractiveElement for ListRow {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.root.interactivity()
    }
}

impl StatefulInteractiveElement for ListRow {}

pub fn list_row_fill(selected: bool, tone: SelectedTone, p: &Palette) -> Option<Hsla> {
    match (selected, tone) {
        (false, _) => None,
        (true, SelectedTone::Row) => Some(p.row_selected),
        (true, SelectedTone::Accent) => Some(p.form_accent),
    }
}

impl RenderOnce for ListRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let now = motion_clock::now();
        let selected = self.selected;
        let interactive = self.interactive;
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| HoverMotion::new());
        let (row_state, opacity, running) = state.update(cx, |motion, _| {
            motion.sync(motion.hovered && interactive && !selected, selected, now);
            (
                ListRowState {
                    hovered: motion.hovered,
                    pressed: motion.pressed,
                    selected,
                },
                motion.fill.value(now),
                motion.fill.running(now),
            )
        });
        if running {
            window.request_animation_frame();
        }
        let p = self.p;
        let hover_state = state.clone();
        let press_state = state.clone();
        let release_state = state;
        let notify = self.on_hover;
        let press_in = self.on_press_in;
        self.root
            .when_some(self.label, |this, label| match self.expanded {
                Some(open) => this.a11y_button(label).aria_expanded(open),
                None => this
                    .a11y(Role::ListBoxOption, label)
                    .aria_selected(selected),
            })
            .when_some(list_row_fill(selected, self.tone, &p), |this, fill| {
                this.bg(fill)
            })
            .on_hover(move |hovered, window, cx| {
                hover_state.update(cx, |motion, cx| {
                    motion.hovered = *hovered;
                    if !*hovered {
                        motion.pressed = false;
                    }
                    cx.notify();
                });
                if let Some(notify) = &notify {
                    notify(*hovered, window, cx);
                }
            })
            .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                press_state.update(cx, |motion, cx| {
                    motion.pressed = true;
                    cx.notify();
                });
            })
            .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                release_state.update(cx, |motion, cx| {
                    motion.pressed = false;
                    cx.notify();
                });
            })
            .when_some(press_in, |this, handler| {
                this.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    handler(event, window, cx)
                })
            })
            .when_some(self.on_click, |this, handler| {
                this.on_click(move |event, window, cx| handler(event, window, cx))
            })
            .when(opacity > 0.0, |this| {
                this.child(hover_fill_layer(p.row_hover, radius::control(), opacity))
            })
            .children(self.children)
            .when_some(self.with_state, |this, build| this.child(build(row_state)))
            .when_some(self.hover_accessory, |this, accessory| {
                this.child(
                    div()
                        .flex_none()
                        .when(!row_state.hovered, |slot| slot.opacity(0.0))
                        .child(accessory),
                )
            })
    }
}

pub(crate) fn group_corners<E: Styled + FluentBuilder>(element: E, first: bool, last: bool) -> E {
    element
        .when(first, |this| this.rounded_t(px(radius::card())))
        .when(last, |this| this.rounded_b(px(radius::card())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glass_sheet_rows_leave_the_shell_visible_at_rest() {
        let state = crate::mock::fresh_state();
        let mut p = crate::look::Look::new(&state, "missing", gpui::WindowAppearance::Dark).p;
        p.glass = true;
        let mut glass_row = ListRow::new("sheet-row", &p).in_sheet(true, true);
        assert!(glass_row.style().background.is_none());
        assert!(
            ListRowState::default()
                .grouped(&p, true, true)
                .style()
                .background
                .is_some()
        );
        assert!(list_row_fill(true, SelectedTone::Row, &p).is_some());
        p.glass = false;
        let mut solid_row = ListRow::new("sheet-row", &p).in_sheet(true, true);
        assert!(solid_row.style().background.is_some());
    }

    #[test]
    fn rows_use_the_old_padding() {
        assert_eq!(row_padding(false), (40., 12., 8.));
        assert_eq!(row_padding(true), (34., 12., 6.));
    }

    #[test]
    fn hover_fills_hide_at_once_under_a_selection() {
        let start = Instant::now();
        let mut motion = HoverMotion::new();
        motion.sync(true, false, start);
        assert!(motion.fill.running(start));
        motion.sync(false, true, start);
        assert!(!motion.fill.running(start));
        assert_eq!(motion.fill.value(start), 0.0);
    }
}
