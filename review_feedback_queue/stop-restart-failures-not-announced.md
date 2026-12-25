# A failed Stop or Restart is not announced to screen readers

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A person using a screen reader chooses Stop or Replace on a session. The row shows "Stopping…". Then the host refuses,
the progress goes away, and a red line with the reason appears under the row and in the session's header. Nothing is
spoken. They believe the action worked until they happen to come across that line.

## Details

Suggested bucket: `other`. The failure stays on screen and can be read by browsing to it. Likely: the roles are
confirmed from source, but nobody listened with a screen reader.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

The failure lines are plain blocks that hold a host sentence: `line_text` for a row (`session_list/outcome.rs:276`) and
`pane_line` for the header (`:243`). A host sentence has the label role (`host_text.rs:801`), so its words can be read
but nothing asks for them to be announced. The refusal in a group's header (`session_list.rs:1567`, `failure_line`) and
the notice left by a late Delete (`session_list/delete_notice.rs`) are the same.

A status or alert role is not enough to fix this. The pinned accessibility libraries announce a node only when it has a
live priority and a value, and only two places in the app set a live priority: `session_pane/trust_band.rs:447` and the
launcher's checkout line (`launcher/view/checkout.rs`, about line 1027). The progress line
(`session_list/outcome.rs:361-400`) has the status role without a live priority, so it is probably silent too.

Possible cover: `danger-banner-and-alerts-not-announced.md` in this queue reports the same gap on four other surfaces
and is triaged as `fix code`. Its completion criteria name those four, so its fix would leave these lines silent.
R-R6TZG asks that such text be exposed, which it is, and does not mention announcing.

Verify by checking the live setting of the failure lines in an accessibility tree. Fix: put the failure's words on a
polite live label with a value, as the trust band does, once per failure: in the header for the open session and on the
row otherwise. Test the live setting and not only the role.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.
