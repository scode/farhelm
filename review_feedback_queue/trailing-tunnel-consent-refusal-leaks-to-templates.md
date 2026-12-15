# Refused tunnel consent save is never forgotten from OpKey::preferences(), leaking into an open Templates dialog

Reviewed commit: 22f84c4b71d7f15b181d626d50a799b202325de6

## TLDR

If you open the Templates dialog, change a template's quick-launch setting, and then try to allow tunnels from an
approval card whose consent save fails, the tunnel consent error leaks into the Templates dialog behind the warning and
appears as a failed template shortcut update.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Refused tunnel consent save is never forgotten from OpKey::preferences(), leaking into an open Templates dialog

Reviewer record `tunnels-notices-and-consent/f2` (finding, log line 12); location:
`crates/gui/farhelm-gui/src/terminal/tunnels.rs:869`.

Reviewed commit: 22f84c4b71d7f15b181d626d50a799b202325de6 (reviewed at tip eb65f30ac97ace103892d916d4adaabb1ef9858b)
Suggested bucket: other Confidence: confirmed proposed_drop: none possible_cover: none TLDR: If you open the Templates
dialog, change a template's quick-launch setting, and then try to allow tunnels from an approval card whose consent save
fails, the tunnel consent error leaks into the Templates dialog behind the warning and appears as a failed template
shortcut update. Details: In crates/gui/farhelm-gui/src/terminal/tunnels.rs:869-879, `save_consent` runs
`PUT /api/preferences` on `OpKey::preferences()`. When the helm refuses the save, `Operations::settle`
(crates/gui/farhelm-gui/src/operations.rs:1120-1129) stores the refusal in `self.failures` under `OpKey::preferences()`,
and `save_consent` reports it to `ask_consent_about` -> `attempt.failed(...)` so the tunnel warning displays the refusal
inside itself. However, `save_consent` never calls `operations.forget(&OpKey::preferences(), cx)`.

Meanwhile, `TemplatesDialog` (crates/gui/farhelm-gui/src/templates/dialog.rs:1135-1143, 1315-1322) keeps
`self.last_write = Some(write)` after any ⚡ or number-key preference write (never clearing it on success) and renders
`self.last_write.zip(operations.failure(&OpKey::preferences()))` as a `templates-write-refused` error line prefixed with
`write.refused()`. Because approval cards remain usable over any modal dialog including Templates (R-1Q5TH, R-4PRNS,
layers::opened_from_approval_card), a user who adjusted a quick-launch shortcut in Templates and then clicked Tunnel and
open on a waiting link card will see the tunnel consent save's refusal appear inside Templates as a template shortcut
failure both behind the warning and after cancelling the warning.

Why it is wrong: Violates the operation store's contract in crates/gui/farhelm-gui/src/operations.rs:1206-1208 ("Drop
the refusal or partial result recorded on `key`, for a feature that has already shown it somewhere else, such as a
dialog, so that it does not also stay where the store's record is drawn ... and report the one refusal twice"), which
other fallible prompts follow (e.g. crates/gui/farhelm-gui/src/hosts/remove.rs:410-412). Note: supported by source
analysis; no test was executed. Caveats: Triggering requires an open Templates dialog that previously ran a quick-launch
preference write (without a subsequent template-editor rename clearing `last_write`) when an approval card's tunnel
consent save fails. How to verify: Open TemplatesDialog, toggle a template's quick-launch mark (204 reply), open a link
approval card's tunnel warning over TemplatesDialog, click Allow tunnels, reply 500 to `PUT /api/preferences`, cancel
the warning, and inspect `templates-write-refused` in TemplatesDialog. Fix: Inside `save_consent`'s completion callback
(crates/gui/farhelm-gui/src/terminal/tunnels.rs:870-878), when `settled.outcome` is `Outcome::Refused(_)`, call
`if let Some(operations) = session::current_operations(cx) { operations.update(cx, |operations, cx| operations.forget(&OpKey::preferences(), cx)); }`
(matching hosts/remove.rs:410-412).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `tunnels-notices-and-consent/f2` (finding), group `tunnels-notices-and-consent`, findings log line 12
