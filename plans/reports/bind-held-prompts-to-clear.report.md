### What this was about

If you typed during `/clear`, disconnected and missed another window clearing the chat again, Farhelm could send those
messages to a later conversation. The request was to send only into the next conversation in the same run and return
messages when that destination was missed.

### Things you should know

Farhelm now waits for a complete reconnect and checks the destination again before sending. When the conversation has
moved past the target, the recovery note explains why the messages stayed unsent. The oldest message can return to an
empty editor with its attachments. If there's a draft, Farhelm leaves it alone. History keeps text only and the note
counts files to attach again.

Review caught a case where the first clear failed and another started without changing the conversation number. A
different pending request now returns the first batch. A later batch can still follow that second clear. The shared
supervisor counter advances once per opening and the Codex integration uses that same rule.

### Open questions and possible follow-ups

No decision needed. If a failed clear and a replacement opening both happen entirely offline, a single advance in the
same run still counts as the next conversation. The settled request permits this. Proving which request opened it would
require additional information across reconnects, beyond this change.

### PRs

- [Keep held messages out of later conversations after /clear (#7088)](https://github.com/scode/farhelm/pull/7088/changes)

### Checks run, reused and skipped

- The focused outbox and clear tests passed before and after the review fixes (22 in
  `34b6973f-ddc1-4a34-8c3c-8b02ea0217ac`, 24 in `de3bbb62-520d-4c28-8b3f-269640e77b37`). The latter includes a narrow
  pane at the largest text size, so the explanation can't hide the count of other messages.
- All 1,212 selected chat and supervisor tests passed on the tree at `fc2049e2d3` (identical worker tree `45e76ae66c`,
  run `a9258e37-4a49-4f1d-b08b-378633bd20d0`). This covers repeated reconnects, uncertain runs, attachments, literal
  messages, recovery and the supervisor's checks for duplicate delivery. Command
  `python3 scripts/record-test-run.py --kind development --runner nextest --selection held3 --concurrency 4 -- cargo nextest run --locked -p farhelm-gui -p farhelm-supervisor --lib -E '(package(farhelm-gui) & test(/direct_agent::/)) | test(/one_prompt_has_one_fate|runtime::tests::outbox::/)'`.
- After moving the explanation above the quoted message and then editing the wording, all 1,198 GUI tests in the
  selection passed on both runs (`1eed542b-8708-44fd-b560-ae0b253e11d3` at `79fa82455c` and
  `75c82f53-b9c5-4a3b-a195-dfd07396ca61` at final `8188804a34`). The final command was
  `python3 scripts/record-test-run.py --kind development --runner nextest --selection held5 --concurrency 4 -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/direct_agent::/)'`.
  I reused the 14 supervisor results from `fc2049e2d3` because the later edits only affect GUI notices and their tests.
- Rust and Markdown formatting, whitespace, instructions, changelog and test delay checks passed. The spec checker
  reported zero errors and 370 warnings. No live vendor sessions or unrelated workspace suites ran because the change is
  local to message handling and recovery and the tests control reconnect timing directly.

### Review outcome

Resolved the Opus findings on replacement requests, warning placement and test coverage. The full spec review caught a
clipped explanation when a different prompt came back first. The fix passed independent delta review. Antigravity's
wording review led to two edits, consistent counts and a shorter editor message. I verified the wording and label
assertions locally against the reviewed rule.
