# Open bulk Stop/Delete modal silently switches failed_run after one frame when error words match

Reviewed commit: b6ef480755fe2fa7c70fdbe5435ef754b6fef764

## TLDR

If you open a bulk Stop or Delete confirmation dialog that includes a failed directly integrated agent, and while you
are reading it that session is restarted elsewhere and fails again with the same error message, the dialog looks
completely unchanged — yet after a single frame (~16 ms) Confirm silently switches to stopping or deleting the new run.

## Details

Bucket: `highest`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Bucket uncertainty: confirmed route that stops/deletes a newer failed direct-agent run from an already-open bulk modal
with zero visible change; borderline because `R-5939G` and `bulk_tests.rs:1012-1042` deliberately modeled a run change
as an in-place reword gated by one painted frame. Kept in `highest` per the unattended trailing-review rule so triage
decides whether single-frame silent rebinding is acceptable.

### Open bulk Stop/Delete modal silently switches failed_run to a newer run after one frame (~16 ms) when error words are identical

Reviewer record `failed-run-gui/f2` (finding, log line 2); location:
`crates/gui/farhelm-gui/src/session_list/bulk.rs:1293-1312`.

Reviewed commit: b6ef480755fe2fa7c70fdbe5435ef754b6fef764 Suggested bucket: highest (confirmed route that stops or
deletes a newer failed direct-agent process from an already-open bulk confirmation modal with zero visible change on
screen; borderline because R-5939G and bulk_tests.rs intentionally model a run change as an in-place reword gated by one
painted frame, so kept in highest for triage/drop-check) Confidence: confirmed Proposed drop: none Possible cover:
crates/gui/farhelm-gui/src/session_list/CONTRACT.md R-5939G ("A change of run in an open bulk question requires a fresh
answer even when all the words stay the same"), CONTRACT/destructive-consent.md R-G7ACS ("An accepted changed target
rewords the question and replaces its opening"), and crates/gui/farhelm-gui/src/prompt/CONTRACT.md R-45WFZ ("A
non-Cancel answer after a reword does nothing until a frame showing the new words is on screen"); none of these states
an accepted gap for silently re-arming Confirm on a new failed_run after one frame when no visible text changed. TLDR:
If you open a bulk Stop or Delete confirmation dialog that includes a failed directly integrated agent, and while you
are reading the dialog that session is restarted elsewhere and fails again with the same error message, the dialog looks
completely unchanged. After a single rendered frame (about 16 ms), the Confirm button silently switches to authorizing
deletion or stopping of the brand-new run, so clicking Confirm ends a different agent process than the one you opened
the dialog for. Details: In crates/gui/farhelm-gui/src/session_list/bulk.rs:227-249, 785-801, and 1293-1312,
`SessionList::reconcile_bulk_question` rebuilds each `Target` from the live store and compares
`*asked.targets == *targets`. Because `Target.guard` contains `DeleteGuard::FailedRun { run, .. }` (or
`SessionStopRequest { failed_run, .. }`), a transition from `Error { detail: "same", failed_run: Id(A) }` to
`Error { detail: "same", failed_run: Id(B) }` makes `*asked.targets != *targets` and calls
`asked.open.reword(question(asked.action, targets.clone()), window, cx)`.

In `crates/gui/farhelm-gui/src/prompt.rs:987-1024, 1038-1045`, `Prompt::reword` replaces `open.frozen` with `B`,
increments `self.wording += 1`, and notifies the view. On the very next render, `when_shown` fires right before the
frame presents (~16 ms later) and sets `drawn_wording = wording`, re-arming Confirm with `B` while preserving focus and
rendering the exact same pixels (neither `bulk.rs` nor `status.rs` displays `failed_run`).

While `bulk_tests.rs::a_new_failed_run_requires_a_fresh_bulk_answer_even_with_identical_words` (lines 1012-1042)
verifies that a click arriving _before_ the next frame paints (`click_before_redraw`) is dropped, the presentation gate
(`when_shown`) only protects against an already-in-flight click during that single ~16 ms frame. For any human reading a
multi-row bulk dialog for >16 ms, there is zero visual cue that `A` was replaced by `B`, yet clicking Confirm sends
`failed_run = B` and stops/deletes the new run — defeating the same-run protection for open bulk modals (contrast
single-session Stop/Delete/Replace anchored questions, which freeze `A` on open so `B` is refused by the supervisor).

Concrete trigger route:

1. Mark a direct-agent session showing `Error { detail: "missing key", failed_run: Id(A) }` (alone or with other
   sessions) and click Stop or Delete in the marked bar to open the bulk confirmation modal.
2. While reading the modal, another client/CLI restarts the session and it fails again as
   `Error { detail: "missing key", failed_run: Id(B) }`.
3. Wait one frame (>16 ms; dialog pixels are byte-for-byte identical).
4. Click Confirm. The GUI sends `failed_run = B`, which matches the live supervisor state and stops/deletes run `B`.

How to verify: Trace `bulk_tests.rs:1012-1042`: line 1029 explicitly asserts `assert_eq!(status_words(cx, "a"), words)`
and line 1036 clicks `prompt-confirm` after presentation, observing `delete("/api/sessions/a?failed_run={second}")`.

What a fix looks like: When a bulk modal's target changes `failed_run` while open (so the user has no visible run
identifier to distinguish the old run from the new one), either keep the originally frozen `failed_run` (so the
supervisor refuses the changed run, matching single-session modals) or drop/mark that row with an explicit visible
change/dismissal (e.g., close the modal or show a visible "new failed run" notice and move focus back to Cancel) instead
of silently re-arming Confirm on identical text after one frame.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `failed-run-gui/f2` (finding), group `failed-run-gui`, findings log line 2
