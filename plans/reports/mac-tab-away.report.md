### What this was about

With Keyboard navigation off (the Mac default), Tab skipped both buttons in a session Delete question. Someone who
pressed Tab then Enter to cancel could delete the session. The triage decision was to let Tab and Shift+Tab move between
answers in destructive questions, including Cancel, regardless of that setting.

### Things you should know

The question still opens on the same button. Enter takes the focused answer and Escape cancels. If any answer is marked
as dangerous, both Tab directions now reach all enabled answers. Ordinary forms still follow the Mac setting. Linux
keeps its usual Tab order. The separate decision about clicks that bring a window forward belongs to another plan.

### Open questions and possible follow-ups

None.

### PRs

- #6946 lets Tab move away from Delete on Mac.

### Checks run, reused and skipped

The recorded Linux run of `cargo nextest run --locked -p farhelm-gui --lib` selected focus, prompt, layer and session
menu tests. All 293 passed on `7a1f019d` (run `488ab395-74f1-4d27-bc79-db5a3452bcbd`). After review, all 294 passed on
`54840fa6` (run `7040b9d6-7037-4787-996e-4ebba71c941e`). Both runs used four slots and no retries. The first attempt to
copy the checkout failed before testing started. The tests simulate the Mac setting, check both directions, Enter and
Escape in centered and anchored questions, and distinguish a three-answer question from an ordinary one.

Reused the second run, Rust and Markdown formatting, test delay, changelog and agent instruction checks because only the
archived PR link changed afterwards. Rechecked whitespace and spec structure after adding the link (zero errors, 382
warnings, none about the changed rules). Skipped native Mac testing because the runner was Linux. The platform setting
reader did not change. Skipped screenshot and full workspace runs because only keyboard traversal changed.

### Review gate

Opus High found no behavior bug. I corrected the spec size overrun and stale comments, clarified which answers qualify
and added the three-answer test. Spec review deferred to landing (#6855). Skipped user-facing text review because no
in-app wording changed.
