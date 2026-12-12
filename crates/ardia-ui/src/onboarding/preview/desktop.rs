use super::super::{mock, source};
use super::*;
use crate::primitives::a11y::Accessible;
use gpui::{Div, Image, ImageFormat};
use std::sync::{Arc, OnceLock};

const FINDER: &str = "/System/Library/CoreServices/Finder.app";
const MESSAGES: &str = "/System/Applications/Messages.app";
const DOCK_APPS: [&str; 6] = [
    "/System/Applications/Mail.app",
    MESSAGES,
    "/System/Applications/Maps.app",
    "/System/Applications/Photos.app",
    "/System/Applications/Music.app",
    "/System/Applications/Notes.app",
];

const WIDTH: f32 = 760.0;
const HEIGHT: f32 = WIDTH / MOCK_ASPECT;
const DOCK_MOVE: Duration = Duration::from_millis(560);
const MAGNIFY: Duration = Duration::from_millis(145);
const ICON: f32 = 50.0;
const DOCK_PAD: f32 = 7.0;
const LOAD_LINK: Duration = Duration::from_millis(650);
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
    Launch,
    Login,
}

#[derive(Clone, Debug)]
pub(super) struct Desktop {
    choices: Option<Choices>,
    action: Action,
    reveal: Motion,
    window: Motion,
    link: Motion,
    pin: Motion,
    pointer: Motion,
    zoom: Motion,
    signing_in: Option<Instant>,
    dock_caption: bool,
}

