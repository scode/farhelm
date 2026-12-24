# Editing the launcher while 'Set up and launch' is saving hides a refused save

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After pressing 'Set up and launch' or 'Don't ask again' for Grok or Antigravity, if the user changes anything in the
form before the setting is saved and the save is then refused, nothing starts and no message says the setting was not
saved. The launcher can also be closed during that save, so a successful change for all hosts is not acknowledged
either.

## Details

Bucket: `other`. It needs an edit during one local save plus a refusal, and nothing starts or is lost. The queued YOLO
counterpart sits in high because it concerns a consent setting.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-launch-3/f3`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: trailing-failed-retired-yolo-write-silently-dropped.md is the same kind of defect in the
YOLO question, with separate code. The 'Rare, self-correcting glitches' filter may fit (an edit during one local save
plus a refusal; the lost result is a message), but the launcher also closes under a running save against R-JGR7C, so the
match is not clear.

Location: `crates/gui/farhelm-gui/src/launcher/view/hook_question.rs:236`

Every edit calls changed() -> retire_hook_answer (view.rs:1109-1130), which drops hook_question once a write is in
flight (hook_question.rs, the `writing` branch ending in self.hook_question = None). save()'s Refused arm only calls
attempt.failed(..) on that retired inline question (hook_question.rs:420-428), which nothing draws any more; unlike
success (hook_setup_saved) there is no launcher state for a refusal. The words stay under OpKey::preferences(), whose
stored failure only templates/dialog.rs:1317 reads. In addition hook_write_in_flight is derived from the open question,
so after the edit it is false and Escape, Close and Cancel (view.rs show()'s on_dismiss, cancel) no longer hold the
launcher while the attempt is unsettled, against R-JGR7C. The YOLO question met the same problem and fixed the hold by
counting writes (yolo_question.rs module docs, 'The hold outlives the question'; yolo_writes_in_flight). Its own refused
write after an edit is likewise not said in the launcher, though the host's row can show that one (hosts.rs:603).
R-0GZCQ: every failed operation surfaces an actionable error.

Verify: press Set up and launch, type in Name before the reply, answer the PUT with 503; no text appears.

Fix: count hook writes as YOLO writes are counted, and report a refusal of a retired question as a launcher note.

Confidence: confirmed from source.

Possible cover: R-JGR7C, R-0GZCQ are the rules broken; none accepts it.

The queued `trailing-failed-retired-yolo-write-silently-dropped.md` covers the YOLO question's half.
