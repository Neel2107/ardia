use super::*;

#[derive(Clone, Copy)]
pub(in crate::onboarding) struct PreviewFrame {
    pub(super) browser: Geo,
    pub pins: Option<Pins>,
    pub width: f32,
    pub height: f32,
    pub style: f32,
    pub new_tab: f32,
    pub diagnostics: Option<(bool, f32)>,
    offset: f32,
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

impl PreviewFrame {
    pub fn new(width: f32, height: f32, style: f32) -> Self {
        let w = (width - INSET_X * 2.0).max(1.0);
        let h = (height - INSET_TOP - INSET_BOTTOM).max(1.0);
        let browser = Geo::of(w, h);
        Self {
            browser,
            pins: None,
            width: w,
            height: h,
            new_tab: 0.0,
            diagnostics: None,
            offset: (INSET_TOP - INSET_BOTTOM) * 0.5,
            style,
        }
    }

    pub(super) fn browser_content(
        self,
        k: Kit,
        motion: &Values,
        inset: f32,
        accent: RgbaColor,
    ) -> AnyElement {
        let slots = |active| {
            self.pins
                .map(|pins| pins.slots(k, motion, active))
                .unwrap_or_default()
        };
        let welcome = || {
            window_state(
                k,
                &Values {
                    site: 0.0,
                    ..*motion
                },
                inset,
                Slots {
                    welcome: Some(nearest_preset(accent)),
                    crumb: Some(None),
                    ..slots(BLANK)
                },
            )
        };
        if self.new_tab == 1.0 {
            return welcome();
        }
        let regular = window_state(k, motion, inset, slots(tab(0)));
        if self.new_tab == 0.0 {
            return regular;
        }
        fill()
            .child(regular)
            .child(fading_layer(self.new_tab).child(welcome()))
            .into_any_element()
    }

    pub(super) fn compose(
        self,
        k: Kit,
        motion: &Values,
        inset: f32,
        browser: Option<Div>,
    ) -> AnyElement {
        let edge = RgbaColor::hexa(if k.look.dark { 0xFFFFFF2E } else { 0x0000002A });
        let (x, y) = light_origin(motion, inset);
        let content = fill()
            .rounded(px(
                (DEFAULT_WINDOW_CORNER_RADIUS * k.g.s - FRAME_BORDER).max(0.0)
            ))
            .overflow_hidden()
            .children(browser)
            .when_some(self.diagnostics, |el, (sharing, opacity)| {
                let tab = window_state(
                    k,
                    &Values {
                        site: 0.0,
                        ..*motion
                    },
                    inset,
                    Slots {
                        sharing: Some(sharing),
                        ..Slots::default()
                    },
                );
                if opacity == 1.0 {
                    el.child(tab)
                } else {
                    el.child(fading_layer(opacity).child(tab))
                }
            })
            .when(k.external_lights, |el| el.child(lights(k, x, y)));
        div()
            .relative()
            .flex_none()
            .w(px(self.width))
            .h(px(self.height))
            .child(
                window_frame(k, edge, DEFAULT_WINDOW_CORNER_RADIUS)
                    .top(px(self.offset))
                    .left_0()
                    .size_full()
                    .child(content),
            )
            .into_any_element()
    }
}

pub(super) fn light_origin(motion: &Values, inset: f32) -> (f32, f32) {
    let y = LIGHTS_TOOLBAR - CARD_INSET + inset;
    (
        mix(25.0, 20.75, motion.lay),
        mix(y, LIGHTS_STRIP, motion.lay) + motion.addr * (LIGHTS_FIELD - y),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appearance_controls_never_resize_or_move_the_browser() {
        for (w, h) in [(760.0, 536.0), (420.0, 300.0)] {
            let full = PreviewFrame::new(w, h, 0.0);
            for progress in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let frame = PreviewFrame::new(w, h, progress);
                assert_eq!(frame.browser, full.browser);
                assert_eq!(
                    (frame.width, frame.height, frame.offset),
                    (w - 16., h - 18., -4.)
                );
            }
        }
    }
}
