use super::super::{mock, source};
use super::*;
use crate::primitives::a11y::Accessible;
use gpui::{Div, Image, ImageFormat};
use std::sync::{Arc, OnceLock};

const WIDTH: f32 = 760.0;
const HEIGHT: f32 = WIDTH / MOCK_ASPECT;
const OPEN: Duration = Duration::from_millis(220);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Destination {
    Ardia,
    Trial,
    Current,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Choices {
    links: Destination,
    dock: bool,
    login: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Start,
    Link,
    Quit,
    Launch,
    Login,
}

#[derive(Clone, Debug)]
pub(super) struct Desktop {
    choices: Option<Choices>,
    action: Action,
    reveal: Motion,
    window: Motion,
    pin: Motion,
    signing_in: Option<Instant>,
}

impl Default for Desktop {
    fn default() -> Self {
        Self {
            choices: None,
            action: Action::Start,
            reveal: Motion::rest(0.0),
            window: Motion::rest(1.0),
            pin: Motion::rest(0.0),
            signing_in: None,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Frame {
    pub progress: f32,
    pub running: bool,
    open: f32,
    pinned: f32,
    action: Action,
    choices: Choices,
    signing_in: bool,
}

impl Frame {
    fn other_browser(self) -> bool {
        self.action == Action::Link && self.choices.links == Destination::Current
    }

    pub(super) fn article(self) -> Option<mock::Article> {
        (self.progress > 0.0 && self.action != Action::Link).then_some(mock::Article {
            title: "A weekend in the hills",
            byline: "Mara Lindqvist · 4 min read",
            body: "We followed the old footpath past the last few houses. By noon the whole valley was spread out below us.",
            hero: mock::TRIP.hero,
            ..mock::NOTES
        })
    }

    fn caption(self) -> &'static str {
        match self.action {
            Action::Start => "Click Maya’s link to see where it opens.",
            Action::Link => match self.choices.links {
                Destination::Ardia => "Maya’s link opens in Ardia.",
                Destination::Trial => "Links open in Ardia during your seven-day trial.",
                Destination::Current => "Maya’s link opens in your current browser.",
            },
            Action::Quit if self.choices.dock => {
                "Ardia stays in the Dock after you quit. Click it to reopen."
            }
            Action::Quit => "After you quit, Ardia leaves the Dock.",
            Action::Launch => "Ardia opens from the Dock.",
            Action::Login if self.signing_in => "Signing in…",
            Action::Login if self.choices.login => "Ardia opens automatically when you sign in.",
            Action::Login => "When you sign in, Ardia stays closed.",
        }
    }
}

fn aim(motion: &mut Motion, show: bool, duration: Duration, still: bool, now: Instant) {
    let target = if show { 1.0 } else { 0.0 };
    if still {
        motion.snap(target);
    } else if motion.target() != target {
        motion.go(target, duration, Curve::EaseInOutQuad, now);
    }
}

impl Desktop {
    fn show(&mut self, action: Action, now: Instant) {
        self.action = action;
        self.signing_in = (action == Action::Login).then_some(now);
    }

    fn update(&mut self, home: bool, choices: Choices, now: Instant, still: bool) -> Frame {
        aim(&mut self.reveal, home, PREVIEW_SWAP, still, now);
        let progress = self.reveal.value(now);
        if home {
            match self.choices {
                None => {
                    self.show(Action::Start, now);
                    self.pin.snap(if choices.dock { 1.0 } else { 0.0 });
                }
                Some(old) if old.login != choices.login => self.show(Action::Login, now),
                Some(old) if old.dock != choices.dock => self.show(Action::Quit, now),
                Some(old) if old.links != choices.links => self.show(Action::Link, now),
                _ => {}
            }
            self.choices = Some(choices);
        } else if progress == 0.0 {
            self.choices = None;
            self.signing_in = None;
        }
        let choices = self.choices.unwrap_or(choices);
        if still
            || self
                .signing_in
                .is_some_and(|at| now.saturating_duration_since(at) >= Duration::from_millis(460))
        {
            self.signing_in = None;
        }
        let open = match self.action {
            Action::Quit => false,
            Action::Login => choices.login && self.signing_in.is_none(),
            _ => true,
        };
        aim(&mut self.window, !home || open, OPEN, still, now);
        aim(&mut self.pin, choices.dock, OPEN, still, now);
        Frame {
            progress,
            open: self.window.value(now),
            pinned: self.pin.value(now),
            action: self.action,
            choices,
            signing_in: self.signing_in.is_some(),
            running: self.signing_in.is_some()
                || [self.window, self.reveal, self.pin]
                    .iter()
                    .any(|m| m.running(now)),
        }
    }
}

fn wallpaper() -> Arc<Image> {
    static WALL: OnceLock<Arc<Image>> = OnceLock::new();
    WALL.get_or_init(|| {
        Arc::new(Image::from_bytes(
            ImageFormat::Svg,
            include_bytes!("../../../assets/onboarding/desktop.svg").to_vec(),
        ))
    })
    .clone()
}

fn at(x: f32, y: f32, w: f32, h: f32) -> Div {
    div().absolute().left(px(x)).top(px(y)).w(px(w)).h(px(h))
}

fn text(label: &'static str, size: f32, weight: FontWeight) -> Div {
    div()
        .text_size(px(size))
        .line_height(px(size * 1.3))
        .font_weight(weight)
        .whitespace_nowrap()
        .child(label)
}

impl OnboardingWindowView {
    pub(super) fn desktop_state(&mut self, home: bool, now: Instant, still: bool) -> Frame {
        let extras = &self.flow.extras;
        let system = self.system;
        let links = if system.is_default || extras.set_default.unwrap_or(true) {
            Destination::Ardia
        } else if !self.flow.redo && extras.trial.unwrap_or(false) {
            Destination::Trial
        } else {
            Destination::Current
        };
        let choices = Choices {
            links,
            dock: system.in_dock || (system.dock_available && extras.dock.unwrap_or(true)),
            login: extras.login.unwrap_or(system.login_enabled),
        };
        self.stage.desktop.update(home, choices, now, still)
    }

    fn demo_click(&self, action: Action, cx: &mut Context<Self>) -> parts::Click {
        self.listen(cx, move |this, _, cx| {
            this.stage.desktop.show(action, motion_clock::now());
            cx.notify();
        })
    }

    fn desktop_icon(&self, path: &'static str, size: f32) -> AnyElement {
        if let Some(image) = self.host.file_icon(path, 64.0) {
            img(image).size(px(size)).into_any_element()
        } else {
            div().size(px(size)).into_any_element()
        }
    }

    fn preview_message(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        at(500., 74., 240., 88.)
            .id("onboarding-preview-link")
            .a11y_button("Preview opening Maya’s link")
            .debug_selector(|| "onboarding-preview-link".into())
            .rounded(px(19.))
            .bg(gpui::rgba(0x22222AF5))
            .border(px(1.))
            .border_color(gpui::rgba(0xffffff37))
            .shadow(vec![shadow(gpui::rgba(0x00000040).into(), 7., 22.)])
            .flex()
            .items_center()
            .gap(px(9.))
            .px(px(12.))
            .cursor_pointer()
            .hover(|this| this.bg(gpui::rgb(0x383741)))
            .on_click(self.demo_click(Action::Link, cx))
            .child(self.desktop_icon("/System/Applications/Messages.app", 44.))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(text("Maya", 15., FontWeight::SEMIBOLD))
                            .child(
                                text("now", 12., FontWeight::NORMAL)
                                    .text_color(gpui::rgb(0xbabac1)),
                            ),
                    )
                    .child(text("Saturday’s hike?", 14., FontWeight::NORMAL))
                    .child(
                        text("fieldnotes.blog/coast", 14., FontWeight::MEDIUM)
                            .text_color(gpui::rgb(0x98caff))
                            .underline(),
                    ),
            )
    }

    fn preview_dock(&self, frame: Frame, cx: &mut Context<Self>) -> Div {
        let running = frame.open > 0.5 && !frame.other_browser();
        let temporary = !frame.choices.dock && running && frame.action != Action::Quit;
        let width = 14.0 + 7.0 * 50.0 + if temporary { 60. } else { 50.0 * frame.pinned };
        let icon = div()
            .id("onboarding-preview-launch")
            .a11y_button("Preview opening Ardia from the Dock")
            .debug_selector(|| "onboarding-preview-launch".into())
            .relative()
            .size(px(50.))
            .cursor_pointer()
            .on_click(self.demo_click(Action::Launch, cx))
            .child(img(source::app_icon()).size(px(50.)))
            .when(running, |el| {
                el.child(at(23., 49., 4., 4.).rounded_full().bg(gpui::white()))
            });
        at((WIDTH - width) * 0.5, HEIGHT - 79., width, 66.)
            .rounded(px(20.))
            .bg(gpui::rgba(0xeeeeee47))
            .border(px(1.))
            .border_color(gpui::rgba(0xffffff60))
            .shadow(vec![shadow(gpui::rgba(0x00000035).into(), 5., 16.)])
            .flex()
            .items_center()
            .justify_center()
            .child(self.desktop_icon("/System/Library/CoreServices/Finder.app", 50.))
            .when(!temporary && frame.pinned > 0., |el| {
                el.child(
                    div()
                        .w(px(50. * frame.pinned))
                        .h(px(50.))
                        .opacity(frame.pinned)
                        .child(icon),
                )
            })
            .children(
                [
                    "/System/Applications/Mail.app",
                    "/System/Applications/Messages.app",
                    "/System/Applications/Maps.app",
                    "/System/Applications/Photos.app",
                    "/System/Applications/Music.app",
                    "/System/Applications/Notes.app",
                ]
                .map(|path| self.desktop_icon(path, 50.)),
            )
            .when(temporary, |el| {
                el.child(
                    div()
                        .w(px(1.))
                        .h(px(34.))
                        .mx(px(4.))
                        .bg(gpui::rgba(0xffffff55)),
                )
                .child(
                    div()
                        .id("onboarding-preview-running")
                        .cursor_pointer()
                        .on_click(self.demo_click(Action::Launch, cx))
                        .child(img(source::app_icon()).size(px(50.))),
                )
            })
    }

    pub(super) fn desktop_preview(
        &self,
        browser: AnyElement,
        width: f32,
        frame: Frame,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let t = frame.progress;
        let scale = width / WIDTH;
        let ink = self.ink();
        let app = if frame.open < 0.5 {
            "Finder"
        } else if frame.other_browser() {
            "Current browser"
        } else {
            "Ardia"
        };
        let layer = || {
            div()
                .absolute()
                .inset_0()
                .opacity_group()
                .opacity(t)
                .text_color(gpui::white())
        };
        let menu = at(16., 0., WIDTH - 32., 30.)
            .flex()
            .items_center()
            .gap(px(18.))
            .child(text("", 16., FontWeight::MEDIUM))
            .child(text(app, 13., FontWeight::BOLD))
            .children(
                ["File", "Edit", "View", "Window"].map(|name| text(name, 12., FontWeight::MEDIUM)),
            )
            .child(div().flex_1())
            .child(text("Sun 13 Dec   9:00 AM", 12., FontWeight::MEDIUM));
        div()
            .relative()
            .flex_none()
            .w(px(width))
            .h(px(width / MOCK_ASPECT))
            .child(
                at(
                    (width - WIDTH) * 0.5,
                    (width / MOCK_ASPECT - HEIGHT) * 0.5,
                    WIDTH,
                    HEIGHT,
                )
                .scale(scale)
                .child(layer().child(img(wallpaper()).size_full()).child(menu)),
            )
            .child(
                at(
                    -75. * scale * t,
                    (-10. * t + 20. * (1. - frame.open)) * scale,
                    width,
                    width / MOCK_ASPECT,
                )
                .flex()
                .items_center()
                .justify_center()
                .scale(1.0 - 0.29 * t)
                .opacity_group()
                .opacity(frame.open)
                .child(browser),
            )
            .child(
                at(
                    (width - WIDTH) * 0.5,
                    (width / MOCK_ASPECT - HEIGHT) * 0.5,
                    WIDTH,
                    HEIGHT,
                )
                .scale(scale)
                .child(
                    layer()
                        .child(self.preview_message(cx))
                        .child(self.preview_dock(frame, cx))
                        .child(
                            at(4., HEIGHT + 13., WIDTH - 8., 22.)
                                .text_color(ink.subtitle)
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(text(frame.caption(), 14., FontWeight::NORMAL))
                                .child(
                                    div()
                                        .id("onboarding-replay-login")
                                        .a11y_button("Replay sign-in")
                                        .debug_selector(|| "onboarding-replay-login".into())
                                        .cursor_pointer()
                                        .on_click(self.demo_click(Action::Login, cx))
                                        .hover(|el| el.text_color(ink.title))
                                        .child(text("↻  Replay sign-in", 14., FontWeight::MEDIUM)),
                                ),
                        ),
                ),
            )
            .into_any_element()
    }
}
