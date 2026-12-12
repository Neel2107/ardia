mod desktop;

use std::time::{Duration, Instant};

use crate::sidebar::motion_clock;
use crate::window::motion::{Curve, Motion};

use ardia_theme::tokens::{radius, space};
use gpui::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement, Styled, Window, div, img,
    prelude::*,
};

use super::OnboardingWindowView;
use super::flow::QuestionId;
use super::parts::{self, MOCK_ASPECT, MOCK_MAX_WIDTH, PANE_MARGIN, PANE_PAD};
use crate::primitives::controls::shadow;
use crate::primitives::icons::{Icon, icon};
use crate::scale::px;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlay {
    Source,
    SetupBrings,
    SetupApplied,
    Default,
    Plugins,
}

impl Overlay {
    pub fn of(question: Option<QuestionId>) -> Option<Overlay> {
        Some(match question? {
            QuestionId::Source => Overlay::Source,
            QuestionId::Default if !cfg!(target_os = "macos") => Overlay::Default,
            QuestionId::Plugins if !cfg!(target_os = "macos") => Overlay::Plugins,
            _ => return None,
        })
    }
}

pub const LAYER_RISE: f32 = 0.98;
pub const PREVIEW_SWAP: Duration = Duration::from_millis(400);

#[derive(Clone, Debug)]
pub struct Stage {
    mock_shown: Motion,
    desktop: desktop::Desktop,
    style: Motion,
    new_tab: Motion,
    diagnostics: Motion,
    pins: Option<super::mock::Pins>,
    layers: Vec<(Overlay, bool, Motion)>,
    placed: bool,
}

impl Default for Stage {
    fn default() -> Self {
        Stage {
            mock_shown: Motion::rest(1.0),
            desktop: desktop::Desktop::default(),
            style: Motion::rest(0.0),
            new_tab: Motion::rest(0.0),
            diagnostics: Motion::rest(0.0),
            pins: None,
            layers: Vec::new(),
            placed: false,
        }
    }
}

impl Stage {
    fn aim(
        &mut self,
        overlay: Option<Overlay>,
        question: Option<QuestionId>,
        still: bool,
        now: Instant,
    ) -> bool {
        let first = !self.placed;
        self.placed = true;
        let new_tab = question == Some(QuestionId::Outro)
            || (question == Some(QuestionId::Plugins) && overlay.is_none());
        for (motion, active, curve) in [
            (
                &mut self.style,
                question == Some(QuestionId::Style),
                Curve::EaseInOutQuad,
            ),
            (&mut self.new_tab, new_tab, Curve::EaseInOutQuad),
            (
                &mut self.diagnostics,
                question == Some(QuestionId::Crash),
                Curve::EaseOut,
            ),
        ] {
            let target = if active { 1.0 } else { 0.0 };
            if first || still || self.mock_shown.value(now) == 0.0 {
                motion.snap(target);
            } else if overlay.is_none() && motion.target() != target {
                motion.go(target, PREVIEW_SWAP, curve, now);
            }
        }
        let mock = if overlay.is_some() { 0.0 } else { 1.0 };
        if first {
            self.mock_shown.snap(mock);
        } else if (self.mock_shown.target() - mock).abs() > f32::EPSILON {
            self.mock_shown.go(mock, PREVIEW_SWAP, Curve::EaseOut, now);
        }
        for (key, live, motion) in &mut self.layers {
            let should = Some(*key) == overlay;
            if *live != should {
                *live = should;
                motion.go(
                    if should { 1.0 } else { 0.0 },
                    PREVIEW_SWAP,
                    Curve::EaseOut,
                    now,
                );
            }
        }
        if let Some(key) = overlay
            && !self.layers.iter().any(|(k, _, _)| *k == key)
        {
            let mut motion = Motion::rest(if first { 1.0 } else { 0.0 });
            if !first {
                motion.go(1.0, PREVIEW_SWAP, Curve::EaseOut, now);
            }
            self.layers.push((key, true, motion));
        }
        self.layers
            .retain(|(_, live, motion)| *live || motion.running(now) || motion.value(now) > 0.0);
        self.style.running(now)
            || self.new_tab.running(now)
            || self.diagnostics.running(now)
            || self.mock_shown.running(now)
            || self.layers.iter().any(|(_, _, m)| m.running(now))
    }
}

