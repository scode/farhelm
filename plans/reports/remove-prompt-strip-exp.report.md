### What this was about

The `· exp` at the end of the line above the prompt looked like another measurement beside Antigravity's context meter.
The maintainer chose to remove it in both Antigravity (Farhelm) and Codex (Farhelm) and keep the other experimental
warnings.

### Things you should know

The marker is gone from the screen and from what a screen reader hears. Only queued prompts reserve space on the right.
When there's room, the context reading sits at the edge or one character before the count. In a narrow pane, the count
shrinks before a selected command gets cut, even if the agent hasn't reported any settings yet. Some compact views can
now show more of the key hint or give the settings more space.

Both integrations remain experimental. The launcher warning, Agent tab chip, first transcript notice and Settings
marking remain. Terminal sessions and shell tabs are unchanged.

### Open questions and possible follow-ups

No decision needed. For the direct agent experience effort, this finishes the shared layout change. I recommend
proceeding with just the already queued Codex model and startup notice plan. A model selection can still leave the
previous name or Unknown above the prompt. Confirming the selection for Restart and distinguishing routine startup
messages from failures require Codex-specific work outside this change.

The two-launch test supplies the same example context data to isolate layout. Codex doesn't currently supply that
reading. Steering has separate tests. A combined Codex steering and layout case would be useful if the next plan changes
how they interact.

### The PRs

- [#7052](https://github.com/scode/farhelm/pull/7052/changes) removes the trailing experimental mark above the prompt.

### Checks run, reused and skipped

- On Linux,
  `python3 scripts/record-test-run.py … -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/direct_agent::|terminal::set::/)'`
  passed 1,413 tests on `3b68df6a` (`60ece34f-434f-40e2-b2d1-a254f4b53e3a`). These include both launch rows, empty and
  full queues, 320 px at maximum text size, open forms, ended sessions, the transcript notice and the Agent tab.
- The recorded full `scripts/check-gui-goldens.py --update` run (`eb26fd36-7bad-4f68-b48a-57f3e2f08630`) changed 94
  scenes in both themes. I inspected all 188 changed regions, grouping identical before-and-after pairs. Only the
  intended prompt area changed. I published the references and verified `--scene 'direct-agent-*'` on `396a3cff`
  (`111eb395-aea4-4b68-9058-be76bd36af39`).
- Reused those runs because only the screenshot manifest and Markdown changed after the tests, and only Markdown after
  the comparison. Rust and Markdown formatting, spec, instruction, changelog, TODO and test-delay checks passed. The
  spec checker reported 371 warnings and no errors. Skipped unrelated runtime suites and live agent launches because
  this change only affects drawing in the desktop app.

### Review gate

Opus high found two text issues. The contracts were reformatted and the changelog no longer implies that Codex provides
a context reading. Whole-plan spec review and Gemini 4 Neon high wording review were clean at `457f5e8d`.

### Landing

The line above the prompt in Antigravity (Farhelm) and Codex (Farhelm) sessions no longer ends in `· exp`. The Agent
tab, the first line of the conversation, the launcher and Settings still mark both as experimental.

This was the only plan in the round. Since the work was based, main had gained only new TODO entries and planning files,
so nothing there interacted with it. The rebase had no conflicts, and the landing changed nothing in the pull request.

I skipped the spec review at landing because the executor's review of the whole change was clean and the same patch went
onto a main with no new code or rules. A separate review of the change itself, and of how it meets main, found no bugs.
It checked sessions with and without settings, picked commands and queued prompts, as well as narrow panes, large text,
open forms and ended sessions.

That review left three small notes, and I left all three as they are:

- An idea in the user experience collection is now partly out of date ("The strip above the prompt has no hover help for
  anything on it"). It proposes hover help for the settings on this line and for `· exp`, which is now gone. The part
  about settings still applies: hovering a cut-off model name shows nothing. A picked command and the context reading
  already have hover help. I left the idea's text alone because it belongs to separate work this plan didn't cover.
  Whoever picks it up should drop the part about the mark.
- The test that keeps the mark away looks for text ending in `exp` or a stray `·`. It wouldn't recognize a differently
  worded mark, though the checks on where the line ends would still notice the space it took. I left it because it
  covers what was removed.
- When the line stands alone, under an open form or in an ended session, its test checks for the mark but not that the
  line reaches the right edge. The same drawing code is checked for that above the prompt, so I saw no need for another
  test.

I ran no new runtime tests. Main had gained no code, so I reused the executor's three runs described above: 1,413
passing chat and terminal tab tests, the full screenshot comparison with its 188 inspected images, and the final check
of the chat screens against the published references. Their run ids are in the report. The code and references haven't
changed since.

On the test worker (arm64 Linux), the Rust linter passed for the whole desktop interface crate. I allowed one lint,
because a chat test from #6960 already failed it on main before this plan. That line still needs a fix, and I left it
because it is unrelated to this work.

The spec check reported no errors and the same 371 warnings the executor saw. The formatting, whitespace, changelog,
instruction, TODO and test delay checks passed. Main now matches the tree I checked, apart from status lines in the plan
queue's index. I skipped the other test suites because nothing outside the desktop interface changed.

```sh
cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check --warnings
python3 scripts/check-agents-md.py
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python -B scripts/check-test-sleeps.py
dprint check <changed-Markdown>
cargo fmt --all --check
git diff --check <base> <tip>
```
