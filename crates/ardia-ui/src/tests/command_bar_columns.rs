use ardia_state::Action;
use ardia_state::settings::SettingsPatch;
use gpui::{Bounds, Pixels, TestAppContext};

use super::support::{Browser, FRAME};
use crate::UiHost as _;

const SAME_COLUMN: f32 = 0.5;

fn open_results(cx: &mut TestAppContext, placement: &str, style: &str) -> Browser {
    let browser = Browser::open_with(cx, |host| {
        host.dispatch(Action::UpdateSettings {
            patch: SettingsPatch::new()
                .set("appearance", "dark")
                .set("interfaceStyle", style)
                .set("commandBarPlacement", placement),
            from_sync: false,
        });
    });
    browser.redraw(cx);
    browser.keys(cx, "cmd-t");
    browser.typed(cx, "zzzz-no-such-qqqxv");
    for _ in 0..20 {
        cx.executor().advance_clock(FRAME);
        cx.run_until_parked();
        browser.redraw(cx);
    }
    browser
}

fn center_x(bounds: Bounds<Pixels>) -> f32 {
    f32::from(bounds.center().x)
}

#[gpui::test]
fn the_command_bar_query_heads_the_icon_and_text_columns_of_its_results(cx: &mut TestAppContext) {
    for placement in ["field", "centred"] {
        for style in ["glass", "classic"] {
            let browser = open_results(cx, placement, style);
            let case = format!("{placement}/{style}");
            let result = browser.drawn(cx, "suggestion-0");
            assert_eq!(
                f32::from(result.size.height),
                crate::little_search::ROW_HEIGHT,
                "{case}"
            );
            assert_eq!(
                f32::from(result.size.height),
                crate::content::split_empty::SPLIT_ROW_HEIGHT,
                "{case}"
            );
            let field_icon = browser.drawn(cx, "command-leading-icon");
            let row_icon = browser.drawn(cx, "suggestion-icon-0");
            let field_text = browser.drawn(cx, "command-field");
            let row_text = browser.drawn(cx, "suggestion-title-0");
            let icon_step = center_x(field_icon) - center_x(row_icon);
            assert!(
                icon_step.abs() <= SAME_COLUMN,
                "{case}: the query's icon sits {icon_step:+.1} pt off the result icons' center"
            );
            let text_step = f32::from(field_text.left() - row_text.left());
            assert!(
                text_step.abs() <= SAME_COLUMN,
                "{case}: the query starts {text_step:+.1} pt off the result titles"
            );
            browser.update(cx, |_, window, _| window.remove_window());
            cx.run_until_parked();
        }
    }
}

#[test]
fn suggestion_margins_fit_the_search_window_and_split_rows_fit_without_margins() {
    use crate::content::split_empty::{
        HEADER_HEIGHT, LIST_GAP, PANE_PADDING, PANEL_PADDING_Y, rows_that_fit,
    };
    use crate::little_search::{FIELD_HEIGHT, LIST_PADDING, SHADOW_ROOM, window_size};
    use crate::omnibox::{
        SUGGESTION_LIMIT,
        view::{ROW_GAP_Y, ROW_HEIGHT},
    };

    let pitch = ROW_HEIGHT + 2.0 * ROW_GAP_Y;
    let chrome = FIELD_HEIGHT + 2.0 * (LIST_PADDING + SHADOW_ROOM);
    crate::scale::for_each_test_scale(|scale| {
        assert_eq!(
            window_size(scale)[1],
            (chrome + pitch * SUGGESTION_LIMIT as f32) * scale
        );
    });
    let header = 2.0 * (PANE_PADDING + PANEL_PADDING_Y) + HEADER_HEIGHT + LIST_GAP;
    for rows in 1..=SUGGESTION_LIMIT {
        let boundary = header + rows as f32 * ROW_HEIGHT;
        assert_eq!(rows_that_fit(boundary.next_down()), rows - 1);
        assert_eq!(rows_that_fit(boundary), rows);
        assert_eq!(rows_that_fit(boundary.next_up()), rows);
    }
}

#[gpui::test]
fn little_search_draws_the_same_result_height_as_the_command_bar(cx: &mut TestAppContext) {
    let browser = open_results(cx, "centred", "glass");
    let main = browser.drawn(cx, "suggestion-0");
    let handle = cx
        .update(|cx| crate::little_search::open(browser.host.clone(), true, cx))
        .expect("Little Ardia search opens");
    cx.run_until_parked();
    let mut search = gpui::VisualTestContext::from_window(handle, cx);
    search.simulate_input("zzzz-no-such-qqqxv");
    search.run_until_parked();
    let row = search
        .debug_bounds("little-search-row-0")
        .expect("Little Ardia renders a suggestion");
    assert_eq!(row.size.height, main.size.height);
    let query = search.debug_bounds("little-search-input").unwrap();
    let title = search.debug_bounds("little-search-title-0").unwrap();
    assert_eq!(query.left(), title.left());
}

#[gpui::test]
fn split_query_and_prompt_align_with_suggestion_titles(cx: &mut TestAppContext) {
    let _clock = super::support::SteppedClock::start();
    let browser = Browser::open(cx);
    browser.new_tab(cx, "https://match.example/");
    browser.act(
        cx,
        Action::OpenSplitPane {
            window: browser.window.clone(),
            side: ardia_state::splits::SplitSide::Right,
            url: None,
        },
    );
    browser.settle_split_motion(cx);
    let prompt = browser.drawn(cx, "split-empty-input");
    browser.typed(cx, "match");
    browser.redraw(cx);
    let query = browser.drawn(cx, "split-empty-input");
    let title = browser.drawn(cx, "split-empty-item-0-title");
    assert_eq!(prompt.left(), query.left());
    assert_eq!(query.left(), title.left());
}
