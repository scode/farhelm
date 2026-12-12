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
