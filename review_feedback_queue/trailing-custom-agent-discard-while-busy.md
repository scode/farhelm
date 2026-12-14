# Custom agent footer Discard runs restore() while a save or delete is in flight

Reviewed commit: 9c4ac59d97d446ec1bced4e1a334af0d1c2dd34a

## TLDR

Clicking Discard on a custom agent page just as a save starts (for example, while a Settings close save loop advances to
that custom agent, or right after clicking Save before the next redraw) wipes the form's fields while the save is still
in flight. If the save succeeds, the saved values remain in the stored definition while the form now displays the old
values as a new unsaved draft (preventing Settings from closing); if the save is refused, the user's draft is lost
instead of staying editable; and for Add custom agent, the ID field is unlocked while the create request is still in
flight.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Custom agent footer Discard runs restore() while a save or delete is in flight

Reviewer record `settings-close-and-search/f1` (finding, log line 1); location:
`crates/gui/farhelm-gui/src/settings/custom_agents.rs:746-755`.

Reviewed commit: 9c4ac59d97d446ec1bced4e1a334af0d1c2dd34a Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: Clicking Discard on a custom agent page just as a save starts (for example, while a
Settings close save loop advances to that custom agent, or right after clicking Save before the next redraw) wipes the
form's fields while the save is still in flight. If the save succeeds, the saved values remain in the stored definition
while the form now displays the old values as a new unsaved draft (preventing Settings from closing); if the save is
refused, the user's draft is lost instead of staying editable; and for Add custom agent, the ID field is unlocked while
the create request is still in flight. Details: In crates/gui/farhelm-gui/src/settings/custom_agents.rs:746-755 (at
eb65f30ac97ace103892d916d4adaabb1ef9858b), commit 9c4ac59d97d446ec1bced4e1a334af0d1c2dd34a replaced Discard's click
callback with `Editor::discard_shown`, which guards only on `self.edit_revision(cx) == action.revision` and then calls
`self.restore(window, cx)`. Unlike `Editor::save` (line 453), `Editor::ask_delete` (line 543), `Editor::delete` (line
593), and ordinary Settings pages' `SettingsDialog::discard_page` (crates/gui/farhelm-gui/src/settings/editing.rs:676,
which checks `edit.state(cx) == EditState::Dirty`), neither `discard_shown` nor `restore` (lines 409-428) checks
`self.busy()`, and `edit_revision` (lines 405-407) does not include `self.saving` or `self.deleting`. Concrete route in
shipped code: user edits another form (e.g., Checkouts) and a custom agent, stays on the custom agent page (R-NS0X3
keeps the shown page when multiple pages are dirty), clicks Close -> Save. While Checkouts' save is in flight, the
custom agent editor is not yet busy, so its footer is presented (`action.shown()` is `Some(...)`) with Discard enabled.
When Checkouts' save settles, `SaveLoop::advance_loop` calls `custom_agents::Editor::save`, setting
`self.saving = true`, locking inputs via `set_read_only`, and scheduling a redraw via `cx.notify()`. A click or MouseUp
on Discard dispatched before that redraw runs `discard_shown`, passes `self.edit_revision(cx) == action.revision`, and
calls `self.restore(window, cx)` while `self.saving` is true. `restore()` resets `name`, `id`, `command`, `resumption`,
and `reporting` to `self.stored` and calls `self.id.set_read_only(saved.is_some(), cx)` (unlocking `id` on Add custom
agent despite `self.saving == true`). When the in-flight PUT finishes with `Outcome::Done` (lines 497-501),
`editor.stored = Some(draft)` records the saved draft while the inputs hold the pre-edit values, leaving
`dirty() == true` and stopping `finish_loop` from closing Settings; if refused, the draft is already wiped (contrary to
R-ZAXXN for editable drafts). Same applies if Save and Discard clicks arrive before redraw or if Delete starts before
redraw. Bucket note: losing unsaved form input does not qualify for `highest` per review_feedback_queue/AGENTS.md, and
the trigger requires a sub-frame timing race, so `other`. How to verify: in a GPUI test, start a close save loop with
Checkouts + custom agent dirty, settle Checkouts so custom agent's `saving` becomes true, and dispatch
`test_support::click_before_redraw` on `custom-agent-discard-<key>` before drawing. Fix: guard
`if !self.busy() && self.edit_revision(cx) == action.revision` in `Editor::discard_shown` (matching `discard_page`'s
`EditState::Dirty` check).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `settings-close-and-search/f1` (finding), group `settings-close-and-search`, findings log line 1
