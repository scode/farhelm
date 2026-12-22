### What this was about

In a direct Antigravity session, turn numbers and routine protocol notices competed with the answer. A returning reader
can now find the current action, plan progress and elapsed time in a single header. Prompts have a tinted band, replies
stand out, and tool details sit under their action. When the agent finishes, the time stays with the exchange and the
header returns to Ready.

### Things you should know

- A folded title stays on one line. As agreed, copying keeps the complete line and a cut title's links work after
  expansion. Failed and unconfirmed commands stay open. New routine session information is quiet. Old notices, unknown
  updates and lost-output warnings remain.
- An approval keeps the action and answers above the draft. A tall pane keeps the editor in place. A short one gives up
  padding first. The recording bar stays above the request so the answers remain next to the editor. Its controls and
  errors follow the dark pane even in light mode.
- I compared both appearances at normal and minimum window sizes against the frozen proposal in
  `docs/design/direct-agent-turn/`. The Linux pictures are in `refs/gui-goldens/keep`, indexed by
  `crates/gui/farhelm-gui/tests/goldens.txt`. Compare the first and last PRs using the `direct-agent-` scenes idle,
  listening, upload, typed, voice, voice-expanded, prompt, thinking, parallel, reads, approval, voice-approval, failure,
  edit, reply, reconnected, aged and their compact versions. The voice-input scene includes disconnection.
- The pane uses the reported operation once, leaves unconfirmed commands open, omits pinned children and shows only
  changed lines without line numbers. Read/search groups have no combined timer. Durations use minutes and seconds,
  replies use short ages. Completion has no invented file counts or summary. The experimental notice, status line and
  centered hold hint remain. Recording state is local to the bar without a pane-wide frame.

### Open questions and possible follow-ups

I recommend finishing the voice-prompt and readable-reply plans, then reviewing the three together before planning
direct Codex. The simulated turn showed that the shared layout works with sparse updates. With opt-in, check a real
parallel turn, failure, approval and reconnect because the fixture cannot model all those events. The plan reserves
physical microphone testing for the maintainer on macOS. I staged recording and upload without opening a device.

The existing limit of 64 distinct unknown update kinds still applies. A 65th distinct kind gets no notice. The plan
preserves that bound. The next docs refresh should mention opening a shortened title to follow its links and use the new
Ready capitalization. Regular code plans leave those pages to that refresh.

The same layout can serve Codex app-server and Claude Agent SDK. Each integration decides which routine updates to
consume before emitting shared events. Neither integration is part of this change.

### PRs

