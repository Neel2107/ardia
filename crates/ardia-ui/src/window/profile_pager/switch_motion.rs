use std::time::Duration;

use ardia_state::{ProfileId, TabId};
use gpui::TestAppContext;

use super::{PAGE_FLOOR, PAGE_SLIDE};
use crate::tests::support::{Browser, SteppedClock};

const FRAME: Duration = Duration::from_millis(8);

#[derive(Clone, Copy, Debug)]
struct Shot {
    x: f32,
    opacity: f32,
    pager: Option<f32>,
}

struct TwoProfiles {
    browser: Browser,
    home: ProfileId,
    work: ProfileId,
    home_tab: TabId,
    work_tab: TabId,
}

fn handle(address: usize) -> Option<ardia_engine::NativeViewHandle> {
    Some(ardia_engine::NativeViewHandle(
        address as *mut std::ffi::c_void,
    ))
}

fn settle(browser: &Browser, cx: &mut TestAppContext) {
    for _ in 0..150 {
        crate::sidebar::motion_clock::advance(FRAME);
        cx.executor().advance_clock(FRAME);
        browser.redraw(cx);
    }
}

fn two_profiles(cx: &mut TestAppContext) -> TwoProfiles {
    let browser = Browser::open_with(cx, |host| host.enable_page_slots());
    let home_tab = browser.active();
    browser
        .host
        .set_native_views(home_tab.clone(), handle(0x4200_0a00), None);
    let home = browser
        .state()
        .window(browser.window.as_str())
        .expect("window")
        .profile_id
        .clone();
    browser.create_profile(cx, "Work", Some(ardia_theme::ProfileColor::Green));
    let work = browser
        .state()
        .profile_order
        .iter()
        .find(|profile| **profile != home)
        .cloned()
        .expect("work");
    browser.switch_profile(cx, &work);
    let work_tab = browser.new_tab(cx, "https://work.test/");
    browser
        .host
        .set_native_views(work_tab.clone(), handle(0x4200_0b00), None);
    browser.switch_profile(cx, &home);
    settle(&browser, cx);
    assert_eq!(browser.active(), home_tab, "home shows its own page");
    TwoProfiles {
        browser,
        home,
        work,
        home_tab,
        work_tab,
    }
}

fn shot(browser: &Browser, cx: &mut TestAppContext, tab: &TabId) -> Shot {
    browser.redraw(cx);
    let window = browser.window.clone();
    let pager =
        crate::sidebar::pager::pager_position(window.as_str(), crate::sidebar::motion_clock::now());
    let gpui_window = browser.handle.window_id();
    browser
        .handle
        .update(cx, |view, window, cx| {
            let id = view
                .natives
                .view_of(tab, gpui_window, cx)
                .expect("the page has a native view")
                .id();
            let scale = window.scale_factor();
            let scene = window.rendered_scene().flatten_groups();
            let page = scene
                .attached_native_views()
                .find(|native| native.id == id)
                .expect("the page is drawn");
            Shot {
                x: page.bounds.origin.x.0 / scale,
                opacity: page.opacity,
                pager,
            }
        })
        .expect("the window is open")
}

fn tick(browser: &Browser, cx: &mut TestAppContext, tab: &TabId) -> Shot {
    crate::sidebar::motion_clock::advance(FRAME);
    cx.executor().advance_clock(FRAME);
    shot(browser, cx, tab)
}

fn switch_and_film(
    setup: &TwoProfiles,
    cx: &mut TestAppContext,
    to: &ProfileId,
    tab: &TabId,
) -> Vec<Shot> {
    setup.browser.switch_profile(cx, to);
    let mut shots = vec![shot(&setup.browser, cx, tab)];
    for _ in 0..90 {
        shots.push(tick(&setup.browser, cx, tab));
    }
    shots
}

fn remaining(shot: &Shot, target: f32, toward: f32) -> Option<f32> {
    shot.pager
        .map(|position| ((target - position) * toward).clamp(0.0, 1.0))
}

