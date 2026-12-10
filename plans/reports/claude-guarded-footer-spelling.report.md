### What this was about

Farhelm reads the permission footer that Claude Code draws under its prompt to tell whether a Claude session is running
in YOLO mode. Some Claude Code release after 2.1.300, and no later than 2.1.332 (the version the drift check caught it
on), changed how it draws Guarded mode (Farhelm launches Guarded as `claude --permission-mode auto`): the footer now
reads `⏵⏵ auto mode on (shift+tab to cycle)` instead of `⏸ auto mode on`. The supervisor only knew the old spelling, so
it read every Guarded Claude session's footer as unreadable, and the live `permission_modes` drift check for Claude
failed on it. YOLO detection was never affected, and because Farhelm only acts on a YOLO reading (the session row's YOLO
shield), nobody running Farhelm saw a difference.

During planning you decided to replace the old spelling rather than keep both (the two-week harness support window), to
capture a complete fresh set of footer screens from the current Claude Code, and to run the live drift check without
upgrading Claude.

The PR swaps the spelling in the Claude footer reader, adds three real screens captured from Claude Code 2.1.341
(Guarded footer, YOLO footer, and the `/permissions` dialog hiding the footer) beside the older 2.1.300 set, and removes
the TODO entry. The live check now passes: Claude 2.1.341's YOLO, Guarded and Custom launches all read as the right
mode.

### Things you should know

