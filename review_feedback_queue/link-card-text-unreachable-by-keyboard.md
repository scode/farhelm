# No key scrolls the body of an approval card, so a long address cannot be read by keyboard

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks to open a single sign-on link of a thousand characters or more. The address wraps in full, and in a small
window it can be taller than the space above the buttons. A user on the keyboard can move to Allow and Deny, but Page
Down, End and the arrow keys do not move the text, so they cannot read the end of the address. For a link to a local
address, the sentence that explains why it needs separate permission comes after the address and can be hidden too.

## Details

Bucket: `other`. It needs a long address, a small window and keyboard-only use, and the site is shown first.

The card's body scrolls by wheel or trackpad, with only `focus::scroll_region`
(`crates/gui/farhelm-gui/src/approvals/card.rs:119-155`). That helper reveals a control when it takes focus and adds no
keys (`focus.rs:1481-1499`). A link card's facts are the site and the address (`approvals/model.rs:416-426`), and
nothing in the body takes focus. Cards with a command or prompt have boxes that scroll by keyboard, but a note after
those boxes has the same problem when the body overflows. The helm accepts addresses of up to 4096 bytes
(`crates/farhelm-helm/src/browser.rs:23`).

To verify, draw a link request with a 1500-character address at the smallest window size and press Page Down from Allow.
A fix gives the body a tab stop when nothing in it takes focus, and lets the page keys scroll it from the card's
buttons. Later main says above the answers how much more there is, which makes the missing keys more noticeable.

Confidence: confirmed from source that no key scrolls the body. The lengths at which it overflows are estimated from
layout constants, not measured.

Coverage: `R-A06TZ` says that a scrollable region whose content holds nothing focusable gets its own tab stop, which
asks for the opposite. No rule accepts it.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
