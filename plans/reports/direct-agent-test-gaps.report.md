## What this was about

Seven trailing code reviews of the direct-agent work (agents Farhelm drives over their protocol rather than in a
terminal) and of the agent host found places where tests or test fixtures did not prove what they claimed, or where an
internal note had drifted from the code. None of them was a user-visible bug. The maintainer accepted all seven at
triage on 2026-12-12 as low-risk insurance: running agent hosts outlive Farhelm updates and cannot be patched in place,
so their tests are worth tightening. This plan made one test-only PR per review. No product behavior changed, and no
changelog entry was needed.

What each PR now proves:

- **Agent host (PR 01).** The internal note on how much memory queued input can use now says the true worst case: under
  twice the budget, not under one and a half times. The per-segment charge stayed as it was, as the maintainer decided
  on 2026-12-13, so this is a wording fix only. An oversized checkpoint is refused while the connection stays open, both
  in the codec and on a live connection. The host refuses oversized fields it reads back. A "too large" refusal wins
  when it coincides with another refusal. On real OS pipes, the agent's stdout and stderr each report their own close
  while the agent keeps running. The descriptor-leak test now duplicates onto a high descriptor, so it can no longer
  clobber the pipe the process launcher uses to report a failed start.
- **Direct-agent tests and helpers (PR 02).** Four tests cited the wrong spec rules; they now cite the right ones. A
  comment that described a credential-file conformance case as a real write now says it is an immediate "unauthorized"
  refusal. Two new end-to-end tests prove the agent's protocol pipes survive the launch's systemd scope wrapper and the
  step that keeps a session on its Farhelm version, with shell startup output kept off them. The zsh login-shell test
  now isolates zsh's own config directory. The Antigravity entries in a supervisor test helper no longer share another
  kind's answer. The desktop app's fake connection now refuses input the real connection could not encode, which a new
  parity step checks.
- **/clear checkpoints (PR 03).** A saved checkpoint from the oldest format that records an in-progress /clear without
  its message is now proven to be refused. Golden checkpoints from the two older formats are now adopted by a real host,
  not just decoded. After /clear, the tests check the model and thinking settings carried over exactly.
- **The fake agent's resume (PR 04).** The test fake no longer hands out a conversation id it has already used after a
  resume. A new end-to-end test proves that /clear after a restart opens a genuinely fresh conversation.
- **Cancelling a turn (PR 05).** The fake now reports a cancelled turn's commands as failed, which is what real
  Antigravity was seen to do. A new end-to-end test proves cancelling ends the commands a mid-turn prompt carried.
- **/clear and the agent's mode (PR 06).** The test now proves that the model choice a /clear carries is really sent
  after an earlier request is discarded, not just that some request of the right kind went out.
- **Output gaps (PR 07).** The test now proves that a line cut by an output gap never reaches the protocol parser,
  rather than reaching it and being dismissed as noise.

## Things you should know

- Only the zsh variant of the login-shell test did not run, because zsh is not installed on the machine that ran the
  checks. Its isolation fix is untested here; it runs wherever zsh exists.
- The fake agent's "commands fail on cancel" behavior rests partly on an assumption. The probe of real Antigravity on
  2026-12-10 saw a turn's own command end on cancel. It never saw a command carried by a mid-turn prompt being
  cancelled. The fake, its comment, and the Antigravity spec all treat the carried case as the same, but nobody has
  observed it. If real Antigravity leaves a carried command running on cancel, the fake is stricter than the real agent,
  and the new end-to-end test could pass while Farhelm mishandles the real case.
- The agent host's change policy asks every change to that crate to say why the host must change. PR 01's description
  does: tests, spec text and one doc comment only, with no change to the wire, journal, child process setup or golden
  fixtures.

## Open questions and possible follow-ups

- A real-agent drift probe could cancel a turn while a mid-turn prompt's command is still running on Antigravity. That
  would confirm or refute the assumption above (searchable as R-7SXR6).
- Golden checkpoints from the newest format are still only decoded in some cases, not adopted by a real host: the ones
  carried across a restart, a restart plan, and a /clear that is opening or configuring.
