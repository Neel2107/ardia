use std::time::{Duration, Instant};

use ardia_state::model::EffectiveLayout;
use ardia_theme::motion::{LAYOUT_SWITCH_LEG_MS, millis};

use crate::window::layout::{ChromeLayout, LayoutInput, chrome_layout};
use crate::window::motion::{Curve, Motion};

#[cfg(test)]
mod tests;

const LEG: Duration = millis(LAYOUT_SWITCH_LEG_MS);
const CURVE: Curve = Curve::DockSlide;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Shape {
    layout: EffectiveLayout,
    trailing: bool,
    compact: bool,
    field_hidden: bool,
}

impl Shape {
    fn of(input: &LayoutInput) -> Shape {
        Shape {
            layout: input.layout,
            trailing: input.trailing,
            compact: input.compact,
            field_hidden: input.field_hidden,
        }
    }

    fn sidebar(self) -> (EffectiveLayout, bool, bool) {
        let field = self.layout == EffectiveLayout::ArcSidebar && !self.field_hidden;
        (self.layout, self.trailing, field)
    }

    fn laid_over(self, input: LayoutInput) -> LayoutInput {
        LayoutInput {
            layout: self.layout,
            trailing: self.trailing,
            compact: self.compact,
            field_hidden: self.field_hidden,
            ..input
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Lines {
    toolbar: f32,
    header: f32,
    first_row_top: f32,
    lights: Option<f32>,
    controls: Option<f32>,
    caption: Option<f32>,
}

impl Lines {
    fn of(layout: &ChromeLayout) -> Lines {
        Lines {
            toolbar: layout.toolbar,
            header: layout.header,
            first_row_top: layout.first_row_top,
            lights: layout.lights.map(|spot| spot[1]),
            controls: layout.controls.map(|spot| spot[1]),
            caption: layout.caption_corner.map(|spot| spot[1]),
        }
    }
}

fn mix(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

fn mix_y(spot: &mut Option<[f32; 2]>, from: Option<f32>, t: f32) {
    if let (Some(spot), Some(from)) = (spot.as_mut(), from) {
        spot[1] = mix(from, spot[1], t);
    }
}

fn now_or_rest(motion: &Motion, now: Instant) -> f32 {
    if motion.running(now) {
        motion.value(now)
    } else {
        motion.target()
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct LayoutSwitch {
    aim: Shape,
    shown: Shape,
    fold: Motion,
    inset: Motion,
    lines: Motion,
    from: Lines,
    sidebar_lines: bool,
    last: Option<Lines>,
}

impl LayoutSwitch {
    fn rest(input: &LayoutInput) -> LayoutSwitch {
        let shape = Shape::of(input);
        LayoutSwitch {
            aim: shape,
            shown: shape,
            fold: Motion::rest(1.0),
            inset: Motion::rest(input.inset),
            lines: Motion::rest(1.0),
            from: Lines::of(&chrome_layout(*input)),
            sidebar_lines: false,
            last: None,
        }
    }

    pub(super) fn running(&self, now: Instant) -> bool {
        self.fold.running(now) || self.inset.running(now) || self.lines.running(now)
    }

    pub(super) fn lay_out(
        switch: &mut Option<LayoutSwitch>,
        input: LayoutInput,
        animate: bool,
        now: Instant,
    ) -> ChromeLayout {
        if !animate || input.page_full_screen {
            *switch = Some(LayoutSwitch::rest(&input));
            return chrome_layout(input);
        }
        let switch = switch.get_or_insert_with(|| LayoutSwitch::rest(&input));
        switch.aim_at(&input, now);
        switch.place(input, now)
    }

    fn aim_at(&mut self, input: &LayoutInput, now: Instant) {
        let aim = Shape::of(input);
        let on_screen = input.has_sidebar && input.dock > 0.0;
        let folds = on_screen && self.shown.sidebar() != aim.sidebar();
        if aim != self.aim {
            let whole = if folds { LEG * 2 } else { LEG };
            self.from = self.last.unwrap_or(self.from);
            self.sidebar_lines = self.shown.sidebar() == aim.sidebar();
            self.lines = Motion::rest(0.0);
            self.lines.go(1.0, whole, CURVE, now);
            self.inset.go(input.inset, whole, CURVE, now);
            self.aim = aim;
        } else if (self.inset.target() - input.inset).abs() > f32::EPSILON {
            self.inset.snap(input.inset);
        }
        if !folds {
            if self.shown.sidebar() != aim.sidebar() {
                self.sidebar_lines = false;
            }
            self.shown = aim;
            if self.fold.target() < 1.0 {
                self.fold.go(1.0, LEG, CURVE, now);
            }
        } else if self.fold.target() > 0.0 {
            self.fold.go(0.0, LEG, CURVE, now);
        } else if !self.fold.running(now) {
            self.shown = aim;
            self.sidebar_lines = false;
            self.fold.go(1.0, LEG, CURVE, now);
        }
    }

    fn place(&mut self, input: LayoutInput, now: Instant) -> ChromeLayout {
        let inset = now_or_rest(&self.inset, now);
        let fold = now_or_rest(&self.fold, now);
        let mut out = chrome_layout(LayoutInput {
            dock: input.dock * fold,
            inset,
            ..self.shown.laid_over(input)
        });
        if self.lines.running(now) {
            let t = self.lines.value(now);
            let aim = chrome_layout(LayoutInput { inset, ..input });
            let from = self.from;
            out.toolbar = mix(from.toolbar, aim.toolbar, t);
            out.toolbar_row = out.toolbar;
            if self.sidebar_lines {
                out.header = mix(from.header, out.header, t);
                out.first_row_top = mix(from.first_row_top, out.first_row_top, t);
                mix_y(&mut out.lights, from.lights, t);
                mix_y(&mut out.controls, from.controls, t);
                mix_y(&mut out.caption_corner, from.caption, t);
            }
        }
        self.last = Some(Lines::of(&out));
        out
    }
}

impl super::BrowserWindowView {
    pub(super) fn switching_layout(&self, now: Instant) -> bool {
        self.layout_switch.is_some_and(|switch| switch.running(now))
    }

    #[cfg(test)]
    pub(crate) fn land_layout_switch(&mut self) -> bool {
        let now = crate::sidebar::motion_clock::now();
        let running = self.switching_layout(now);
        if running {
            self.layout_switch = None;
        }
        running
    }
}
