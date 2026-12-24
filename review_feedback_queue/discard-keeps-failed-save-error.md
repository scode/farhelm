# Discard restores the saved file types or voice preamble but leaves the failed save's error

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Saving the terminal file types list or the voice preamble fails, and you press Discard. The field goes back to the saved
text and the footer buttons disappear, yet the red failure message stays, as if the saved value had been rejected. It
goes only when a new save starts, an import resets the page or Settings closes.

## Details

Bucket: `other`. A misleading leftover message; the stored value is right and nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-settings-core-2/f1`, `gui-settings-core-4/f1`, `gui-settings-core-5/f2`,
`gui-shell-1/f1`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: The queued trailing-settings-voice-stacks-stale-refusal.md has the same root
(Draft::refusal is cleared only by a new save) but another trigger, a local validation error after a refusal; its fix
would not clear the line on Discard.

Location: `crates/gui/farhelm-gui/src/settings/file_types.rs:206`.

FileTypes::discard (crates/gui/farhelm-gui/src/settings/file_types.rs:206-210) and Preamble::discard
(crates/gui/farhelm-gui/src/settings/voice.rs:407-411) clear `invalid` and call DraftInput::discard
(crates/gui/farhelm-gui/src/drafts.rs), which only drops the touched mark and follows the stored value. Draft::refusal
is cleared only when a new save starts (crates/gui/farhelm-gui/src/drafts.rs, save()). Both renders draw draft.refusal()
with no other condition. The busy line (`refused`) is not cleared either. ntfy replaces its whole Draft on discard
(ntfy.rs:867-875) and the Tensorlake key clears its outcome
(crates/gui/farhelm-gui/src/settings/tensorlake_key.rs:457-461), so the forms disagree.

Verify: save `md, sh`, refuse it, press Discard, look for settings-file-types-error. The existing test
a_refused_save_keeps_the_draft_and_shows_the_helms_words (crates/gui/farhelm-gui/src/settings/file_types_tests.rs) stops
before Discard.

Fix: a user-requested discard that also clears the refusal, used by these two forms; the checkout field must keep its
reason after a refused save (R-8YPQ2).

Why it is wrong: Preamble::discard's own comment says 'Discard also retires any diagnosis of the abandoned text'
(voice.rs:406), and the refusal is such a diagnosis. NtfyAlerts::discard replaces the whole draft with Draft::load,
whose refusal is None (ntfy.rs:867-875); TensorlakeKey::discard sets outcome = None (tensorlake_key.rs:457-461).

DraftInput::discard keeps the refusal on purpose for the checkout fields, which call it themselves after a refused save
so the reason outlives the dropped edit.

A fix therefore belongs in the two forms' discard, or in a separate user-discard method, not in DraftInput::discard
itself. After a refused save the checkout fields are already clean, so the footer offers no Discard for that edit;
typing again and discarding that newer edit also leaves the older reason, by the same path.

Route: Settings, Terminal, Downloaded files (or Voice, preamble): type, footer Save, the helm refuses or cannot store
it, footer Discard. crates/gui/farhelm-gui/src/settings/editing.rs:712-734 calls the form's discard.

No test presses Discard after a refusal: `a_failed_preamble_save_keeps_the_draft`
(crates/gui/farhelm-gui/src/settings/voice_tests.rs) stops at the refusal, the Reset test's doc claims Discard undoes a
Reset without pressing it (voice_tests.rs:123), and the tests in drafts.rs do not exercise discard at all.

Confidence: confirmed by source; not run.

Possible cover: none. `review_feedback_queue/trailing-settings-voice-stacks-stale-refusal.md` is a related symptom of
the same draft code. R-ZAXXN and R-68T9A cover reporting a failed save and leave keeping the text to each editor;
neither says the reason stays after the user discards that text.
