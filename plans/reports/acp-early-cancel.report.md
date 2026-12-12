# Interrupt an ACP turn right after sending a prompt

## What this was about

If you pressed Escape or Ctrl+C just after sending a prompt in Antigravity (ACP), you could have to press it again. The
agent could already be working while the desktop was still waiting to hear that the turn had started. The same gap
opened when a prompt replaced a running turn.

Both keys now work in that gap. In an empty editor Escape still takes back the newest prompt queued locally first.
Ctrl+C leaves that queue alone. With text selected in the editor it leaves the selection and the running turn alone.
With a draft and no selection it clears the draft first. Neither key takes a prompt back from the supervisor.

## Things you should know

The interrupt goes to the turn running when the supervisor handles it. If another turn has taken over, that one gets
interrupted. If the turn has already ended, nothing stops. A forwarded interrupt still counts as attention and can clear
a blocked mark or withdraw an alert, even if the prompt was refused and still shows as sending.

When a session starts, an initial prompt or one released from the supervisor's queue can look exactly like a prompt from
the conversation being loaded. A press in that gap waits for just the next event. If it confirms a turn, the interrupt
goes first, ahead of the next local prompt. Otherwise the press expires. A new submission or losing the connection also
discards it. There is no retry when the session reconnects.

## Open questions and possible follow-ups

A refusal warning can slip between a startup prompt and its turn, even though the stream rules say the two arrive
together. As planned, that warning discards the press and you may have to press again. The fix leaves delivery alone.

An agent that repeats a user message while ready but idle could make the app think a turn is about to start. An
interrupt could then count as attention with no turn to stop. I have no evidence of Antigravity doing this in practice.

## PRs

