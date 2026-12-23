// Modified for Farhelm: changed or added by the patch layers in vendor/patches/gpui/ (vendor/README.md, "GPUI").
//! `Window::activate_window_with_token` on a platform that has no activation tokens.

use gpui::{Empty, TestAppContext};

/// Why: a second launch brings the running app forward through this call on every platform, and only Wayland does
/// anything with the token. Elsewhere it has to be an ordinary activation, or the second launch would do nothing.
///
/// Specified: with another window active, activating a window with a token on a platform without its own support makes
/// that window the active one. What Wayland does with the token needs a compositor and is not covered here.
#[gpui::test]
fn a_token_activates_the_window_where_the_platform_has_no_tokens(cx: &mut TestAppContext) {
    let first = cx.add_window(|_, _| Empty);
    let second = cx.add_window(|_, _| Empty);
    second
        .update(cx, |_, window, _| window.activate_window())
        .unwrap();
    cx.run_until_parked();
    // The premise: the window about to be activated is not active already.
    assert_eq!(cx.update(|cx| cx.active_window()), Some(second.into()));

    first
        .update(cx, |_, window, _| {
            window.activate_window_with_token("another client's token".into())
        })
        .unwrap();
    cx.run_until_parked();
    assert_eq!(cx.update(|cx| cx.active_window()), Some(first.into()));
}