impl OnboardingWindowView {
    fn mock_inputs_settings_in(
        &self,
        fcx: &super::flow::Context,
    ) -> ardia_state::settings::Settings {
        let mut settings = (*self.state.settings).clone();
        let _ = settings.set("tabLayout", &self.flow.resolve("tabLayout", fcx));
        for step in super::flow::Step::ALL {
            for question in super::flow::all_questions(step) {
                for key in question.keys {
                    let value = self.flow.resolve(key, fcx);
                    if !value.is_null() || *key == "cleanUpInactiveTabsAfterMinutes" {
                        let _ = settings.set(key, &value);
                    }
                }
            }
        }
        settings
    }

    fn overlay_body(
        &mut self,
        overlay: Overlay,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match overlay {
            Overlay::Source => self.source_preview(window, cx),
            Overlay::SetupBrings | Overlay::SetupApplied => self
                .setup_code_preview()
                .unwrap_or_else(|| div().into_any_element()),
            Overlay::Default => self.system_preview(),
            Overlay::Plugins => self.terminal_preview(),
        }
    }

    pub(crate) fn preview_stage(
        &mut self,
        flow_cx: &super::flow::Context,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let now = motion_clock::now();
        let ink = self.ink();
        let current = self.flow.current(flow_cx);
        let overlay = match (current, &self.setup_code) {
            (Some(QuestionId::Source), Some(super::setup_screen::SetupCode::Entering { .. })) => {
                Some(Overlay::SetupBrings)
            }
            (Some(QuestionId::Source), Some(super::setup_screen::SetupCode::Applied(_))) => {
                Some(Overlay::SetupApplied)
            }
            _ => Overlay::of(current),
        };
        let special = matches!(
            current,
            Some(QuestionId::Style | QuestionId::Crash | QuestionId::Pins)
        );
        let mut running = self.stage.aim(overlay, current, cx.reduce_motion(), now);
        let terminal = current == Some(QuestionId::Plugins) && overlay.is_none();
        let home = (current == Some(QuestionId::Default) || terminal) && overlay.is_none();
        let desktop = self.desktop_state(home, terminal, now, window, cx);
        running |= desktop.running;
        let mock_opacity = self.stage.mock_shown.value(now);
        let mock_layer = (mock_opacity > 0.0 || self.stage.mock_shown.running(now)).then(|| {
            let size = window.viewport_size();
            let stage_w =
                (f32::from(size.width) / crate::scale::current() - parts::COLUMN - PANE_MARGIN)
                    .max(0.0);
            let stage_h =
                (f32::from(size.height) / crate::scale::current() - PANE_MARGIN * 2.0).max(0.0);
            let room_w = stage_w - PANE_PAD * 2.0;
            let room_h = stage_h - PANE_PAD * 2.0;
            let width = MOCK_MAX_WIDTH
                .min(room_w)
                .min(room_h * MOCK_ASPECT)
                .max(0.0);
            let ending = current == Some(QuestionId::Outro);
            let covered = overlay.is_some() || special || home || ending;
            let settings = self.mock_inputs_settings_in(flow_cx);
            let group = format!("{}.{}", self.flow.step.key(), self.flow.sub);
            let want = self.mock_focus.current().filter(|_| !covered);
            let (shown, scene, waiting) = self.director.update(
                want,
                &settings,
                &group,
                parts::SECTION_SCROLL_MS as u64,
                now,
            );
            running |= waiting;
            let profile = self.state.profile(self.profile().as_str()).cloned();
            let accent = profile
                .as_ref()
                .map_or(ardia_theme::ProfileColor::Plum.spec().swatch, |p| {
                    ardia_theme::profile_accent(p.look())
                });
            let inputs = super::mock::MockInputs {
                settings: &shown,
                accent,
                custom: profile.as_ref().and_then(|p| p.theme.clone()),
                system_dark: crate::look::system_dark(window.appearance()),
            };
            let host = self.host.clone();
            let mut viewport = super::mock::PreviewFrame::new(
                width,
                width / MOCK_ASPECT,
                self.stage.style.value(now),
            );
            viewport.new_tab = self.stage.new_tab.value(now);
            viewport.dim = desktop.terminal * 0.14;
            let diagnostics = self.stage.diagnostics.value(now);
            viewport.diagnostics = (diagnostics > 0.0).then(|| (self.share(), diagnostics));
            if cfg!(target_os = "macos")
                && current == Some(QuestionId::Pins)
                && self.stage.pins.is_none()
            {
                self.warm_desktop_icons();
            }
            let keep_pins = home || ending || viewport.new_tab > 0.0;
            if current == Some(QuestionId::Pins) || keep_pins && self.stage.pins.is_none() {
                let selected = self.chosen_pins();
                self.stage.pins = Some(super::mock::Pins::new(&selected, shown.balanced_top_apps));
            }
            if keep_pins {
                viewport.pins = self.stage.pins.filter(|pins| !pins.is_empty());
            } else {
                if current != Some(QuestionId::Pins) && diagnostics == 0.0 && overlay.is_none() {
                    self.stage.pins = None;
                }
                viewport.pins = self.stage.pins;
            }
            let (mock, mock_running) =
                self.mock
                    .render(host.as_ref(), &inputs, scene, viewport, now);
            running |= mock_running;
            let mock = if desktop.progress > 0.0 {
                self.desktop_preview(mock, width, desktop, cx)
            } else {
                mock
            };
            super::mock::fading_layer(mock_opacity)
                .flex()
                .items_center()
                .justify_center()
                .child(mock)
        });
        #[expect(
            clippy::needless_collect,
            reason = "the collect ends the borrow of self before the &mut self and cx calls below"
        )]
        let layers: Vec<(Overlay, bool, f32)> = self
            .stage
            .layers
            .iter()
            .map(|(k, live, m)| (*k, *live, m.value(now)))
            .collect();
        let overlays: Vec<AnyElement> = layers
            .into_iter()
            .map(|(key, live, t)| {
                let body = self.overlay_body(key, window, cx);
                let scale = LAYER_RISE + (1.0 - LAYER_RISE) * t;
                super::mock::fading_layer(t)
                    .p(px(PANE_PAD))
                    .scale(scale)
                    .when(!live, |this| this.occlude())
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(body)
                    .into_any_element()
            })
            .collect();
        if running {
            window.request_animation_frame();
        }
        div()
            .id("onboarding-stage")
            .debug_selector(|| "onboarding-stage".into())
            .relative()
            .flex_1()
            .m(px(PANE_MARGIN))
            .ml_0()
            .rounded(px(radius::sheet()))
            .bg(ink.stage)
            .border(px(1.))
            .border_color(ink.tile_border)
            .shadow(vec![shadow(ink.pane_shadow, 10., 24.)])
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(radius::sheet()))
                    .overflow_hidden()
                    .children(mock_layer)
                    .children(overlays),
            )
            .into_any_element()
    }

    fn system_preview(&self) -> AnyElement {
        let ink = self.ink();
        let extras = &self.flow.extras;
        let system = self.system;
        let set_default = extras.set_default.unwrap_or(true);
        let trial = !self.flow.redo && extras.trial.unwrap_or(false);
        let default_on = system.is_default || set_default;
        let dock = system.in_dock || (extras.dock.unwrap_or(true) && system.dock_available);
        let login = extras.login.unwrap_or(system.login_enabled);
        let chip = |on: bool, glyph: Icon, label: &'static str| {
            div()
                .h(px(34.))
                .pl(px(space::L))
                .pr(px(space::ML))
                .rounded(px(17.))
                .bg(ink.tile)
                .border(px(1.))
                .border_color(ink.tile_border)
                .flex()
                .flex_row()
                .items_center()
                .gap(px(space::M))
                .opacity(if on { 1.0 } else { 0.45 })
                .child(icon(glyph, 13., ink.title))
                .child(
                    div()
                        .text_size(px(crate::primitives::tokens::type_size::small()))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(ink.title)
                        .child(label),
                )
                .child(parts::check_ring(on, true, &ink))
        };
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(space::XXXL))
            .child(img(super::source::app_icon()).size(px(132.)))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(space::M))
                    .child(chip(
                        default_on || (!default_on && trial),
                        Icon::Globe,
                        "Default browser",
                    ))
                    .child(chip(dock, Icon::Window, "In your Dock"))
                    .child(chip(login, Icon::Plug, "Opens at login")),
            )
            .into_any_element()
    }
}

