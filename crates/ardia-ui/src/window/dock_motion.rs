use std::time::Instant;

use ardia_state::model::EffectiveLayout;
use ardia_theme::motion::Spring;

use crate::window::browser_window::BrowserWindowView;
use crate::window::layout::ChromeLayout;
use crate::window::motion::{DockMove, PEEK_MOVE};

impl BrowserWindowView {
    pub(super) fn move_dock(
        &mut self,
        movement: DockMove,
        target: f32,
        peek_out: f32,
        now: Instant,
    ) {
        let floating = self.float_morph.value(now) > 0.0;
        match movement {
            DockMove::Jump => {
                self.dock.snap(target);
                self.float_morph.snap(0.0);
                self.float_peek.snap(0.0);
            }
            DockMove::Slide => {
                self.dock.go_spring(target, Spring::STRIP_DOCK, now);
            }
            DockMove::HoverToDock if !floating => {
                self.float_peek.snap(peek_out);
                self.float_morph.snap(1.0);
                self.float_morph.go_spring(0.0, Spring::SIDEBAR_DOCK, now);
                self.dock.go_spring(target, Spring::SIDEBAR_DOCK, now);
            }
            DockMove::HoverToDock | DockMove::Spring if floating => {
                if target > 0.5 {
                    self.float_peek.snap(self.float_peek.value(now));
                    self.float_morph.go_spring(0.0, Spring::SIDEBAR_DOCK, now);
                } else {
                    let (duration, curve) = PEEK_MOVE;
                    self.float_peek.go(0.0, duration, curve, now);
                    self.float_morph.go_spring(1.0, Spring::SIDEBAR_DOCK, now);
                }
                self.dock.go_spring(target, Spring::SIDEBAR_DOCK, now);
            }
            DockMove::HoverToDock | DockMove::Spring => {
                self.dock.go_spring(target, Spring::SIDEBAR_DOCK, now);
            }
        }
        if target > 0.5 {
            self.peek.snap(0.0);
        }
    }

    pub(super) fn settle_float_morph(&mut self, now: Instant) {
        let floating = self.float_morph.value(now) > 0.0 || self.float_peek.value(now) > 0.0;
        if floating && !self.float_morph.running(now) && !self.float_peek.running(now) {
            self.float_morph.snap(0.0);
            self.float_peek.snap(0.0);
        }
    }

    #[cfg(test)]
    pub(crate) fn snap_dock(&mut self, value: f32) {
        self.dock.snap(value);
        self.float_morph.snap(0.0);
        self.float_peek.snap(0.0);
    }

    pub(super) fn strip_slide_overhang(&self, layout: &ChromeLayout, now: Instant) -> f32 {
        let web_page = self
            .state
            .active_tab(self.window_id.as_str())
            .is_some_and(|tab| !tab.url.is_empty());
        if layout.layout == EffectiveLayout::TopStrip && web_page && self.dock.running(now) {
            (layout.card.y - layout.frame.inset).max(0.0)
        } else {
            0.0
        }
    }

    pub(crate) fn dock_moving(&self, now: Instant) -> bool {
        self.dock.running(now) || self.float_morph.running(now) || self.float_peek.running(now)
    }
}