impl Default for Desktop {
    fn default() -> Self {
        Self {
            choices: None,
            action: Action::Start,
            reveal: Motion::rest(0.0),
            window: Motion::rest(1.0),
            link: Motion::rest(1.0),
            pin: Motion::rest(0.0),
            pointer: Motion::rest(0.0),
            zoom: Motion::rest(0.0),
            signing_in: None,
            dock_caption: false,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Frame {
    pub progress: f32,
    pub running: bool,
    open: f32,
    loaded: f32,
    pinned: f32,
    pointer: f32,
    zoom: f32,
    action: Action,
    choices: Choices,
    signing_in: bool,
    dock_caption: bool,
}

impl Frame {
    fn other_browser(self) -> bool {
        self.action == Action::Link && self.choices.links == Destination::Current
    }

    pub(super) fn navigation(self) -> Option<mock::Navigation> {
        (self.progress > 0.0 && self.action == Action::Link).then_some(mock::Navigation {
            progress: self.loaded,
            article: mock::Article {
                title: "A weekend in the hills",
                byline: "Mara Lindqvist · 4 min read",
                body: "We followed the old footpath past the last few houses. By noon the whole valley was spread out below us.",
                hero: mock::TRIP.hero,
                ..mock::NOTES
            },
        })
    }

    fn caption(self) -> &'static str {
        if self.dock_caption {
            return if self.choices.dock {
                "Ardia stays in the Dock after you quit."
            } else {
                "Ardia appears in the Dock only while it’s running."
            };
        }
        match self.action {
            Action::Start => match self.choices.links {
                Destination::Ardia => "Click Maya’s link to open it in Ardia.",
                Destination::Trial => "During the trial, Maya’s link will open in Ardia.",
                Destination::Current => "Click Maya’s link to open it in your current browser.",
            },
            Action::Link if self.loaded < 1.0 && self.other_browser() => {
                "Opening in your current browser…"
            }
            Action::Link if self.loaded < 1.0 => "Opening in Ardia…",
            Action::Link => match self.choices.links {
                Destination::Ardia => "Maya’s link opened in Ardia.",
                Destination::Trial => "Maya’s link opened in Ardia during your trial.",
                Destination::Current => "Maya’s link opened in your current browser.",
            },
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
    fn point_at(&mut self, x: f32, now: Instant) {
        if self.zoom.value(now) == 0.0 {
            self.pointer.snap(x);
        } else if self.pointer.target() != x {
            self.pointer
                .go(x, Duration::from_millis(70), Curve::EaseOut, now);
        }
        aim(&mut self.zoom, true, MAGNIFY, false, now);
    }

    fn show(&mut self, action: Action, now: Instant) {
        self.action = action;
        if action == Action::Link {
            self.link.snap(0.0);
            self.link.go(1.0, LOAD_LINK, Curve::Linear, now);
        } else {
            self.link.snap(1.0);
        }
        self.dock_caption = false;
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
                Some(old) if old.dock != choices.dock => self.dock_caption = true,
                Some(old) if old.links != choices.links => self.show(Action::Start, now),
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
            Action::Login => choices.login && self.signing_in.is_none(),
            _ => true,
        };
        aim(&mut self.window, !home || open, OPEN, still, now);
        if !home || still {
            self.link.snap(1.0);
            self.zoom.snap(0.0);
            self.pointer.snap(0.0);
        }
        let target = if choices.dock { 1.0 } else { 0.0 };
        if still {
            self.pin.snap(target);
        } else if self.pin.target() != target {
            let remaining = (target - self.pin.value(now)).abs();
            self.pin.go(
                target,
                DOCK_MOVE.mul_f32(remaining.sqrt()),
                Curve::DockSlide,
                now,
            );
        }
        Frame {
            progress,
            open: self.window.value(now),
            loaded: self.link.value(now),
            pinned: self.pin.value(now),
            pointer: self.pointer.value(now),
            zoom: self.zoom.value(now),
            action: self.action,
            choices,
            signing_in: self.signing_in.is_some(),
            dock_caption: self.dock_caption,
            running: self.signing_in.is_some()
                || [
                    self.window,
                    self.link,
                    self.reveal,
                    self.pin,
                    self.pointer,
                    self.zoom,
                ]
                .iter()
                .any(|m| m.running(now)),
        }
    }
}

#[derive(Clone, Copy)]
struct DockIcon {
    x: f32,
    side: f32,
}

impl DockIcon {
    fn tile(self) -> Div {
        at(self.x, 8.0 + ICON - self.side, self.side, self.side)
    }
}

struct DockLayout {
    width: f32,
    visibility: f32,
    separator: f32,
    position: f32,
    pointer: f32,
    zoom: f32,
}

impl DockLayout {
    fn new(frame: Frame) -> Self {
        let pinned = frame.pinned;
        let running = if frame.other_browser() {
            0.0
        } else {
            frame.open
        };
        let temporary = (1.0 - pinned) * running;
        let visibility = pinned + temporary;
        let separator = temporary * 10.0;
        Self {
            width: 2.0 * DOCK_PAD + (1.0 + DOCK_APPS.len() as f32 + visibility) * ICON + separator,
            visibility,
            separator,
            pointer: frame.pointer,
            zoom: frame.zoom,
            position: if visibility > 0.0 {
                temporary / visibility
            } else {
                0.0
            },
        }
    }

    fn edge(&self, x: f32) -> f32 {
        let radius = 2.25 * ICON;
        let limit = self.width * 0.5 - DOCK_PAD - ICON * 0.5;
        let offset = x - self.width * 0.5 - self.pointer.clamp(-limit, limit);
        let t = (offset / radius).clamp(-1.0, 1.0);
        let wave = t + (std::f32::consts::PI * t).sin() / std::f32::consts::PI;
        x + 0.26 * self.zoom * radius * wave
    }

    fn icon(&self, x: f32) -> DockIcon {
        DockIcon {
            x: self.edge(x) - self.edge(0.0),
            side: self.edge(x + ICON) - self.edge(x),
        }
    }

    fn drag(&self) -> f32 {
        let progress = self.position.min(1.0 - self.position) * 6.0;
        Curve::EaseInOutQuad.apply(progress) * self.visibility
    }

    fn ardia(&self) -> DockIcon {
        let travel = self.position * DOCK_APPS.len() as f32 * ICON + self.separator;
        let mut icon = self.icon(DOCK_PAD + ICON + travel);
        let extra = 0.16 * ICON * self.drag();
        icon.x -= extra * 0.5;
        icon.side += extra;
        icon
    }

    fn app(&self, index: usize) -> DockIcon {
        let span = 2.5;
        let travel = self.position * (DOCK_APPS.len() as f32 + span - 1.0);
        let shift = Curve::EaseInOutQuad.apply((index as f32 + span - travel) / span);
        self.icon(DOCK_PAD + (index as f32 + 1.0 + shift * self.visibility) * ICON)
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

    pub(super) fn warm_desktop_icons(&self) {
        for path in std::iter::once(FINDER).chain(DOCK_APPS) {
            self.host.file_icon(path, 64.0);
        }
    }

    fn desktop_icon(&self, path: &'static str, size: f32) -> AnyElement {
        if let Some(image) = self.host.file_icon(path, 64.0) {
            img(image).size(px(size)).into_any_element()
        } else {
            div().size(px(size)).into_any_element()
        }
    }

    fn preview_message(&self, frame: Frame, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let message = match frame.choices.links {
            _ if frame.loaded >= 1.0 => "Saturday’s hike?",
            Destination::Current => "Opening link…",
            Destination::Ardia | Destination::Trial => "Opening in Ardia…",
        };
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
            .active(|this| this.bg(gpui::rgb(0x494956)))
            .on_click(self.demo_click(Action::Link, cx))
            .child(self.desktop_icon(MESSAGES, 44.))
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
                    .child(text(message, 14., FontWeight::NORMAL))
                    .child(
                        text("fieldnotes.blog/hills", 14., FontWeight::MEDIUM)
                            .text_color(gpui::rgb(0x98caff))
                            .underline(),
                    ),
            )
    }

    fn preview_dock(
        &self,
        frame: Frame,
        scale: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let dock = DockLayout::new(frame);
        let left = dock.edge(0.0);
        let width = dock.edge(dock.width) - left;
        let app = |icon: DockIcon, path| icon.tile().child(self.desktop_icon(path, icon.side));
        at((WIDTH - dock.width) * 0.5 + left, HEIGHT - 79., width, 66.)
            .id("onboarding-preview-dock")
            .on_mouse_move(
                cx.listener(move |this, event: &gpui::MouseMoveEvent, window, cx| {
                    if cx.reduce_motion() || scale <= 0.0 {
                        return;
                    }
                    let center = (crate::scale::points(window.viewport_size().width)
                        + parts::COLUMN
                        - PANE_MARGIN)
                        * 0.5;
                    let x = (crate::scale::points(event.position.x) - center) / scale;
                    this.stage.desktop.point_at(x, motion_clock::now());
                    cx.notify();
                }),
            )
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                if !hovered {
                    aim(
                        &mut this.stage.desktop.zoom,
                        false,
                        MAGNIFY,
                        cx.reduce_motion(),
                        motion_clock::now(),
                    );
                    cx.notify();
                }
            }))
            .rounded(px(20.))
            .bg(gpui::rgba(0xeeeeee47))
            .border(px(1.))
            .border_color(gpui::rgba(0xffffff60))
            .shadow(vec![shadow(gpui::rgba(0x00000035).into(), 5., 16.)])
            .child(app(dock.icon(DOCK_PAD), FINDER))
            .children(
                DOCK_APPS
                    .into_iter()
                    .enumerate()
                    .map(|(index, path)| app(dock.app(index), path)),
            )
            .when(dock.separator > 0., |el| {
                let end = dock.app(DOCK_APPS.len() - 1);
                el.child(
                    at(end.x + end.side + dock.separator * 0.5, 16., 1., 34.)
                        .opacity(dock.separator / 10.0)
                        .bg(gpui::rgba(0xffffff55)),
                )
            })
            .when(dock.visibility > 0., |el| {
                let icon = dock.ardia();
                el.child(
                    icon.tile()
                        .id("onboarding-preview-launch")
                        .a11y_button("Preview opening Ardia from the Dock")
                        .debug_selector(|| "onboarding-preview-launch".into())
                        .opacity(dock.visibility)
                        .cursor_pointer()
                        .on_click(self.demo_click(Action::Launch, cx))
                        .child(img(source::app_icon()).size(px(icon.side)))
                        .when(frame.open > 0.0 && !frame.other_browser(), |el| {
                            el.child(
                                at(icon.side * 0.5 - 2., icon.side - 1., 4., 4.)
                                    .rounded_full()
                                    .opacity(frame.open * (1.0 - dock.drag()))
                                    .bg(self.ink().title),
                            )
                        }),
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
        let desktop_scale = scale * (0.9 + 0.1 * t);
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
            .child(text("9:00 AM", 12., FontWeight::MEDIUM));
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
                .scale(desktop_scale)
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
                .scale(desktop_scale)
                .child(
                    layer()
                        .child(self.preview_message(frame, cx))
                        .child(self.preview_dock(frame, desktop_scale, cx))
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

#[cfg(test)]
mod tests {
    use super::*;

    const CHOICES: Choices = Choices {
        links: Destination::Ardia,
        dock: true,
        login: false,
    };

    #[test]
    fn the_desktop_reverses_in_place_and_preserves_the_page_until_a_link_opens() {
        let mut desktop = Desktop::default();
        let start = Instant::now();
        desktop.update(true, CHOICES, start, false);
        let turn = start + PREVIEW_SWAP / 2;
        let entering = desktop.update(true, CHOICES, turn, false);
        assert_eq!(entering.progress, 0.5);
        assert!(entering.navigation().is_none());
        let leaving = desktop.update(false, CHOICES, turn, false);
        assert_eq!(leaving.progress, entering.progress);
        let returned = desktop.update(false, CHOICES, turn + PREVIEW_SWAP, false);
        assert_eq!(returned.progress, 0.0);
        assert!(!returned.running);
    }

    #[test]
    fn clicking_the_message_restarts_navigation_during_and_after_loading() {
        let mut desktop = Desktop::default();
        let start = Instant::now();
        desktop.update(true, CHOICES, start, true);
        for now in [start, start + LOAD_LINK / 2, start + LOAD_LINK * 2] {
            desktop.show(Action::Link, now);
            let clicked = desktop.update(true, CHOICES, now, false);
            assert_eq!(clicked.navigation().unwrap().progress, 0.0);
            assert_eq!(clicked.caption(), "Opening in Ardia…");
            let loading = desktop.update(true, CHOICES, now + LOAD_LINK / 2, false);
            assert!(loading.running);
            assert_eq!(loading.navigation().unwrap().progress, 0.5);
        }
        let end = start + LOAD_LINK * 3;
        let opened = desktop.update(true, CHOICES, end, false);
        assert!(!opened.running);
        assert_eq!(opened.navigation().unwrap().progress, 1.0);
        assert_eq!(opened.caption(), "Maya’s link opened in Ardia.");
        let changed = desktop.update(
            true,
            Choices {
                links: Destination::Current,
                ..CHOICES
            },
            end,
            false,
        );
        assert!(changed.navigation().is_none());
        assert!(!changed.running);
    }

    #[test]
    fn simulated_links_respect_the_default_and_trial_with_reduced_motion() {
        let mut desktop = Desktop::default();
        let now = Instant::now();
        desktop.update(true, CHOICES, now, true);
        for links in [Destination::Ardia, Destination::Trial, Destination::Current] {
            let choices = Choices { links, ..CHOICES };
            let ready = desktop.update(true, choices, now, true);
            assert!(ready.navigation().is_none());
            desktop.show(Action::Link, now);
            let frame = desktop.update(true, choices, now, true);
            assert_eq!(frame.other_browser(), links == Destination::Current);
            assert!(frame.navigation().is_some());
            assert!(!frame.running);
        }
    }

    #[test]
    fn the_running_icon_crosses_the_dock_once_and_can_reverse_in_place() {
        let mut desktop = Desktop::default();
        let now = Instant::now();
        let unpinned = Choices {
            dock: false,
            ..CHOICES
        };
        desktop.update(true, unpinned, now, true);
        desktop.show(Action::Link, now);
        let mut previous = f32::INFINITY;
        let mut last_slots = [0.0; DOCK_APPS.len()];
        for step in 0..=60 {
            let frame = desktop.update(true, CHOICES, now + DOCK_MOVE * step / 60, false);
            assert_eq!(frame.open, 1.0);
            assert!(frame.navigation().is_some());
            let dock = DockLayout::new(frame);
            let DockIcon { x, side } = dock.ardia();
            assert_eq!(dock.visibility, 1.0);
            assert!(x < previous);
            if step == 0 {
                assert!(x > dock.app(DOCK_APPS.len() - 1).x + ICON);
            } else if step == 30 {
                assert!(side > ICON && side < ICON * 1.2);
            } else if step == 60 {
                assert_eq!((x, side), (DOCK_PAD + ICON, ICON));
            }
            for (index, last) in last_slots.iter_mut().enumerate() {
                let next = dock.app(index).x;
                assert!(next >= *last);
                *last = next;
            }
            previous = x;
        }
        let start = now + DOCK_MOVE;
        desktop.update(true, unpinned, start, false);
        let turn = start + DOCK_MOVE / 2;
        let outgoing = desktop.update(true, unpinned, turn, false);
        let incoming = desktop.update(true, CHOICES, turn, false);
        assert_eq!(outgoing.pinned, incoming.pinned);
        assert!((incoming.pinned - 0.5).abs() < 0.001);
        let still = desktop.update(true, unpinned, turn, true);
        assert_eq!(still.pinned, 0.0);
        assert!(!still.running);
    }

    #[test]
    fn dock_magnification_follows_the_pointer_without_overlapping_neighbors() {
        let mut desktop = Desktop::default();
        let now = Instant::now();
        let rest = desktop.update(true, CHOICES, now, true);
        let dock = DockLayout::new(rest);
        let center = dock.ardia().x + ICON * 0.5 - dock.width * 0.5;
        desktop.point_at(center, now);
        let mid = desktop.update(true, CHOICES, now + MAGNIFY / 2, false);
        let focused = desktop.update(true, CHOICES, now + MAGNIFY, false);
        let zoomed = DockLayout::new(focused);
        assert!(DockLayout::new(mid).ardia().side > ICON);
        assert!(zoomed.ardia().side > zoomed.app(0).side);
        assert!(zoomed.app(0).side > zoomed.app(1).side);
        for x in -230..=230 {
            let dock = DockLayout::new(Frame {
                pointer: x as f32,
                ..focused
            });
            let mut previous = dock.icon(DOCK_PAD);
            for icon in
                std::iter::once(dock.ardia()).chain((0..DOCK_APPS.len()).map(|i| dock.app(i)))
            {
                assert!(icon.x + 0.001 >= previous.x + previous.side);
                previous = icon;
            }
        }
        desktop.point_at(-center, now + MAGNIFY);
        let moved = desktop.update(true, CHOICES, now + MAGNIFY * 2, false);
        assert!(DockLayout::new(moved).app(4).side > zoomed.app(4).side);
        let still = desktop.update(true, CHOICES, now + MAGNIFY * 2, true);
        assert_eq!(still.zoom, 0.0);
        assert!(!still.running);
    }

    #[test]
    fn the_dock_and_login_choices_are_independent_while_ardia_is_closed() {
        let mut desktop = Desktop::default();
        let now = Instant::now();
        desktop.update(true, CHOICES, now, true);
        desktop.show(Action::Login, now);
        let unpinned = Choices {
            dock: false,
            ..CHOICES
        };
        desktop.update(true, unpinned, now, true);
        let start = now + DOCK_MOVE;
        let closed = desktop.update(true, unpinned, start, false);
        assert_eq!((closed.open, closed.pinned), (0.0, 0.0));
        let pinned = desktop.update(true, CHOICES, start, true);
        assert_eq!((pinned.open, pinned.pinned), (0.0, 1.0));
        desktop.show(Action::Launch, start);
        assert_eq!(desktop.update(true, CHOICES, start, true).open, 1.0);
        let login = Choices {
            login: true,
            ..CHOICES
        };
        let start = now + OPEN * 2;
        desktop.update(true, login, start, false);
        let waiting = desktop.update(true, login, start + OPEN, false);
        assert!(waiting.signing_in && waiting.running);
        assert_eq!(waiting.open, 0.0);
        let signed_in = start + Duration::from_millis(460);
        desktop.update(true, login, signed_in, false);
        let ready = desktop.update(true, login, signed_in + OPEN, false);
        assert_eq!(ready.open, 1.0);
        assert!(!ready.running);
        assert_eq!(
            desktop.update(true, CHOICES, signed_in + OPEN, true).open,
            0.0
        );
    }
}
