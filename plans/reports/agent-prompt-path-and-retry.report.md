### What this was about

The written rules said every path had to be UTF-8 and every request waiting on a lost connection had an unknown outcome.
Neither matched the CLI. Someone following the old retry guidance could open a page twice or send a second blocked
alert.

### Things you should know

The maintainer confirmed the Unix exception on December 30. The CLI reads the exact local path passed to
`--prompt-file`, including its parent folders. Two names can look alike in an error. The file contents still have to be
UTF-8. Attachments and launch folders keep their existing restrictions.

If the connection closes after a request enters the queue, the CLI cannot tell whether the helm received it. A change
such as Stop or a launch gets `Timeout`. Check the session before trying again. Listings, links and notifications get
`Unavailable`. Only listings are safe to repeat without checking. A second link request can open another page and a
second notification can send the same blocked alert again. A refusal before queueing rules out delivery. The error label
alone doesn't establish that the refusal came that early.

After a lost launch reply, check `farhelm agent sessions` before retrying. Seeing the new session doesn't prove the
agent read its prompt. A missing entry doesn't prove the launch failed. Repeating a listing is safe. Repeating a launch
can start another session.

### Open questions and possible follow-ups

I recommend stopping here. The same file reader already serves the launch and template commands, and one relay rule
covers the different retry outcomes. A shared UI control wouldn't help. Two existing issues remain outside this
spec-only change.

- Some protocol and supervisor comments still imply that a timeout proves delivery or that an unavailable response
  guarantees no effect. The implementation has no proof of delivery. Update those comments with the next relay change.
- Tailscale discovery can run a status check using an executable path that isn't valid UTF-8 before rejecting it for the
  SSH proxy. I recommend reviewing that separately. The maintainer approved the path exception only for local prompt
  files.

### PRs

- [#7495](https://github.com/scode/farhelm/pull/7495/changes) documents local prompt files and what can happen if you
  retry after losing a reply.

### Checks run, reused and skipped

Formatting, diff, TODO, instruction and spec checks passed. The spec checker reported 369 warnings outside the edited
rules. I checked the file readers, parsing order and lost-connection handling against the existing tests. I ran no
runtime suite and reused no test results because only Markdown changed.

### Review gate

Both parts of the whole-stack spec review passed cleanly at ab090de2. Opus High found missing coverage references. The
spec now cites the parsing and invalid-content tests and identifies manual review as part of enforcement. The exact
handling of a non-UTF-8 filename has no dedicated automated test. I left new tests out because the plan limits the patch
to specs. A future Unix test could give the original name and its display spelling different contents. No in-app wording
changed, so I skipped the user-facing text review.

### Landing

The rebase kept the Claude launch requirements alongside the local prompt file exception. The launcher changes in this
round leave CLI parsing and the advice about retrying after a lost connection unchanged. No landing fix was needed.

This round covered approval and dictation controls, recipe imports, Mac removal advice, launcher setup, marked actions,
CLI prompt paths and retries, and Settings feedback. I ran full independent spec reviews on each rebased plan and
checked how the changes work together, including the Claude work on main.

On Linux x86-64, `python3 scripts/record-test-run.py` recorded two runs of
`cargo nextest run --locked -p farhelm-supervisor -p farhelm-gui --lib -E '<selection>'` with four slots and no retries.
The first passed 3,164 tests at `bc1cf4b5` (run `77397d34-388d-4e55-9790-4f4e453e532e`). After the landing fixes I reran
the selection and added permission Copy, steering and chat questions. All 3,270 passed at `aed379d0`, the same tree as
`04224be1` (run `210e074d-c9fb-43fb-a439-078cff66e761`). No selected test skipped at runtime. The final selection was

`test(/^installation::/) | test(/^settings::/) | test(/^launcher::/) | test(/^operations::/) | test(/^session_list::bulk/) | test(/^session_list::marking_tests::/) | test(/^approvals::/) | test(/^session_pane::/) | test(/^voice::/) | test(/^focus/) | test(/^layers::/) | test(enter_on_a_recent_setup) | test(approval) | test(dictation) | test(credential_delivery) | test(recording) | test(return_focus) | test(permission_copy) | test(steering) | test(/^direct_agent::tests::questions::/)`

The final tree passed `git diff --check`, `cargo fmt --all -- --check`, `dprint check` on changed Markdown, the test
delay, instruction, TODO and changelog checks and `scripts/spec-for check` (370 warnings, no errors). I used no earlier
test results in place of these runs. I skipped unrelated suites and screenshots because the fixes concern input timing
and a warning outside the captured scenes. The Mac change is advice only, so I didn’t install or reboot. The CLI plan
changed only written rules.
