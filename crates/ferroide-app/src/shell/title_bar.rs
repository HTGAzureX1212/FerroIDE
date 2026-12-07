//! Frameless window title bar.

use gpui_kit::{
    InteractiveElement, IntoElement, MouseButton, ParentElement, Styled, component::Theme, div, px,
};

/// Render the main toolbar.
pub fn render(theme: &Theme) -> impl IntoElement {
    let pad = if cfg!(target_os = "macos") {
        // Leave room for the traffic lights macOS draws for us.
        px(80.0)
    } else {
        px(12.0)
    };

    div()
        .id("main-titlebar")
        .h(px(44.0))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .bg(theme.tokens.title_bar)
        .pl(pad)
        .pr(px(8.0))
        .child(
            // The empty center is the window drag area.
            div()
                .flex_1()
                .h_full()
                .on_mouse_down(MouseButton::Left, |event, window, _| {
                    if event.click_count == 2 {
                        window.titlebar_double_click();
                    } else {
                        window.start_window_move();
                    }
                }),
        )
}
