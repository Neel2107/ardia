use std::time::Duration;

use ardia_state::model::TabLayout;
use gpui::{Bounds, Modifiers, MouseButton, Pixels, TestAppContext, point, px};

use super::support::{Browser, InWindow, SteppedClock};
use crate::content::peek_motion::PeekPhase;

const STEP: Duration = Duration::from_millis(8);

fn page(browser: &Browser, cx: &mut TestAppContext) -> [f32; 2] {
    browser.redraw(cx);
    cx.in_window(browser.handle.into(), |_, window, _| {
        let scale = window.scale_factor();
        let scene = window.rendered_scene().flatten_groups();
        let page = scene
            .attached_native_views()
            .next()
            .expect("the native page");
        let shown = page.bounds.intersect(&page.content_mask.bounds);
        [shown.origin.x.0 / scale, shown.origin.y.0 / scale]
    })
}

fn advance(cx: &mut TestAppContext) {
    crate::sidebar::motion_clock::advance(STEP);
    cx.executor().advance_clock(STEP);
}

fn over_a_page(cx: &mut TestAppContext) -> Browser {
    let browser = Browser::open_with(cx, |host| host.enable_page_slots());
    browser.host.set_native_views(
        browser.active(),
        Some(ardia_engine::NativeViewHandle(
            0x4200_0b00 as *mut std::ffi::c_void,
        )),
        None,
    );
    browser.redraw(cx);
    browser
}

fn steady(values: &[f32], from: f32, to: f32) -> bool {
    let toward = (to - from).signum();
    values
        .windows(2)
        .all(|pair| (pair[1] - pair[0]) * toward >= -0.01)
}

fn largest_step(values: &[f32]) -> f32 {
    values
        .windows(2)
        .map(|pair| (pair[1] - pair[0]).abs())
        .fold(0.0, f32::max)
}

fn between(values: &[f32], from: f32, to: f32) -> usize {
    values
        .iter()
        .filter(|v| (**v - from).abs() > 0.5 && (**v - to).abs() > 0.5)
        .count()
}

fn glides(name: &str, values: &[f32], from: f32, to: f32) {
    assert!(
        (values[0] - from).abs() < 0.5,
        "{name}: the first frame is where it was, {} vs {from}: {values:?}",
        values[0]
    );
    let last = *values.last().expect("frames");
    assert!(
        (last - to).abs() < 0.5,
        "{name}: it lands at rest, {last} vs {to}: {values:?}"
    );
    assert!(
        steady(values, from, to),
        "{name}: it never turns back: {values:?}"
    );
    assert!(
        between(values, from, to) >= 4,
        "{name}: it passes through frames between, not a cut: {values:?}"
    );
    assert!(
        largest_step(values) < 0.4 * (to - from).abs(),
        "{name}: no single frame carries it most of the way: {values:?}"
    );
}

#[derive(Clone, Copy, Debug)]
struct StripFrame {
    strip: Option<Bounds<Pixels>>,
    floating: bool,
    page_top: f32,
}

fn strip_frame(browser: &Browser, cx: &mut TestAppContext) -> StripFrame {
    let page_top = page(browser, cx)[1];
    let card = browser.bounds(cx, "strip-peek");
    StripFrame {
        strip: card.or_else(|| browser.bounds(cx, "tab-strip")),
        floating: card.is_some(),
        page_top,
    }
}

fn strip_peek_over_a_page(cx: &mut TestAppContext, shown: f32) -> Browser {
    let browser = over_a_page(cx);
    browser.set_tab_layout(cx, TabLayout::Top);
    browser.keys(cx, "cmd-s");
    browser.update(cx, |view, _, _| view.dock.snap(0.0));
    browser.redraw(cx);
    let now = crate::sidebar::motion_clock::now();
    crate::sidebar::tab_strip::with_peek(&browser.window, |peek| {
        peek.out = true;
        peek.leave_at = None;
        peek.from = shown;
        peek.moved_at = Some(now);
    });
    browser.redraw(cx);
    assert!(
        browser.bounds(cx, "strip-peek").is_some(),
        "the strip's peek is out"
    );
    browser
}

