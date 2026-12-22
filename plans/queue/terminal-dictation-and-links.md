# Leave Enter to the user when dictation meets composed text

You are the executing session. This file is the whole goal: you have none of the conversation that produced it. The work
runs unattended, inside a checkout of `scode/farhelm`.

## Goal

When the user sends a dictated prompt to an agent in a terminal, Farhelm presses Enter for them only if nothing has
happened in between. `terminal-voice-drain-guard` (#5948) made it start watching when the user presses Send. That left
one case wrong. The user presses Send and then starts composing text with an input method, before the microphone has
delivered its last audio. If they abandon it before the upload finishes, nothing is typed, so nothing tells Farhelm that
they were busy, and it presses Enter. Before #5948, Farhelm noticed.

Acceptance criteria:

- If the user is composing text when Farhelm takes over the recorded audio for upload, the prompt and file path are
  pasted without Enter, even if the composition is abandoned before the upload finishes.
- R-D30DP says so.
- The changelog fragment for dictation mentions composed text.
- Everything else about dictation stays as #5948 leaves it: typing, pasting or a dialog after Send still holds Enter
  back, a second Send doesn't replace the first, a failed microphone forgets the Send before it, and the ten-minute
  limit counts from the handover.

## Runs after

- `terminal-non-left-outside-press-cancel.md`, which itself runs after `terminal-tab-switch-link-press.md`. Those two
  build the held-link half of the TODO entry, which this plan removes. Nothing here uses their code.

`terminal-voice-drain-guard` (#5948), whose code and rule text this plan changes, is already on `main`. Before removing
the TODO entry, confirm that both link plans are there too: another press, another button's release and a tab switch
each cancel a held link press in a terminal. If one of them was abandoned instead, narrow the entry to what is still
missing, and say so in the report.

## Where the requirements come from

- **The maintainer's request**, verbatim TODO entry, reworded in the planning PR to what #5948 left:

  > **Fix where terminal dictation and held link presses land.** A dictated prompt leaves Enter to the user if they were
  > composing text when its audio was handed over for upload. Switching tabs, pressing elsewhere or using another button
  > cancels a held link press, as it does in a direct agent's transcript. Items 12 and 13.

- **The maintainer's decisions**, 2026-12-22, second planning page: this plan keeps only the dictation bugs, and the
  queued plans build the rest. Of the two dictation bugs, #5948 fixed the failed microphone, code and rule text both.
  The composed text is left.
- **Repository rules**: see `## Spec compliance`.
- **Planner's choice**, open to challenge: the handover repeats only the check for composed text. The comparison made at
  the end already catches typed input and dialogs since Send, because both leave a count or a newer layer behind.
  Abandoned composed text leaves nothing.

Background, evidence and rejected alternatives: `lore/2026-12-22-structural-improvement-assessment.md`, items 12 and 13.
That file is a dated record. Where it and this file differ, this file wins.

## Out of scope

- Held link presses. The two queued link plans own them.
- Any redesign of dictation, and direct agents, which check their draft when the upload finishes.
- `/clear` during a direct agent's dictation upload
  (`review_feedback_queue/trailing-direct-agent-clear-allows-voice-autosubmit.md`) and an agent that exits during a
  terminal upload (`review_feedback_queue/trailing-terminal-voice-fails-open-on-ended-status.md`).

## Implementation outline

Paths below are relative to `crates/gui/farhelm-gui/src/`. This describes `main` on 2026-12-22, with #5948 landed.

- **Composed text at the handover.** `AttachedTerminal::voice_attach` in `terminal/attached.rs` runs when the audio is
  handed over for upload. It takes the guard from Send, or makes one there if there is none:
  `guard.unwrap_or_else(|| self.voice_guard(window, cx))`. After that line, clear the guard's `can_submit` if
  `self.marked` is set. A guard made there has already checked it. Say in a comment why this one check is repeated:
  abandoned composed text sends no input, so the comparison at the end can't see it. Update the function's docs, and
  cite R-D30DP rather than restating it.

## Expected complexity

- **Extends:** the guard that #5948 stores, with one condition in `voice_attach`.
- **New types, state, messages or saved fields:** none.
- **Modules touched:** `terminal` in the GUI crate, and `session_pane` for one test. One rule text, one history entry
  and one existing changelog fragment. Nothing in the helm, the supervisor or the protocol.
- **Most likely to grow:** nothing. #5948's test helpers already hold the last buffer back and check what is pasted.

Signs that the work has outgrown this plan:

- the voice controller has to track input, composed text or dialogs itself;
- a second guard, a guard history or a new voice state is needed;
- the direct agent's delivery has to change.

## PRs

1. **`plan/terminal-dictation-and-links/01-composed-text`**,
   `fix: keep dictation from submitting while text is being composed`.
   - Contains: everything above.
   - Test in `session_pane/tests.rs`, beside `voice_composition_at_send_suppresses_enter` and with the same helpers:
     `voice_composition_at_the_handover_suppresses_enter`. Send, mark text while the last buffer is held back, deliver
     the buffer, clear the mark, then finish the upload. The prompt and path are pasted with no Enter.
   - Spec edits: R-D30DP, with a dated entry in `spec-lore/HISTORY.md`.
   - Changelog: dictation hasn't been released, so edit `releasing/changelog.d/voice-dictation.md`: say that Farhelm
     also leaves Enter to you if you were composing text with an input method. If a stable release has shipped dictation
     by then, add a `kind: fixed` fragment.
   - Removes the TODO entry quoted above, as "Runs after" describes. It removes nothing from `review_feedback_queue/`.

## Validation

- Run the new test and the voice tests in `session_pane` and `terminal` in `farhelm-gui` through
  `scripts/record-test-run.py`, as `.agents/narrow-tests.md` shows. They include the failed-microphone test.
- Confirm that the new test fails without the fix.
- `cargo clippy --all-targets -- -D warnings`, `cargo fmt` and `python3 -B scripts/check-gui-lints.py`.
- `python -B scripts/check-test-sleeps.py`, with the interpreter `docs/test-sleep-check.md` describes.
- `python3 -B scripts/spec-for check` and `python3 releasing/check-changelog.py format`.
- Don't run the goldens, since nothing is drawn differently, or the helm, supervisor, installer or provisioning suites.
- Real microphone capture on a Mac can't be checked here. Say so in the report.

## How to run this goal

- **Checkout.** Confirm that the nearest checkout is one of `scode/farhelm`. If not, stop and write nothing. Paths here
  are relative to its root.
- **Resuming.** Your working log is the record `plan/terminal-dictation-and-links`: find its `log.md` with
  `cargo xtask records path plan/terminal-dictation-and-links` once you hold the claim. If it exists, read it, check it
  against the open PRs and resume. Follow the `agent-resumeable` skill with that file.
- **Setup, blocking and closing** follow `plans/.agents/executing.md`, "Executing one plan". Never edit `plans/`.
- **Execution mode.** Do the work at your own model and effort. Don't send any of it to a weaker model or a lower
  effort, and don't load `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is active, stop it. Sub-agents
  at your own model and effort are fine where they save time. The sub-agents in `plans/AGENTS.md`, "Sub-agents this file
  requires" are exempt from this rule, the spec-compliance review among them.
- **PRs.** Use the `jjstack` skill for one linear stack on `main@origin`, or on this plan's own open PRs when resuming,
  never on another plan's. PRs stay drafts, and you never merge. Reshape a PR that needs correcting instead of adding a
  correction on top.
- **Review gate.** Before finishing a PR, have it reviewed by an Opus agent at high reasoning effort, in a fresh
  context, with this charter: review the PR's changes for correctness (bugs, unhandled cases, broken invariants, wrong
  behavior against this goal's acceptance criteria), design (whether the shape fits the codebase and the goal, and
  whether a simpler one would) and idiomatic code; report findings to a named file, most severe first, each with the
  file, the quoted code, what is wrong and the smallest fix; edit nothing and touch no version control. Give it the
  checkout root, the commit range, this file and the findings path. For test changes also give it
  `.agents/test-authoring.md` verbatim. Launch it natively or with the `scode-harness-shellout` skill. Address the
  findings before moving on.
- **Complexity gate.** `## Expected complexity` says what this work should take. When finishing it appears to need
  significant complexity beyond that, stop building that part and block for the maintainer's assessment. Judge by kind,
  never by line count: a new mechanism or persistent state, a new protocol or saved-format change, a compatibility
  layer, a second copy of something that exists, a rule that every caller now has to remember, a change spreading into
  modules the outline doesn't name, or repeated review findings on the same part. More code of the expected kind isn't a
  reason to block, and neither is a small helper. Before blocking, have a fresh-context sub-agent at your own model
  check that the need is real and that no existing facility or simpler design would do; if one would, use it and log a
  DECISION. The block says what the plan expected, what turned out to be needed and why, the simplest way to do it, what
  a smaller version would leave out, and your recommendation. Finish independent parts first. **This block needs the
  maintainer's own authorization** (`AGENTS.md`, "Unattended runs"). Say so in its first line. The landing monitor must
  leave it for the maintainer (`plans/.agents/landing.md`, "Answering blocks").
- **Resource watchdog.** Before the first delegation or build, start the `scode-build-goal` skill's `scripts/watchdog`
  as that skill's "Resource watchdog" section describes. Put its status file at
  `farhelm-plan-terminal-dictation-and-links-watchdog.json` in the parent directory of the checkout. Run its `check`
  before each heavy launch, act on shortages, and stop it at the end.
- **Decisions.** Log each consequential choice in the working log as DECISION, with the alternatives.
- **No questions.** Never ask the maintainer anything in conversation, not even an optional question or an offer. Decide
  and log a fork that stays within this goal. When something needs a decision only the maintainer can make (a wider
  scope, a weaker guarantee, a rule change not listed below), block as `plans/.agents/executing.md` describes. Things
  worth knowing and possible follow-ups go in the report.
- **Conventions.** Commit messages, changelog fragments, code rules and documentation follow `AGENTS.md`. Don't edit
  user docs pages. Leave a pointer in `website/docs-notes.d/` only for something a docs writer could miss.

## Done

Every PR above exists as a draft, has passed its review gate, and together they meet the acceptance criteria. The latest
`## Decisions` entry, if any, is satisfied. Delivering the report is your closing step, not part of the goal.

## Spec compliance

Checked again during execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11). Follow-ups to a
review go by `.agents/spec-compliance-review.md`, "Repeating a review". A rule change that isn't listed here and needs
the maintainer is a block.