fn pages_with_the_sidebar(shots: &[Shot], rest: f32, target: f32, toward: f32, name: &str) {
    let first = shots[0];
    let left = remaining(&first, target, toward)
        .unwrap_or_else(|| panic!("{name}: the sidebar pages on the frame the switch lands"));
    assert!(
        left > 0.5,
        "{name}: the sidebar has most of a page to go, {left}"
    );
    for (frame, shot) in shots.iter().enumerate() {
        let Some(left) = remaining(shot, target, toward) else {
            continue;
        };
        let offset = (shot.x - rest) * toward;
        assert!(
            (offset - PAGE_SLIDE * left).abs() < 0.6,
            "{name}: frame {frame} the page card is {offset}pt out while the sidebar has {left} of a page left"
        );
        let alpha = 1.0 - (1.0 - PAGE_FLOOR) * left;
        assert!(
            (shot.opacity - alpha).abs() < 0.02,
            "{name}: frame {frame} the page card is at {} while the sidebar has {left} of a page left",
            shot.opacity
        );
    }
    for pair in shots.windows(2) {
        let (before, after) = ((pair[0].x - rest) * toward, (pair[1].x - rest) * toward);
        assert!(
            after <= before + 0.01 && after >= -0.01,
            "{name}: the page card only travels home, never past it: {before} then {after}"
        );
        assert!(
            pair[1].opacity >= pair[0].opacity - 0.001,
            "{name}: the page card only fades in"
        );
    }
    let last = shots.last().expect("shots");
    assert!(last.pager.is_none(), "{name}: the sidebar came to rest");
    assert_eq!(last.x, rest, "{name}: the page card lands where it rests");
    assert_eq!(last.opacity, 1.0, "{name}: the page card lands opaque");
}

#[gpui::test]
fn switching_to_the_next_profile_pages_the_page_card_with_the_sidebar(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let setup = two_profiles(cx);
    let rest = shot(&setup.browser, cx, &setup.home_tab).x;
    let shots = switch_and_film(&setup, cx, &setup.work.clone(), &setup.work_tab);
    pages_with_the_sidebar(&shots, rest, 1.0, 1.0, "home to work");
}

#[gpui::test]
fn switching_back_pages_the_page_card_in_from_the_other_side(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let setup = two_profiles(cx);
    let rest = shot(&setup.browser, cx, &setup.home_tab).x;
    switch_and_film(&setup, cx, &setup.work.clone(), &setup.work_tab);
    let shots = switch_and_film(&setup, cx, &setup.home.clone(), &setup.home_tab);
    pages_with_the_sidebar(&shots, rest, 0.0, -1.0, "work to home");
}

#[gpui::test]
fn with_the_sidebar_hidden_the_page_card_still_eases_in(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let setup = two_profiles(cx);
    setup.browser.keys(cx, "cmd-s");
    settle(&setup.browser, cx);
    let rest = shot(&setup.browser, cx, &setup.home_tab).x;
    let shots = switch_and_film(&setup, cx, &setup.work.clone(), &setup.work_tab);
    assert!(
        shots.iter().all(|shot| shot.pager.is_none()),
        "the hidden sidebar does not page"
    );
    let first = shots[0];
    assert!(
        first.x > rest + PAGE_SLIDE * 0.5 && first.opacity < 0.75,
        "the page card starts out of place, {first:?}"
    );
    for pair in shots.windows(2) {
        assert!(pair[1].x <= pair[0].x + 0.01 && pair[1].x >= rest - 0.01);
        assert!(pair[1].opacity >= pair[0].opacity - 0.001);
    }
    let settle_frames = crate::window::backdrop::CROSS_FADE.as_millis() / FRAME.as_millis() + 1;
    let landed = shots[settle_frames as usize];
    assert_eq!(landed.x, rest, "the page card lands with the backdrop fade");
    assert_eq!(landed.opacity, 1.0);
}

#[gpui::test]
fn with_reduce_motion_the_page_card_lands_at_once(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let setup = two_profiles(cx);
    cx.update(|cx| cx.set_reduce_motion(true));
    let rest = shot(&setup.browser, cx, &setup.home_tab).x;
    let shots = switch_and_film(&setup, cx, &setup.work.clone(), &setup.work_tab);
    for shot in &shots {
        assert_eq!(shot.x, rest, "the page card does not move");
        assert_eq!(shot.opacity, 1.0, "the page card does not fade");
    }
}
