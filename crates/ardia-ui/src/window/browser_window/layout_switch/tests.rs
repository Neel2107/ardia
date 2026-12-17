use std::time::Duration;

use ardia_state::Action;
use ardia_state::model::TabLayout;
use ardia_state::settings::SettingsPatch;
use gpui::{Bounds, Pixels, TestAppContext};

use crate::UiHost;
use crate::tests::support::{Browser, InWindow, SteppedClock};

const STEP: Duration = Duration::from_millis(8);
const FRAMES: usize = 70;

#[derive(Clone, Copy, Debug)]
struct Frame {
    page: [f32; 4],
    sidebar: Option<[f32; 2]>,
    strip: Option<f32>,
}

fn page(browser: &Browser, cx: &mut TestAppContext) -> [f32; 4] {
    browser.redraw_mid_switch(cx);
    cx.in_window(browser.handle.into(), |_, window, _| {
        let scale = window.scale_factor();
        let scene = window.rendered_scene().flatten_groups();
        let page = scene
            .attached_native_views()
            .next()
            .expect("the native page");
        let shown = page.bounds.intersect(&page.content_mask.bounds);
        [
            shown.origin.x.0 / scale,
            shown.origin.y.0 / scale,
            (shown.origin.x.0 + shown.size.width.0) / scale,
            (shown.origin.y.0 + shown.size.height.0) / scale,
        ]
    })
}

fn edges(bounds: Bounds<Pixels>) -> [f32; 2] {
    [
        bounds.origin.x.as_f32(),
        (bounds.origin.x + bounds.size.width).as_f32(),
    ]
}

fn frame(browser: &Browser, cx: &mut TestAppContext) -> Frame {
    let page = page(browser, cx);
    Frame {
        page,
        sidebar: browser.bounds(cx, "sidebar").map(edges),
        strip: browser
            .bounds(cx, "tab-strip")
            .map(|strip| strip.origin.y.as_f32()),
    }
}

fn switch(browser: &Browser, cx: &mut TestAppContext, action: Action) {
    browser.host.dispatch(action);
    cx.run_until_parked();
}

fn tab_layout(browser: &Browser, cx: &mut TestAppContext, layout: TabLayout) {
    let window = Some(browser.window.clone());
    switch(browser, cx, Action::SetTabLayout { window, layout });
}

fn setting(browser: &Browser, cx: &mut TestAppContext, patch: SettingsPatch) {
    let from_sync = false;
    switch(browser, cx, Action::UpdateSettings { patch, from_sync });
}

fn advance(cx: &mut TestAppContext) {
    crate::sidebar::motion_clock::advance(STEP);
    cx.executor().advance_clock(STEP);
}

fn film(browser: &Browser, cx: &mut TestAppContext, frames: usize) -> Vec<Frame> {
    let mut out = vec![frame(browser, cx)];
    for _ in 0..frames {
        advance(cx);
        out.push(frame(browser, cx));
    }
    out
}

fn settle(browser: &Browser, cx: &mut TestAppContext) -> Frame {
    film(browser, cx, FRAMES);
    frame(browser, cx)
}

fn over_a_page(cx: &mut TestAppContext) -> Browser {
    let browser = Browser::open_with(cx, |host| host.enable_page_slots());
    browser.host.set_native_views(
        browser.active(),
        Some(ardia_engine::NativeViewHandle(
            0x4200_0c00 as *mut std::ffi::c_void,
        )),
        None,
    );
    browser.redraw_mid_switch(cx);
    browser
}

fn edge(frames: &[Frame], at: usize) -> Vec<f32> {
    frames.iter().map(|f| f.page[at]).collect()
}

fn largest_step(values: &[f32]) -> f32 {
    values
        .windows(2)
        .map(|pair| (pair[1] - pair[0]).abs())
        .fold(0.0, f32::max)
}

fn lands(name: &str, values: &[f32], from: f32, to: f32) {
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
}

fn never_turns_back(name: &str, values: &[f32], from: f32, to: f32) {
    let toward = (to - from).signum();
    assert!(
        values
            .windows(2)
            .all(|pair| (pair[1] - pair[0]) * toward >= -0.01),
        "{name}: it never turns back: {values:?}"
    );
}

fn travels(name: &str, values: &[f32], from: f32, to: f32) {
    lands(name, values, from, to);
    let low = values.iter().copied().fold(f32::INFINITY, f32::min);
    let high = values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let span = high - low;
    if span < 0.5 {
        return;
    }
    let passing = values
        .iter()
        .filter(|v| (**v - low).abs() > 0.5 && (**v - high).abs() > 0.5)
        .count();
    assert!(
        passing >= 4,
        "{name}: it passes through frames between, not a cut: {values:?}"
    );
    assert!(
        largest_step(values) < 0.25 * span,
        "{name}: no single frame carries it most of the way: {values:?}"
    );
}