### Must honor

- R-6VHWT: how a recording starts and stops, and that a prompt already being sent is left alone.
- R-MC1DX: Send removes the indicator at once and uploads one file, and ten minutes sends by itself.
- R-2P4J5: what discards a recording.
- R-22S1P: how the audio is buffered and how long an opening may take.
- R-27FD6: a direct agent's own delivery checks, which don't change.
- R-3N5WK, R-4MQ7F: which status delivery uses, and that status never delays the user's own typing.
- R-PPJJJ: a failed microphone keeps earlier audio for a retry the user starts.
- R-FSQB0: an upload never blocks typing.
- R-4K6V3, R-8MRC4, R-G645K, R-RQX27: GUI code has no detached task, clock read, unwrap or test-only branch.
- R-SMCM7: maintainer decisions are recorded and dated.
- R-T2TN6, R-6A4K7, R-T7BJX: deterministic GUI tests and redraw rules.

### Must change

- **R-D30DP**, `CONTRACT/voice-dictation.md`, PR 1. Follows from the settled behavior. It holds Enter back in one more
  case. The status check at delivery and the sentence on a failed microphone are unchanged. The maintainer kept this fix
  but hasn't seen the wording. It needs no separate approval, because it only withholds Enter more often and leaves no
  choice open.
  - Current summary text: "Skip Enter for unknown status, or if from when Send stops capture (or automatic send hands
    off) through upload any terminal input arrives, a focus-taking layer is open at any point, or marked text is present
    at either end."
  - New summary text: "Skip Enter for unknown status, or if from when Send stops capture (or automatic send hands off)
    through upload any terminal input arrives, a focus-taking layer is open at any point, or marked text is present at
    either end or when the audio is handed over for upload."
  - Current detail text: "no terminal input arrived, no focus-taking layer was open or opened and no marked text was
    present at either end."
  - New detail text: "no terminal input arrived, no focus-taking layer was open or opened and no marked text was present
    at either end or when the audio was handed over for upload."
  - Add each new test to `enforced_by`.
  - In `spec-lore/HISTORY.md`, beside the entry that `terminal-voice-drain-guard` added: "2026-12-22 (R-D30DP): on the
    second planning page of the `terminal-dictation-and-links` plan the maintainer chose that composed text at the
    handover also leaves Enter to the user, since abandoning it sends no input that a later check could see."

### Concern checklist

- Does it change what a helm or supervisor sends or accepts (R-3BX7G)? No.
- Running terminal or agent hosts, adoption, replay (R-6D400)? No. The input sent to a terminal has the same form.
- What the app fetches from Farhelm's sites (R-RDJKN)? No.
- What survives a restart or an older build reads (R-ZM4W8)? No. The guard lives in memory.
- Sessions started by an older build (R-QMPWJ)? No.
- Installer, updater, uninstall or release output (R-C5698)? No.
- Automatic Enter reaching an agent? Yes. Opened `CONTRACT/voice-dictation.md`. Composed text now holds Enter back in
  one more case.
- Keyboard, focus and accessibility? No focus, name or role changes.
- Per-agent or per-provider behavior? No.
- User-visible wording? None in the app.

## Release note

No release note needed.
