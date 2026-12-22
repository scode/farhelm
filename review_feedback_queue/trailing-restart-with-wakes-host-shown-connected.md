# Restart with and Replace with can wake a sandbox the screen still shows as connected

Reviewed commit: b0f6112436cd59e7108ffe899fa2f1cc6779ddaf

## TLDR

If a sandbox is suspended just as the user presses Restart or Replace in the launcher, the press starts the sandbox
again, with its running charges, although the screen still showed it as connected.

## Details

Bucket: `other`. The user did ask to restart on that host, and suspending it again undoes the effect; the cost is a
short billed run. Unseen billed actions have been bucketed `high` before
(`trailing-snapshot-build-buttons-missing-action-frame.md`), but there the user had not asked for the action.

From the trailing review of `ee83080ac531a020e31579c8274936a4ec8ba21a..b0f6112436cd59e7108ffe899fa2f1cc6779ddaf` (run
`e8b5f226-58d4-447b-8d4a-899122f1c799`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only.

### `SourceAction` does not record whether the press wakes the host

Reviewer record `session-prompts-consent/l1` (finding, log line 6, revised at line 7); location:
`crates/gui/farhelm-gui/src/launcher/view.rs:627`.

- Introduced by: `d849ae242619c472b471418bbdc6620634170e99` (#5942) for Restart with, which brought it under R-XRNS6
  without binding the wake. The Replace with half is older.
- Confidence: confirmed by source; not observed in a running app
- Proposed drop: none
- Possible cover: R-6J06Y ("A launch on a suspended host resumes it"), R-NX2GG (trivially undone) and R-5NHH8 (early
  input accepted in general). None says the wake may happen unseen for a launch that R-XRNS6
  (`CONTRACT/helm-connection.md`) names: "destructive confirmations, launches that retire a session, and Restart with
  act only on the action and consent already shown". The plan `restart-with-presentation-guards.md` (#5942) does not
  mention waking.

`SourceAction` holds only `consent`, `available` and `template_revision`. `LaunchDraft::host_refusal`
(`launcher/request.rs:480`) accepts both a connected host and a suspended one that `can_wake` allows. When the host goes
from connected to suspended, `available` therefore stays true and the value compares equal, so `ActionFrame::capture`
(`prompt.rs`) returns the snapshot already marked as shown. `submit` then calls `begin_host_wake` (`view.rs:3426`),
which reads the live host and starts it. The footer names the host's phase (`host_name_with_phase`), so what the screen
says about the action did change.

The launcher's two questions do record the wake: `ShownYoloLaunch::Wake` and `shown_checkout_wake` in
`yolo_question.rs`, and `HookDestination.can_wake` in `hook_question.rs`. The reviewer checked the other live values the
press reads (host, connection, stored launch, managed checkout, consent after a wake) and found no other one that
changes what the press does while `SourceAction` stays equal.

How to verify: no test changes the host's phase between the shown frame and the press. Push a suspended host state and
use `click_before_redraw` on `launcher-launch`, for both modes.

Fix: add the wake offer to `SourceAction`.