fn docks_the_strip_in_one_motion(cx: &mut TestAppContext, shown: f32) {
    let _clock = SteppedClock::start();
    let name = format!("top strip shown {shown}");
    let browser = strip_peek_over_a_page(cx, shown);
    let start = strip_frame(&browser, cx);
    let floating = start.strip.expect("the floating strip is drawn");
    browser.keys(cx, "cmd-s");
    let mut frames = vec![strip_frame(&browser, cx)];
    let first = frames[0];
    assert!(
        first.floating,
        "{name}: the floating strip is still drawn the frame the dock starts"
    );
    let card = first.strip.expect("a strip");
    assert!(
        (card.origin.y - floating.origin.y).abs() < px(0.5)
            && (card.origin.x - floating.origin.x).abs() < px(0.5),
        "{name}: the dock starts where the floating strip is, {card:?} vs {floating:?}"
    );
    for _ in 0..60 {
        advance(cx);
        frames.push(strip_frame(&browser, cx));
    }
    let docked = *frames.last().expect("frames");
    assert!(
        !docked.floating,
        "{name}: the strip lands docked: {docked:?}"
    );
    let landed = docked.strip.expect("the docked strip is drawn");
    assert_eq!(landed.origin.y, px(0.0), "{name}: docked at the top");
    let tops: Vec<f32> = frames.iter().map(|f| f.page_top).collect();
    glides(
        &format!("{name}, page top"),
        &tops,
        start.page_top,
        docked.page_top,
    );
    let floating_frames: Vec<&StripFrame> = frames.iter().filter(|f| f.floating).collect();
    let ys: Vec<f32> = floating_frames
        .iter()
        .map(|f| f.strip.expect("a strip").origin.y.as_f32())
        .collect();
    let lefts: Vec<f32> = floating_frames
        .iter()
        .map(|f| f.strip.expect("a strip").origin.x.as_f32())
        .collect();
    assert!(
        steady(&ys, ys[0], 0.0) && steady(&lefts, lefts[0], 0.0),
        "{name}: the card heads for the docked strip every frame: {ys:?} {lefts:?}"
    );
    let last_card = floating_frames
        .last()
        .and_then(|f| f.strip)
        .expect("a last floating frame");
    assert!(
        last_card.origin.y.as_f32().abs() < 3.0 && last_card.origin.x.as_f32().abs() < 3.0,
        "{name}: the card's last frame sits where the docked strip lands: {last_card:?}"
    );
}

#[gpui::test]
fn docking_the_top_strip_from_its_peek_moves_it_and_the_page_in_one_motion(
    cx: &mut TestAppContext,
) {
    docks_the_strip_in_one_motion(cx, 1.0);
}

#[gpui::test]
fn docking_a_half_open_strip_peek_carries_it_from_where_it_is(cx: &mut TestAppContext) {
    docks_the_strip_in_one_motion(cx, 0.5);
}

#[gpui::test]
fn with_reduce_motion_docking_the_strip_from_its_peek_lands_at_once(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = strip_peek_over_a_page(cx, 1.0);
    cx.update(|cx| cx.set_reduce_motion(true));
    browser.keys(cx, "cmd-s");
    let first = strip_frame(&browser, cx);
    assert!(!first.floating, "the floating strip is gone at once");
    let landed = first.strip.expect("the docked strip is drawn at once");
    assert_eq!(landed.origin.y, px(0.0));
    for _ in 0..30 {
        advance(cx);
    }
    let last = strip_frame(&browser, cx);
    assert!((last.page_top - first.page_top).abs() < 0.5);
}

fn page_left(browser: &Browser, cx: &mut TestAppContext) -> f32 {
    page(browser, cx)[0]
}

