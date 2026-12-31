### What this was about

In Restart with… and Replace with…, a Tensorlake sandbox or Podman container could fall asleep just before you answered
the YOLO question. A click on a form that still showed the host connected could wake it and run the session. Separately,
choosing Guarded while a template waited for models could leave permissions at YOLO on a sleeping host.

### Things you should know

The maintainer adopted both
[confident council recommendations, Q2 and Q3](https://github.com/scode/farhelm/blob/main/product-council/decisions/2026-12-31-claude-conversation-landed-review.md).

- If the host fell asleep before the form showed it, the launcher discards the answer, shows the sleeping host and
  explains that launching would wake it. This applies to YOLO for this session only, Guarded instead, and “don't ask
  again on this host”. To proceed, press Restart (Stop and restart for a working agent) or Replace again. That extra
  click gives you a chance to decline a potentially billable wake.
- The discarded answer never enables “Start YOLO sessions without asking”. Pressing the main button again doesn't save
  that preference either. If you choose “don't ask again on this host” on the fresh question, Farhelm saves the
  preference before waking the host. When the question already shows the host asleep, one answer still wakes it and
  proceeds.
- In New, Clone, Restart with… and Replace with…, choosing Guarded while a template waits for models switches
  permissions immediately and cancels the template with a notice. Nothing wakes or launches, even if sleep happened just
  before the click. Pick the template again if you still want its other settings.

### Open questions and possible follow-ups

None.

### PRs

- [#7531](https://github.com/scode/farhelm/pull/7531/changes) checks what the launcher showed before acting on a YOLO
  answer.

### Checks run, reused and skipped

- On Linux x86-64, recorded `cargo nextest run --locked -p farhelm-gui --lib` filtered to the launcher wake, Restart
  with, Replace with and YOLO suites. On a9c628fb, 253 passed and both new tests failed to observe the messages
  (retained run `24cd6fa7-aa0a-466c-afe6-2514d32cd6d8`). The tests now present the question before simulating a click
  and the result afterward. On 4a554b98 both passed in isolation (`5068b398-526e-47da-8177-01efcdd5f573`), then all 255
  selected tests passed (`eb5a0fbf-b970-4601-8ed8-b315d256906f`). The new tests cover 40 combinations of host, frame,
  launcher and answer.
- While adding a check that the template was waiting, hovering advanced the test clock and the fake helm rejected an
  out-of-order reply on 44d0215a (retained run `3f34e2ef-8029-4b8a-88cb-eaaf1f7ee023`). Checking the queue directly
  preserved the timing. On d3bd0133 the test passed alone (`1b68873c-8610-44bc-84e8-2e968f9dc518`) and all 255 passed
  again (`eb4af368-aea4-48dc-9d24-bd9761b5c3de`).
- Formatting, test delay, spec, TODO, changelog, agent instruction and GUI lint checks passed. On 4a554b98 strict GUI
  Clippy failed on large enum variants and redundant clones in unchanged files. It passed with those two lints set to
  warn. All warnings came from untouched files, so this fix leaves them alone.
- No earlier runtime results reused. The Clippy result still covers the product code because the final change only adds
  a test assertion and its test-only accessor. Skipped unrelated suites and live provider runs because the fake helm
  lets the tests control the precise instant between a host update and redraw.

### Review

Opus found no behavior defects. I clarified why canceling the template is safe and corrected the release note to
describe the fresh press. The whole-stack spec review requested proof that the template was waiting before the click.
Both reviewers verified the correction in a follow-up review of the changes and newly applicable rules. No user-facing
text review was needed because the launcher uses the existing warning unchanged.

### Landing

This was the only plan in the round. While it was being built, main gained one code change, which disables
Restart/Replace for marked sessions while every session that can start is already starting (#7529). I read it against
this plan, and so did an independent reader. They don't affect each other. The YOLO question for marked sessions is
separate from the one in the launcher that this plan changes, and an answer the launcher discards starts nothing that
could keep the marked button disabled.

The rebase conflicted only in `TODO.md`, where both plans removed neighboring finished entries. I removed both. The
code, tests and specs match the delivery exactly.

Because of that change on main I had the whole rebased change reviewed again for spec compliance, by two independent
readers. They found no bugs in the behavior and no rule that needed changing.

I made one landing fix. The review feedback queue already held a high-priority finding for the first bug, that answering
YOLO in Restart with… or Replace with… could wake a sandbox that had just gone to sleep and start its billing again. The
plan fixed it but left the finding queued, so a later triage would have brought it to you as an open bug. I deleted the
finding and its index entry. No code or rule changed, so I closed this locally with the formatting and spec checks.

I'm leaving one related finding in the queue. It predates this plan, which covers only answers to the YOLO question and
choosing Guarded while a template waits, and it hasn't been triaged. If the host goes to sleep while you're scrolled
down in Restart with… or Replace with…, the notice at the top may be out of view and nothing beside the main button
shows the change. Pressing Restart or Replace could then wake a sandbox and start its billing again without you
noticing. This comes from reading the code. Nobody has reproduced it.

On Linux x86-64 I ran the desktop app's whole library suite on the rebased tree through the recorder, with
`cargo nextest run --locked -p farhelm-gui --lib`. All 8,445 selected tests passed, both new ones included (run
`148c8df0-0ecb-49df-982e-85b82a0ea89f`). The 28 tests left out are benchmarks and golden tools that only run when asked
for. That run came before I deleted the feedback finding, which changed no code. By the merge, main had also gained
planning documents and queue records, and no code.

`cargo fmt --all --check`, the test delay check, the changelog format check, `python3 -B scripts/spec-for check`,
`python3 -B scripts/todo-picker.py check` and `dprint check` on the changed Markdown all passed.

I reused the executor's Clippy result, since the rebase left the plan's code unchanged and main's change was in other
files. I skipped screenshot goldens because the change adds no new appearance, and live sandbox runs because the tests
control the exact moment a host falls asleep.
