### What this was about

Dictating to a direct agent filled the conversation with Farhelm's transcription request and the recording's path. A
sent recording now takes one line, such as `Voice prompt · voice-1.wav · 0:06`. Open it for the instruction and the
full, clickable path. The label itself can't open a different file in the session directory.

### Things you should know

- Your text stays above the recording. Edit the instruction and it stays visible too, even if you later undo the edit.
  Where an edit could have touched the instruction, Farhelm leaves the words visible. Removing the chip leaves the text.
  Copying uses the visible text. Pasting identical words may keep the fold. Two sends of the same host file share the
  fold.
- The agent still gets the original text and attachment. Only the recording app identifies an inserted instruction. Each
  recording keeps its own duration and attachment through queueing, taking back, refusal, reconnect and supervisor
  restart. Sending and queued rows prefer your own words. A lone recording gets one line with the status kept in view if
  the title has to be cut. Up brings back text alone as agreed. Down restores the draft with its recordings.
- Protocol 112 includes the list in the queue size limit. A nearly full queue can therefore leave a recording in the
  editor. Checkpoint format 6 still reads formats 1–5. Older and replayed prompts show in full. Invalid recording data
  on a saved transcript loses just that list. An invalid list of queued recordings or one present under an older format
  prevents the supervisor from resuming that session after restart. Invalid live messages are rejected.
- The compact mark shares the two-cell gutter with the disclosure to align the text. Compared with the mock, Farhelm
  keeps its duration and reply-age formats, the current operation in the header, the running preview when an exit is
  unconfirmed, and its own status and microphone controls. The hold hint stays below the microphone without a colored
  frame. Grouped reads have no timer. Diffs show changed lines only. No pinned children, change count or generated
  summary.

### Open questions and possible follow-ups

No decision is blocking delivery. Review the combined conversation once the readability work is in. Stop there before
planning more. A short prompt helps, but an agent can still repeat a long path in its own reply. The mock and scripted
agent can't tell us how often that matters in real use. The same recording information can stay entirely in Farhelm for
Codex app-server and the Claude Agent SDK. Neither needs to echo it. Those integrations are outside this plan.

The remaining physical check is to dictate on a Mac with a microphone. The plan reserves that for the maintainer. The
staged WAV exercises everything from the recorder handoff onward.

### PRs