fn steady(name: &str, values: &[f32], from: f32, to: f32) {
    travels(name, values, from, to);
    never_turns_back(name, values, from, to);
}

fn page_follows_the_sidebar(name: &str, frames: &[Frame], rest: Frame) {
    let [rest_left, rest_right] = rest.sidebar.expect("a resting sidebar");
    let width = rest_right - rest_left;
    let leading = rest_left < 1.0;
    let inset = frames
        .iter()
        .filter(|f| f.sidebar.is_none())
        .map(|f| if leading { f.page[0] } else { f.page[2] })
        .next();
    let Some(inset) = inset else {
        return;
    };
    let docked = if leading { rest.page[0] } else { rest.page[2] };
    for f in frames {
        let Some([left, right]) = f.sidebar else {
            continue;
        };
        let (sidebar_in, page_in) = if leading {
            (right / width, (f.page[0] - inset) / (docked - inset))
        } else {
            (
                (rest_right - left) / width,
                (f.page[2] - inset) / (docked - inset),
            )
        };
        if !(0.0..=1.0).contains(&sidebar_in) || (rest_right - rest_left - width).abs() > 0.5 {
            continue;
        }
        assert!(
            (sidebar_in - page_in).abs() < 0.03,
            "{name}: the page edge moves with the sidebar edge, {sidebar_in} vs {page_in}: {f:?}"
        );
    }
}

#[gpui::test]
fn switching_to_the_top_strip_folds_the_sidebar_away_then_lowers_the_strip(
    cx: &mut TestAppContext,
) {
    let _clock = SteppedClock::start();
    let browser = over_a_page(cx);
    let before = frame(&browser, cx);
    assert!(before.sidebar.is_some() && before.strip.is_none());
    tab_layout(&browser, cx, TabLayout::Top);
    let frames = film(&browser, cx, FRAMES);
    let after = *frames.last().expect("frames");
    assert!(after.sidebar.is_none() && after.strip.is_some());
    steady(
        "page left",
        &edge(&frames, 0),
        before.page[0],
        after.page[0],
    );
    steady("page top", &edge(&frames, 1), before.page[1], after.page[1]);
    assert!(
        frames
            .iter()
            .all(|f| f.sidebar.is_none() || f.strip.is_none()),
        "the strip comes in only once the sidebar is away: {frames:?}"
    );
    page_follows_the_sidebar("to the strip", &frames, before);
    let strip: Vec<f32> = frames.iter().filter_map(|f| f.strip).collect();
    assert!(
        strip.len() >= 4 && strip[0] < -1.0,
        "the strip lowers in from above the window: {strip:?}"
    );
}

#[gpui::test]
fn switching_back_to_the_sidebar_raises_the_strip_then_slides_the_sidebar_in(
    cx: &mut TestAppContext,
) {
    let _clock = SteppedClock::start();
    let browser = over_a_page(cx);
    let docked = frame(&browser, cx);
    tab_layout(&browser, cx, TabLayout::Top);
    let before = settle(&browser, cx);
    tab_layout(&browser, cx, TabLayout::Sidebar);
    let frames = film(&browser, cx, FRAMES);
    steady(
        "page left",
        &edge(&frames, 0),
        before.page[0],
        docked.page[0],
    );
    steady(
        "page top",
        &edge(&frames, 1),
        before.page[1],
        docked.page[1],
    );
    assert!(
        frames
            .iter()
            .all(|f| f.sidebar.is_none() || f.strip.is_none()),
        "the sidebar comes in only once the strip is away: {frames:?}"
    );
    page_follows_the_sidebar("to the sidebar", &frames, docked);
}

#[gpui::test]
fn moving_the_sidebar_to_the_right_slides_it_out_then_in_on_the_other_side(
    cx: &mut TestAppContext,
) {
    let _clock = SteppedClock::start();
    let browser = over_a_page(cx);
    let before = frame(&browser, cx);
    setting(
        &browser,
        cx,
        SettingsPatch::new().set("sidebarSide", "right"),
    );
    let frames = film(&browser, cx, FRAMES);
    let after = *frames.last().expect("frames");
    let [left, _] = after.sidebar.expect("the sidebar on the right");
    assert!(left > before.page[0], "it lands on the right: {after:?}");
    steady(
        "page left",
        &edge(&frames, 0),
        before.page[0],
        after.page[0],
    );
    steady(
        "page right",
        &edge(&frames, 2),
        before.page[2],
        after.page[2],
    );
    let leaving: Vec<Frame> = frames
        .iter()
        .copied()
        .take_while(|f| f.sidebar.is_some_and(|[l, _]| l < 1.0))
        .collect();
    page_follows_the_sidebar("leaving on the left", &leaving, before);
    let arriving: Vec<Frame> = frames
        .iter()
        .copied()
        .skip_while(|f| f.sidebar.is_none_or(|[l, _]| l < 1.0))
        .collect();
    assert!(arriving.len() >= 4, "it slides in on the right: {frames:?}");
    page_follows_the_sidebar("arriving on the right", &arriving, after);
}

