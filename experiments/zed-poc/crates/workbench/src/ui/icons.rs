use gpui::{Hsla, Styled as _, Svg, px, svg};

/// A migrated OpenIDEA icon, tinted like the surrounding text.
pub fn icon(name: &'static str, size: f32, color: Hsla) -> Svg {
    svg()
        .path(format!("openidea/{name}.svg"))
        .size(px(size))
        .text_color(color)
}
