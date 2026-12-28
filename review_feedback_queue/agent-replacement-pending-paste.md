# Open-to-open agent replacement bypasses cancellation and warning for an outstanding paste

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A paste still waiting when the old agent ends can land in the replacement agent’s draft without warning if reconnect
skips the exit event.

## Details

### Source from `messages/l8`

Change under review: 0d4569fb32b50df6e7ec84cf1e90d5d9d7fc2b61

Location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:3316`

This supersedes the provisional focus caveat. Under crates/gui/farhelm-gui/src, direct_agent/tests.rs:30755-82
demonstrates a replacement with no intervening exit. direct_agent/view.rs:3775-95 leaves reads intact across an ordinary
stream reattach. :9099-9129 creates the field once and :9137-48 draws the same state while disconnected when no form or
veil intervenes. A different ready snapshot at :3301-23 skips close_editor, and :3631-45 handles changed run identity
without invalidating pastes. No send or draft restoration is needed. The same focused field, or that field refocused
before delivery, still satisfies components/text_input.rs:504-11. Compare direct_agent/tests.rs:14819-14884 without an
explicit exit. Cancel outstanding reads and notify on known replacement, preserving existing draft text.
direct_agent/CONTRACT.md:192-205 (R-A70GF) defines replacement for submitted prompts. Pending clipboard text instead
falls under CONTRACT/terminal-links.md:200-205 (R-5W6NH). The underlying ability to paste across reconnect predates the
change, which misses this case in its new cancellation and warning.

Suggested bucket: other, requires specific timing and affects the draft only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none

### Related evidence from `recovery/l9`

Change under review: 0d4569fb32b50df6e7ec84cf1e90d5d9d7fc2b61 (cross-group incomplete fix, not introduced by #6344)

Location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:3314`

CONTRACT/terminal-links.md:199–204 R-5W6NH covers text still pending when the agent ends. Trace a focused unedited
composer and a delayed Wayland paste (direct_agent/view.rs:6005–6036) through a new run snapshot without an intervening
close, as in direct_agent/tests.rs:30755. view.rs:3314–3323 cuts off only an open-to-closed transition. bind_run at
3631–3674 handles outgoing prompts but leaves the waiting paste. At 6211–6240 the new run is open and cut_off is false.
Apply the paste cancellation and note from :6091–6114 when the run changes too, including a read handed to the editor.
Compare same-run reconnect. Card remount at terminal/set.rs:1973–2009 instead replaces the whole view.

Suggested bucket: other, delayed visible edit, no automatic submission established. Confidence: confirmed by source for
a retained focused view. direct_agent/view.rs:3740–3748,9087–9141,9893–9909 retains the editor separately from the
reconnect overlay. components/text_input.rs:504–511,568–587 checks revision, focus, editability, selection and
composition, not run. No blur or edit is necessary between snapshots (direct_agent/tests.rs:6690–6701). No runtime
observations.

Possible cover: messages/l8, reconnect/l7 and launcher/l11, R-5W6NH does not exempt replacement

Proposed drop: consolidate only as duplicate of messages/l8, “Open-to-open agent replacement bypasses cancellation and
warning for an outstanding paste” (messages/l8, direct_agent/view.rs:3316). Same skipped close transition and warning.

### Related evidence from `launcher/l11`

Change under review: 0d4569fb32b50df6e7ec84cf1e90d5d9d7fc2b61

Location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:9137`

Same issue as messages/l8, requested cross-check only. Paths under crates/gui/farhelm-gui/src. Consider a chosen,
non-inert pane without a form, restore, question, or pending send. Stream-only recovery at
direct_agent/view.rs:3775–3829 keeps the phase open (:3927–3936). The same composer remains drawn
(:9087–9148,9893–9908), with the reconnect card layered above it (:10679). No focus change or field edit is needed. See
direct_agent/tests.rs:28011–28032 for dispatch across recovery and :30755–30796 for different run without exit.
Open-to-open skips close_editor (:3316–3323). bind_run (:3631–3646) handles submitted prompts per
direct_agent/CONTRACT.md:192–195 but leaves the paste. components/text_input.rs:504–511,585–590 therefore still admits
the unchanged target. direct_agent/view.rs:6218–6239 hands back the text without the note required by
CONTRACT/terminal-links.md:199–204 R-5W6NH. Check the existing close coverage at direct_agent/tests.rs:14660 against the
replacement transition. Cut off outstanding reads on an established run change while preserving the ordinary draft.

Suggested bucket: other, narrow timing and no automatic submission

Confidence: confirmed by source for uninterrupted focus on stream-only recovery

Possible cover: messages/l8, same record

Proposed drop: none

### Related evidence from `reconnect/l7`

Change under review: 0d4569fb32b50df6e7ec84cf1e90d5d9d7fc2b61 (#6376 incomplete protection, predates #6409–6410)

Location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:3314-3323`

Resolved the lead by tracing an open editor with a pending Wayland paste, link loss, Restart from another window during
the gap, and a ready snapshot of the new run while focus stays put.
crates/gui/farhelm-gui/src/direct_agent/view.rs:3775-3817 retains the editor. At 3314-3323 only open-to-closed calls
close_editor (6091-6115). A replacement snapshot can go open-to-open, as in direct_agent/tests.rs:30746-30784. Run
comparison at view.rs:3631-3678,3745 only protects submitted prompts. components/text_input.rs:504-511 checks focus,
selection and edit revision, not run, so view.rs:6227-6242 still admits the text. Compare
CONTRACT/terminal-links.md:200-205 R-5W6NH. Invalidate both pending reads and preserve the note on a known change of run
at snapshot application, before live, without clearing existing draft text. A same-run reconnect should keep the paste.
Test distinction added after checking the second clipboard read:
crates/gui/farhelm-gui/src/direct_agent/tests.rs:14660-14710 explicitly delivers Exited before dropping the link, which
invokes abandon_paste. That test therefore cannot detect a missed exit. The replacement test at 30746-30784 omits Exited
but has no pending clipboard read. The second read can outlive even a focus change if the editor regains focus
(14650-14658). This also matters when a parked view returns, though parking is not needed for the first route.

Suggested bucket: other, unexpected draft edit requiring a slow read and missed exit. Confidence: confirmed source path
conditional on focus and timing. No evidence of automatic submission or loss of work.

Possible cover: messages/l8, recovery/l9

Proposed drop: Duplicate only. Interface comparison establishes same transition, focus premise and pending reads as
messages/l8 “Open-to-open agent replacement bypasses cancellation and warning for an outstanding paste” at
crates/gui/farhelm-gui/src/direct_agent/view.rs:3316. Keep messages/l8.
