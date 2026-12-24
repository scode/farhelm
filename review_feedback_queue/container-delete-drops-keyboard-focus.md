# Confirming a leftover container's Delete from the keyboard loses the user's place

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A keyboard user who deletes a leftover container and confirms does not return to that row. Every Delete and Refresh on
the page is disabled while the deletion runs, up to 20 seconds, so focus moves to some other control in Settings. If the
deletion is refused, they must find the row again to retry.

## Details

Bucket: `other`. It affects keyboard users only, and nothing is lost or acted on by itself.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-env-1/f9`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-7P3DR (store/CONTRACT.md) states the busy-not-disabled rule for Save buttons only.

Location: `crates/gui/farhelm-gui/src/settings/containers.rs:457`.

Containers::ask opens the question with prompt::ask_inline, which remembers the focused control, the row's Delete, and
returns focus to it when an answer closes the question (crates/gui/farhelm-gui/src/prompt.rs, ask_inline and
Prompt::close, 963-989). The confirm handler runs Containers::delete, which sets deleting
(crates/gui/farhelm-gui/src/settings/containers.rs:339-381), and the next frame draws each row's Delete with
.disabled(self.deleting) (:457) and Refresh the same way (:496). Button::disabled gives up focus, while Button::busy
keeps it (crates/gui/farhelm-gui/src/components/button.rs:474-491), so the focus rule for a vanished control (R-KR9GC)
picks the closest one left. R-DK175 (CONTRACT/keyboard-focus.md) says closing something returns focus to where it was.
The matching Tensorlake list uses .busy(self.deleting) for this reason, with a comment saying so
(crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs, row), and its test asserts it
(crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs:557-559: 'the answered question gives focus back to the
Delete, busy and still holding it'). crates/gui/farhelm-gui/src/settings/containers_tests.rs checks only the starting
focus on Cancel (:575).

Verify by comparing the two rows.

Fix: draw the row's Delete, and Refresh, busy instead of disabled; ask, delete and refresh already return early while
deleting. Which control gets focus instead was not worked out.

Confidence: confirmed from source that the button is disabled as focus returns to it; not observed running.

Possible cover: R-7P3DR (store/CONTRACT.md) states the busy-not-disabled rule for Save buttons only.
