// Modified for Farhelm: added by the zoomed-open patch layer.
//! Opening a maximized window on macOS, where the platform window zooms itself before it is shown.
#![cfg(target_os = "macos")]

use gpui::{
    AppContext as _, Bounds, Empty, TestAppContext, WindowBounds, WindowOptions, point, px, size,
};

/// Why: AppKit's zoom is a toggle. If GPUI zoomed again after the platform window opened zoomed, a restored maximized
/// window would come back at its ordinary size.
///
/// Specified: opening a maximized window never calls the platform window's `zoom`. The test window's `zoom` is
/// unimplemented, so a call would panic. That AppKit zooms before the window appears is not covered.
#[gpui::test]
fn a_maximized_window_is_not_zoomed_a_second_time(cx: &mut TestAppContext) {
    let bounds = Bounds::new(point(px(20.), px(30.)), size(px(800.), px(600.)));
    let opened = cx.update(|cx| {
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Maximized(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Empty),
        )
    });
    cx.run_until_parked();
    let window = cx.foreground_executor().block_test(opened);
    assert!(window.is_ok());
}