fn reverses_the_dock(cx: &mut TestAppContext, arc: bool) {
    let _clock = SteppedClock::start();
    let browser = over_a_page(cx);
    browser.patch(
        cx,
        ardia_state::settings::SettingsPatch::new()
            .set("addressBar", if arc { "sidebar" } else { "toolbar" }),
    );
    let name = if arc { "arc" } else { "dia" };
    let docked = page_left(&browser, cx);
    browser.keys(cx, "cmd-s");
    let mut leaving = vec![page_left(&browser, cx)];
    let ticks = if arc { 3 } else { 12 };
    for _ in 0..ticks {
        advance(cx);
        leaving.push(page_left(&browser, cx));
    }
    let turned_at = *leaving.last().expect("frames");
    assert!(
        (turned_at - docked).abs() > 20.0,
        "{name}: the page is well into the slide when the dock turns back: {leaving:?}"
    );
    browser.keys(cx, "cmd-s");
    let mut back = vec![page_left(&browser, cx)];
    for _ in 0..40 {
        advance(cx);
        back.push(page_left(&browser, cx));
    }
    glides(&format!("{name} reversal"), &back, turned_at, docked);
    let first_step = (back[1] - back[0]).abs();
    assert!(
        first_step >= 0.5 * largest_step(&back),
        "{name}: the turn heads home at once instead of idling: {back:?}"
    );
    let home = back
        .iter()
        .position(|x| (x - docked).abs() < 0.5)
        .expect("it gets home");
    let full_trip = if arc { 13 } else { 25 };
    assert!(
        home < full_trip * 3 / 4,
        "{name}: giving back part of the slide takes part of the time, {home} frames: {back:?}"
    );
}

#[gpui::test]
fn reversing_a_dia_dock_mid_slide_heads_straight_back(cx: &mut TestAppContext) {
    reverses_the_dock(cx, false);
}

#[gpui::test]
fn reversing_an_arc_dock_mid_slide_heads_straight_back(cx: &mut TestAppContext) {
    reverses_the_dock(cx, true);
}

fn grab_the_resize_edge(
    browser: &Browser,
    cx: &mut TestAppContext,
    by: f32,
) -> gpui::Point<Pixels> {
    let handle = browser.drawn(cx, "sidebar-resize");
    let mut visual = browser.visual(cx);
    let start = point(handle.origin.x + px(2.0), handle.center().y);
    let to = point(start.x + px(by), start.y);
    visual.simulate_mouse_move(start, None, Modifiers::none());
    visual.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
    for step in 1..=8 {
        let x = start.x + px(by * step as f32 / 8.0);
        visual.simulate_mouse_move(
            point(x, start.y),
            Some(MouseButton::Left),
            Modifiers::none(),
        );
    }
    visual.run_until_parked();
    to
}

fn release(browser: &Browser, cx: &mut TestAppContext, at: gpui::Point<Pixels>) {
    let mut visual = browser.visual(cx);
    visual.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    visual.run_until_parked();
}

fn settle(browser: &Browser, cx: &mut TestAppContext) -> Vec<f32> {
    let mut edges = vec![page_left(browser, cx)];
    for _ in 0..40 {
        advance(cx);
        edges.push(page_left(browser, cx));
    }
    edges
}

#[gpui::test]
fn releasing_the_sidebar_past_its_widest_settles_the_stretch_back(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = over_a_page(cx);
    let at = grab_the_resize_edge(&browser, cx, 900.0);
    let stretched = page_left(&browser, cx);
    release(&browser, cx, at);
    let limit = browser.state().settings.sidebar_width as f32;
    let edges = settle(&browser, cx);
    let rest = *edges.last().expect("frames");
    assert!(
        stretched - rest > 10.0,
        "the drag stretched past the widest sidebar: {stretched} vs {rest}"
    );
    glides("release past the widest", &edges, stretched, rest);
    assert_eq!(
        browser.state().settings.sidebar_width as f32,
        limit,
        "the width is saved on release"
    );
}

#[gpui::test]
fn releasing_the_sidebar_past_its_narrowest_settles_the_stretch_back(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = over_a_page(cx);
    let at = grab_the_resize_edge(&browser, cx, -400.0);
    let stretched = page_left(&browser, cx);
    release(&browser, cx, at);
    let edges = settle(&browser, cx);
    let rest = *edges.last().expect("frames");
    assert!(
        rest - stretched > 10.0,
        "the drag squeezed past the narrowest sidebar: {stretched} vs {rest}"
    );
    glides("release past the narrowest", &edges, stretched, rest);
}

