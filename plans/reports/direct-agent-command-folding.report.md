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

### Landing

#### What else landed

This was the only plan in its round. Since it branched, main had gained only planning text: the plan and design for
tables in direct agent replies (#5913, #5914). No code changed, the rebase applied without conflicts, and it left the
plan's changes as delivered. The tables plan runs after this one.

#### The landing's reviews

The spec review ran again on the rebased change and was clean. A separate review read the code against the plan and
against what main gained. It found no interaction and nothing that should hold the landing. It raised the two small
points under "Left for later".

#### Fixes the landing made

Nothing in the app changed. One code comment still said that only a finishing read folds by itself. It now also names a
finishing command and a late rejection. This was closed without another review.

#### Left for later

- **`exit unknown` can lose its first letters when a command printed nothing.** By arithmetic, which nobody has tried in
  the app, this happens in the narrowest pane with the text enlarged to size 16: the words need 108 pixels and get 107,
  so the row shows something like `…it unknown`. A row that also has a line count gets extra room for its status, but a
  row without one does not. This is a second cause of the enlarged-text cut that the executor's report mentions. The
  default text size, which is what the plan guarantees, is fine for any command shorter than about 100 hours. The
  reviewer suggested a fix of a few lines for this landing. The landing monitor left it out because it would also change
  how other folded rows, such as voice recordings, divide a line in the same narrow, enlarged case. Ask for a follow-up
  if you want it.
- **A command in a very old session can stay open for no visible reason.** This needs a transcript written by an early
  build that reused call IDs after a Restart, where you had rejected the earlier command with the same ID. Current
  builds never reuse IDs. The landing monitor left this because the mistake only leaves a command open, and forgetting
  rejections at a Restart would fold the command you did reject.

What the executor's report says under "Things you should know" and "Open questions and possible follow-ups" still
stands.

#### Checks

Checks run now, on Linux, on the plan's rebased code (commit 3e3edd32). What landed differs from that commit only in the
reworded comment. After the comment fix, `cargo fmt --all --check` and the spec check ran again. All passed.

- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`: 4790 passed and 4 were skipped
  (run c02e7194-b95f-4cd1-b5a5-981fcd47d098). The skipped tests are ignored by design.
- The full screenshot comparison, `python3 scripts/check-gui-goldens.py`, passed (run
  16d86add-63e4-45e1-8aa9-97f9a7af2278). The landing monitor looked at three of the changed pictures: the new command
  scene in both sizes and the reply scene. They show what the plan asked for.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter (319 delays, none
  without a reason), `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py`, `python3 -B scripts/test-gui-agent.py` and
  `dprint check` on the changed Markdown files passed.

Reused: the executor's run of the desktop app with a simulated agent, described in the report. The report says which fix
came after it.

Skipped:

- The helm, supervisor and end-to-end tests. Only the desktop app's direct session pane changed.
- A real Antigravity session, because it spends vendor turns and needs you to ask for it.
- A macOS run. Nobody has looked at the folded rows on a Mac yet.
- On-demand CI. Landing does not require it.
