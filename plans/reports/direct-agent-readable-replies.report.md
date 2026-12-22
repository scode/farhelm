# Reading replies and following links in Antigravity (ACP)

## What this was about

Replies showed raw quote markers and link syntax. Long paths could push the file name out of a folded tool title.
Farhelm now draws a rule beside a quote, renders italics and shows a Markdown link by its label. Long paths in replies,
attachments and folded tool titles keep the beginning and the file name.

## Things you should know

As agreed, the first click on a shortened path or a label that differs from its destination reveals the full line (or
opens the tool row). Even a modified click opens nothing outside the conversation. Move the pointer before following a
link that appeared under it. This keeps a double-click from opening it accidentally. The usual address and file checks
apply once you can see the destination. A file URI stays inert. An attachment with spaces can't offer separate downloads
for parts of its name.

Click outside a live link to shorten the line again. Identical lines open together. A growing line takes the state of
its new text, normally closed. Unfinished inline links keep their spelling. Copy gives what you see, including the
middle ellipsis and omitting a hidden target. The existing exception for a row cut at the pane edge still copies the
whole summary with paths shortened. Assistive technology gets full paths and destinations either way. Approval details
and open tool output stay exact.

I chose 38 characters for wrapping lines and 17 for folded tool titles. At minimum width the read title needed room for
its verb, stat and time. Applying 17 everywhere also shortened ordinary repository paths unnecessarily. Resizing leaves
the text alone. A file name alone can exceed the budget and a wrapping line can break after a slash.

## Open questions and possible follow-ups

I recommend stopping after this phase for the combined Mac walkthrough of the layout, replies and voice prompts. The
narrow scenes showed why tool titles need a separate limit. They don't establish how well the three changes work
together during recording. Try a real recording there and check the opened prompt's exact path, wrapping and controls
before scheduling more work. The voice prompt work is a separate stack sharing these rows. Whichever lands second needs
to preserve the full opened path. This plan left the effort brief and microphone alone.

I see no need for a different renderer for Codex app-server or the Claude Agent SDK. Both would feed Markdown through
the same rows. Integrating either was outside this plan. At the next docs refresh, mention the reveal click in the
Antigravity and work-in-a-session guides. Regular code plans leave those pages to the docs flow.

## PRs

