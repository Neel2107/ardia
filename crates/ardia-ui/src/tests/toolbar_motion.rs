use std::time::Duration;

use ardia_state::actions::PageUpdate;
use ardia_state::settings::SettingsPatch;
use gpui::{Bounds, Pixels, SpriteAnimationId, TestAppContext};

use super::support::{Browser, InWindow, SteppedClock};
use crate::content::nav_buttons::{STATE_IN, STATE_OUT};

const STEP: Duration = Duration::from_millis(8);

#[derive(Clone, Copy, Debug, Default)]
struct Glyphs {
    reload: f32,
    stop: f32,
}

fn glyphs(browser: &Browser, cx: &mut TestAppContext, button: Bounds<Pixels>) -> Glyphs {
    browser.redraw(cx);
    cx.in_window(browser.handle.into(), |_, window, _| {
        let scale = window.scale_factor();
        let scene = window.rendered_scene().flatten_groups();
        let mut seen = Glyphs::default();
        for sprite in &scene.monochrome_sprites {
            let centre = sprite.bounds.center();
            let x = Pixels::from(centre.x.0 / scale);
            let y = Pixels::from(centre.y.0 / scale);
            if !button.contains(&gpui::point(x, y)) {
                continue;
            }
            if sprite.animation == SpriteAnimationId::NONE {
                seen.reload = seen.reload.max(sprite.color.a);
            } else {
                seen.stop = seen.stop.max(sprite.color.a);
            }
        }
        seen
    })
}

fn tick(browser: &Browser, cx: &mut TestAppContext, button: Bounds<Pixels>, ink: f32) -> Glyphs {
    crate::sidebar::motion_clock::advance(STEP);
    cx.executor().advance_clock(STEP);
    let drawn = glyphs(browser, cx, button);
    Glyphs {
        reload: drawn.reload / ink,
        stop: drawn.stop / ink,
    }
}

fn set_loading(browser: &Browser, cx: &mut TestAppContext, loading: bool) {
    browser.update_page(
        cx,
        &browser.active(),
        PageUpdate {
            loading: Some(loading),
            ..PageUpdate::default()
        },
    );
}

fn largest_step(values: &[f32]) -> f32 {
    values
        .windows(2)
        .map(|pair| (pair[1] - pair[0]).abs())
        .fold(0.0, f32::max)
}

fn a_load_that_ends_mid_morph_turns_back_smoothly(
    cx: &mut TestAppContext,
    address_bar: &str,
    button: &'static str,
) {
    let _clock = SteppedClock::start();
    let browser = Browser::open(cx);
    browser.patch(cx, SettingsPatch::new().set("addressBar", address_bar));
    browser.redraw(cx);
    let at = browser.drawn(cx, button);
    let rest = glyphs(&browser, cx, at);
    let ink = rest.reload;
    assert!(
        ink > 0.1 && rest.stop == 0.0,
        "{button}: Reload at rest, {rest:?}"
    );
    set_loading(&browser, cx, true);
    let mut frames = vec![tick(&browser, cx, at, ink)];
    let into_the_morph = (STATE_IN.as_millis() * 2 / 5 / STEP.as_millis()) as usize;
    for _ in 0..into_the_morph {
        frames.push(tick(&browser, cx, at, ink));
    }
    let midway = *frames.last().expect("frames");
    assert!(
        midway.stop > 0.2 && midway.stop < 0.98,
        "{button}: the load ends while the Stop is still growing in, {midway:?}"
    );
    set_loading(&browser, cx, false);
    let flipped = tick(&browser, cx, at, ink);
    frames.push(flipped);
    assert!(
        flipped.stop <= midway.stop + 1e-3,
        "{button}: the Stop turns back from where it was instead of jumping to full, {midway:?} -> {flipped:?}"
    );
    let settle = (STATE_OUT.as_millis() / STEP.as_millis()) as usize + 4;
    for _ in 0..settle {
        frames.push(tick(&browser, cx, at, ink));
    }
    let stops: Vec<f32> = frames.iter().map(|g| g.stop).collect();
    let reloads: Vec<f32> = frames.iter().map(|g| g.reload).collect();
    let tail = &stops[into_the_morph..];
    assert!(
        tail.windows(2).all(|pair| pair[1] <= pair[0] + 1e-3),
        "{button}: the Stop only fades once the load ends, {tail:?}"
    );
    assert!(
        largest_step(&stops) < 0.2 && largest_step(&reloads) < 0.2,
        "{button}: no glyph jumps between frames, stop {stops:?} reload {reloads:?}"
    );
    let end = *frames.last().expect("frames");
    assert!(
        end.reload > 0.99 && end.stop == 0.0,
        "{button}: Reload settles, {end:?}"
    );
}

#[gpui::test]
fn the_toolbar_reload_button_turns_back_mid_morph(cx: &mut TestAppContext) {
    a_load_that_ends_mid_morph_turns_back_smoothly(cx, "toolbar", "toolbar-reload");
}

#[gpui::test]
fn the_sidebar_reload_button_turns_back_mid_morph(cx: &mut TestAppContext) {
    a_load_that_ends_mid_morph_turns_back_smoothly(cx, "sidebar", "arc-reload");
}

fn step(cx: &mut TestAppContext) {
    crate::sidebar::motion_clock::advance(STEP);
    cx.executor().advance_clock(STEP);
}

