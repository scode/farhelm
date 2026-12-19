# HostCredentialsSection::save_frame omits Discard presence from ActionFrame Offer, allowing an unpresented Discard to fire

Reviewed commit: 49ba9d6db376c5947d4feef1f73eb8899466668d

## TLDR

On Host settings' Credentials page, if a save is refused after the host's identity arrives or changes while the save was
in flight, the newly appearing Discard footer button can fire from input before the frame drawing Discard has been
presented on screen, clearing your unsaved credential edits.

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### HostCredentialsSection::save_frame omits Discard presence from ActionFrame Offer, letting an unpresented Discard fire

Reviewer record `host-settings-sidebar/f1` (finding, log line 13); location:
`crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:212`.

- Reviewed commit:
  `49ba9d6db376c5947d4feef1f73eb8899466668d (still present at 9236782a9d43bff28bef935e336314d2cd6887aa)`
- Suggested bucket: other (requires identity arrival/change + save refusal + pre-presentation input, and consequence is
  dropping unsaved form input rather than losing persisted credentials/data, which `review_feedback_queue/AGENTS.md`
  puts outside `highest`).
- Confidence: confirmed (established directly from source in `credentials.rs:212,355-383,483-486,590-600,667-670` and
  `prompt.rs:1208-1266`).
- `proposed_drop`: none
- `possible_cover`: none

- In commit #5692, `HostCredentialsSection` moved Save to the pinned footer and added a Discard button rendered only
  when `!self.saving` (`crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:365-383`), but kept
  `save_frame: ActionFrame<HostCredentialsView, bool>` (`credentials.rs:212`) where the `Offer` tuple is only
  `busy = !self.can_save(&drafted, cx)` (`credentials.rs:362-363`).
- By contrast, `HostSettingsDialog::checkout_frame` (`hosts/settings.rs:688,1318`), `SettingsDialog::page_frame`
  (`settings.rs:820`), and `SettingsDialog::custom_frame` (`settings.rs:824`) all use `Offer = (bool, bool)` =
  `(discard_offered, save_busy)` so that Discard appearing or disappearing invalidates the presented snapshot.
- Concrete failure route: (1) User edits Credentials (`drafted = D`) and clicks Save -> `self.saving = true`,
  `busy = !self.can_save(&D, cx) = true`, Discard is not drawn, and Frame 1 is presented so `save_frame` holds
  `(D, true)` with `shown = true`. (2) While the save is in flight, a host push changes `view.identity` — either on
  ordinary first contact (`None -> Some(id)`) or on host replacement/reinstall (`Some(old) -> Some(new)`) — setting
  `self.identity_changed = true` (`credentials.rs:483-486`). (3) The save settles with `Outcome::Refused` (or
  `Outcome::Accepted`) -> `self.saving = false`, `self.drafted()` is still `D`, and `self.can_save(&D, cx)` is still
  `false` (due to `identity_changed`), so `busy` is still `true`. (4) Before Frame 2 is presented, GPUI draws the dirty
  window to dispatch input (per `prompt.rs:1221-1224`): `footer_answers` calls
  `self.save_frame.capture(D, true, window)`, which sees `last.0.value == D && *offered == true` and reuses Frame 1's
  already-shown `ShownAction` (`shown == true`). Discard is newly drawn in Frame 2 with `action.shown() == Some(&D)`
  before Frame 2 has ever been presented on screen, violating R-G9KB0, R-2JC9M, and R-VJ0D4.
- Note also that `crates/gui/farhelm-gui/src/hosts/INTERNALS.md` (R-VJ0D4) names the type
  `ActionFrame<HostCredentialsView, bool>` in its detail prose, so fixing the code should update that type mention to
  `ActionFrame<HostCredentialsView, (bool, bool)>` (or omit the concrete Rust tuple).
- How to verify: Add a GPUI test on `HostCredentialsSection` matching the sequence above (save in flight -> push
  new/first-contact identity -> reply 409/500 -> before presenting next frame, trigger Discard via
  keyboard/pre-presentation draw) and assert Discard does not clear the draft until a frame presenting Discard is shown.
- Fix: Change `save_frame` in `crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:212` to
  `ActionFrame<HostCredentialsView, (bool, bool)>` and call
  `self.save_frame.capture(drafted, (!self.saving, busy), window)` at line 363; update the type mention in
  `crates/gui/farhelm-gui/src/hosts/INTERNALS.md` (R-VJ0D4).

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `host-settings-sidebar/f1` (finding), group `host-settings-sidebar`, findings log line 13
