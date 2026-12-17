use super::*;
use crate::primitives::controls::{ChoiceCard, ChoiceInk, RadioInk, TabControl};

pub(super) fn examples(p: &Palette, folder: usize, cx: &Context<Gallery>) -> Div {
    stack()
        .gap(px(space::XXL))
        .child(group(
            p,
            "Option rows",
            "Option padding and corners",
            stack().gap(px(space::XXS)).children(
                ["Ask every time", "Always allow"]
                    .into_iter()
                    .enumerate()
                    .map(|(index, name)| {
                        ListRow::new(("gallery-option", index), p)
                            .label(name)
                            .density(list::ListRowDensity::Option)
                            .selected(index == 0)
                            .child(div().flex_1().child(name))
                    }),
            ),
        ))
        .child(group(
            p,
            "Group boxes",
            "Card and well corners  ·  One-line empty message",
            stack()
                .gap(px(space::M))
                .child(list::group_box(p).child(list::empty_line("No downloads yet", p)))
                .child(list::group_well(p).child(list::empty_line("No matches", p))),
        ))
        .child(group(
            p,
            "Tab chips",
            "Selected fill  ·  Backing  ·  Outline  ·  Content inset  ·  Count chip",
            row()
                .gap(px(space::M))
                .children([(0usize, "Pinned"), (1, "Muted")].map(|(index, name)| {
                    let row_group = format!("gallery-tab-chip-{index}");
                    let frame = TabControl::frame(
                        ("gallery-tab-frame", index),
                        space::XXL,
                        radius::control(),
                    )
                    .group(row_group.clone())
                    .gap(px(space::S))
                    .child(div().flex_1().child(name))
                    .child(TabControl::chip(row_group, space::L, radius::badge(), p).child("3"));
                    let framed = TabControl::content_inset(frame, space::M, space::S);
                    let filled = TabControl::selected_fill(framed, index == 0, p);
                    let backed = TabControl::backing(filled, (index == 1).then_some(p.group_fill));
                    TabControl::outline(
                        backed,
                        crate::primitives::tokens::HAIRLINE,
                        p.pinned_resting_stroke,
                    )
                    .flex_1()
                })),
        ))
        .child(group(
            p,
            "Choice cards",
            "Radio card with preview  ·  Plain card",
            row()
                .gap(px(space::M))
                .child(
                    ChoiceCard::new("gallery-choice-vertical", "Vertical tabs", folder == 0, p)
                        .subtitle("Tabs live in the sidebar")
                        .preview(
                            div()
                                .h(px(space::HUGE))
                                .w_full()
                                .rounded(px(radius::control()))
                                .bg(p.group_fill),
                        )
                        .on_click(local_action(cx, |s| s.folder = 0))
                        .flex_1(),
                )
                .child(
                    ChoiceCard::new("gallery-choice-top", "Horizontal tabs", folder == 1, p)
                        .subtitle("Tabs run along the top")
                        .plain()
                        .on_click(local_action(cx, |s| s.folder = 1))
                        .flex_1(),
                )
                .child(
                    ChoiceCard::new("gallery-choice-ink", "Over a backdrop", folder == 1, p)
                        .subtitle("Ink palette from its surface")
                        .ink(backdrop_ink(p))
                        .on_click(local_action(cx, |s| s.folder = 1 - s.folder))
                        .flex_1(),
                ),
        ))
}

fn backdrop_ink(p: &Palette) -> ChoiceInk {
    ChoiceInk {
        rest: p.control,
        hover: p.control_hover,
        selected: p.control_pressed,
        edge: p.divider,
        edge_selected: p.text_secondary,
        title: p.text,
        subtitle: p.text_tertiary,
        radio: RadioInk {
            fill: p.control,
            border: p.control_border,
            on: p.text,
            dot: p.control,
        },
    }
}