fn through_a_dock_slide<T>(
    browser: &Browser,
    cx: &mut TestAppContext,
    probe: impl Fn(&Browser, &mut TestAppContext) -> T,
) -> Vec<T> {
    browser.keys(cx, "cmd-s");
    browser.redraw(cx);
    let mut frames = vec![probe(browser, cx)];
    for _ in 0..90 {
        step(cx);
        browser.redraw(cx);
        frames.push(probe(browser, cx));
    }
    frames
}

fn glides(name: &str, values: &[f32]) {
    let travel = (values[values.len() - 1] - values[0]).abs();
    assert!(travel > 4.0, "{name}: the edge moves, {values:?}");
    let moving = values
        .windows(2)
        .filter(|pair| (pair[1] - pair[0]).abs() > 0.01)
        .count();
    assert!(
        moving >= 4 && largest_step(values) < travel * 0.4,
        "{name}: the edge glides instead of jumping, {values:?}"
    );
    let toward = (values[values.len() - 1] - values[0]).signum();
    assert!(
        values
            .windows(2)
            .all(|pair| (pair[1] - pair[0]) * toward >= -0.01),
        "{name}: the edge never turns back, {values:?}"
    );
}

#[gpui::test]
fn the_url_field_makes_room_for_the_update_button_on_the_value_that_fades_it_in(
    cx: &mut TestAppContext,
) {
    let _clock = SteppedClock::start();
    let browser = Browser::open_with(cx, |host| {
        host.set_pending_update(Some(crate::host::PendingUpdate::ready("9.9.9")));
    });
    browser.patch(cx, SettingsPatch::new().set("addressBar", "toolbar"));
    browser.redraw(cx);
    assert!(
        browser.bounds(cx, "toolbar-update").is_none(),
        "no update button beside the field while the tabs show"
    );
    let probe = |browser: &Browser, cx: &mut TestAppContext| {
        let field = browser.drawn(cx, "url-field");
        let update = browser.bounds(cx, "toolbar-update");
        (
            f32::from(field.right()),
            update.map(|b| f32::from(b.left())),
        )
    };
    for (name, appears) in [("hiding the tabs", true), ("showing the tabs", false)] {
        let frames = through_a_dock_slide(&browser, cx, probe);
        let edges: Vec<f32> = frames.iter().map(|f| f.0).collect();
        glides(name, &edges);
        let with_button = frames.iter().filter(|f| f.1.is_some()).count();
        assert!(
            with_button > 0 && with_button < frames.len(),
            "{name}: the button is drawn only while it fades, {frames:?}"
        );
        assert_eq!(
            frames.last().expect("frames").1.is_some(),
            appears,
            "{name}"
        );
        assert_eq!(
            frames.first().expect("frames").1.is_some(),
            !appears,
            "{name}: the button starts to move with the slide's first frame"
        );
        for (edge, button) in frames.iter().filter_map(|f| f.1.map(|b| (f.0, b))) {
            assert!(
                (button - edge - crate::sidebar::update_button::GAP).abs() < 0.5,
                "{name}: the button rides the field edge, {frames:?}"
            );
        }
    }
}

#[gpui::test]
fn the_incognito_badge_folds_into_the_url_field_with_the_dock_slide(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = Browser::open_kind(cx, ardia_state::windows::WindowKind::Incognito, |_| {});
    browser.patch(
        cx,
        SettingsPatch::new()
            .set("addressBar", "toolbar")
            .set("showFullUrl", true),
    );
    browser.redraw(cx);
    let probe = |browser: &Browser, cx: &mut TestAppContext| {
        let field = browser.drawn(cx, "url-field");
        let trail = browser.drawn(cx, "url-trail-shown");
        f32::from(trail.left() - field.left())
    };
    for name in ["hiding the tabs", "showing the tabs"] {
        let frames = through_a_dock_slide(&browser, cx, probe);
        glides(name, &frames);
    }
}

fn pinned_extension(pinned: bool) -> crate::host_data::ExtensionItem {
    crate::host_data::ExtensionItem {
        id: "a".into(),
        name: "Alpha".into(),
        enabled: true,
        pinned,
        pinned_index: pinned.then_some(0),
        has_action: true,
        ..crate::host_data::ExtensionItem::default()
    }
}

#[gpui::test]
fn the_url_field_edge_glides_when_an_extension_is_pinned_or_unpinned(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = Browser::open_with(cx, |host| {
        host.set_extensions(vec![pinned_extension(false)]);
    });
    browser.patch(cx, SettingsPatch::new().set("addressBar", "toolbar"));
    browser.redraw(cx);
    for (name, pinned) in [("pinning", true), ("unpinning", false)] {
        browser.host.set_extensions(vec![pinned_extension(pinned)]);
        browser.update(cx, |_, window, _| window.refresh());
        browser.redraw(cx);
        let mut edges = vec![f32::from(browser.drawn(cx, "url-field").right())];
        for _ in 0..40 {
            step(cx);
            browser.redraw(cx);
            edges.push(f32::from(browser.drawn(cx, "url-field").right()));
        }
        assert_eq!(
            browser.bounds(cx, "toolbar-action:a").is_some(),
            pinned,
            "{name}"
        );
        glides(name, &edges);
    }
}
