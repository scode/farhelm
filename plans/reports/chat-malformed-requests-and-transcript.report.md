# Chat permission choices, damaged messages and replies

## What this was about

Two choices on a permission request could send the same answer. Even Reject could send Allow. Farhelm now cancels the
request and explains why if a choice has no name or its answer is missing, empty or shared. This also applies to
requests saved before an update. The conversation stays open.

A damaged permission request or question could look like an ordinary update when its ID came after the damage. Farhelm
now recognizes those request types ahead of the body, always warns and lets one press of Interrupt end the affected turn
locally. Ordinary damaged updates still just warn.

Chat now renders and copies code between matching tilde fences like code between backtick fences. A one-line
`~~~cargo test~~~` stays visible. When a new prompt overtakes a turn, the earlier turn keeps its work counts without a
misleading “Worked for” time. Running tools stay active and their results update the same rows, even after a reconnect.

## Things you should know

- A bad saved request stays hidden while the supervisor catches up. It doesn't put the session in Waiting. If the agent
  isn't reading, new input can briefly be refused. Cancellation releases queued prompts in order once nothing else holds
  them back.
- As agreed, extra text after a complete update on the same line counts as lost output. That can fail a reload or
  Guarded clear. Past 4 MiB only the first 512 bytes survive, so Farhelm can miss trailing text.
- Older conversations recorded overtaken turns as finished and keep their times. An empty turn immediately followed by a
  prompt still shows no completion row. Overtaking alone doesn't cancel tools. The supervisor still cancels outstanding
  calls at the next normal end. A viewer receiving no such result keeps showing them as active.
- The wire protocol moves from 120 to 121 in this stack because older viewers cannot decode the new ending. No database
  or checkpoint format change.

## Open questions and possible follow-ups

The Antigravity guide still describes the earlier turn as finished. Update it at the next docs refresh. Regular code
plans leave the published guide alone.

## PRs

- [#6845](https://github.com/scode/farhelm/pull/6845/changes) cancels unusable permission requests.
- [#6848](https://github.com/scode/farhelm/pull/6848/changes) recognizes damaged requests regardless of ID order.
- [#6850](https://github.com/scode/farhelm/pull/6850/changes) recognizes tilde code fences.
- [#6857](https://github.com/scode/farhelm/pull/6857/changes) distinguishes overtaken turns from finished ones.

## Checks run, reused and skipped

- On Linux, recorded `cargo nextest run --locked` with four slots and no retries. The final supervisor
  `--lib -E 'test(direct_agent::)'` run passed 521 tests including restored requests and warning text
  (e92f2461-0706-4290-88d9-64c5fd31f13b).
- Reused the combined GUI, supervisor, proto and farhelm library and e2e run at f4918d5a, selecting `direct_agent::`,
  `direct_agents::` and the version pin (b85117f1-5dd5-48c6-89fe-435077c1ba71). All 1,796 selected tests reported a
  pass. The login zsh pre-step skipped because zsh was absent. The chat screenshot comparison
  `check-gui-goldens.py --scene 'direct-agent-*'` matched (0806ee2c-640f-440e-b2da-256e19796234). Only supervisor
  warning copy, corresponding assertions and comments changed afterwards. The supervisor rerun covers them.
- An early retry fixture closed its output prematurely. Keeping it open fixed the test. A stale queued-prompt assertion
  reproduced alone and now checks the new ending and event order. A clean build without incremental compilation
  succeeded after a compiler crash and a missing dependency artifact.
- Checked touched Rust and Markdown formatting, whitespace, spec structure, instruction links, changelog format, test
  delays and TODO assignments. No errors. Skipped unrelated suites and opt-in live agents. The recorded fixtures
  exercise the changed protocol and view without vendor turns.

## Review gate

Opus at high effort reviewed each PR. All findings addressed. The first spec review caught a case where a queued prompt
could go to the old run after Restart closed it. The correction and the fourth PR's queued-prompt test were verified by
delta reviews. The other two PRs reviewed clean. The whole stack was reviewed, then corrected locally for two stale
comments. Antigravity's Gemini 4 Neon High review led to three warning edits, removing redundant titles and explaining
what choices would send.
