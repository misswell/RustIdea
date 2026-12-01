use gpui::{AnyElement, Hsla, IntoElement as _, Styled as _, img, px, svg};

/// A migrated OpenIDEA icon, tinted like the surrounding text.
pub fn icon(name: &'static str, size: f32, color: Hsla) -> AnyElement {
    if crate::icons_generated::is_colored(name) {
        img(format!("openidea/{name}.png"))
            .size(px(size))
            .into_any_element()
    } else {
        svg()
            .path(format!("openidea/{name}.svg"))
            .size(px(size))
            .text_color(color)
            .into_any_element()
    }
}
