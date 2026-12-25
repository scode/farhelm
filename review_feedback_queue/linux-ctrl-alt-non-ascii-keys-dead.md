# On Linux, Ctrl+Alt with a non-Latin or accented letter types nothing in a terminal

Reviewed commit: 3f43f94222623e3d1026027cdf622e72550ca6da

## TLDR

On Linux with a Russian, Greek or similar keyboard layout, pressing Ctrl and Alt together with a letter in a terminal
does nothing. The program never gets the key and nothing says why. Ctrl+Alt with an accented letter key, such as é or ö,
is dropped the same way.

## Details

Bucket: `other`. The chords are rare, nothing wrong is sent, and the Linux app has no installer yet (R-8QWNH).

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; not reproduced.

Coverage check when recorded: not covered.

- `alt-letters-dead-on-non-latin-layouts.md` is the same loss for Alt without Ctrl. PR 1 of its plan,
  `plans/queue/keyboards-type-their-letters.md`, fixes only that case, and has the module docs name Ctrl+Alt as what is
  left.
- `mac-ctrl-option-enter-not-sent.md` is about the same rule in the code, but for Enter and Tab on a Mac. Its fix limits
  the rule to printable keys, which these are.
- No TODO.md, BUGS.md or `TRIAGE_OUTCOMES.md` entry covers it.

Location: `crates/gui/farhelm-input-mapping/src/keys.rs:175` (`map_key`)

With Ctrl and Alt held, `map_key` leaves a key to text input when its text differs from its label. On a Russian layout
the key that a US keyboard labels B has the label "b" and the text "и", so the rule applies. A key with no ASCII label,
such as é on a French layout, already goes to text input earlier, because `infer` doesn't know it.

Linux text input then inserts a key's text only with at most Shift held
(`vendor/gpui_platform_linux/src/linux/wayland/window.rs:1625`, and `x11/window.rs:1232`). With Ctrl and Alt held the
key is dropped.

On a US layout Ctrl+Alt+B is not affected: with Ctrl held the key's text is a control character, which the Linux backend
leaves out, so the key is sent and the supervisor writes ESC and the control character
(`crates/farhelm-supervisor/src/grid_input.rs:523`).

What the rules say: R-CAP7W has what works over plain SSH work here, apart from the limits in R-PT2FR
(`CONTRACT/terminal-core.md`). R-PT2FR calls its list "the whole set of accepted divergences", and this isn't on it.

Verify: `map_key` on `Platform::Linux` with key "b", `key_char` Some("и"), and control and alt set returns
`Text { cancel: false }`. It should return Send with key code 66.

Fix: extend what PR 1 of the plan does for Alt to Ctrl plus Alt on Linux. When the character is a non-Latin letter and
the label is ASCII, send the key with that label. For é, ö and similar keys there is no obvious byte sequence, so either
choose one or add the case to R-PT2FR's list, which needs the maintainer. Text that a layout produces on purpose with
Ctrl+Alt must still not become a shortcut. Best done after that PR.

Confidence: likely. The path is confirmed from source. Not confirmed: that the keyboard library reports the non-Latin
letter while Ctrl is held. As far as I know it falls back to a Latin layout when the user has one configured as well, in
which case only users without one are affected.

Possible cover: the module docs of `crates/gui/farhelm-gui/src/terminal/attached.rs:207` say that such a key "types
nothing there" and that the gap is "recorded, not built around". That is a code comment and not a rule.
