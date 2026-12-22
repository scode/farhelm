### What this was about

In a direct Antigravity session, a short question could leave several screens of command output between the prompt and
the answer. Antigravity reports that a command completed but not how it exited, and Farhelm kept every such command
open. You decided that completion is enough to fold on, as long as the row says the exit status is unknown.

A command now stays open while it runs and folds to one line when Antigravity reports that it completed, for example
`run cargo test --workspace` with `40 lines · exit unknown` and `0:06` on the right. The words are quiet secondary text
with no success mark. Commands that failed, were cancelled, never reported a finish or were rejected by you still start
open. A row you opened or closed stays that way.

### Things you should know

- A folded command may have exited with an error. `exit unknown` is the only hint until you open it, and Farhelm doesn't
  look in the output for more.
- A command you rejected stays open even if the agent then reports it as completed, because the protocol doesn't say
  what a rejected call ends with. That holds even if the agent asks again about the same call and you allow it. If it
  runs the command again as a new call, that one folds as usual. There is one exception. If you reconnect to a session
  so long that the request has been dropped from the transcript, a rejected command that the agent reported as completed
  folds like any other.
- Existing sessions change too. Reopening one folds its completed commands.
- In a narrow pane the line count is cut before the status. That is guaranteed at the default text size, which is what
  the plan covered. With enlarged text in a very narrow pane, `exit unknown` itself can be cut, because the command
  keeps at least part of the row. At the smallest pane width, opening a folded command can wrap `exit unknown` onto two
  lines. Nothing is lost, and the width of open rows was outside this plan, so I left it.
- Screen readers now get the status of every tool row, open or folded. Before, `running` and `failed` weren't exposed to
  them either. I checked the labels the app exposes, not a screen reader itself.

Compared with the Command stage of the [animated example](https://snippets.scode.org/s/turn-spinners/), with compact
output on and off, three things differ on purpose. The line count comes before `exit unknown`, so that a narrow row
keeps the status. The rows are slightly further apart, which is the pane's existing spacing. The spinner above the
editor belongs to the separate plan for it.

To see it, look at these pictures in the golden storage (`refs/gui-goldens/keep`, indexed by
`crates/gui/farhelm-gui/tests/goldens.txt`), each in light and dark and with a `-compact` version for the 720×560
window. `python3 scripts/gui-goldens.py fetch` downloads them:

- `direct-agent-commands` is new. It has a prompt, four completed commands, one failure and the reply. Only the failure
  is open.
- `direct-agent-reply`, `direct-agent-reconnected` and `direct-agent-aged` changed. The previous version of the manifest
  names the pictures from before. Only the finished commands differ.

The new scene drawn with the old folding isn't published, because that code never had the scene. There, the commands'
output pushed the prompt out of the window.

### Open questions and possible follow-ups

I recommend looking at the combined pane before anything more is planned on direct Codex, as the brief asks. Nothing
here is a reason to change direction. Folding was a small change on top of the shared transcript. I expect it to matter
most in a real session with many commands, which I didn't run, so include a failed and a rejected command in that look.
The pinned spinner and the reply tables were still in the queue when I finished, so the best moment is once those have
landed. I wouldn't plan another step for the pane until then.

Farhelm can't show a real exit status yet, not even for a command that exited with 0. I left that out because no agent
it supports reports one. I checked the vendor pages again on 2026-12-22. The agent protocol that Antigravity uses still
has only completed and failed, and now describes completed as having finished successfully. That is about the tool call,
and it still gives no exit code. Codex app-server's page has moved but still documents a status, an exit code and a
duration for a command, and now lists declined as a status of its own. The Claude Agent SDK still reports only whether a
tool result was an error. Direct Codex can therefore show a real exit status, and its declined status would make the
rejection rule simpler there.

The user docs still say that only commands with confirmed success fold. Code plans don't edit those pages, so I left a
note for the next docs refresh.

### PRs

- [Fold completed commands in direct agent sessions](https://github.com/scode/farhelm/pull/5915/changes)

### Checks run, reused and skipped

- All 575 tests of the direct agent pane pass on the delivered code (247406a1). They cover folding on completion, live
  and on replay. They also cover rejections before, after and across a repeated start, commands that stay open, manual
  choices, a reader who scrolled up, the smallest pane width with durations up to ten hours, and the spoken status.
- All 298 session pane and golden harness tests passed (b24e72cd). I reused that run, made before the code review's
  fixes. Those were the narrow-row fix and a shorter sample failure in the new scene. These tests check neither, and the
  scene was rendered again afterwards.
- I rendered every golden scene twice (c6a48901, 223b9d00) and looked at what changed. Only the scenes listed above
  differ from main.
- In the desktop app with a simulated agent, I watched a long command run, finish and fold while following the newest
  rows, and others finish while scrolled up. The rows on screen stayed put and the count of new lines didn't grow. That
  was before the narrow-row fix, which makes no difference at that window's width. It ran from a local script around
  `scripts/gui-agent.py`, not through the test recorder.
- An earlier test run (7e5a593d) stopped at a compile error before any test ran. I fixed it.
- Lint, formatting, changelog, test-delay, TODO and spec checks pass. The Markdown formatter still reports the triage
  archive, which was that way before and is frozen.
- Skipped: a real Antigravity session, because it spends vendor turns and needs an opt-in; macOS, because nothing here
  is specific to it; and the supervisor, helm and installer suites, because only the pane changed.

```text
247406a1  cargo nextest run -p farhelm-gui --lib -E 'test(direct_agent::)'
b24e72cd  cargo nextest run -p farhelm-gui --lib -E 'test(session_pane::) or test(/^goldens::/)'
c6a48901  python3 scripts/check-gui-goldens.py --update
223b9d00  python3 scripts/check-gui-goldens.py --update
cargo clippy -p farhelm-gui --all-targets -- -D warnings
cargo fmt --all -- --check
python3 -B scripts/spec-for check
python3 releasing/check-changelog.py format
python -B scripts/check-test-sleeps.py
python3 -B scripts/todo-picker.py check
dprint check
```

### Review outcome

The code review (Opus, high effort) found one problem that had to be fixed. In the narrowest pane, a command that ran
for over an hour lost the first letters of `exit unknown`. At the default text size the status now gets the room it
needs, and the test covers it for durations up to ten hours. Of its three optional points, I shortened the sample
failure so that the small picture shows the whole turn. I left the two-line status described above, and kept a helper's
shape because the suggested one was no simpler.

The spec-compliance review, covering the pull request and the whole plan together, was reviewed clean. Afterwards only
the hashes of four republished pictures changed, which I checked locally. The user-facing text review was clean.
