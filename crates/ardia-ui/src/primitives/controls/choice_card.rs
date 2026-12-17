use crate::look::Palette;
use crate::primitives::tokens::typography::TextRole;
use crate::scale::px;
use ardia_theme::tokens::space;
use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, Hsla, Interactivity, IntoElement, ParentElement,
    RenderOnce, SharedString, Stateful, StyleRefinement, Styled, Window, div, prelude::*,
};

use super::{PushButton, RadioLook, radio};

pub const CHOICE_CARD_GAP: f32 = space::ML;
pub const CHOICE_CARD_MARK_GAP: f32 = space::M;

#[derive(IntoElement)]
pub struct ChoiceCard {
    root: Stateful<Div>,
    title: SharedString,
    subtitle: Option<SharedString>,
    preview: Option<AnyElement>,
    radio: bool,
    selected: bool,
    p: Palette,
}

impl ChoiceCard {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        selected: bool,
        p: &Palette,
    ) -> Self {
        let title = crate::i18n::shared(title.into());
        ChoiceCard {
            root: PushButton::card_tile(id, title.clone(), selected, p)
                .flex()
                .flex_col()
                .gap(px(CHOICE_CARD_GAP)),
            title,
            subtitle: None,
            preview: None,
            radio: true,
            selected,
            p: *p,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(crate::i18n::shared(subtitle.into()));
        self
    }

    pub fn preview(mut self, preview: impl IntoElement) -> Self {
        self.preview = Some(preview.into_any_element());
        self
    }

    pub fn plain(mut self) -> Self {
        self.radio = false;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.root = self.root.on_click(handler);
        self
    }

    pub fn fill(&self) -> Hsla {
        PushButton::card_fill(self.selected, &self.p)
    }

    pub fn text_inks(&self) -> (Hsla, Hsla) {
        (self.p.text, self.p.text_secondary)
    }

    pub const fn title_role() -> TextRole {
        TextRole::SupportingEmphasis
    }

    pub const fn subtitle_role() -> TextRole {
        TextRole::Caption
    }
}

impl Styled for ChoiceCard {
    fn style(&mut self) -> &mut StyleRefinement {
        self.root.style()
    }
}

impl InteractiveElement for ChoiceCard {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.root.interactivity()
    }
}

impl StatefulInteractiveElement for ChoiceCard {}

impl RenderOnce for ChoiceCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let (title_ink, subtitle_ink) = self.text_inks();
        let text = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(
                Self::title_role()
                    .apply(div())
                    .text_color(title_ink)
                    .child(self.title),
            )
            .when_some(self.subtitle, |this, subtitle| {
                this.child(
                    Self::subtitle_role()
                        .apply(div())
                        .text_color(subtitle_ink)
                        .child(subtitle),
                )
            });
        self.root.children(self.preview).child(
            div()
                .flex()
                .items_center()
                .gap(px(CHOICE_CARD_MARK_GAP))
                .when(self.radio, |row| {
                    row.child(radio(self.selected, RadioLook::Form, &self.p))
                })
                .child(text),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choice_cards_take_the_card_tile_face_and_text_roles() {
        let state = crate::mock::fresh_state();
        for appearance in [gpui::WindowAppearance::Dark, gpui::WindowAppearance::Light] {
            let p = crate::look::Look::new(&state, "missing", appearance).p;
            let mut picked =
                ChoiceCard::new("layout", "Vertical tabs", true, &p).subtitle("Tabs on the side");
            assert_eq!(picked.fill(), PushButton::card_fill(true, &p));
            assert_eq!(picked.text_inks(), (p.text, p.text_secondary));
            let style = picked.style();
            assert_eq!(style.padding.left, Some(px(space::ML).into()));
            assert_eq!(
                style.background,
                Some(PushButton::card_fill(true, &p).into())
            );
            assert_eq!(style.border_color, Some(p.form_accent));
            let mut resting = ChoiceCard::new("layout", "Horizontal tabs", false, &p).plain();
            assert!(!resting.radio);
            assert_eq!(resting.style().border_color, Some(p.group_stroke));
        }
        assert_eq!(ChoiceCard::title_role(), TextRole::SupportingEmphasis);
        assert_eq!(ChoiceCard::subtitle_role(), TextRole::Caption);
    }
}
