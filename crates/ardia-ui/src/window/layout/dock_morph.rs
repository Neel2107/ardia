use super::{ChromeLayout, LayoutInput, Rect, strip_peek_rect, strip_rect};
use ardia_theme::layout::PageFrame;

impl ChromeLayout {
    pub fn docking_strip(&self) -> Option<(Rect, f32)> {
        self.strip_peek
            .and(self.docking)
            .map(|dock| (strip_rect(self.width, 1.0), dock))
    }
}

pub(super) fn docking(input: &LayoutInput, dock: f32) -> Option<f32> {
    (input.docks_from_peek > 0.0 && dock < 1.0).then_some(dock)
}

fn mix(from: f32, to: f32, dock: f32) -> f32 {
    from + (to - from) * dock.clamp(0.0, 1.0)
}

pub(super) fn toward(floating: Rect, docked: Rect, dock: f32) -> Rect {
    Rect::new(
        mix(floating.x, docked.x, dock),
        mix(floating.y, docked.y, dock),
        mix(floating.w, docked.w, dock),
        mix(floating.h, docked.h, dock),
    )
}

pub(super) fn strip_card(
    input: &LayoutInput,
    frame: PageFrame,
    width: f32,
    dock: f32,
    shown: bool,
) -> (Option<Rect>, Option<f32>) {
    let Some(dock) = docking(input, dock).filter(|_| shown) else {
        return (None, None);
    };
    let floating = strip_peek_rect(frame, width, input.docks_from_peek);
    (
        Some(toward(floating, strip_rect(width, 1.0), dock)),
        Some(dock),
    )
}

pub(crate) fn mix_point(floating: [f32; 2], docked: [f32; 2], dock: f32) -> [f32; 2] {
    [
        mix(floating[0], docked[0], dock),
        mix(floating[1], docked[1], dock),
    ]
}

#[cfg(test)]
mod tests {
    use super::super::{LayoutInput, chrome_layout};
    use ardia_state::model::EffectiveLayout;

    fn floating(trailing: bool, shown: f32) -> LayoutInput {
        LayoutInput {
            trailing,
            dock: 0.0,
            peek: 0.0,
            docks_from_peek: shown,
            ..LayoutInput::for_tests(EffectiveLayout::ArcSidebar)
        }
    }

    #[test]
    fn docking_from_a_full_or_half_open_peek_carries_the_card_to_the_docked_frame() {
        for (trailing, shown) in [(false, 1.0), (true, 1.0), (false, 0.5), (true, 0.5)] {
            let start = floating(trailing, shown);
            let resting = chrome_layout(LayoutInput {
                docks_from_peek: 0.0,
                peek: shown,
                ..start
            });
            let docked = chrome_layout(LayoutInput { dock: 1.0, ..start });
            let first = chrome_layout(start);
            assert_eq!(first.peek, resting.peek, "the dock starts at the peek");
            assert_eq!(first.sidebar, None);
            assert_eq!(first.docking, Some(0.0));
            assert!(first.resize.is_none());
            let landed = docked.sidebar.expect("docked");
            assert_eq!(docked.peek, None);
            assert_eq!(docked.docking, None);
            let rest = resting.peek.expect("a peek");
            let mut last = first;
            for step in 1..10 {
                let dock = step as f32 / 10.0;
                let mid = chrome_layout(LayoutInput { dock, ..start });
                let rect = mid.peek.expect("the card stays drawn while it docks");
                assert_eq!(mid.sidebar, None);
                assert_eq!(mid.docking, Some(dock));
                assert!((mid.peek_shown() - 1.0).abs() < f32::EPSILON);
                let previous = last.peek.expect("a card");
                let toward =
                    |from: f32, now: f32, to: f32| (now - from) * (to - from).signum() >= 0.0;
                assert!(toward(previous.x, rect.x, landed.x));
                assert!(toward(previous.y, rect.y, landed.y));
                assert!(toward(previous.h, rect.h, landed.h));
                assert!(toward(last.card.x, mid.card.x, docked.card.x));
                assert!(toward(
                    last.card.right(),
                    mid.card.right(),
                    docked.card.right()
                ));
                assert!(rect.y > landed.y && rect.y < rest.y);
                last = mid;
            }
        }
    }
}
