## What this was about

After a disconnect, Farhelm can put an unconfirmed prompt back in the editor. If the agent then exited, the desktop app
showed the ended status and still said the prompt was back in the editor. There was no editor left on screen. After
reviewing prompt history, you chose to remove that message and keep the draft.

## Things you should know

The message now goes away when the agent exits, you stop it, setup fails or the agent loses its session. A connection
drop or a temporarily disabled pane alone leaves it in place. The draft survives and you can still remove attached
files. Nothing is resent.

If other prompts came back at the same time, you still see how many went into history, why when known, and how many
files need attaching again. That count stops suggesting Up until the editor returns. A new warning naming a dropped
prompt takes priority. The other prompts stay in history.

The editor can disappear before Farhelm has heard which prompts reached the agent. The message disappears immediately,
but Farhelm waits for that answer before calling a prompt dropped.

## Open questions and possible follow-ups

I’d stop here on sharing draft handling. All the ways an agent closes now use the same check. I found no remaining path
where one of those callers could forget to save a draft or remove this notice. Moving more into a shared operation would
obscure the timing difference between closing the editor and deciding what got through.

Replacing all the text in one edit can still leave the notice until the box empties, a prompt or command clears it, or
the agent closes. That’s the accepted limitation. Separately, a warning that names a rejected prompt or one taken back
from the queue can still suggest Up after closure. This change leaves those warnings alone.

## PRs

- [#5751](https://github.com/scode/farhelm/pull/5751/changes) removes the stale editor notice.

## Checks run, reused and skipped

Linux, pinned nextest through the recorder, four slots, no retries. All runs used
`cargo nextest run -p farhelm-gui --lib -E '<selection>'`.

- The existing `test(the_note_over_a_put_back_prompt_goes_with_its_last_chip)` passed on the original code
  (958e4e1f-c399-497d-a59e-5d87ece33c1a).
- Before the fix, `test(an_exit_retires_the_put_back_note_and_keeps_the_draft)` failed because the notice remained after
  the ended status replaced the editor (0539e893-fe0e-45d0-98a3-2a33d8ee67d3).
- All 476 tests matching `test(/^direct_agent::/)` passed after the fix (5a1969d4-b1b2-406f-802c-1326a6eec135). After
  review I strengthened the checks for a temporarily disabled pane and for history when a new warning wins. All 476
  passed again (83ab3aab-a355-4248-80e8-c969137a6c19).

I ran `cargo fmt -p farhelm-gui -- --check`, `cargo clippy -p farhelm-gui --all-targets -- -D warnings` and
`python -B scripts/check-test-sleeps.py` for the Rust changes. For the spec and bookkeeping I ran `dprint check` on the
changed Markdown, `git diff --check HEAD^ HEAD`, `python3 -B scripts/todo-picker.py check`,
`python3 scripts/check-agents-md.py`, `python3 -B scripts/spec-for check` and
`python3 releasing/check-changelog.py format`. All passed with unrelated warnings from the instructions and spec checks.

I reused no earlier checks for the final revision. I skipped the workspace suite and screenshot comparisons because only
the desktop notice changed, the GUI tests check the drawn and accessible text, and no screenshot covers this case.

## Review gate

Opus 5.5 at high effort found no correctness issues. I strengthened the tests as described above, simplified the wording
helper’s input and clarified the comments and changelog context. The whole PR was reviewed clean against the specs at
4d5f1614. Gemini 4 Neon at high effort found no in-app wording issues.