- The PR fixes more module-routing metadata than the plan listed. The plan named two additions to the per-harness
  module's spec manifest (the terminal emulator dependency and the notifications product part), and both are in. The
  execution-time spec reviews found that the module also used eight other modules without declaring them (the
  supervisor's process, store, terminal host, grid and service modules, farhelm-common, the terminal host crate and the
  grid wire types), made OpenCode's per-harness decisions without declaring the OpenCode harness part, and relied on the
  shared agent-credentials contract (it names the Codex endpoint token's environment variable) without being one of its
  participants. All of those are fixed in the same front-matter edits, with no rule text changed. One effect: changes to
  that module now route the terminal host's contract to their reviewers too, because the screen-capture backend the
  module owns starts terminal hosts.
- Two queued review findings (both in the review queue's record of modules whose manifests under-declare) covered part
  of that metadata. Each is narrowed in the PR to what is left: that the supervisor's launch module, which starts
  terminal tabs, does not declare the terminal-tabs product part; and whether the supervisor's status module should
  declare the OpenCode and shells harness parts.
- The `ssh-host-credentials` plan's first PR also edits the shared agent-credentials contract. This PR only adds one
  participant to its header list, so whichever lands second gets a mechanical merge.
- Capturing the screens meant answering Claude's workspace trust question for one empty throwaway folder, which leaves a
  trust entry for that folder in this machine's Claude configuration. The folder was deleted when this plan closed, and
  the leftover entry for a path that no longer exists needs nothing from you. The `/permissions` screen shows the
  dialog's "Recently blocked" tab rather than "Allow", because the Allow tab listed this machine's own permission rules,
  which do not belong in a public fixture.
- Nothing visible changes for users, so the changelog fragment is `kind: none`.
- `spec-for check` passed with 0 errors on this PR's original base, as the plan asks. On the current main it reports two
  errors, both in the SSH host credentials plan's file, whose Blocked section (added to main after this PR started)
  cites a rule ID that does not exist. This PR does not touch that file, and the errors go away when that text is fixed.

### Open questions and possible follow-ups

- Possible TODO entry: the reader still accepts `⏸ manual mode on`, and the only captured screen showing it is from
  Claude Code 2.1.300, which is outside the support window. A Manual-mode capture from a current Claude Code would
  confirm it, or show that the prefix can go. The live drift check does not launch Manual mode, so it does not cover it
  either.
- For the record only, no action proposed: a spec review noted a pre-existing tension: the credentials rule that no
  credential is passed on a command line, against the Codex endpoint's base URL going on Codex's command line. The code
  and its tests treat the base URL as not secret. Nothing here depends on it.
- Possible TODO entry: the reviews suggested a lint that checks each module's declared dependencies against the code it
  covers, which would have caught most of the extra manifest gaps above automatically.

### PRs

- #5235 fix: read Claude Code's new Guarded permission footer

### Checks

Run now, on the rebased commit:

- Live drift check: `run-harness-drift.py --no-upgrade --category permission_modes --harness claude`, run
  f60dd613-95cc-4012-a1e3-6095f3b32b55: PASSED on Claude Code 2.1.341 (YOLO, Guarded and Custom confirmed). It was run
  again after the rebase because main had changed the drift test's own code in the meantime. It spent one short Claude
  text turn. The earlier run on the pre-rebase commit (d432ac3d-272b-4dda-a0e5-fe260ef1bcbb) also passed.
- `cargo fmt --all -- --check`, `dprint check` on the changed Markdown and `check-changelog.py format`: clean.
- `spec-for check`: only the two errors in the other plan's file described above. It reported 0 errors on this PR's
  original base.

Reused, from the first version of the commit (before the rebase):

- Footer, screen reader and session ticker unit tests:
  `record-test-run.py --runner nextest -- cargo nextest run -p farhelm-supervisor --lib -E 'test(/^agent_kind::screen_fixtures::/) | test(/^agent_kind::status_line_fixtures::/) | test(/^agent_kind::screen_reader::/) | test(/^service::ticker::/)'`,
  run 68889120-d509-414e-8d81-edd3d6608579: 83 passed, 0 failed, including both footer fixture tests against the new
  screens.
- `cargo clippy -p farhelm-supervisor --all-targets -- -D warnings`: clean.

These still apply because nothing they cover has changed since. After they ran, this PR changed only spec manifest
headers, review-queue text and the commit message, and the rebase brought in no supervisor code: what landed on main in
between touched the drift test, docs, plan bookkeeping and TODO.md, and the only conflict was a TODO.md merge keeping
main's new entries.

Skipped: the test-sleep checker, because the only Rust test change is a module doc comment, which cannot add a delay.

### Review gate

- Independent Opus 5.5 review at high effort, two rounds. The first found that a queued review finding this PR partly
  fixes had not been narrowed, and that the commit message claimed the new spelling started in exactly 2.1.332, which no
  capture shows. Both were fixed. The second round found no defects.
- Execution-time spec-compliance review: five per-PR rounds while the manifest fixes above were being found. The fifth
  was clean. The whole-stack review after the rebase was clean, with record-only notes (the follow-ups above).

### Landing

#### What landed with it

Nothing that interacts with it. Since the stack was based, main gained a helm upgrade test (#5232), a TODO entry
recording a decision on the `ssh-host-credentials` plan (#5236) and plan bookkeeping, and this was the only plan in the
round. None of it touches the supervisor's footer readers or the manifests this plan edits.

#### Review

An independent reviewer and I read the change against main and against the plans still being built. We checked that:

- the new `⏵⏵ auto mode on` prefix cannot be mistaken for the YOLO footer, which is checked first, or for any other
  Claude mode;
- nothing else in the code, the specs or the docs relies on the old spelling;
- the three new screens follow the captured-screen conventions and hold no personal details;
- every module the manifest now names is one the module's code really uses.

#### Fixes the landing made

The spec-compliance review asked for two small fixes, and the landing made both in the plan's own commit before merging.
The review then came back clean.

- The per-harness module's manifest now also names the credentials part of the product spec. That module builds Codex's
  endpoint settings, and it is what keeps the endpoint's token off Codex's command line, which the credentials part
  promises (R-4Z3DG). Without the entry, changes to that code would not have been checked against that promise.
- The new comment on the Claude footer reader now cites the rule that makes Guarded launch Claude with
  `--permission-mode auto` (R-ANTM3), instead of restating it unsourced.

Neither fix changes what the code does: one is a manifest entry, the other a comment.

#### Possible follow-ups

- As the report says, the reader still accepts `⏸ manual mode on`, which only a capture from an unsupported Claude Code
  shows. A Manual-mode capture from a current Claude Code would settle whether to keep it.
- The module's manifest now also depends on the terminal host, because a developer tool it owns (the screen-capture
  backend) starts terminal hosts. So every later change to the per-harness code has its reviewers read the terminal
  host's whole spec, even when the change has nothing to do with terminal hosts. Moving that tool's file to the module
  that runs terminal hosts would avoid that extra reading.

#### For plans still being built

`ssh-host-credentials` (#5226) adds a different module to the same participant line of the shared agent-credentials
contract. Its rebase will conflict there and must keep both entries.

#### Checks

These checks ran on the rebased PR just before the landing's two fixes. The fixes changed only a comment and a manifest
entry, so the build and test results below still apply to the landed tree; `cargo fmt --all -- --check`, `dprint check`
on the manifest and `spec-for check` ran again after them, with the same results. Main after the merge is the landed
tree plus plan bookkeeping. The Rust build and tests ran on the maintainer's SSH test worker, an arm64 (aarch64) Ubuntu
machine, to keep them off the shared development host; the source checks ran locally.

- `cargo clippy -p farhelm-supervisor --all-targets`, on the test worker: no warnings.
- The supervisor's per-harness tests and the session ticker's
  (`cargo nextest run -p farhelm-supervisor --lib -E 'test(/^agent_kind::/) | test(/^service::ticker::/)'`), on the test
  worker: recorded run f0bddd7c-d851-4886-9ae9-ae177ee63420, 164 passed. These include the captured-screen and footer
  tests that read the three new Claude screens, and their privacy checks.
- `cargo fmt --all -- --check`, the test-sleep check, the changelog format check, and `dprint check` on the five changed
  Markdown files: passed.
- `python3 -B scripts/spec-for check`: three errors, none from this plan. All three are in the `ssh-host-credentials`
  plan's own file on main, which cites a rule (R-4FXJF) that only that plan's unlanded PR adds: two citations in the
  question its executor blocked on, and a third that the landing monitor's answer to that block added after this plan's
  executor ran the check, which is why the report counts two. The rule is not missing, only not landed yet, so no text
  needs fixing: main without this PR reports the same three, and they go away when that plan lands with the rule.

Reused: the live drift check of Claude's permission modes
(`run-harness-drift.py --no-upgrade --category permission_modes --harness claude`), run
f60dd613-95cc-4012-a1e3-6095f3b32b55 on the executor's rebased commit, which passed on Claude Code 2.1.341. It spends
real Claude turns and is run only by opt-in, and nothing it exercises has changed since: the landing rebased the PR onto
a main that gained a helm test and TODO entries, and its two fixes are a comment and a manifest entry. Skipped: every
other suite, since the change touches only the supervisor's footer reader, its captured screens, and Markdown.