#[gpui::test]
fn minimalism_moves_every_edge_without_a_cut(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = over_a_page(cx);
    let before = frame(&browser, cx);
    setting(
        &browser,
        cx,
        SettingsPatch::new().set("minimalismMode", true),
    );
    let frames = film(&browser, cx, FRAMES);
    let after = *frames.last().expect("frames");
    assert!(
        (after.page[1] - before.page[1]).abs() > 10.0,
        "minimalism drops the toolbar: {before:?} {after:?}"
    );
    for (at, name) in [(0, "left"), (1, "top"), (2, "right"), (3, "bottom")] {
        travels(
            &format!("page {name}"),
            &edge(&frames, at),
            before.page[at],
            after.page[at],
        );
    }
    setting(
        &browser,
        cx,
        SettingsPatch::new().set("minimalismMode", false),
    );
    let frames = film(&browser, cx, FRAMES);
    for (at, name) in [(0, "left"), (1, "top"), (2, "right"), (3, "bottom")] {
        travels(
            &format!("page {name} on the way back"),
            &edge(&frames, at),
            after.page[at],
            before.page[at],
        );
    }
}

#[gpui::test]
fn the_compact_toolbar_glides_the_page_up_with_the_sidebar_in_place(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = over_a_page(cx);
    let before = frame(&browser, cx);
    setting(
        &browser,
        cx,
        SettingsPatch::new().set("compactToolbar", true),
    );
    let frames = film(&browser, cx, FRAMES);
    let after = *frames.last().expect("frames");
    assert!(after.page[1] < before.page[1] - 1.0);
    steady("page top", &edge(&frames, 1), before.page[1], after.page[1]);
    assert!(
        frames.iter().all(|f| f.sidebar == before.sidebar),
        "the sidebar stays put: {frames:?}"
    );
}

#[gpui::test]
fn a_switch_turned_back_mid_flight_returns_from_where_it_is(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = over_a_page(cx);
    let before = frame(&browser, cx);
    tab_layout(&browser, cx, TabLayout::Top);
    let leaving = edge(&film(&browser, cx, 8), 0);
    let turned = *leaving.last().expect("frames");
    assert!(
        (turned - before.page[0]).abs() > 10.0,
        "the sidebar is well on its way out: {leaving:?}"
    );
    tab_layout(&browser, cx, TabLayout::Sidebar);
    let frames = film(&browser, cx, FRAMES);
    let back = edge(&frames, 0);
    lands("page left on the way back", &back, turned, before.page[0]);
    never_turns_back("page left on the way back", &back, turned, before.page[0]);
    assert!(
        largest_step(&back) <= 2.0 * largest_step(&leaving),
        "it heads back no faster than twice its way out: {leaving:?} {back:?}"
    );
    assert!(
        frames.iter().all(|f| f.strip.is_none()),
        "the strip never shows: {frames:?}"
    );
}

#[gpui::test]
fn with_reduce_motion_a_layout_switch_lands_at_once(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = over_a_page(cx);
    cx.update(|cx| cx.set_reduce_motion(true));
    tab_layout(&browser, cx, TabLayout::Top);
    let first = frame(&browser, cx);
    assert!(first.sidebar.is_none() && first.strip == Some(0.0));
    let rest = settle(&browser, cx);
    assert_eq!(first.page, rest.page);
}

#[gpui::test]
fn the_last_frame_of_a_switch_is_the_resting_layout(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = over_a_page(cx);
    setting(
        &browser,
        cx,
        SettingsPatch::new().set("sidebarSide", "right"),
    );
    let frames = film(&browser, cx, FRAMES);
    let landed = *frames.last().expect("frames");
    let later = settle(&browser, cx);
    assert_eq!(landed.page, later.page);
    assert_eq!(landed.sidebar, later.sidebar);
    let layout = browser.update(cx, |view, _, _| view.layout.expect("laid out"));
    assert_eq!(layout.sidebar.map(|s| s.x + s.w), Some(layout.width));
}
