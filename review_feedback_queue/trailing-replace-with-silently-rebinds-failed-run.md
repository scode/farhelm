# Replace with and its YOLO/hook questions silently rebind failed_run with no visible change

Reviewed commit: b6ef480755fe2fa7c70fdbe5435ef754b6fef764

## TLDR

While the Replace with launcher — or its YOLO or hook-setup confirmation — is open on a failed directly integrated
agent, if the session is restarted elsewhere and fails again, the launcher's warning text does not change at all, yet
after one frame (~16 ms) it silently switches to authorizing deletion of the newer failed run.

## Details

Bucket: `highest`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Bucket uncertainty: confirmed route that stops/deletes a newer failed direct-agent run with zero visible warning change;
borderline only if `R-2PHC8` and `R-6DWQA` are intended to accept silent live rebinding of an invisible `failed_run`
identity when warning wording stays identical. Kept in `highest` per the unattended trailing-review rule so triage
settles the contract question.

### Replace with (and its YOLO and hook setup questions) silently rebinds failed_run to a newer failed run with no visible change

Reviewer record `failed-run-gui/f1` (finding, log line 1); location:
`crates/gui/farhelm-gui/src/launcher/view.rs:2625-2650`.

Reviewed commit: b6ef480755fe2fa7c70fdbe5435ef754b6fef764 Suggested bucket: highest (confirmed route that can
stop/delete a different, newer direct-agent process without any visible warning change; borderline if R-2PHC8/R-6DWQA
are read as accepting live silent rebinding, so kept in highest for triage/drop-check) Confidence: confirmed Proposed
drop: none Possible cover: CONTRACT/sessions-lifecycle.md R-2PHC8 and crates/gui/farhelm-gui/src/prompt/CONTRACT.md
R-6DWQA (both specify live source warnings in the launcher and its YOLO/hook setup questions, though neither states an
accepted gap for silently swapping a hidden failed_run identity when no visible warning text changes;
CONTRACT/destructive-consent.md R-9BG71 and crates/gui/farhelm-gui/src/session_list/CONTRACT.md R-5939G require stopping
only the displayed run) TLDR: While the Replace with launcher is open on a failed directly integrated agent — or while
its YOLO or hook setup confirmation is waiting for an answer after clicking Launch — if the session is restarted
elsewhere and fails again (even with a completely different error message), the warning shown in the launcher does not
change at all, yet after a single rendered frame the launcher silently switches to authorizing deletion of the new
failed run. Unlike plain Replace, whose YOLO confirmation keeps the original failed run and refuses a newer run, Replace
with can end up stopping and deleting a newer agent run the user never knew existed. Details: In
crates/gui/farhelm-gui/src/launcher/view.rs:1391-1406 and 2625-2650, Launcher::render recomputes
`source = self.source_consent(cx)` from the live store on every frame and passes the resulting
`DeleteGuard::FailedRun { run, refuse_if_tabs_open }` into:

1. `self.source_frame.capture(SourceAction { consent: source, .. }, (), window)` (lines 2630-2639), which arms the
   Launch button and Enter shortcut on the next painted frame via `when_shown`;
2. `self.yolo.show_request(source, self.request(false, source, cx), shown_checkout_wake, cx)` (lines 2640-2650 ->
   crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:137-151), which overwrites `ask.source = Some(source)` and
   calls `inline.refresh_value(ask, cx)`, re-arming all three YOLO answers (one-off, guarded, and permanent) after a
   single painted frame (~16 ms);
3. `self.hook_question.show_launch(self, source, refusal.is_none(), cx)` (lines 2626-2628 ->
   crates/gui/farhelm-gui/src/launcher/view/hook_question.rs:62-86), which likewise calls `inline.refresh_value`.

Meanwhile, `replace::launcher_warning` (crates/gui/farhelm-gui/src/session_list/replace.rs:104-107, 131-144) renders the
exact same static string for every direct-agent Error ("The agent failed and may still be running — replacing kills it
and discards any conversation the session could resume; the session launched here takes its place.") and does not
display either the run identity or even `Error.detail`. Consequently, when a source transitions from `Error(run A)` to
`Error(run B)` (whether directly between refreshes or via a brief Restart) while the user is editing fields in Replace
with or reading the YOLO/hook setup question, zero visible pixels in the launcher change, yet one paint later
(`when_shown`) the controls silently carry `failed_run = B` and pass both the helm pre-create check (sessions.rs:4973)
and supervisor teardown check.

This also diverges directly from plain Replace (`crates/gui/farhelm-gui/src/session_list/replace.rs:321-378`,
`replace_yolo.rs:188-247`, tested by
`lifecycle_tests.rs::a_skipped_stop_and_a_replace_yolo_retry_keep_the_displayed_failed_runs`), where `Sent.guard`
freezes `failed_run = A` from the initial click across the YOLO retry so a newer failed run `B` is refused.

Concrete trigger route:

1. Open Replace with on a direct-agent session showing `Error { detail: "missing key", failed_run: Id(A) }`.
2. Either edit settings in the launcher, OR click Launch and receive a YOLO confirmation (`yolo_question.rs`) or pick an
   agent that opens the hook setup question (`hook_question.rs`).
3. While the user reads or edits (>16 ms), another client/CLI restarts the session and it fails again as
   `Error { detail: "rate limited", failed_run: Id(B) }`.
4. After one frame, click Launch or answer the YOLO / hook setup question. The GUI sends `failed_run: B` and
   stops/deletes run `B` despite zero visible indication in the launcher that the run changed.

How to verify: In `crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs`, open Replace with on
`failed_direct(run_a)`, trigger a YOLO refusal (or stay in the launcher), push `failed_direct(run_b)`, call
`show_next_frame(cx)`, and click the YOLO answer (or Launch); observe that `body["failed_run"]` is `run_b` while
`name_of(cx, "launcher-source-warning")` is byte-for-byte unchanged.

What a fix looks like: At minimum, once a Replace with dispatch hits a YOLO confirmation (`YoloAsk`), freeze the
dispatched `DeleteGuard::FailedRun` (as plain Replace's `Sent.guard` does, or refuse/retire the YOLO question when
`failed_run` changes rather than silently refreshing it to `B`). For the open Replace with launcher and hook setup
question, either freeze the initial `failed_run` (requiring the user to re-open or acknowledge an explicit "source
failed run changed" notice if it changes) or surface a visible change instead of silently re-arming identical warning
text after one frame.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `failed-run-gui/f1` (finding), group `failed-run-gui`, findings log line 1
