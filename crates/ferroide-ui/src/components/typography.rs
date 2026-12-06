//! Semantic text presets for gpui-component's [`Label`].
//!
//! These presets use the active theme's typography scale, so components do not
//! repeat font sizes and colors at each call site.

use gpui_kit::{
    FontWeight, SharedString, Styled,
    component::{Theme, label::Label},
    px,
};

/// Semantic typography constructors for [`Label`].
pub trait LabelExt: Sized {
    /// Create a large, bold heading label.
    fn heading(text: impl Into<SharedString>, theme: &Theme) -> Self;

    /// Create a default body label.
    fn body(text: impl Into<SharedString>, theme: &Theme) -> Self;

    /// Create a small, muted supporting label.
    fn caption(text: impl Into<SharedString>, theme: &Theme) -> Self;

    /// Create a secondary detail label with the full foreground color.
    fn detail(text: impl Into<SharedString>, theme: &Theme) -> Self;

    /// Create a monospace body label.
    fn mono(text: impl Into<SharedString>, theme: &Theme) -> Self;

    /// Apply the muted foreground color to an existing label.
    fn muted(self, theme: &Theme) -> Self;
}

impl LabelExt for Label {
    fn heading(text: impl Into<SharedString>, theme: &Theme) -> Self {
        let style = theme.typography_tokens().xl;

        Label::new(text)
            .text_size(style.size)
            .line_height(style.size * 1.35)
            .font_weight(FontWeight::BOLD)
            .text_color(theme.foreground)
    }

    fn body(text: impl Into<SharedString>, theme: &Theme) -> Self {
        let style = theme.typography_tokens().sm;

        Label::new(text)
            .text_size(style.size)
            .line_height(style.size * 1.4)
            .text_color(theme.foreground)
    }

    fn caption(text: impl Into<SharedString>, theme: &Theme) -> Self {
        let style = theme.typography_tokens().xs;

        Label::new(text)
            .text_size(style.size)
            .line_height(style.size * 1.3)
            .text_color(theme.foreground.opacity(0.7))
    }

    fn detail(text: impl Into<SharedString>, theme: &Theme) -> Self {
        let style = theme.typography_tokens().sm;
        let size = style.size + px(1.0);

        Label::new(text)
            .text_size(size)
            .line_height(size * 1.35)
            .text_color(theme.foreground)
    }

    fn mono(text: impl Into<SharedString>, theme: &Theme) -> Self {
        let style = theme.typography_tokens().mono_md;

        Label::new(text)
            .font_family(theme.mono_font_family.clone())
            .text_size(style.size)
            .line_height(style.size * 1.35)
    }

    fn muted(self, theme: &Theme) -> Self {
        self.text_color(theme.muted_foreground)
    }
}