pub fn terminal_lines(command: Option<&str>, version: Option<&str>) -> Vec<String> {
    match command {
        Some(command) => vec![
            format!("$ {command} --version"),
            match version {
                Some(version) => format!("{command} {version}"),
                None => command.to_owned(),
            },
            format!("$ {command} tabs"),
        ],
        None => vec!["$ ardia tabs".to_owned()],
    }
}

impl OnboardingWindowView {
    fn terminal_commands(&self) -> Vec<String> {
        let plugins = self.official_plugins();
        let subject = self
            .plugins_step
            .current
            .as_ref()
            .and_then(|name| plugins.iter().find(|p| &p.name == name))
            .or_else(|| plugins.first());
        let linked = subject
            .map(|p| self.host.linked_programs(p.name.clone()))
            .unwrap_or_default();
        terminal_lines(
            linked.first().map(|l| l.program.as_str()),
            subject
                .and_then(|p| p.version.as_deref())
                .or_else(|| linked.first().and_then(|l| l.version.as_deref())),
        )
    }

    fn terminal_preview(&self) -> AnyElement {
        let ink = self.ink();
        let lines = self.terminal_commands();
        div()
            .w(px(320.))
            .rounded(px(radius::panel()))
            .bg(ink.card)
            .border(px(1.))
            .border_color(ink.row_border)
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(space::S))
                    .px(px(space::L))
                    .py(px(space::ML))
                    .border_b(px(1.))
                    .border_color(ink.row_border)
                    .children(
                        (0..3).map(|_| div().size(px(9.)).rounded_full().bg(ink.progress_track)),
                    ),
            )
            .child(
                div()
                    .p(px(space::L))
                    .gap(px(space::S))
                    .min_h(px(96.))
                    .flex()
                    .flex_col()
                    .children(lines.into_iter().map(|line| {
                        div()
                            .font_family(crate::look::mono_font())
                            .text_size(px(crate::primitives::tokens::type_size::small()))
                            .text_color(if line.starts_with('$') {
                                ink.title
                            } else {
                                ink.subtitle
                            })
                            .child(line)
                    })),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod frame_tests {
    use super::*;

    #[test]
    fn terminal_prepares_the_same_new_tab_that_expands_on_welcome() {
        let start = Instant::now();
        let mut stage = Stage::default();
        let home = Some(QuestionId::Default);
        let terminal = Some(QuestionId::Plugins);
        let welcome = Some(QuestionId::Outro);
        stage.aim(None, home, false, start);
        stage.aim(None, terminal, false, start);
        let turn = start + PREVIEW_SWAP / 2;
        assert_eq!(stage.new_tab.value(turn), 0.5);
        stage.aim(None, welcome, false, turn);
        assert_eq!(stage.new_tab.value(turn), 0.5);
        let end = start + PREVIEW_SWAP;
        assert_eq!(stage.new_tab.value(end), 1.0);
        assert!(!stage.aim(None, terminal, false, end));
        assert_eq!(stage.new_tab.value(end + PREVIEW_SWAP), 1.0);
        stage.aim(None, home, false, end);
        assert_eq!(stage.new_tab.value(end + PREVIEW_SWAP), 0.0);
        assert!(!stage.aim(None, terminal, true, end + PREVIEW_SWAP));
        assert_eq!(stage.new_tab.value(end + PREVIEW_SWAP), 1.0);
        assert!(stage.layers.is_empty());
    }

    #[test]
    fn welcome_opens_in_the_same_window_when_skipping_extras() {
        let start = Instant::now();
        let mut stage = Stage::default();
        let home = Some(QuestionId::Default);
        let welcome = Some(QuestionId::Outro);
        stage.aim(None, home, false, start);
        stage.aim(Overlay::of(welcome), welcome, false, start);
        let turn = start + PREVIEW_SWAP / 2;
        assert!(stage.layers.is_empty());
        assert_eq!(stage.mock_shown.value(turn), 1.0);
        assert_eq!(stage.new_tab.value(turn), 0.5);
        stage.aim(None, home, false, turn);
        assert_eq!(stage.new_tab.value(turn), 0.5);
        assert_eq!(stage.new_tab.value(turn + PREVIEW_SWAP), 0.0);
        assert!(!stage.aim(Overlay::of(welcome), welcome, true, turn + PREVIEW_SWAP));
        assert_eq!(stage.new_tab.value(turn + PREVIEW_SWAP), 1.0);
    }

    #[test]
    fn color_style_and_the_next_section_share_an_opaque_frame() {
        let start = Instant::now();
        let mut stage = Stage::default();
        for (i, id) in [
            QuestionId::Color,
            QuestionId::Style,
            QuestionId::Address,
            QuestionId::Style,
            QuestionId::Color,
            QuestionId::Style,
            QuestionId::Cmdl,
        ]
        .into_iter()
        .enumerate()
        {
            let now = start + PREVIEW_SWAP * i as u32;
            let style = id == QuestionId::Style;
            stage.aim(Overlay::of(Some(id)), Some(id), false, now);
            assert!(stage.layers.is_empty());
            for t in [now, now + PREVIEW_SWAP / 2, now + PREVIEW_SWAP] {
                assert_eq!(stage.mock_shown.value(t), 1.0);
            }
            if i > 0 {
                assert_eq!(stage.style.value(now + PREVIEW_SWAP / 2), 0.5);
            }
            assert_eq!(
                stage.style.value(now + PREVIEW_SWAP),
                if style { 1.0 } else { 0.0 }
            );
        }
    }

    #[test]
    fn diagnostics_fades_inside_the_frame_in_both_directions() {
        let start = Instant::now();
        let mut stage = Stage::default();
        for (i, id) in [
            QuestionId::Frame,
            QuestionId::Crash,
            QuestionId::Pins,
            QuestionId::Crash,
            QuestionId::Frame,
        ]
        .into_iter()
        .enumerate()
        {
            let now = start + PREVIEW_SWAP * i as u32;
            stage.aim(Overlay::of(Some(id)), Some(id), false, now);
            assert!(stage.layers.is_empty());
            assert_eq!(stage.mock_shown.value(now + PREVIEW_SWAP / 2), 1.0);
            if i > 0 {
                let mid = stage.diagnostics.value(now + PREVIEW_SWAP / 2);
                assert!(mid > 0.0 && mid < 1.0);
            }
            assert_eq!(
                stage.diagnostics.value(now + PREVIEW_SWAP),
                if id == QuestionId::Crash { 1.0 } else { 0.0 }
            );
        }
    }

    #[test]
    fn reversing_keeps_the_current_size_and_reduced_motion_settles_immediately() {
        let mut stage = Stage::default();
        let start = Instant::now();
        stage.aim(None, Some(QuestionId::Color), false, start);
        stage.aim(None, Some(QuestionId::Style), false, start);
        let turn = start + PREVIEW_SWAP / 3;
        let current = stage.style.value(turn);
        assert!(current > 0.0 && current < 1.0);
        stage.aim(None, Some(QuestionId::Color), false, turn);
        assert_eq!(stage.style.value(turn), current);
        assert!(!stage.aim(None, Some(QuestionId::Style), true, turn));
        assert_eq!(stage.style.value(turn), 1.0);
    }
}