- [Capture reproducible before pictures](https://github.com/scode/farhelm/pull/5887/changes)
- [Keep routine session updates quiet](https://github.com/scode/farhelm/pull/5888/changes)
- [Separate prompts, replies and tool output](https://github.com/scode/farhelm/pull/5890/changes)
- [Show current work and keep the draft usable](https://github.com/scode/farhelm/pull/5893/changes)

### Checks run, reused and skipped

- All 1,060 selected GUI tests passed at 1f2ea765 for direct conversations, components, session panes, voice and
  attachments (9a2fc0a9). Two earlier short-window tests assumed fixed padding. Both passed after measuring the compact
  layout (7aa596f0). The final change only fixes the size of pinned clear warnings without an approval. All four
  affected checks passed at 8886c5ad (2fce2b6c), including the new maximum zoom height comparison. Earlier zoom and
  recording setup failures were corrected by clicking while visible and using the editor's driver ID.
- Reused the 1f2ea765 visual checks because no scene or walkthrough triggers a refused clear. Compared regenerated Linux
  screenshots (49a71e46, ccbfd547). Built the agent-enabled desktop and ran fake ACP at minimum dark and wide light
  sizes (c1b2fb9a, 567e1661). The draft survived approval. Relaunch replayed history and accepted a fresh prompt.
  Relaunch clears the draft and can reset appearance. The reconnect scene separately covers an unsent draft across link
  loss. An earlier smoke used the wrong approval selector.
- Reused 143 passing supervisor ACP tests (a1038a3b at 7f8ad195). Subsequent changes there only affect a comment.
  Formatting, changelog, instruction, test-delay and spec checks passed with existing reference warnings. Skipped
  unrelated suites and real vendor sessions because this uses a scripted agent and staged voice.

Redacted commands follow. Runtime commands ran through `python3 scripts/record-test-run.py`. The walkthrough used a
local driver around `scripts/gui-agent.py` with a fake ACP launch wrapper.

```text
9a2fc0a9  cargo nextest run -p farhelm-gui --lib -E "test(/direct_agent|voice::|components::|session_pane::|terminal::attachments/)"
7aa596f0  cargo nextest run -p farhelm-gui --lib -E "test(/a_hidden_agent_clear|a_short_window_shrinks/)"
2fce2b6c  cargo nextest run -p farhelm-gui --lib -E "test(/startup_ask|clear_keeps_the_attachment_limit_warning|uncertain_before_clear/)"
a1038a3b  cargo nextest run -p farhelm-supervisor --lib -E "test(/direct_agent::acp/)"
49a71e46  python3 scripts/check-gui-goldens.py --update
ccbfd547  python3 scripts/check-gui-goldens.py --scene 'direct-agent*' --scene 'voice-input'
cargo build --locked -p farhelm-desktop --features agent -p farhelm -p farhelm-fixtures
cargo build --locked --manifest-path vendor/gpui-agent/Cargo.toml -p gpui-agent-cli --target-dir <target>
c1b2fb9a  turn.ts 762x636 dark
567e1661  turn.ts 1322x876 light
cargo fmt --all -- --check
git diff --check <range>
dprint check <changed Markdown and JSON files>
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
python3 -B scripts/spec-for check --warnings --diff <range>
```

### Review outcome

Opus reviewed all four changes. Corrections included folded row sizing, stable approval spacing and consistent dark
controls. PR3 passed a spec delta review. PR4's local corrections clarified when the initial ready row clears and why
the host delays its ready event. The whole-stack spec review caught the pinned warning size. An independent review
verified the correction against the stack and the fourth PR. Gemini 4 Neon found no wording issues.

### Landing

#### What else landed

This plan was the only one in its round. Since it branched, main gained the current Claude models with launcher search
(#5886), the billed sandbox confirmation (#5892), design documents for direct Codex sessions and queue bookkeeping.
Those changes are in the launcher, host setup and sandbox code. None touches the direct conversation pane or the shared
controls this plan changed, and no interaction was found. The rebase applied without conflicts and left the plan's
changes as delivered.

#### The landing's reviews

The spec review ran again on the rebased stack, in two parts, because main had gained code. One part was clean. The
other found one missing entry, described below. A separate code review and the landing monitor's own reading found
nothing that should hold the landing. The monitor also looked at some of the new pictures. Ordinary terminal sessions
keep their recording pill and upload strip as they were.

#### Fixes the landing made

Nothing the user sees changed. The voice code's list of rules to check now includes the one about control sizes in a
direct session (R-Q52B9), so later voice changes are reviewed against it. A fresh independent review of just this fix
was clean.

#### Left for later

- When a tool's row is open, its title wraps at 60% of the width, even if the right side holds only `1 line` or
  `running`. A long command or path takes an extra line beside empty space. Commands stay open by default, so this will
  be common. The landing monitor left it because the simplest fix could slow long conversations down, which the project
  avoids, and a proper one needs a chosen width limit and new pictures. It recommends fixing this when the three direct
  session plans are reviewed together.
- In a very small pane with very large text, a recording, several attachments, a message that something was refused and
  a failed upload, all at once, could make the prompt area a few pixels too tall for its space, so its edge might be cut
  off. This is from arithmetic, not from a run. The new padding is given back only while an approval is waiting. The
  landing monitor left it because giving it back at other times would move the draft when a recording starts, which the
  plan avoids on purpose.
- Two cosmetic points, for the same combined look: the running and failed marks sit tight against the title, and the
  experimental notice nearly touches the rule under the header. The landing monitor left them because they are matters
  of taste.

#### Checks

Checks run now, on the plan rebased onto the latest main, at e6b6b43f. The code that landed, 84b8e491, differs from it
only in the one voice entry described above, which no build or test reads, so these results still apply.

- On x86-64 Linux cloud sandboxes:
  - `cargo clippy --locked --workspace --all-targets -- -D warnings` and
    `cargo clippy --locked -p farhelm --bins -- -D warnings` passed. The executor's report lists no clippy run.
  - The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`: 4718 passed and 4 were
    skipped (run eb7adc8b-24c0-4f59-bbe6-8063313b79e5). It was run whole because the plan changed shared buttons, scroll
    boxes and focus rings.
  - The whole supervisor library suite, `cargo nextest run --locked -p farhelm-supervisor --lib`: 2155 passed and 12
    were skipped (run 7b387106-e009-4932-bee3-597b8b673b51).
  - The end-to-end tests for direct sessions, their viewers and structured launches, after
    `cargo build --locked -p farhelm --bin farhelm`:
    `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^direct_agents::/) | test(/^direct_viewer::/) | test(/^structured_launches::/)'`,
    reported 55 passes, of which 54 tested something (run ceb20172-82b3-4dfd-9305-d5a149d15f7a). The other, the check
    that a direct session starts under a zsh login shell, did nothing because the sandbox has no zsh. This plan does not
    change how sessions start.

  The 16 tests skipped in the two library suites are ignored by design: screenshot comparison helpers, fixture and image
  writers, measurements run by hand, and helper processes that other tests start.
- On the landing machine:
  - The full screenshot comparison, `python3 scripts/check-gui-goldens.py`, passed (run
    1812c207-5c8e-4b76-bb0f-3e6bea2d8a73), so every new picture is published.
  - `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter (319 delays, none
    without a reason), `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
    `python3 scripts/check-agents-md.py` and `dprint check` on the changed Markdown files passed.
  - `python3 -B scripts/spec-for check` passed with no errors and passed again at 84b8e491.

Reused: the executor's walkthrough of the real app with a scripted agent (runs c1b2fb9a and 567e1661 in its report
above). Nothing in the rebase or the landing fix changes what it showed.

Skipped:

- The rest of the workspace and end-to-end battery. The clippy build compiles every target, and the suites above cover
  every module the plan changed.
- A real microphone and a real Antigravity turn. The plan keeps the first for the maintainer on macOS, and the second
  spends vendor turns.
- On-demand CI. Landing does not require it.
