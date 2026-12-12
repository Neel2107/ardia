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
use crate::ntp::mark_image;
use crate::primitives::controls::shadow;
use crate::primitives::icons::{Icon, icon};
use crate::primitives::theme_bridge::hsla;
use crate::scale::px;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlay {
    Source,
    SetupBrings,
    SetupApplied,
    Default,
    Plugins,
    Outro,
}

impl Overlay {
    pub fn of(question: Option<QuestionId>) -> Option<Overlay> {
        Some(match question? {
            QuestionId::Source => Overlay::Source,
            QuestionId::Default if !cfg!(target_os = "macos") => Overlay::Default,
            QuestionId::Plugins => Overlay::Plugins,
            QuestionId::Outro => Overlay::Outro,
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
        for (motion, id, curve) in [
            (&mut self.style, QuestionId::Style, Curve::EaseInOutQuad),
            (&mut self.diagnostics, QuestionId::Crash, Curve::EaseOut),
        ] {
            let target = if question == Some(id) { 1.0 } else { 0.0 };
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
            Overlay::Outro => self.postcard(),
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
        let home = current == Some(QuestionId::Default) && overlay.is_none();
        let desktop = self.desktop_state(home, now, cx.reduce_motion());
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
            let covered = overlay.is_some() || special || home;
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
            let diagnostics = self.stage.diagnostics.value(now);
            viewport.diagnostics = (diagnostics > 0.0).then(|| (self.share(), diagnostics));
            if cfg!(target_os = "macos")
                && current == Some(QuestionId::Pins)
                && self.stage.pins.is_none()
            {
                self.warm_desktop_icons();
            }
            if current == Some(QuestionId::Pins) || home && self.stage.pins.is_none() {
                let selected = self.chosen_pins();
                self.stage.pins = Some(super::mock::Pins::new(&selected, shown.balanced_top_apps));
            }
            if home {
                viewport.pins = self.stage.pins.filter(|pins| !pins.is_empty());
            } else {
                if current != Some(QuestionId::Pins) && diagnostics == 0.0 && overlay.is_none() {
                    self.stage.pins = None;
                }
                viewport.pins = self.stage.pins;
            }
            viewport.desktop = desktop.navigation();
            let style = (viewport.style_opacity() > 0.0)
                .then(|| self.style_preview(flow_cx, window, viewport, accent));
            let (mock, mock_running) =
                self.mock
                    .render(host.as_ref(), &inputs, scene, viewport, style, now);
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

    fn postcard(&self) -> AnyElement {
        let ink = self.ink();
        let lines: Vec<String> = self.flow.picked_lines().into_iter().take(8).collect();
        let left = div()
            .flex_1()
            .min_w_0()
            .pr(px(space::XL))
            .flex()
            .flex_col()
            .gap(px(space::ML))
            .child(
                div()
                    .text_size(px(crate::primitives::tokens::type_size::display()))
                    .font_weight(FontWeight::LIGHT)
                    .italic()
                    .text_color(ink.title)
                    .child(crate::i18n::t("Hello!")),
            )
            .child(if lines.is_empty() {
                div()
                    .text_size(px(crate::primitives::tokens::type_size::small()))
                    .line_height(px(17.))
                    .text_color(ink.subtitle)
                    .child(crate::i18n::t("Glad you're here. Make yourself at home. Your tabs, bookmarks and pins are ready."))
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(space::XS))
                    .child(div().text_size(px(crate::primitives::tokens::type_size::caption())).text_color(ink.subtitle).child(crate::i18n::t("You picked:")))
                    .children(lines.into_iter().map(|line| {
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(space::S))
                            .child(div().pt(px(3.)).child(icon(Icon::Check, 8., ink.title)))
                            .child(div().flex_1().text_size(px(crate::primitives::tokens::type_size::caption())).line_height(px(crate::primitives::tokens::line_height::caption())).text_color(ink.title).child(line))
                    }))
                    .into_any_element()
            });
        let stamp = div()
            .w(px(56.))
            .h(px(66.))
            .border(px(1.))
            .border_color(ink.row_border)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(space::XS))
            .child(img(mark_image()).size(px(28.)))
            .child(
                div()
                    .text_size(px(crate::primitives::tokens::type_size::badge()))
                    .font_weight(FontWeight::BOLD)
                    .text_color(ink.progress_track)
                    .child(crate::i18n::t("WELCOME")),
            );
        div()
            .w(px(340.))
            .min_h(px(210.))
            .rotate(gpui::radians(POSTCARD_TURN.to_radians()))
            .p(px(space::XL))
            .bg(ink.card)
            .border(px(1.))
            .border_color(ink.row_border)
            .flex()
            .flex_row()
            .child(left)
            .child(div().flex_none().w(px(1.)).bg(ink.separator))
            .child(
                div()
                    .flex_none()
                    .w(px(96.))
                    .pl(px(space::XL))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .items_end()
                    .child(stamp)
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(space::L))
                            .children((0..3).map(|_| div().h(px(1.)).bg(ink.separator))),
                    ),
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

pub const POSTCARD_TURN: f32 = -3.0;
pub const STYLE_STAGE_W: f32 = 420.0;
pub const STYLE_STAGE_H: f32 = 380.0;
const STYLE_PAD: f32 = 22.0;
const STYLE_TILES_TOP: f32 = 50.0;
const STYLE_TILES_H: f32 = 84.0;
const STYLE_TILES_GAP: f32 = 14.0;
const STYLE_TILES_RADIUS: f32 = 18.0;
const STYLE_TILES_ICON: f32 = 30.0;
const STYLE_FIELD_TOP: f32 = 156.0;
const STYLE_FIELD_H: f32 = 52.0;
const STYLE_FIELD_RADIUS: f32 = 16.0;
const STYLE_BUTTONS_TOP: f32 = 232.0;
const STYLE_BUTTON: f32 = 50.0;
const STYLE_BUTTON_GAP: f32 = 12.0;
const STYLE_SUN: f32 = 72.0;
const STYLE_SUN_FROM: f32 = -90.0;
const STYLE_SUN_TO: f32 = STYLE_STAGE_W + 18.0;
const STYLE_SUN_LEG_MS: f32 = 6500.0;
const STYLE_SEA_H: f32 = 62.0;
const STYLE_SKY_BANDS: usize = 12;
const STYLE_GLINTS: [(f32, f32, f32); 3] = [
    (40.0, 18.0, 90.0),
    (190.0, 34.0, 140.0),
    (300.0, 12.0, 70.0),
];

pub fn sun_travel(elapsed_ms: f32) -> f32 {
    let leg = (elapsed_ms / STYLE_SUN_LEG_MS).rem_euclid(2.0);
    let pulse = |t: f32| -(std::f32::consts::PI * t).cos() / 2.0 + 0.5;
    if leg < 1.0 {
        pulse(leg)
    } else {
        1.0 - pulse(leg - 1.0)
    }
}

impl OnboardingWindowView {
    fn style_preview(
        &mut self,
        fcx: &super::flow::Context,
        window: &mut Window,
        viewport: super::mock::PreviewFrame,
        accent: ardia_theme::RgbaColor,
    ) -> AnyElement {
        use ardia_theme::RgbaColor;
        let style = self.flow.resolve_str("interfaceStyle", fcx);
        let hovered = match self.mock_focus.current() {
            Some(super::mock::PreviewId::StyleGlass) => Some("glass"),
            Some(super::mock::PreviewId::StyleClassic) => Some("classic"),
            _ => None,
        };
        let glass =
            crate::look::liquid_glass_available() && hovered.unwrap_or(style.as_str()) == "glass";
        let tinted = self.flow.resolve_bool("glassTintWithTheme", fcx);
        let tint = if tinted {
            self.flow.resolve_f64("glassTintAmount", fcx).unwrap_or(0.8) as f32
        } else {
            0.0
        };
        let dark = match self.flow.resolve_str("appearance", fcx).as_str() {
            "dark" => true,
            "light" => false,
            _ => crate::look::system_dark(window.appearance()),
        };
        let look = super::mock::MockLook::new(dark, accent);
        let started = *self.style_started.get_or_insert_with(motion_clock::now);
        let travel = if motion_clock::still() {
            0.5
        } else {
            window.request_animation_frame();
            sun_travel(motion_clock::since(started).as_secs_f32() * 1000.0)
        };
        let ink = if dark {
            (
                [0x0F1A2C, 0x34506E],
                0xFFB03B,
                0x2F8C78,
                0x1D5E50,
                0x2468B4,
                0x7FB4F0,
            )
        } else {
            (
                [0x6EC1F2, 0xF7CDB2],
                0xFFB627,
                0x5DBF8C,
                0x2C9867,
                0x2F95DB,
                0xBDE6FF,
            )
        };
        let col = |hex: u32| hsla(RgbaColor::hex(hex));
        let sky_top = RgbaColor::hex(ink.0[0]);
        let sky_bottom = RgbaColor::hex(ink.0[1]);
        let t = look.t;
        let face = |radius: f32, child: AnyElement| -> AnyElement {
            let base = div()
                .absolute()
                .inset_0()
                .rounded(px(radius))
                .flex()
                .flex_row()
                .items_center()
                .justify_center()
                .gap(px(space::S));
            if glass {
                let fill = crate::primitives::glass::control_glass_tint_of(
                    t.pinned_resting,
                    t.accent,
                    crate::primitives::glass::GlassState::Rest,
                    tint,
                );
                base.child(crate::primitives::glass::surface_glass(
                    fill.with_alpha(fill.a * crate::primitives::glass::CONTROL_GLASS_STRENGTH),
                    dark,
                    radius,
                ))
                .child(child)
                .into_any_element()
            } else {
                base.bg(hsla(look.card))
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded(px(radius))
                            .border(px(0.5))
                            .border_color(hsla(t.pinned_resting_stroke))
                            .bg(hsla(t.pinned_resting)),
                    )
                    .child(child)
                    .into_any_element()
            }
        };
        let host = self.host.clone();
        let sym = |name: &str, size: f32, boxed: f32| {
            crate::icon_picker::symbols::symbol(
                host.as_ref(),
                name,
                size,
                boxed,
                crate::icon_picker::symbols::SymbolWeight::Semibold,
                hsla(t.text_primary),
            )
        };
        let tile_w = (STYLE_STAGE_W - STYLE_PAD * 2.0 - STYLE_TILES_GAP * 2.0) / 3.0;
        let fav = |i: usize, size: f32| {
            let tb = super::mock::tab(i);
            div()
                .size(px(size))
                .rounded(px(size * 0.25))
                .bg(col(tb.color))
                .flex()
                .items_center()
                .justify_center()
                .child(crate::icon_picker::symbols::symbol(
                    host.as_ref(),
                    tb.icon,
                    size * 0.58,
                    size,
                    crate::icon_picker::symbols::SymbolWeight::Semibold,
                    gpui::white(),
                ))
                .into_any_element()
        };
        let at = |x: f32, y: f32, w: f32, h: f32| {
            div().absolute().left(px(x)).top(px(y)).w(px(w)).h(px(h))
        };
        let pill_x = STYLE_PAD + 3.0 * (STYLE_BUTTON + STYLE_BUTTON_GAP);
        let corner = ardia_theme::layout::DEFAULT_WINDOW_CORNER_RADIUS * viewport.scale;
        let border = 0.5;
        let inner_corner = px(corner - border);
        let sky = div()
            .absolute()
            .inset_0()
            .bottom(px(STYLE_SEA_H))
            .rounded_t(inner_corner)
            .overflow_hidden()
            .bg(hsla(sky_top))
            .children((0..STYLE_SKY_BANDS - 1).map(|i| {
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .top(px(
                        (i + 1) as f32 / STYLE_SKY_BANDS as f32 * (viewport.height - STYLE_SEA_H)
                    ))
                    .bg(hsla(sky_top.mix(
                        sky_bottom,
                        (i + 1) as f32 / (STYLE_SKY_BANDS - 1) as f32,
                    )))
            }))
            .child(
                div()
                    .absolute()
                    .left(px(STYLE_SUN_FROM + (STYLE_SUN_TO - STYLE_SUN_FROM) * travel))
                    .top(px(STYLE_TILES_TOP + (STYLE_TILES_H - STYLE_SUN) / 2.0))
                    .size(px(STYLE_SUN))
                    .rounded_full()
                    .bg(col(ink.1)),
            )
            .child(
                div()
                    .absolute()
                    .left(px(150.))
                    .top(px(196.))
                    .size(px(560.))
                    .rounded_full()
                    .bg(col(ink.2)),
            )
            .child(
                div()
                    .absolute()
                    .left(px(-240.))
                    .top(px(262.))
                    .size(px(520.))
                    .rounded_full()
                    .bg(col(ink.3)),
            );
        let sea = div()
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .h(px(STYLE_SEA_H))
            .rounded_b(inner_corner)
            .bg(col(ink.4))
            .children(STYLE_GLINTS.map(|(x, y, w)| {
                div()
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .w(px(w))
                    .h(px(3.))
                    .rounded(px(1.5))
                    .bg(col(ink.5))
            }));
        let surfaces = at(
            (viewport.width - STYLE_STAGE_W) * 0.5,
            (viewport.height - STYLE_STAGE_H) * 0.5,
            STYLE_STAGE_W,
            STYLE_STAGE_H,
        )
        .children((0..3).map(|i| {
            at(
                STYLE_PAD + i as f32 * (tile_w + STYLE_TILES_GAP),
                STYLE_TILES_TOP,
                tile_w,
                STYLE_TILES_H,
            )
            .child(face(STYLE_TILES_RADIUS, fav(i + 1, STYLE_TILES_ICON)))
        }))
        .child(
            at(
                STYLE_PAD,
                STYLE_FIELD_TOP,
                STYLE_STAGE_W - STYLE_PAD * 2.0,
                STYLE_FIELD_H,
            )
            .child(face(
                STYLE_FIELD_RADIUS,
                div()
                    .flex_1()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(space::M))
                    .px(px(space::L))
                    .child(fav(0, 20.))
                    .child(
                        div()
                            .text_size(px(crate::primitives::tokens::type_size::large()))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(hsla(t.text_primary))
                            .child(super::mock::tab(0).host),
                    )
                    .into_any_element(),
            )),
        )
        .children(
            ["chevron.left", "chevron.right", "arrow.clockwise"]
                .into_iter()
                .enumerate()
                .map(|(i, name)| {
                    at(
                        STYLE_PAD + i as f32 * (STYLE_BUTTON + STYLE_BUTTON_GAP),
                        STYLE_BUTTONS_TOP,
                        STYLE_BUTTON,
                        STYLE_BUTTON,
                    )
                    .child(face(STYLE_BUTTON / 2.0, sym(name, 17., 22.)))
                }),
        )
        .child(
            at(
                pill_x,
                STYLE_BUTTONS_TOP,
                STYLE_STAGE_W - STYLE_PAD - pill_x,
                STYLE_BUTTON,
            )
            .child(face(
                STYLE_BUTTON / 2.0,
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(space::S))
                    .child(sym("plus", 15., 20.))
                    .child(
                        div()
                            .text_size(px(crate::primitives::tokens::type_size::large()))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(hsla(t.text_primary))
                            .child(crate::i18n::t("New Tab")),
                    )
                    .into_any_element(),
            )),
        );
        div()
            .id("onboarding-style-preview")
            .absolute()
            .inset_0()
            .child(sky)
            .child(sea)
            .child(surfaces)
            .into_any_element()
    }

    fn terminal_preview(&self) -> AnyElement {
        let ink = self.ink();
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
        let lines = terminal_lines(
            linked.first().map(|l| l.program.as_str()),
            subject
                .and_then(|p| p.version.as_deref())
                .or_else(|| linked.first().and_then(|l| l.version.as_deref())),
        );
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