#[gpui::test]
fn escape_during_a_sidebar_resize_glides_back_to_the_saved_width(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = over_a_page(cx);
    let saved = browser.state().settings.sidebar_width;
    let resting = page_left(&browser, cx);
    let at = grab_the_resize_edge(&browser, cx, 80.0);
    let dragged = page_left(&browser, cx);
    assert!(dragged - resting > 40.0, "the drag widened the sidebar");
    browser.keys(cx, "escape");
    release(&browser, cx, at);
    let edges = settle(&browser, cx);
    glides("escape", &edges, dragged, resting);
    assert_eq!(browser.state().settings.sidebar_width, saved);
}

fn link_peek_over_a_page(cx: &mut TestAppContext) -> Browser {
    let browser = over_a_page(cx);
    browser.open_peek(cx, "https://peek.example/article", None);
    let peek = browser
        .state()
        .shown_peek(browser.window.as_str())
        .expect("a shown peek")
        .tab_id
        .clone();
    browser.host.set_native_views(
        peek,
        Some(ardia_engine::NativeViewHandle(
            0x4200_0c00 as *mut std::ffi::c_void,
        )),
        None,
    );
    browser
}

fn peek_phase(browser: &Browser, cx: &mut TestAppContext) -> PeekPhase {
    browser.view(cx, |view| view.peek_motion.motion().phase())
}

fn run_peek_until(browser: &Browser, cx: &mut TestAppContext, phase: PeekPhase) {
    for _ in 0..200 {
        if peek_phase(browser, cx) == phase {
            return;
        }
        advance(cx);
        browser.redraw(cx);
    }
    panic!("the peek never reached {phase:?}");
}

fn peek_card_width(browser: &Browser, cx: &mut TestAppContext) -> Option<f32> {
    browser.redraw(cx);
    browser
        .bounds(cx, "peek-card")
        .map(|card| card.size.width.as_f32())
}

fn widths_through_a_dock(browser: &Browser, cx: &mut TestAppContext, phase: PeekPhase) -> Vec<f32> {
    advance(cx);
    advance(cx);
    let mut widths = vec![peek_card_width(browser, cx).expect("the peek card is drawn")];
    browser.keys(cx, "cmd-s");
    for frame in 0..6 {
        widths.push(peek_card_width(browser, cx).unwrap_or(0.0));
        assert_eq!(
            peek_phase(browser, cx),
            phase,
            "frame {frame}: the peek carries on while the page card slides: {widths:?}"
        );
        advance(cx);
    }
    widths
}

#[gpui::test]
fn a_link_peek_zooming_in_keeps_zooming_while_the_sidebar_slides(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = link_peek_over_a_page(cx);
    run_peek_until(&browser, cx, PeekPhase::Entering);
    let widths = widths_through_a_dock(&browser, cx, PeekPhase::Entering);
    let rest = browser.view(cx, |view| {
        view.peek_motion
            .motion()
            .geometry()
            .expect("a stage")
            .card
            .w
    });
    assert!(
        largest_step(&widths) < 0.4 * rest,
        "the card grows a frame at a time, not to its rest size at once: {widths:?} toward {rest}"
    );
}

#[gpui::test]
fn a_link_peek_closing_keeps_closing_while_the_sidebar_slides(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = link_peek_over_a_page(cx);
    run_peek_until(&browser, cx, PeekPhase::Open);
    let window = browser.window.clone();
    browser.update(cx, |view, w, cx| {
        view.dispatch(ardia_state::Action::ClosePeek { window }, w, cx)
    });
    assert_eq!(peek_phase(&browser, cx), PeekPhase::Closing);
    let widths = widths_through_a_dock(&browser, cx, PeekPhase::Closing);
    assert!(
        widths.iter().all(|w| *w > 0.0),
        "the closing card stays drawn while the page card slides: {widths:?}"
    );
}
