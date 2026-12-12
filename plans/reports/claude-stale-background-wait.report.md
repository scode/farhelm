# Claude status after a background agent finishes

## What this was about

Claude Code 2.1.341 could finish a turn and leave “Waiting for 1 background agent to finish” on screen above its reply.
If the reply was short, Farhelm kept showing Running until more output pushed the message far enough up the screen. This
also kept the check for nested Claude sessions from getting past its first turn.

Farhelm now shows Idle on the next status check in that case. It counts a background wait as work only on the last
nonblank line above the input box. A new wait there still counts, even with the previous reply on screen. For a timed
spinner Farhelm still looks up to six nonblank lines above the box because Claude can put notices below it.

## Things you should know

Restart can now proceed without the warning about interrupting work once Claude has replied. The warning itself is
unchanged. The distinction matters in the other direction too. If Claude puts a notice between a live background wait
and the input box, Farhelm could show Idle and play the turn-finished sound early, and Restart could skip the warning.
The available captures show notices below spinners. None shows that layout during a live background wait.

## Open questions and possible follow-ups

A future screen capture could check for notices during a live wait. The regression test reconstructs the finished screen
from the earlier drift run. The live check for nested Claude sessions is unchanged and remains unverified pending a
separately requested drift run.

## PRs

- [#5296](https://github.com/scode/farhelm/pull/5296/changes) ignores the old wait after Claude replies.

## Checks run, reused and skipped

- Before the fix, the new test failed with Running on the finished turn in run `cfb96904-abd7-4d35-acc4-1847f2167798`
  (`cargo nextest run -p farhelm-supervisor --lib -E 'test(claude_background_wait_must_be_the_last_nonblank_line_above_the_box)'`).
- The focused supervisor tests passed after the fix (`c4b61110-811a-4ac5-84c2-f15133e3ab1e`) and again with stronger
  test assertions at `9e74ed33` (`ae9e139a-b596-488d-a360-fc504a4e0ffc`). All 40 selected tests ran each time, including
  the screen readers, status lines and replay of captured screens through the terminal emulator. Both runs used
  `cargo nextest run -p farhelm-supervisor --lib -E 'test(/^agent_kind::screen_reader::/) | test(/^agent_kind::screen_fixtures::/) | test(/^agent_kind::status_line_fixtures::/)'`
  through the recorder.
- `cargo fmt -p farhelm-supervisor -- --check`, `git diff --check` and `python -B scripts/check-test-sleeps.py` passed.
  `python3 -B scripts/spec-for check` found no errors and 371 warnings.
- I reused the passing `dprint check` on the edited Markdown, `python3 releasing/check-changelog.py format` and
  formatting check for the CLI crate from the tree committed as `e2fe5f65`. Only supervisor comments and test assertions
  changed after those checks.
- I skipped upgrades and live agent tests as planned. The only runtime change is how the supervisor reads Claude's
  screen, so I skipped the full workspace, desktop and installation suites.

## Review outcome

The independent Opus 5.5 review passed after the test gained checks that the old wait is recognizable and still in
range. The reader now documents the risk of a notice below a live wait. The PR and whole-stack spec reviews found no
violations. They noted an existing discrepancy about whether any terminal change dates activity or only work and the
start of a question do. This fix leaves the timestamp rules alone.

### Landing

#### What landed with it

The round landed two plans: the OpenCode session-commands fix (`opencode-session-commands`, #5295) first, then this one,
stacked on it. Since the stack's base, main gained only plan bookkeeping. The two plans share TODO.md, where each
removed its own entry, and `docs/harness-drift-tests.md`, where they edit different paragraphs. The rebase keeps both
sides. An independent cross-plan review and the landing spec reviews both found no interaction: the OpenCode fix changes
the arguments an OpenCode launch gets, and OpenCode uses the generic status reader, not Claude's.

#### Fixes made at landing

Rule text and one code comment, from the spec-compliance review. Nothing changes what Farhelm does:

- The rule for how Claude's screen is read (R-SGKRV) now states the risk the plan accepted, which only a code comment
  had stated: if Claude ever draws a notice, such as its tip row, between a live background wait and the input box, the
  session reads Idle while background agents still run. The turn-finished sound can then play early, and Restart can
  skip its warning about interrupting work. No captured Claude screen shows that layout. The rule's one-line entry in
  the rule index now marks the accepted gap, and the code comment cites the rule instead of carrying the acceptance
  itself.

The checks ran on the stack before this fix. The fix changes only that rule text and the comment, and the spec check and
`dprint check` passed again on the final tree.

#### Review

Two spec-compliance reviewers each checked the change against half of the rules it touches. Neither found a violation or
anything that needs you. The plan's two rule edits landed exactly as the plan worded them. Both reviewers asked for the
accepted risk above to be written into the rule itself, the way the opposite risk already is (a Claude reply that
happens to look like a spinner line just above the input box reads as working); one then checked the fix and found it
clean. The rule's stated risk does not name Claude's "tmux detected" hint, which is also drawn below its working line
and so could hide a live wait the same way. The reviewer who checked the fix agreed with leaving it out: only terminals
started before Farhelm 0.36.0 still show that hint, and a Claude started that long ago is older than any supported
Claude version.

#### Possible follow-ups

The report's open questions and follow-ups stand: a future capture of a live background wait would show whether Claude
ever draws a notice below it, and the drift check for nested Claude sessions is still unverified live.

#### Checks

The round's two plans were checked together at `6bedea65`, the tip of the stack that holds both. That was before the fix
made at landing to the Claude background-wait plan, which changed only rule text and one code comment.

Run now on the maintainer's SSH test worker, an arm64 (aarch64) Ubuntu machine:

- the Rust workspace tests except the desktop app crate, through the recorder
  (`cargo nextest run --workspace --exclude farhelm-desktop`): run 76fa0343-c0b1-451d-b9fd-cc1fb9bda0e4, 9785 passed;
  nextest skipped 167 more without running them, the repository's ignored and opt-in tests. The one runtime skip is the
  login-zsh protocol test, since the worker has no zsh;
- `cargo clippy --all-targets` and `cargo clippy -p farhelm --bins`, with warnings not treated as errors: passed, with
  one warning, an unused notification settings method in the helm that main already has.

Run now, locally: `cargo fmt --all -- --check`, the test-sleep check (`python -B scripts/check-test-sleeps.py`),
`python3 releasing/check-changelog.py format`, the launch-program harness's self-test
(`python3 -B scripts/test-gui-agent.py`, since the OpenCode plan changes the arguments a launch gets) and the docs
website build (`bun run build`): passed. At the final tree, after that fix to the Claude plan:
`python3 -B scripts/spec-for check` (0 errors) and `dprint check` on every Markdown, MDX, JSON and TOML file the round
touches (changelog fragments are excluded from dprint): passed. `python3 scripts/check-agents-md.py` reports the same
eight errors and one warning main already has.

Reused: the OpenCode plan's live drift run against OpenCode 2.5.1
(`scripts/run-harness-drift.py --no-upgrade --category base --harness opencode`, run
2be74f55-e46a-4882-a25f-213a51bfcc42), at that plan's `7c2458ec`. The rebase changed nothing on the OpenCode launch path
or in the probe.

Skipped: the desktop app crate's tests, the GPUI screenshot goldens and the GUI smoke, since neither plan changes the
desktop app or anything it draws; and every other live agent run, including the Claude background-subagent drift case,
since live runs spend vendor turns and are opt-in.