- [#5299](https://github.com/scode/farhelm/pull/5299/changes) lets you interrupt before the turn appears.

## Checks run, reused and skipped

- `cargo nextest run -p farhelm-gui --lib -E 'test(/^direct_agent::tests::/)'` exercised both keys through the desktop
  editor. All 128 passed in `cd620ed3-cb7c-4532-8be9-97e463d6ada8`. I extended the same test to cover agents that only
  take prompts between turns and ran the module again. All 128 passed at `ef355181` in
  `8941ae12-59e3-4468-9edd-25ec43c8e211`.
- Reused `cargo nextest run -p farhelm-supervisor --lib -E 'test(/^direct_agent::acp::tests::/)'` from `a0532485`, run
  `5d73fd2f-a304-4ec7-9274-157376e920d8`. All 47 passed, including cancelling the newest turn after a replacement and
  ending commands carried into it. The supervisor code and its tests are unchanged since that run.
- `cargo clippy -p farhelm-gui -p farhelm-supervisor --lib --tests -- -D warnings` and `cargo fmt --all -- --check`
  passed. The isolated `python -B scripts/check-test-sleeps.py` found no unexplained delays. The tests exercise the gaps
  by controlling which events reach the editor.
- `dprint check` on the changed Markdown and `python3 releasing/check-changelog.py format` passed. The spec check
  (`python3 -B scripts/spec-for check`) reported 0 errors and 371 warnings. I checked that the desktop editor now routes
  reviewers to the rules for clearing a blocked mark.
- I skipped real agents as the plan requires. The desktop smoke test drives a terminal and doesn't cover this editor.
  There are no drawing, transport or installation changes to justify screenshot or broader system tests.

## Review gate

Opus 5.5 at high effort found no blocking issue. I clarified the interrupt and test descriptions, corrected the
changelog wording about Ctrl+C and added cases for agents that accept prompts only between turns. The reviewer rechecked
the changes. It also fetched main despite the read-only instruction. I verified that the reviewed files were unchanged.

The pre-push review caught three supervisor rule summaries that left out requirements for attachment ownership, warnings
about lost input and cancellation after a gap in output. I brought the summaries in line with the existing rules and
added the missing reference to the launch rules for initial prompts. The supervisor's behavior stays the same. The three
reviewers passed the revised change.

All three reviewers of the full change found it consistent with the plan. They confirmed the startup warning case above.
Separately, the review turned up three older omissions in rule summaries. The details already cover checking which
session owns an agent, recovering a single unreadable event and keeping the newest transcript item even if it exceeds
the size limit. This change leaves those behaviors alone.

### Landing

#### What landed with it

This plan landed last in a round of three, stacked on the plan that makes `/clear` discard prompts still waiting to be
sent to an Antigravity (ACP) agent (`acp-clear-queue`, #5298), after the plan retiring Cursor for new sessions
(`remove-cursor`, #5297). Since this plan's stack was based, main also gained the previous round's two plans: a fix to
the arguments an OpenCode launch gets (`opencode-session-commands`), and a fix to how Claude's screen is read while its
background agents run (`claude-stale-background-wait`). Neither touches the direct-agent code or rules this plan
changes, and the Cursor plan does not either.

The `/clear` plan meets this one in the desktop's send and interrupt handling, in the supervisor's Antigravity driver
and in the rules of both. The rebase merged them by hand: the supervisor's rule summaries keep both plans' sentences,
the desktop's send path resets both plans' state before a prompt goes out, and the size allowances of the two rule files
were updated to match. An independent cross-plan review found no combination that breaks either plan's rules:

- An Escape or Ctrl+C this plan holds back while the agent is still starting cannot meet a `/clear` from the same
  window, because `/clear` needs a ready agent.
- If a `/clear` discards the prompt an early Escape or Ctrl+C was aimed at, the key finds no turn and does nothing.
- A `/clear` from another window that discards prompts makes every window reload the session. An Escape pressed just
  then can be dropped, which the interrupt rules accept: you may have to press again.

#### Fixes made at landing

From the spec-compliance review. Farhelm's behavior is unchanged; one test was added:

- The desktop now sends an interrupt before it knows whether a turn has started, so it relies on how the supervisor
  handles one. No supervisor rule said, and a later supervisor change could have started refusing such an interrupt with
  a warning. The supervisor rule for a viewer's input (R-HCKBW) now says it. An interrupt acts on whatever turn is open
  when the supervisor handles it, and goes to the agent as the protocol's cancel at most once per turn; a repeat still
  answers any pending permission request as cancelled. With no turn open, it does nothing and raises no warning. A
  cancel to an agent that has ended or stopped reading its input is refused like any other input. A new supervisor test
  pins the no-turn and once-per-turn cases, so the report's statement that the supervisor's tests are unchanged no
  longer holds.
- The desktop's interrupt rule (R-DBDAA) and the code comment on its interrupt handling now cite that supervisor rule
  instead of describing the supervisor's behavior themselves.

#### Review

Two spec-compliance reviewers each checked the change against half of the rules it touches. One of them re-checked the
fixes after they were made, and asked for one more correction, about repeated interrupts, before finding them clean. The
desktop interrupt rule landed as the plan worded it, except its last paragraph, which the landing fix above reworded to
point at the supervisor rule instead of restating it. Edits the plan did not list bring rules and the spec manifest in
line with text or code that already existed: the summaries of three supervisor rules (R-650Q4 on input a runtime loses,
R-2G0T3 on pending permission requests, and R-HCKBW on a viewer's input), and the desktop direct-agent module's spec
manifest (the list of modules it depends on, which decides which rules its reviewers see), which now lists the launcher
and session-list modules whose test helpers its tests borrow. For the record:

- The report's first open question has a rule behind it: the stream rules say nothing comes between a prompt's echo and
  its turn start, but the supervisor can put a refusal warning there. That costs you a second press, never an interrupt
  sent to the wrong turn. Settling it means either narrowing that rule or keeping the pair together in the supervisor.
  No TODO was filed for it; it is yours to decide on review.
- The docs could mention that Escape and Ctrl+C now work right after sending; nothing they say is now untrue.
- Three of the helm's attention rules (R-X79PX, R-QFDQ8, R-1CJ8X, on when a session's alert or blocked mark clears)
  apply to this change, but `scripts/spec-for`, which picks the rules each reviewer reads, did not hand them out. The
  product rules that carry the same promise were, and the change complies with them.

#### Possible follow-ups

The report's open questions stand, the first now tied to the stream rule above.

#### Checks

The round's three plans were checked together at `7dd82ff8`, the tip of the stack that holds all three, before the fixes
made at landing. Those fixes differ by plan. The Cursor plan's fixes change only rule text, a code comment and spec
history. The `/clear` plan's fixes change only rule text and spec history. The early-interrupt plan's fixes change rule
text and a doc comment, and add one supervisor test. The checks listed below as run at the final tip (`6a53e9fd`, the
stack with every landing fix) cover them; no other check needed repeating.

Run on the maintainer's SSH test worker, an arm64 (aarch64) Ubuntu machine, at the stack's tip before the landing fixes:

- the Rust workspace tests except the desktop app crate, through the recorder
  (`cargo nextest run --workspace --exclude farhelm-desktop`): run 66e94a39-2587-4bcb-8a59-e153e9d183b9, 9849 passed;
  nextest skipped 162 more without running them, the repository's ignored and opt-in tests. The one runtime skip is the
  login-zsh protocol test, since the worker has no zsh. A first attempt (run 3de08a61-af44-459f-9271-6cfc3418e44e) never
  reached a test: the worker's compiler was killed while building the desktop GUI crate's tests, most likely for lack of
  memory. The rerun built the test binaries first with two parallel jobs, then ran the same selection. This run includes
  the desktop editor tests the ACP plans added, which live in the GUI crate, not the desktop app crate;
- the desktop app's end-to-end smoke (`scripts/gui-e2e-smoke.py`, through the recorder): run
  56feba35-6049-402d-ae99-cbf9f8200114, 48 steps passed and the clipboard paste step skipped, as it always does on
  headless Linux;
- `cargo clippy --all-targets` and `cargo clippy -p farhelm --bins`, run with warnings not treated as errors because
  main already carries one warning, an unused notification settings method in the helm: passed, with that warning and no
  other.

Run on the worker at the final tip, for the early-interrupt plan's added test: the supervisor's direct-agent unit tests,
through the recorder (`cargo nextest run -p farhelm-supervisor --lib -E 'test(/^direct_agent::/)'`): run
04cfd228-99a7-4dfc-a632-e36377387b4a, 110 passed, the new test among them; and
`cargo clippy -p farhelm-supervisor --all-targets -- -D warnings`: passed.

Run locally: the desktop app's screenshot goldens (`python3 scripts/check-gui-goldens.py`, through the recorder), at the
tip before the landing fixes, which change no drawing code: run cc52578d-708f-4fc4-bcb9-999986819f63, passed; and the
docs website build (`bun run build`), which the fixes do not touch: passed. At the final tip:
`python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all -- --check`, `dprint check` on every Markdown, MDX,
JSON and TOML file the round touches, `python3 releasing/check-changelog.py format`, the test-sleep check
(`python -B scripts/check-test-sleeps.py`), and the self-tests of the launch-program harness, the drift runner and the
screenshot batch (`scripts/test-gui-agent.py`, `scripts/test-run-harness-drift.py`,
`scripts/test-gui-screenshot-batch.py`), since Cursor's removal touches what they list: passed.
`python3 scripts/check-agents-md.py` reports 0 errors and one warning, a stale heading citation in the triage archive
that main already has; the errors main had before this round, stale citations, are fixed by the Cursor plan.

Reused for the final tip: the runs made before the landing fixes, listed above. The fixes change no code those runs
exercised, apart from the one supervisor test, which ran again at the final tip. The plans' own reports list their
earlier runs; the round's runs above repeat or supersede them, except the Cursor plan's Linux app lifecycle run, which
this round did not repeat.

Skipped: the desktop app crate's tests and lints, since no plan changes that crate; the Linux app lifecycle run, since
the Cursor plan's report already covers its restart behavior there, the rebase changed nothing on that path, and neither
ACP plan touches the app's startup; and every live agent run, since live runs spend vendor turns and are opt-in.