- [#5895](https://github.com/scode/farhelm/pull/5895/changes) keeps recording details through queueing and restarts.
- [#5897](https://github.com/scode/farhelm/pull/5897/changes) tracks edits and folds recordings on the desktop.

### Checks run, reused and skipped

- On Linux, recorded `cargo nextest run --locked -p <package> --lib -E <selection>` checks passed for the direct
  protocol (38, `e0d1bdc2`), supervisor (392, `6cb2fe8c`) and GUI (1,075, `17f8db7e`). The end-to-end queued restart
  passed with
  `cargo nextest run -p farhelm --test e2e -E "test(queued_prompts_outlive_their_viewer_and_a_supervisor_restart)"`
  (`cd56c8d9`, first PR at `5ec98649`). Reused that restart because subsequent decoder work only changes unknown fields
  and this case sends known ones. Regenerated format 6 samples and checked adoption. Formatting, changelog, test delays,
  instruction and spec checks passed with existing warnings.
- Compared the design's prompt, upload and reply frames with before and after at normal width and 720×560, dark and
  light. The GUI golden store indexed by `crates/gui/farhelm-gui/tests/goldens.txt` holds `direct-agent-voice` and its
  approval, expanded, closed, open, mixed, edited, queued and reconnected variants, including compact sizes. Six
  pictures changed and 24 were added. Final `check-gui-goldens.py --scene 'direct-agent-voice*'` passed (`49d9f044`).
- A private Linux debug build staged six seconds of silence with `gui-agent.py` and the scripted ACP agent. Two early
  runs (`0a6609d5`, `6feca5ea`) stopped on test selectors for the chip and disclosure. Corrected both. Private
  `voice.ts 762x636 dark` and `voice.ts 1322x876 light` runs (`6e3ea5a9`, `2ae93e41`) covered upload, sending, queue,
  take back, resend, opening the sent row, reconnect, reopening and sending another prompt. Verified the agent received
  the original text and WAV without the folding data. Reused these runs from `559ff7b8` because the later escape fixes
  don't affect this input.
- On Apple Silicon macOS 26.6.2 the standard desktop built at `f387eab0`, with a debug linker warning about unwind table
  size. All 548 direct-agent tests passed with `cargo nextest run -p farhelm-gui --lib -E "test(/direct_agent::/)"`
  (`51ac4096`). The automation build at `f26b5b90` passed 48 app smoke checks with
  `python3 -B scripts/gui-e2e-smoke.py --no-build` (`43d0c971`). The suite skips one Mac-only focus case because
  clicking the actions button leaves it unfocused. Reused that run because only standalone carriage returns and waiting
  label identity changed afterward. The Linux GUI and screenshot runs at `4aaa201d` predate only that label identity
  fix, which changes no pixels. Remote tests used selected tracked files with local snapshot commits on the workers.
- No live vendor agent or microphone. No full suite or release build. The changes concern direct prompts and the
  affected desktop paths, and the plan calls for staged audio and a scripted agent.

### Review gate

Claude Opus 5.6 at high effort reviewed each PR. We corrected the saved queue example, missed edits during text
composition, blank rows and a wrapping queue label, and added a queue limit test. The full stack review and follow-up
reviews verified fixes for unexpected message fields, escaped controls and stable accessibility labels as the queue
advances. Both PRs and the full stack passed spec review after delta review of the fixes. Gemini 4 Neon at high effort
found no issues with the in-app wording.

### Landing

#### What else landed

This plan landed in a round with two others. The sandbox creation plan (#5899) landed just before it and does not touch
the conversation pane. Readable replies in direct Antigravity sessions (#5896, #5898) lands right after it and changes
the same rows. The two were combined by hand on the replies side, so this plan's own changes are as delivered. Together
they behave like this:

- A folded recording shows its file name, and that name is not a link.
- An opened recording always shows its whole path, never the shortened form that replies and attachments now use.
  Clicking it opens that file and nothing else. A path with a space in it is not clickable, so that part of it can't
  open another file.

A new test covers the second point. Main had not changed the client protocol or the saved session format since this plan
branched, so the numbers in the report (112 and 6) still hold.

#### The landing's reviews

The spec review ran again on the rebased stack, in three parts, because main had gained code. A separate review read the
code of all three plans against each other. Neither found anything that should hold the landing. A fresh independent
review of the one fix below was clean. The landing monitor also looked at new pictures of folded recordings beside the
new reply formatting, and they look right. Opened recordings are covered by the full picture comparison and the new
test.

#### Fixes the landing made

One code comment said the supervisor reads saved session formats 1 to 5. It now says 1 to 6. Nothing the user sees
changed.

#### Left for later

- Dictating with a real microphone on a Mac is still unchecked, so a problem in live recording itself could have been
  missed. Everything after the recorder hands over its file was tested with a staged recording. The executor left this
  because the plan reserves it for the maintainer.
- The docs guide on working in a session does not describe the folded recording row, so a reader is not told that
  opening it shows the instruction and the full path. The landing monitor left it because code plans do not edit docs
  pages. It belongs in the next docs refresh.

#### Checks

Checks run now, on Linux, with the round's three plans stacked on the latest main, so they cover the plans together. The
full suites ran at bc1fdf39. The code that landed, 8aec1090, differs from it only in one test, described below.

- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed. Clippy passed again on the desktop app at 8aec1090.
- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`: 4758 passed, 1 failed and 4
  were skipped (run 1a5813d5-61a6-4bf4-8ac9-319bcb41da93). The failure was in a test the landing had just written for
  opened recordings. It checked the recording's heading instead of the path below it. The app's behavior was right. With
  the test corrected, every conversation, host text and link test passed at 8aec1090, 587 tests in all (run
  2d72c484-7a5c-40ec-9176-7296ce3786bb).
- The whole protocol, helm client, helm and supervisor library suites,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-helm-client -p farhelm-helm -p farhelm-supervisor --lib`: 4975
  passed and 15 were skipped (run 96a699d2-b294-402e-8d03-a94c665c27c9).
- The end-to-end tests for direct sessions, their viewers and structured launches, after
  `cargo build --locked -p farhelm --bin farhelm`:
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^direct_agents::/) | test(/^direct_viewer::/) | test(/^structured_launches::/)'`,
  reported 55 passes, of which 54 tested something (run dcfdf7b1-e03c-4006-be1e-53a0bde18488). The other, the check that
  a direct session starts under a zsh login shell, did nothing because the machine has no zsh.
- The first readable replies PR lands on its own before the second, so its conversation, host text and link tests also
  ran at that commit: 579 passed (run 37edf227-830e-4316-bcfd-ee2b2bb9d6a8).
- The full screenshot comparison, `python3 scripts/check-gui-goldens.py`, passed (run
  0374c845-9cce-4644-8e76-e5927eccf434), so every new picture is published.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter (319 delays, none
  without a reason), `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py` and `dprint check` on the changed Markdown
  files passed.

The tests skipped in the library suites are ignored by design: screenshot helpers, fixture and image writers,
measurements run by hand, and helper processes that other tests start.

Reused: the executors' walkthroughs of the real app and their macOS runs, listed in the reports above. The landing
changed only how replies are formatted inside brackets and around stray markers, which those runs did not depend on.

Skipped:

- The rest of the workspace and end-to-end tests. The suites above cover every crate the plans changed.
- A real sandbox, a real microphone and real vendor agents. The plans leave the microphone to the maintainer, and the
  others cost money.
- On-demand CI. Landing does not require it.
