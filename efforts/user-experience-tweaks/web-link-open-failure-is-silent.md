# Clicking a web link does nothing visible when the system cannot open it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On a minimal Linux desktop with no default browser, the user clicks a sign-in link that an agent printed. The link was
underlined and the pointer was a hand, but nothing happens and nothing is said. They click again and conclude that
Farhelm's links are broken.

## Details

`link_released` ends in `cx.open_url(&target)` (`crates/gui/farhelm-gui/src/terminal/attached.rs:2963`), which returns
nothing. On Linux, `open_uri_internal` (`vendor/gpui_platform_linux/src/linux/platform.rs:1229`) tries the system's open
commands and then the desktop portal in a detached background task, and only logs a failure. On macOS the result of
`openURL` is ignored (`vendor/gpui_platform_macos/src/platform.rs:809-815`).

Other link problems do get an explanation: a refused click is explained at the top of the terminal, and a tunnel link
goes through the helm's opener, which reports failures.

Fix: open through the helm's opener, or bring the result back from the platform layer, and show a failure in the
refused-click line together with the address. Without a way to copy a link's address
(`terminal-link-address-cannot-be-copied.md`), the message should offer one.

Confidence: confirmed from source that no failure reaches the user. Not observed on a real desktop.

Suggested bucket: `other`. It needs a misconfigured desktop.

Possible cover: R-6D18Q specifies that plain clicks open directly from the app and does not accept silence. R-0GZCQ
requires a concrete error for a failed operation, and its listed exceptions do not include this.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. The conclusions come from
reading source and specs; nothing was run. The code named here is unchanged on the main the finding was recorded
against.
