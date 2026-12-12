use super::super::preview::{STYLE_STAGE_H, STYLE_STAGE_W};
use super::*;

#[derive(Clone, Copy)]
pub(in crate::onboarding) struct PreviewFrame {
    pub(super) browser: Geo,
    pub pins: Option<Pins>,
    pub desktop: Option<Navigation>,
    pub width: f32,
    pub height: f32,
    pub style: f32,
    pub scale: f32,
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
            desktop: None,
            width: mix(w, STYLE_STAGE_W, style),
            height: mix(h, STYLE_STAGE_H, style),
            scale: mix(browser.s, 1.0, style),
            diagnostics: None,
            offset: (INSET_TOP - INSET_BOTTOM) * 0.5 * (1.0 - style),
            style,
        }
    }

    pub(super) fn browser_opacity(self) -> f32 {
        (1.0 - self.style / 0.6).max(0.0)
    }

    pub(in crate::onboarding) fn style_opacity(self) -> f32 {
        ((self.style - 0.25) / 0.75).max(0.0)
    }

    pub(super) fn compose(
        self,
        k: Kit,
        motion: &Values,
        inset: f32,
        browser: Option<Div>,
        style: Option<AnyElement>,
    ) -> AnyElement {
        let mut frame = k;
        frame.g.s = self.scale;
        let edge = RgbaColor::hexa(if k.look.dark { 0xFFFFFF2E } else { 0x0000002A });
        let t = self.style;
        let (x, y) = light_origin(motion, inset);
        let content = fill()
            .rounded(px((DEFAULT_WINDOW_CORNER_RADIUS * self.scale
                - FRAME_BORDER)
                .max(0.0)))
            .overflow_hidden()
            .children(browser.map(|body| {
                if t == 0.0 {
                    body
                } else {
                    fading_layer(self.browser_opacity())
                        .w(px(self.browser.w * self.browser.s))
                        .h(px(self.browser.h * self.browser.s))
                        .child(body)
                }
            }))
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
            .children(style.map(|body| fading_layer(self.style_opacity()).child(body)))
            .when(k.external_lights, |el| {
                el.child(lights(frame, mix(x, 29.0, t), mix(y, 24.0, t)))
            });
        div()
            .relative()
            .flex_none()
            .w(px(self.width))
            .h(px(self.height))
            .child(
                window_frame(frame, edge, DEFAULT_WINDOW_CORNER_RADIUS)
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
    fn preview_bounds_preserve_the_browser_and_style_endpoints() {
        let full = PreviewFrame::new(760.0, 536.0, 0.0);
        let style = PreviewFrame::new(760.0, 536.0, 1.0);
        assert_eq!((full.width, full.height, full.offset), (744.0, 518.0, -4.0));
        assert_eq!(
            (style.width, style.height, style.offset),
            (420.0, 380.0, 0.0)
        );
        let mid = PreviewFrame::new(760.0, 536.0, 0.5);
        assert_eq!((mid.width, mid.height, mid.offset), (582.0, 449.0, -2.0));
        assert_eq!(full.browser, mid.browser);
        assert_eq!(full.browser, style.browser);
        assert!(full.scale < mid.scale && mid.scale < style.scale);
    }
}