- [#5896](https://github.com/scode/farhelm/pull/5896/changes) renders quotes, emphasis and link labels in replies.
- [#5898](https://github.com/scode/farhelm/pull/5898/changes) shortens paths and preserves literal link text during
  streaming.

## Checks run, reused and skipped

I compared before and after each PR with the wide and narrow reply frames from
`docs/design/direct-agent-turn/capture.ts` in normal and 720×560 windows, light and dark. The reference shows spacing
and hierarchy but lacks the exact quote, italic and disclosure examples. The eight pictures are `direct-agent-voice` and
`direct-agent-voice-expanded`, each with a compact variant, in both appearances. The private GUI golden store holds the
PNGs keyed by `crates/gui/farhelm-gui/tests/goldens.txt` at each revision. The narrow read title kept its filename
beside the stat and time.

These differences from the mock are deliberate. The plan keeps them because this work covers reply formatting and paths.
Commands without confirmed status keep their preview open. There are no pinned children, generated summaries or
completion file count. Diffs show changed lines only. The header names the operation. Durations use minutes and seconds,
reply ages use relative time, and folded read/search groups have no timer. The existing status line and voice controls
remain, with the hold hint below the microphone and recording state above the composer instead of a colored frame.

- Linux `cargo nextest run -p farhelm-gui --lib -E 'test(direct_agent::) | test(host_text::)'` passed 563 tests on #5896
  (d6bde684-f870-4229-a530-79b35d2370ea) and 570 on the combined code (37f9c9f8-aa62-4311-ab93-630926d76025). These
  cover styling, disclosure, pointer movement, copying and replay.
- Full `scripts/check-gui-goldens.py --update` runs (1e41de42-d76c-4131-bef7-11fa50b20090 and
  85bcfefe-a1c8-428b-996b-bc578eec293f) rendered 668 pictures each to check shared rendering. Only those eight changed.
  Later parser and attachment fixes affect cases absent from the scenes. The final `--scene 'direct-agent-*'` comparison
  matched (33bec14b-7c97-4c33-beb9-c249926b687c).
- I drove the Linux app with `scripts/gui-agent.py` and wrapped `fake-acp` at 1220×800 light
  (04771843-25b9-4022-b1b7-89c8f42e1822) and 720×560 dark (39851f1b-901b-4e32-bab1-d04d06a405aa). No unexpected jumps,
  clipping or controls covering text through streaming, completion, opening, closing and switching sessions away and
  back. That exercises a fresh viewer attachment, not a network outage.
- GUI Clippy with all targets and warnings denied, Cargo formatting, spec, instruction, test-delay and changelog checks
  passed. The spec and instruction checks still report warnings. I reused the runtime and lint results from a57a9826
  because only two hover strings changed afterward. No scene or assertion uses them. I rechecked formatting and spec
  routing. No test Mac was available for CoreText. Broader backend tests would add little to this display-only change.
  The plan reserves real microphone use for the maintainer and requires the fake agent.

The recorder summaries in the plan record cover six local and 23 worker attempts. Worker discovery was incomplete
because the selected source copy lacked the flake ledger. I retained the failures separately. An interrupted baseline
(8a597f70) got no pass credit. I fetched its reference pictures by manifest. A long socket name (a09e553a) and an
omitted build input (4e3a6a33) prevented startup. Both setups were corrected. An assertion spanning direction isolates
(c3dd50e1) passed after checking the displayed path separately. One walkthrough timed out with the terminal still
selected (26cfcd74). The cause is uncertain. The isolated retry and final runs passed.

## Review gate

Opus 5.6 High reviewed each PR. I corrected parsing around emphasis and paths, label handling and attachment disclosure.
Both PRs and the combined stack were reviewed, then verified by independent delta reviews. The combined review caught
the unfinished-link case. Gemini 4 Neon High flagged two tooltips. I corrected both locally to explain the reveal and
return to short text. The shared Rust emphasis type changed from an enum to a struct. All workspace users were updated.
External code matching its old variants would need adapting.

### Landing

#### What else landed

This plan landed last in a round with two others. Sandbox creation (#5899) does not touch the conversation pane. Voice
prompts in direct Antigravity sessions (#5895, #5897) changes the same rows as this plan, and the two conflicted, so the
landing monitor combined them by hand. A folded recording's file name is not a link. An opened recording always shows
its whole path, which this plan's shortening leaves alone, as both plans asked. A new test covers that. Recordings and
shortened lines each remember separately whether you opened them.

#### The landing's reviews

The spec review ran again on the rebased stack, in two parts, because main had gained code and the conflict was resolved
by hand. A separate review read the code of all three plans against each other. They found one bug and some imprecise
wording. Fresh independent reviews of the fixes found a flaw in the first version of the bug fix, and a second bug in
the italics this plan added. Both bugs were fixed before landing and are described below. The last review raised one
more point: a deliberately crafted line could be slow to format. That was fixed the way the review proposed and checked
by the landing monitor, without another independent review.

#### Fixes the landing made

- As delivered, this plan stopped formatting bold and code inside square brackets unless the brackets were a link. An
  agent that wrote a severity as a bold word in brackets, or listed code names in brackets, would have shown bare
  asterisks and backticks. Main formatted these correctly before this plan, and the bug was fixed before landing. A
  single `*` or `_` inside such brackets stays plain text, so addresses and index expressions print exactly as written.
  New tests cover both, and the rule on reply formatting now says so (R-Z6HX9).
- A stray `*` or `_` could be taken as the start of italics that ended at a later word. For example,
  `see _build/out.txt and _then_ go` lost the underscore from the path, which would also have made the link point at a
  different file. A stray marker now stays as written and the later word is still italic. A new test covers this.
- The report says to move the pointer before following a link that appeared under it. That applies only after you open
  or close a line or a tool call. A link that new output or scrolling brings under the pointer responds as usual. The
  app already worked this way, and the rules now say so (R-NFHM0, R-Z6HX9).
- One code comment said that an opened or closed line announces its state to screen readers. Only recordings do, and the
  comment now says so. The report's statement that screen readers get full paths and destinations still holds.
- The pictures shared with the voice prompts plan were rendered again. Eight changed, all as expected.

#### Left for later

- Folded tool titles shorten any path longer than 17 characters, however wide the pane is. So `docs/architecture.md`
  shows as `d…/architecture.md`, which hides most of the directory name to save two characters. Opening the row shows
  the whole path. The executor chose 17 because the narrowest pane needs the room. The landing monitor left it because
  it is a design tradeoff, and recommends judging it in the Mac walkthrough of layout, replies and voice prompts that
  the report proposes. A small fix would be to shorten only when that saves eight characters or more.
- The docs guides do not mention that the first click on a shortened path only reveals it, so a reader may think the
  link did not work. The executor raised this in the report. The landing monitor also left it, because code plans do not
  edit docs pages. It belongs in the next docs refresh.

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
