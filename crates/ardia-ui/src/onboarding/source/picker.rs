use super::{FLOW_ARROW, FLOW_ICON, FLOW_TEXT_WIDTH, PICK_MARK, ROW_WIDTH, space};

const PICK_ROW: f32 = PICK_MARK + space::S + 14.0;

fn pick_columns() -> usize {
    ((FLOW_TEXT_WIDTH + space::XL) / (PICK_MARK + space::XL))
        .floor()
        .max(1.0) as usize
}

pub fn list_height(count: usize) -> f32 {
    if count == 0 {
        return 0.0;
    }
    let rows = count.div_ceil(pick_columns()) as f32;
    rows * PICK_ROW + (rows - 1.0) * space::XL + space::HUGE + FLOW_ARROW
}

pub(super) fn pick_position(index: usize, count: usize) -> (f32, f32) {
    let columns = pick_columns();
    let row = index / columns;
    let width = columns.min(count - row * columns);
    let offset = (index % columns) as f32 - (width - 1) as f32 / 2.0;
    let x = (ROW_WIDTH - PICK_MARK) / 2.0 + offset * (PICK_MARK + space::XL);
    (x, row as f32 * (PICK_ROW + space::XL))
}

pub(super) fn mark_frame(
    origin: Option<(f32, f32)>,
    list: f32,
    path: f32,
    row_y: f32,
    opacity: f32,
) -> (f32, f32, f32, f32) {
    let Some(origin) = origin else {
        return (0.0, row_y, FLOW_ICON, path.powi(3) * opacity);
    };
    let side = FLOW_ICON + (PICK_MARK - FLOW_ICON) * list;
    (
        origin.0 * list,
        row_y + (origin.1 - row_y) * list,
        side,
        opacity,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_row_stays_centered_when_the_picker_wraps() {
        let (x, y) = pick_position(4, 5);
        assert_eq!(x, (ROW_WIDTH - PICK_MARK) / 2.0);
        assert_eq!(y, PICK_ROW + space::XL);
        assert_eq!(pick_position(0, 1), (x, 0.0));
    }

    #[test]
    fn the_selected_icon_travels_from_its_slot_into_the_import_row() {
        for index in 0..5 {
            let (x, y) = pick_position(index, 5);
            let frame = |list| mark_frame(Some((x, y)), list, 1.0 - list, 24.0, 1.0);
            assert_eq!(frame(1.0), (x, y, PICK_MARK, 1.0));
            assert_eq!(
                frame(0.5),
                (
                    x / 2.0,
                    (y + 24.0) / 2.0,
                    (PICK_MARK + FLOW_ICON) / 2.0,
                    1.0
                )
            );
            assert_eq!(frame(0.0), (0.0, 24.0, FLOW_ICON, 1.0));
        }
    }

    #[test]
    fn missing_icons_fade_at_full_size_without_leaving_their_slot() {
        let mut last = 0.0;
        for step in 0..=30 {
            let t = step as f32 / 30.0;
            let path = crate::window::motion::Curve::EaseOut.apply(t);
            let (x, y, side, alpha) = mark_frame(None, 1.0 - path, path, 24.0, 1.0);
            assert_eq!((x, y, side), (0.0, 24.0, FLOW_ICON));
            assert!((0.0..0.08).contains(&(alpha - last)));
            last = alpha;
        }
        assert_eq!(last, 1.0);
    }

    #[test]
    fn swapping_icons_changes_only_opacity_after_the_picker_clears() {
        for origin in [None, Some(pick_position(1, 4))] {
            for opacity in [0.0, 0.25, 0.5, 0.75, 1.0] {
                assert_eq!(
                    mark_frame(origin, 0.0, 1.0, 24.0, opacity),
                    (0.0, 24.0, FLOW_ICON, opacity)
                );
            }
        }
    }
}
