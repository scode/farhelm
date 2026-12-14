# Failed YOLO 'don't ask again' host write after a draft edit is silently dropped in the launcher and leaks raw refusal to Hosts panel

Reviewed commit: 8f4bf2df948a5223433ee0028d111e0508786750

## TLDR

If you click "Start, and don't ask again on this host" on the launcher's YOLO confirmation, then edit the form while
that setting is still saving, the launcher stays open waiting for the save to finish, but if the save fails, the error
is silently discarded in the launcher and nothing there tells you the host setting was not updated (while the raw
refusal leaks onto the host's row in the Hosts panel).

## Details

Bucket: `high`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Bucket elevated from reviewer's `other (could be high ...)` to `high` under the unattended trailing-review bucketing
rule (`review_feedback_queue/.agents/trailing-review.md`, "Unattended by default"). Triage may lower this to `other` if
a silent failure on a retired YOLO consent write (with raw refusal leakage onto the Hosts panel) is judged non-material
UX degradation.

### Failed YOLO 'don't ask again' host write after a draft edit is silently dropped in the launcher and leaks raw refusal to Hosts panel

Reviewer record `launcher-and-templates/f1` (finding, log line 9); location:
`crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:689-695`.

Reviewed commit: 8f4bf2df948a5223433ee0028d111e0508786750 Suggested bucket: other (could be high if considered a silent
failure on a consent-setting write; not highest because on the UI channel a transport drop resets and closes the
launcher, and an Outcome::Refused is a helm refusal where the host continues asking before YOLO launches — though if the
helm errored after committing, the user would see neither failure nor warning in the launcher) Confidence: confirmed
proposed_drop: none possible_cover: none TLDR: If you click "Start, and don't ask again on this host" on the launcher's
YOLO confirmation, then edit the form while that setting is still saving, the launcher stays open waiting for the save
to finish, but if the save fails, the error is silently discarded in the launcher and nothing there tells you the host
setting was not updated (while the raw refusal leaks onto the host's row in the Hosts panel). Details: Commit
8f4bf2df948a5223433ee0028d111e0508786750 added `Launcher::yolo_writes_in_flight` so that when an edit retires the inline
YOLO question (`Launcher::changed` at `crates/gui/farhelm-gui/src/launcher/view.rs:1069` sets `self.yolo = None`), the
launcher stays held open until the in-flight `PUT /api/hosts/{id}/yolo-without-asking` write settles. When that write
succeeds (`Outcome::Done(_)` | `Outcome::Accepted(_)`,
`crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:696-714`), `current` is `false` because `self.yolo` is
`None`, so it calls `on_reply.stale_permanent_answer(&answered, true, cx)`, which writes `launcher.yolo_setting_saved`
so the launcher displays the outcome in its notices region (`view.rs:3104-3110, 3177`; `refusal_alert` at
`view.rs:3334-3353` uses `Role::Alert` with `aria_label(sentence.accessible_name())`, so `.with_live_value()` is not
missing there). However, when the write fails (`Outcome::Refused(refusal)`, `yolo_question.rs:690-695`), it only calls
`attempt.failed(stop_asking_failed(&answered.host_name, &words), cx)` and `(on_reply.redraw)(cx)`. Because
`Launcher::changed` already dropped `self.yolo` (the `Inline<YoloAsk>`), the prompt entity is gone and no longer
rendered (`view.rs:3146-3149`); `attempt.failed` is a no-op and nothing is recorded on `launcher.yolo_setting_saved` or
`launcher.note`. The launcher hold releases silently, violating `CONTRACT/global.md` `R-0GZCQ` ("Every failed operation
surfaces a concrete, actionable error in the client"). Additionally, `yolo_question.rs:690-695` never calls
`operations.forget(&OpKey::host(&HostView::key(answered.host)), cx)` (unlike `launcher/launch/wake.rs:209` and
`hosts/refusal.rs:176`), so `Operations::settle` (`operations.rs:1120-1129`) leaves the raw helm refusal in
`operations.failures`, causing `HostsPanel` (`hosts.rs:568, 824, 961-971`) to open the host row and display raw
`refusal.message` under `host-error-{id}` behind the modal (both when the prompt is open — duplicating the error — and
when retired, where the launcher itself shows nothing). How to verify: Extend
`the_launcher_holds_still_while_stop_asking_is_out` in `crates/gui/farhelm-gui/src/launcher/yolo_tests.rs` with a
sibling test where the user edits Name while the `yolo-without-asking` write is in flight, then reply with 409 or 500
instead of 200; assert that no error or notice is rendered in the launcher while `operations.failure(&OpKey::host(...))`
still holds the raw refusal. Fix: In `Outcome::Refused` (`yolo_question.rs:690-695`), check whether the attempt still
belongs to the open question
(`self.yolo.as_ref().and_then(|s| s.inline.as_ref()).is_some_and(|i| attempt.belongs_to(i))`); if it does, call
`attempt.failed(...)` as today, and if the question was already retired, surface
`stop_asking_failed(&answered.host_name, &words)` on the launcher (e.g., via `launcher.yolo_setting_saved` or a
dedicated field/notice that does not erase a newer unrelated note or refusal, matching how
`stale_permanent_answer(..., true, ...)` reports a retired write's success). Once surfaced on the launcher/prompt, call
`operations.forget(&OpKey::host(&HostView::key(answered.host)), cx)` so the refusal is not also left stale on the host
row in the Hosts panel.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `launcher-and-templates/f1` (finding), group `launcher-and-templates`, findings log line 9
