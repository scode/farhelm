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
