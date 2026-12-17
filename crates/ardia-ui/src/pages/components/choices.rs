use super::*;
use crate::primitives::controls::ChoiceCard;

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
                ),
        ))
}
