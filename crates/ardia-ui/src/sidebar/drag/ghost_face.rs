use super::*;

pub fn ghost_fill(c: &Chrome) -> Hsla {
    let theme = &c.look.theme;
    let [top, bottom] = theme.window_tint;
    let sidebar_color = if theme.custom.is_some() {
        top
    } else {
        RgbaColor {
            r: (top.r + bottom.r) / 2.0,
            g: (top.g + bottom.g) / 2.0,
            b: (top.b + bottom.b) / 2.0,
            a: 1.0,
        }
    };
    let selected = theme.roles.tab_selected.over(sidebar_color.opaque());
    let accent = if theme.custom.is_some() {
        sidebar_color
    } else {
        theme.backdrop.tint.color
    };
    let ink = theme.row_selected_text;
    let light_ink = ink.contrast_ratio(RgbaColor::BLACK) > ink.contrast_ratio(RgbaColor::WHITE);
    let step = if light_ink {
        -GHOST_STEP_DEEPER
    } else {
        GHOST_STEP_LIGHTER
    };
    hsla(tone_step(selected, accent, step))
}

#[derive(Clone)]
pub enum GhostArt {
    Folder {
        id: gpui::SharedString,
        side: f32,
        palette: crate::sidebar::group_list::FolderPalette,
    },
    Mosaic(Vec<Vec<Favicon>>),
    Panes(crate::sidebar::split_rules::GhostPanes),
}

fn ghost_icon(ghost: &Ghost, tile: bool) -> AnyElement {
    match &ghost.art {
        Some(GhostArt::Folder { id, side, palette }) => {
            crate::sidebar::group_list::folder_art(id.clone(), false, *side, *palette)
                .into_any_element()
        }
        Some(GhostArt::Mosaic(rows)) if tile => {
            let cell = crate::sidebar::folders::MOSAIC_CELL;
            div()
                .size_full()
                .flex()
                .flex_col()
                .justify_around()
                .children(rows.iter().map(|row| {
                    div()
                        .flex()
                        .items_center()
                        .justify_around()
                        .children(row.iter().map(|favicon| {
                            div()
                                .flex_none()
                                .size(px(cell))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(render_favicon(favicon, cell, &ghost.p))
                        }))
                }))
                .into_any_element()
        }
        _ => render_favicon(&ghost.favicon, 16., &ghost.p),
    }
}

pub fn ghost_face(
    ghost: &Ghost,
    w: f32,
    h: f32,
    radius: f32,
    tile: bool,
    lifted: f32,
) -> gpui::Div {
    let (dark_alpha, light_alpha, blur, y) = DRAG_GHOST_SHADOW;
    let alpha = if ghost.p.dark {
        dark_alpha
    } else {
        light_alpha
    };
    let lift_shadow = vec![shadow(Hsla::black().opacity(alpha * lifted), y, blur)];
    if let Some(art) = ghost.tile_art.as_ref().filter(|_| tile) {
        return div()
            .debug_selector(|| "drag-ghost-tile-face".into())
            .w(px(w))
            .h(px(h))
            .rounded(px(radius))
            .shadow(lift_shadow)
            .child(
                div()
                    .debug_selector(|| "drag-ghost-tile-look".into())
                    .size_full()
                    .rounded(px(radius))
                    .continuous_corners()
                    .overflow_hidden()
                    .opacity(GHOST_OPACITY)
                    .child(art(w)),
            );
    }
    let panes = match &ghost.art {
        Some(GhostArt::Panes(panes)) if !tile => Some(panes.clone()),
        _ => None,
    };
    let labelled = !tile && panes.is_none();
    div()
        .debug_selector(move || {
            if tile {
                "drag-ghost-tile-face".into()
            } else {
                "drag-ghost-row-face".into()
            }
        })
        .w(px(w))
        .h(px(h))
        .rounded(px(radius))
        .shadow(lift_shadow)
        .child(
            div()
                .size_full()
                .rounded(px(radius))
                .when(tile, |d| d.continuous_corners())
                .opacity(GHOST_OPACITY)
                .bg(ghost.fill)
                .border(px(DRAG_GHOST_BORDER))
                .border_color(ghost.tokens.drag_border)
                .flex()
                .items_center()
                .overflow_hidden()
                .when(tile, |d| d.justify_center())
                .when(labelled, |d| {
                    d.pl(px(sidebar::ROW_CONTENT_LEFT))
                        .pr(px(sidebar::ROW_TRAILING))
                        .gap(px(row_look::SPACE_M))
                })
                .when_some(panes, |d, panes| {
                    d.child(crate::sidebar::split_rules::ghost_pane_chips(
                        &panes, ghost.ink, &ghost.p,
                    ))
                })
                .when_some(ghost.container.filter(|_| labelled), |d, mark| {
                    d.child(row_look::container_wash_inside_border(
                        mark,
                        radius,
                        DRAG_GHOST_BORDER,
                    ))
                })
                .when(tile || labelled, |d| d.child(ghost_icon(ghost, tile)))
                .when(labelled, |d| {
                    d.child(
                        fade_label(ghost.title.clone(), ghost.ink, ghost.title_size)
                            .weight(if ghost.kind == DragKind::Group {
                                FontWeight::MEDIUM
                            } else {
                                FontWeight::NORMAL
                            })
                            .line_height(crate::primitives::tokens::line_height::PROSE_BODY),
                    )
                }),
        )
        .when(ghost.count > 1 && ghost.art.is_none(), |d| {
            d.relative().child(ghost_count(ghost))
        })
}

pub fn ghost_faces(
    ghost: &Ghost,
    w: f32,
    h: f32,
    radius: f32,
    tile: f32,
    lifted: f32,
) -> AnyElement {
    if tile >= 1.0 || tile <= 0.0 {
        return ghost_face(ghost, w, h, radius, tile >= 1.0, lifted).into_any_element();
    }
    let layer = |shown: bool, opacity: f32| {
        div()
            .absolute()
            .top_0()
            .left_0()
            .opacity(opacity)
            .child(ghost_face(ghost, w, h, radius, shown, lifted * opacity))
    };
    div()
        .relative()
        .w(px(w))
        .h(px(h))
        .child(layer(false, 1.0 - tile))
        .child(layer(true, tile))
        .into_any_element()
}

fn ghost_count(ghost: &Ghost) -> AnyElement {
    let (top, right) = GHOST_BADGE_OFFSET;
    div()
        .absolute()
        .top(px(top))
        .right(px(right))
        .debug_selector(|| "drag-ghost-count".into())
        .child(
            crate::primitives::controls::badge(ghost.count.to_string(), &ghost.p)
                .tone(crate::primitives::controls::BadgeTone::Accent),
        )
        .into_any_element()
}
