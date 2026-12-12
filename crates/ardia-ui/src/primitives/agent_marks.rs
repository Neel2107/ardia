use std::sync::{Arc, LazyLock};

use gpui::{
    AnyElement, Hsla, Image, ImageFormat, IntoElement, ObjectFit, Styled, StyledImage, img, svg,
};

use crate::scale::px;

enum Mark {
    Tinted(&'static [u8]),
    Colored(&'static LazyLock<Arc<Image>>),
}

macro_rules! source {
    ($file:literal) => {
        include_bytes!(concat!("../../assets/agent-marks/", $file, ".svg"))
    };
}

macro_rules! colored {
    ($file:literal) => {{
        static IMAGE: LazyLock<Arc<Image>> = LazyLock::new(|| {
            Arc::new(Image::from_bytes(ImageFormat::Svg, source!($file).to_vec()))
        });
        Mark::Colored(&IMAGE)
    }};
}

fn mark_of(agent: &str) -> Option<Mark> {
    Some(match agent {
        "Claude Code" => colored!("claude"),
        "Codex" => Mark::Tinted(source!("openai")),
        "Cursor Agent" => Mark::Tinted(source!("cursor")),
        "Gemini CLI" => colored!("gemini"),
        "OpenCode" => Mark::Tinted(source!("opencode")),
        "Copilot CLI" => Mark::Tinted(source!("copilot")),
        _ => return None,
    })
}

pub fn agent_mark(agent: &str, side: f32, tint: Hsla) -> Option<AnyElement> {
    Some(match mark_of(agent)? {
        Mark::Tinted(source) => svg()
            .data(source)
            .size(px(side))
            .flex_none()
            .text_color(tint)
            .into_any_element(),
        Mark::Colored(image) => img(Arc::clone(image))
            .size(px(side))
            .flex_none()
            .object_fit(ObjectFit::Contain)
            .into_any_element(),
    })
}
