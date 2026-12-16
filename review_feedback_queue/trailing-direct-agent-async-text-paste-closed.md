# Async text paste can land in a closed direct-agent composer before redraw

Reviewed commit: ff174b181d8687e1419254ed7cbb20aa3cbde200

## TLDR

When a direct agent exits, fails setup, or loses its session while an asynchronous clipboard paste is waiting (for
example on Wayland), pasted text arriving before the next frame draws can still be inserted into the hidden prompt draft
and saved instead of being dropped.

## Details

Bucket: `other`. From the trailing review of
`847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90..ff174b181d8687e1419254ed7cbb20aa3cbde200` (run
`39098e91-ece4-443f-9ed1-a97b4fecbce1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `DirectAgentView::composer_pasted` omits closed/inert/retired guard before `paste_via_kit`

Reviewer record `surface-focus-paste-and-transcript/f2` (finding, log line 2), with cross-group impact confirmed by
`prompt-notes-attachments-and-status` Turn 2; location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:4279-4297`.

- Reviewed commit: `ff174b181d8687e1419254ed7cbb20aa3cbde200` (introduced in `829d55261fee820be5b4a078b24477e475d85521`
  `#5647`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none`

Under `CONTRACT/terminal-links.md`, `R-5W6NH`: "a text-field paste is dropped if the field is edited, its cursor moved,
submitted into read-only or closed state, or left first".

In `DirectAgentView::composer_pasted` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:4279-4297`), after classifying a
clipboard item as `Paste::Text(pasted)`, the method calls `target.paste_via_kit(window, cx)` without checking
`self.closed().is_some()` (or `self.inert` / `self.retired`).

When `DirectAgentOutput::Exited` or `DirectAgentOutput::PhaseChanged(Failed | SessionLost)` arrives on the stream,
`self.closed()` becomes `Some(...)`, `drop_unsendable()` runs (`view.rs:2406-2423`), and `cx.notify()` schedules a
redraw, but `self.composer` is not cleared, its `TextInputState` is not marked read-only, its paste revision (`state.5`)
is not bumped, and its focus handle remains focused in GPUI until the next frame omits the editor from the tree. If
`composer_paste`'s spawned task (`view.rs:4247-4258`) runs `composer_pasted` before that frame paints:

1. `PasteTarget::paste_via_kit` (`crates/gui/farhelm-gui/src/components/text_input.rs:300-318`) sees
   `state.5.get() == self.revision`, `!state.2.get()`, `is_focused(window) == true`, `selected_range == self.selection`,
   and `!is_composing`.
2. `FocusHandle::dispatch_action(&input::Paste, window, cx)` dispatches against the previous frame's dispatch tree where
   the editor and its interceptor still exist, mutating the closed surface's hidden draft and persisting it via
   `keep_draft` (while `#5660`'s `closed_chips()` displays only chips, leaving the modified draft text hidden until a
   later restart or remount).

Note: `Paste::Attach(offered)` at `view.rs:4287` should still reach `self.offer(offered, cx)` when
`self.closed().is_some()` so closed surfaces visibly refuse new file or image offers per `R-1S9PD`, though
`self.retired` should still bail before `self.offer`.

How to verify: inspect `crates/gui/farhelm-gui/src/direct_agent/view.rs:4241-4297` and
`crates/gui/farhelm-gui/src/components/text_input.rs:300-318`, or write a GPUI test that starts an async text paste,
delivers `DirectAgentOutput::Exited`, and resolves the clipboard read before pumping a redraw.

Fix: return early if `self.retired` at the top of `composer_pasted`, and return early before
`target.paste_via_kit(window, cx)` in the `Paste::Text` path if `self.inert || self.closed().is_some()`.

### Provenance

Trailing code review of `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90..ff174b181d8687e1419254ed7cbb20aa3cbde200` (run
`39098e91-ece4-443f-9ed1-a97b4fecbce1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `surface-focus-paste-and-transcript/f2` (finding), group `surface-focus-paste-and-transcript`, findings log line 2
