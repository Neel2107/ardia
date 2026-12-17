use std::time::Instant;

use gpui::App;

use super::BrowserWindowView;
use crate::window::caption_buttons::WindowFrame;
use crate::window::layout::{ChromeLayout, dock_morph};
use crate::window::motion::{Motion, PEEK_MOVE};

impl BrowserWindowView {
    pub(crate) fn chrome_gliding(&self, now: Instant) -> bool {
        self.dock.running(now)
            || self.switching_layout(now)
            || self
                .sidebar_settle
                .is_some_and(|settle| settle.running(now))
    }

    pub(super) fn settle_sidebar_width(&mut self, from: f32, to: f32, cx: &App) {
        if self.reduce_motion(cx) || (from - to).abs() < 0.5 {
            self.sidebar_settle = None;
            return;
        }
        let (duration, curve) = PEEK_MOVE;
        let mut settle = Motion::rest(from);
        settle.go(to, duration, curve, crate::sidebar::motion_clock::now());
        self.sidebar_settle = Some(settle);
    }

    pub(super) fn settling_sidebar_width(&mut self, now: Instant) -> Option<f32> {
        let settle = self.sidebar_settle?;
        if settle.running(now) {
            Some(settle.value(now))
        } else {
            self.sidebar_settle = None;
            None
        }
    }
}

pub(super) fn strip_peek_controls(
    layout: &ChromeLayout,
    frame: WindowFrame,
) -> ([f32; 2], [f32; 2]) {
    let first = crate::sidebar::tab_strip::peek_controls_first(frame);
    let (first, card) = match (layout.docking, layout.strip_peek) {
        (Some(dock), Some(card)) => (
            dock_morph::mix_point(first, ardia_theme::layout::lights::TOP_STRIP_CENTER, dock),
            card,
        ),
        _ => (first, layout.resting_strip_peek()),
    };
    (first, [card.x, card.y])
}
