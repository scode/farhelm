# Rename dialog's scrollable body (escaped current title / unavailability / refusal) has no keyboard scroll stop

Reviewed commit: 91c6cfc1f5a575b7bd9db7e2edfe6c163a200c3b

## TLDR

When the Rename dialog shows a body (for an escaped current title containing hidden characters, a long refusal, or
unavailability) that overflows vertically, keyboard users cannot scroll it to read the rest of the text—only the mouse
wheel scrolls it.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Rename dialog's scrollable body (escaped current title / unavailability / refusal) has no keyboard scroll stop

Reviewer record `dialogs-focus-and-rename/f1` (finding, log line 1); location:
`crates/gui/farhelm-gui/src/session_list/rename.rs:670`.

Reviewed commit: 91c6cfc1f5a575b7bd9db7e2edfe6c163a200c3b Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: When the Rename dialog shows a body (for an escaped current title containing hidden
characters, a long refusal, or unavailability) that overflows vertically, keyboard users cannot scroll it to read the
rest of the text—only the mouse wheel scrolls it. Details: In crates/gui/farhelm-gui/src/session_list/rename.rs:609-692,
RenameEditor renders `rename-current-title`, `rename-unavailable`, and `rename-refusal` inside
`DialogFrame::new("rename", heading, body, vec![cancel, save])` without calling `.scroll_stop(...)`. In
crates/gui/farhelm-gui/src/components/dialog.rs:513-560, when `scroll_stop` is `None` and `!split_body`, `DialogFrame`
makes the body `.overflow_y_scroll()` and attaches `scroll_from_controls(body, &body_scroll)` plus
`focus::scroll_region(...)`. Because `rename-body` contains only non-focusable text elements, no focusable descendant
can ever hold focus inside `rename-body`, so `scroll_from_controls` never handles Page Up/Down/Home/End and no Tab stop
is created for the scrolling region. Commit 91c6cfc1f5a575b7bd9db7e2edfe6c163a200c3b puts host-supplied escaped titles
(session titles up to 64 KiB, with each hidden character expanding to `<U+XXXX>`) into this scrolling body and updates
R-NNG26 (`crates/gui/farhelm-gui/src/session_list/INTERNALS.md:73`) to state that the naming dialog's body appears for
an escaped current title and scrolls that content. Leaving `rename-body` without a keyboard scroll stop violates R-W4PPP
(`CONTRACT/keyboard-focus.md`: every scrollable region can be reached and scrolled by keyboard alone) and R-A06TZ
(`CONTRACT/keyboard-focus.md`: a scrollable region whose content holds nothing focusable gets its own tab stop with an
accessible name). Note that R-SA17S (`CONTRACT/sessions-lifecycle.md`) states Rename's Tab order is Close, title,
Cancel, Save; adding `.scroll_stop(...)` on `DialogFrame` when `has_body` is true keeps Tab order unchanged for ordinary
titles (`without_body()`) and inserts the body scroll stop between title and Cancel only when the body is drawn (so
R-SA17S should be aligned for the body-present case). Caveat: `rename-unavailable` and `rename-refusal` already shared
this unscrollable body before #5507, and a screen reader still receives the full `aria_label` on `rename-current-title`,
so this is a keyboard-scrolling/accessibility gap rather than data loss or a security bypass. Verify by opening Rename
on a session with a long hidden-character title in a short window and attempting to reach or scroll `rename-body` via
Tab / Page Down / arrows. Fix by adding `.scroll_stop(...)` (e.g., naming the region for Rename details) to
`RenameEditor`'s `DialogFrame` when `has_body` is true and reconciling R-SA17S.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `dialogs-focus-and-rename/f1` (finding), group `dialogs-focus-and-rename`, findings log line 1
