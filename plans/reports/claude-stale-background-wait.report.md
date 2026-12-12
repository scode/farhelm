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
