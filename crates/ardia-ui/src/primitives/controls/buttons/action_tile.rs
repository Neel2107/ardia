use super::*;
use crate::primitives::tokens::{line_height, type_size};

pub const ACTION_TILE_CAPTION_RISE: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionTileSize {
    Action,
    Compact,
    Stacked,
}

impl ActionTileSize {
    pub const fn height(self) -> f32 {
        match self {
            ActionTileSize::Action => 34.0,
            ActionTileSize::Compact => 32.0,
            ActionTileSize::Stacked => 44.0,
        }
    }

    pub fn corner(self) -> f32 {
        match self {
            ActionTileSize::Stacked => radius::pinned(),
            ActionTileSize::Action | ActionTileSize::Compact => radius::control(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionTileLabel {
    Hidden,
    Inline,
    Below,
}

impl ActionTileLabel {
    pub const fn glyph(self, size: ActionTileSize) -> (f32, f32, SymbolWeight) {
        match (self, size) {
            (ActionTileLabel::Inline, _) => (11.0, 14.0, SymbolWeight::Medium),
            (ActionTileLabel::Below, _) | (_, ActionTileSize::Stacked) => {
                (13.0, 16.0, SymbolWeight::Regular)
            }
            (ActionTileLabel::Hidden, ActionTileSize::Action) => {
                (15.0, 22.0, SymbolWeight::Regular)
            }
            (ActionTileLabel::Hidden, ActionTileSize::Compact) => {
                (14.0, 20.0, SymbolWeight::Regular)
            }
        }
    }
}

pub enum TileGlyph {
    Icon(Icon),
    Named(SharedString),
    Symbol(Arc<dyn crate::host::UiHost>, SharedString),
    Content(AnyElement),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActionTileLook {
    pub rest: Hsla,
    pub hover: Hsla,
    pub pressed: Hsla,
    pub glyph: Hsla,
    pub label: Hsla,
    pub outline: Option<Hsla>,
}

pub fn action_tile_look(p: &Palette, state: ActionTileState, ink: Option<Hsla>) -> ActionTileLook {
    let wash = push_look(p, ButtonKind::Plain);
    let rest = wash.rest.unwrap_or(p.prompt_fill);
    let pressed = wash.pressed.unwrap_or(p.prompt_fill_pressed);
    let glyph = match (ink, state.selected) {
        (Some(ink), _) => ink,
        (None, Some(true)) => p.accent,
        (None, _) => p.icon,
    };
    ActionTileLook {
        rest: if state.open { pressed } else { rest },
        hover: wash.hover.unwrap_or(p.prompt_fill_hover),
        pressed,
        glyph,
        label: ink.unwrap_or(p.text),
        outline: state.outlined.then_some(p.group_border),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActionTileState {
    pub open: bool,
    pub selected: Option<bool>,
    pub outlined: bool,
}

#[derive(IntoElement)]
pub struct ActionTile {
    id: ElementId,
    label: SharedString,
    accessible_name: Option<SharedString>,
    form: ActionTileLabel,
    size: ActionTileSize,
    glyph: Option<TileGlyph>,
    state: ActionTileState,
    ink: Option<Hsla>,
    tip: Option<SharedString>,
    selector: Option<SharedString>,
    p: Palette,
    on_click: Option<ClickHandler>,
    on_context_menu: Option<ClickHandler>,
}

impl ActionTile {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, p: &Palette) -> Self {
        let label = crate::i18n::shared(label.into());
        ActionTile {
            id: id.into(),
            tip: Some(label.clone()),
            label,
            accessible_name: None,
            form: ActionTileLabel::Hidden,
            size: ActionTileSize::Action,
            glyph: None,
            state: ActionTileState::default(),
            ink: None,
            selector: None,
            p: *p,
            on_click: None,
            on_context_menu: None,
        }
    }

    pub fn inline(mut self) -> Self {
        self.form = ActionTileLabel::Inline;
        self.tip = None;
        self
    }

    pub fn stacked(mut self) -> Self {
        self.form = ActionTileLabel::Below;
        self.size = ActionTileSize::Stacked;
        self.tip = None;
        self
    }

    pub fn size(mut self, size: ActionTileSize) -> Self {
        self.size = size;
        self
    }

    pub fn icon(mut self, glyph: Icon) -> Self {
        self.glyph = Some(TileGlyph::Icon(glyph));
        self
    }

    pub fn symbol_name(mut self, name: impl Into<SharedString>) -> Self {
        self.glyph = Some(TileGlyph::Named(name.into()));
        self
    }

    pub fn symbol(
        mut self,
        host: Arc<dyn crate::host::UiHost>,
        name: impl Into<SharedString>,
    ) -> Self {
        self.glyph = Some(TileGlyph::Symbol(host, name.into()));
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.glyph = Some(TileGlyph::Content(content.into_any_element()));
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.state.open = open;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.state.selected = Some(selected);
        self
    }

    pub fn outlined(mut self) -> Self {
        self.state.outlined = true;
        self
    }

    pub fn ink(mut self, ink: Option<Hsla>) -> Self {
        self.ink = ink;
        self
    }

    pub fn tooltip(mut self, text: Option<SharedString>) -> Self {
        self.tip = text.map(crate::i18n::shared);
        self
    }

    pub fn accessible_name(mut self, name: impl Into<SharedString>) -> Self {
        self.accessible_name = Some(crate::i18n::shared(name.into()));
        self
    }

    pub fn selector(mut self, name: impl Into<SharedString>) -> Self {
        self.selector = Some(name.into());
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    pub fn on_context_menu(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_context_menu = Some(Rc::new(handler));
        self
    }

    pub fn look(&self) -> ActionTileLook {
        action_tile_look(&self.p, self.state, self.ink)
    }

    fn draw_glyph(&self, glyph: TileGlyph, ink: Hsla) -> AnyElement {
        let (side, frame, weight) = self.form.glyph(self.size);
        let framed = |child: AnyElement| {
            div()
                .flex_none()
                .size(px(frame))
                .flex()
                .items_center()
                .justify_center()
                .child(child)
                .into_any_element()
        };
        match glyph {
            TileGlyph::Icon(glyph) => {
                framed(icon(glyph, side, ink).weight(weight).into_any_element())
            }
            TileGlyph::Named(name) => framed(
                match Icon::from_symbol(&name) {
                    Some(glyph) => icon(glyph, side, ink),
                    None => crate::primitives::icons::symbol_icon(name, Icon::Globe, side, ink),
                }
                .weight(weight)
                .into_any_element(),
            ),
            TileGlyph::Symbol(host, name) => {
                crate::icon_picker::symbols::symbol(host.as_ref(), &name, side, frame, weight, ink)
            }
            TileGlyph::Content(content) => content,
        }
    }

    fn caption(&self, look: &ActionTileLook) -> Option<Div> {
        let text = self.label.clone();
        match self.form {
            ActionTileLabel::Hidden => None,
            ActionTileLabel::Inline => Some(
                div()
                    .min_w_0()
                    .truncate()
                    .text_size(px(type_size::small()))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(look.label)
                    .child(text),
            ),
            ActionTileLabel::Below => Some(
                div()
                    .relative()
                    .top(px(-ACTION_TILE_CAPTION_RISE))
                    .text_size(px(type_size::tiny()))
                    .line_height(px(line_height::tiny()))
                    .text_color(look.label)
                    .whitespace_nowrap()
                    .child(text),
            ),
        }
    }
}

impl RenderOnce for ActionTile {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let look = self.look();
        let p = self.p;
        let corner = self.size.corner();
        let form = self.form;
        let handler = self.on_click.take();
        let Pressable {
            element,
            shown,
            focused,
        } = interactive(
            self.id.clone(),
            None,
            handler.is_some(),
            window,
            cx,
            |hovered, pressed| hovered || pressed,
            true,
        );
        let swap = if shown.pressed {
            look.pressed
        } else {
            look.hover
        };
        let layers = if handler.is_some() {
            hover_swap(shown, look.rest, swap, corner)
        } else {
            vec![fill_layer(look.rest, corner)]
        };
        let glyph = self
            .glyph
            .take()
            .map(|glyph| self.draw_glyph(glyph, look.glyph));
        let caption = self.caption(&look);
        let context_menu = self.on_context_menu.take();
        let interactive_tile = handler.is_some();
        let name = self
            .accessible_name
            .take()
            .unwrap_or_else(|| self.label.clone());
        clicks(element, handler, Some(name))
            .when_some(self.state.selected, |this, selected| {
                this.aria_selected(selected)
            })
            .when(self.state.open, |this| this.aria_expanded(true))
            .when_some(self.selector.take(), |this, name| {
                this.debug_selector(move || name.to_string())
            })
            .relative()
            .h(px(self.size.height()))
            .when(form != ActionTileLabel::Inline, |this| {
                this.w_full().min_w_0()
            })
            .when(form == ActionTileLabel::Inline, |this| {
                this.flex_none().px(px(space::M))
            })
            .flex()
            .when(form == ActionTileLabel::Below, |this| {
                this.flex_col().gap(px(space::XS))
            })
            .items_center()
            .justify_center()
            .when(form == ActionTileLabel::Inline, |this| {
                this.gap(px(space::XS))
            })
            .when(interactive_tile, |this| this.cursor_pointer())
            .children(layers)
            .when_some(look.outline, |this, color| {
                this.child(border_layer(color, hairline::PANEL, corner))
            })
            .when_some(glyph, |this, glyph| {
                this.child(div().relative().flex().child(glyph))
            })
            .when_some(caption, |this, caption| this.child(caption))
            .when_some(context_menu, |this, handler| {
                this.on_mouse_down(MouseButton::Right, move |event, window, cx| {
                    cx.stop_propagation();
                    let click = ClickEvent::Mouse(gpui::MouseClickEvent {
                        down: event.clone(),
                        up: gpui::MouseUpEvent {
                            button: event.button,
                            position: event.position,
                            modifiers: event.modifiers,
                            click_count: event.click_count,
                        },
                    });
                    handler(&click, window, cx);
                })
            })
            .when_some(self.tip.take(), |this, text| {
                this.tooltip(tooltip(text, &p))
            })
            .when(focused, |this| {
                this.child(focus_ring(p.form_accent, corner, false))
            })
    }
}