- The spec routing tool warns when a test or test fixture cites a rule from a product part that its directory does not
  implement. Five such warnings are new here, because the tests now cite the Antigravity part. Declaring that these test
  directories implement Antigravity's behavior would be untrue, so the warnings stay until the tool learns better.
  Teaching the tool to read test and fixture citations as "verifies" rather than "implements" would clear this whole
  class, about 150 warnings repo-wide.
- Small citation polish, optional: one rule ID in a direct-agent spec's test list has a stray leading slash (R-D4659). A
  comment in the supervisor's request-modes code could cite the rule it paraphrases (R-4FXJF). The new scope-wrapper
  test could also check that the agent host itself gets no scope of its own (R-SCDAF).

## PRs

- [#5587](https://github.com/scode/farhelm/pull/5587/changes) test: close agent-host accounting and test gaps
- [#5588](https://github.com/scode/farhelm/pull/5588/changes) test: close direct-agent test and helper gaps
- [#5589](https://github.com/scode/farhelm/pull/5589/changes) test: close /clear checkpoint test gaps
- [#5591](https://github.com/scode/farhelm/pull/5591/changes) test: never reuse a resumed conversation id in the fake
  agent
- [#5596](https://github.com/scode/farhelm/pull/5596/changes) test: report a cancelled turn's commands failed in the
  fake agent
- [#5597](https://github.com/scode/farhelm/pull/5597/changes) test: prove the /clear carried model goes out after a
  discard
- [#5598](https://github.com/scode/farhelm/pull/5598/changes) test: prove a cut line after a gap never reaches the
  driver

## Checks

Run now, at the stack tip (the delivered state):

- `cargo nextest run` over the agent host crate, the fake agent fixture, the direct-agent and session-hold end-to-end
  tests, the supervisor's direct-agent, helper and conformance tests, and the desktop client's parity and fake tests
  (run e4c734d3): 447 passed. Only the zsh login-shell test reported SKIPPED, because zsh is not installed. The new
  scope-wrapper test ran against a real systemd user scope (about two seconds, no SKIPPED message). The agent host's
  golden-fixture generator is ignored by design and did not run.
- `cargo clippy --all-targets -- -D warnings -A dead-code` (test code included; the dead-code lint is off for the whole
  run because an existing unused helper in the helm crate, which these crates build against, fails it on main) and
  `cargo fmt --check` on the five touched crates: clean.
- The spec routing check (0 errors) and the test-sleep check (no unexplained delays): clean.

Earlier evidence, at each PR's own revision; each run passed unless noted:

- Agent host suite: runs 933144a0 and e767ef5d (80 passed each).
- Direct-agent tests and helpers: runs aecece4f, 2e1dffc7, fcdc4995, 4d5c3f78 (22 passed), 69914810 (14 passed) and
  4d17dc72 (9 passed, scope-wrapper and hold tests with no SKIPPED message). The desktop GUI crate ran in 4678f0d1 (1001
  passed). Run 6dc4e239 failed on a mistake in the test being written, fixed before the later runs.
- /clear checkpoints: run eddfc633 (200 passed).
- Fake resume: runs 3df6979b, 368256e4 (32 passed) and 88d44c5b (11 passed).
- Cancel: runs 4ffc439f, 7e4ea4e2 and d91018a5 (34 passed).
- /clear mode: runs 0ac54b6c, 5f71f790 and caa300c9 (77 passed).
- Gap: run 36a3ae0e (77 passed).
- Every new or strengthened test was shown to fail with the fix it guards reverted, in the deliberately failing runs
  c77edb52, 37ff1fdd, dfda0ed5, 70662c4f, 97190671, feb227ba, b8a394b1, 2ef19efe and 85df03db. Run 763c5795 showed the
  old /clear-mode test passing under that same breakage.

Skipped:

- The full test battery. The change is test-only, and the tip run covers every touched test and the code it exercises.
- The macOS and CentOS checks, and CI, which runs only on demand. No product code changed.

## Review gate

Each PR had an independent Opus review at high effort. It found 9 low-severity issues across PRs 01, 02, 04 and 05, all
wording or test-tightness, and all were fixed in those PRs before delivery. PRs 03, 06 and 07 had no findings.

Spec compliance:

- The PRs that edit spec files (01 to 05) each had their own review. PR 01's two comment findings and PR 04's one were
  fixed in those PRs before delivery.
- The whole stack then had a fresh blind review in two shards: reviewed clean at this revision. It found nothing that
  needed a change; its record-only findings are the items under follow-ups.
- It answered no to every cross-cutting concern: wire, stored formats, restart survival, installer, CLI and credentials.

### Landing

#### What else landed, and how it met this plan

Since this plan's stack was based, main gained two plans besides bookkeeping:

- codex-profile-launches: Codex launches carry their settings in a per-session profile file.
- delete-leftover-agent-runs: Delete and Replace end a leftover agent run in a host no runtime holds, instead of
  refusing over it.

This plan was the only one in the round. The rebase applied cleanly, and each file's changes were identical before and
after it.

The cross-plan review, the monitor's and an independent one, found no interaction. None of the plan's tests relied on
Delete refusing over a leftover run, or on a helper main removed; the one Delete its tests make is of a live session,
which neither version of the rules refuses. The Codex profile changes touch nothing these tests and fakes use, and every
test the plan's spec citations name exists after the rebase.

#### Reviews at landing

The spec-compliance review ran on the rebased stack in two shards. One came back clean. The other asked for one fix in
this work: the summary of the session-hold rule said a directly integrated agent's host child starts straight on the
hold step, while the rule's own detail and the launch rules say the child first runs the protocol pre-step, which then
starts the hold step. One of the plan's new tests checks exactly that order. The landing corrected the summary, in
PR 02.

The landing also fixed a formatting failure: PR 05 added a test to a rule's list of enforcing tests in a way the
formatter rewraps.

The summary fix went through a delta review, which came back clean. So: reviewed, then verified via delta review.

The reviews recorded points that need nothing now. Like the executor's report, they note that golden checkpoints of the
newest format are still only decoded in some cases rather than adopted by a real host, and that the new test citations
of the Antigravity part add warnings of a known kind. They also suggest naming the new `/clear` after Restart test among
the tests that enforce the rule it checks.

Nothing in the executor's report was made untrue by the landing.

#### Checks

Checks run now, on the plan's rebased stack before the landing's fixes:

- On the arm64 Linux test worker: `cargo clippy --workspace --all-targets`, clean apart from one warning already on
  main; `cargo build -p farhelm --bins`; through `python3 scripts/record-test-run.py`, the library tests of the four
  crates the plan changes
  (`cargo nextest run --lib -p agent-host -p farhelm-fixtures -p farhelm-helm-client -p farhelm-supervisor`, b5838947:
  2182 passed, 12 ignored by design), the agent host's integration tests the plan edits (`host_lifecycle`,
  `host_process`, `journal_model`, `protocol_codec`; 78963c09: 59 passed), the fake agent's tests (`fake_acp`, 014c417f:
  10 passed), the session hold tests (`session_hold`, ef5205f7: 8 passed) and the end-to-end `direct_agents` module
  (063bf3a8: 24 passed). One end-to-end test, `the_protocol_survives_a_login_zsh`, skipped itself at runtime because the
  worker has no zsh, and neither does the monitor's machine; the plan's isolation fix to that test stays unexercised, as
  the executor's report also says.
- Locally: `python3 -B scripts/spec-for check` (0 errors); `cargo fmt --check`; `dprint check` on the changed files,
  which failed on one rule's list of enforcing tests that PR 05 extended, fixed at landing; the changelog lint;
  `python -B scripts/check-test-sleeps.py` (0 unexplained); `python3 scripts/check-agents-md.py`, since the stack
  deletes review-feedback files.

Checks run now, after the fixes: `dprint check` and `python3 -B scripts/spec-for check` (0 errors) on the two edited
spec files.

Reused: nothing from before this round. The fixes changed only a rule summary and the wrapping of a list of enforcing
tests, which no test reads.

Skipped: the full test battery, because the plan changes tests, fixtures and spec text only and the runs above cover
every suite it edits; the desktop app and browser suites, since nothing they show or send changed.
