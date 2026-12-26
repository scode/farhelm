# Return to recent conversations without replay

## What this was about

Switching straight back to a Farhelm conversation could mean waiting for the transcript again. The desktop now keeps the
five most recently visited conversations attached, including the open one. Replies that arrive while you're away are
there when you switch back. A connected conversation skips replay.

## Things you should know

- Visiting a terminal leaves the five alone. Visiting a sixth conversation displaces the least recently visited one.
  Background replies don't change that order. Leaving the five never stops an agent. A real disconnect can still require
  catch-up, and the list starts fresh with each UI session.
- Five limits ordinary visits. A pending send, answer or recovery note can keep more conversations attached. Only that
  protection keeps the shell viewers too. Otherwise the shells keep running and the desktop restores the chosen tab when
  you return. Memory use varies with transcript size and outstanding work.
- Filtering a conversation out keeps it attached. If a host reconnects and a conversation reappears under the same ID, a
  previous absence no longer counts against the new visit.
- The separate file transfer PR #6803 adds a test outside this stack. When the changes meet, give five other
  conversations a visit before the send settles in its parked copy cancellation test. That forces release and cancels
  the copy. Without those visits the conversation stays attached and the copy can continue after the send.

## Open questions and possible follow-ups

A shell kept for pending work can still let the shortcut change shared text size on a recovery screen. This predates
ordinary conversation retention and changing protected shells was outside the requested scope. A hidden conversation
alone no longer enables it. The next docs refresh can also correct two older claims in Work in a session. Interrupted
audio is kept and clear refuses when prompts are waiting. This code plan leaves guide pages alone.

## PRs

- [#6818](https://github.com/scode/farhelm/pull/6818/changes) keeps five recent conversations attached.

## Checks run, reused and skipped

- On Linux, recorded
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^session_pane::|^terminal::set::|^direct_agent::|^session_list::|text_size/)'`
  for the affected modules passed all 2,520 selected tests at dec066de (e06cd76c-58dd-43ad-8e97-0c26e32d082b). Fake
  streams check opens, replies, protection, eviction, host identity and reconnects. An earlier run
  (5f1c1268-0ed0-4357-9587-988acf863043) caught a filtered query proving removal without releasing the view. The focused
  repeat with `-E 'test(/a_recent_agent_returns_before_its_filtered_row_and_goes_on_proven_removal/)'` passed after the
  fix (b5462be0-2790-4c89-b137-98342c001787).
- Reused the full GUI screenshot comparison (`python3 scripts/check-gui-goldens.py --jobs 16`) at d8aae0ba
  (0c74dab1-0978-4834-982e-77579bb57669). Later changes to removal evidence, shortcut eligibility, tests and spec
  routing left the rendered scenes unchanged.
- GUI library and test Clippy, cargo fmt, dprint, changelog format, agent instructions, test delays, spec structure and
  diff whitespace checks passed. These cover GUI lint rules, formatting and repository invariants.
- Skipped benchmarks by request. No live agent turns, installer or full workspace suite. The change is confined to
  desktop ownership and input handling and the fake streams exercise the relevant transitions.

## Review gate

Opus High caught a hidden conversation enabling a shared text size change on a recovery screen and an outdated comment.
Both were corrected, with a shortcut regression test. Both spec review shards completed. A fresh delta review verified
the fix for stale removal evidence and the session pane's text size rule references. Skipped the wording review because
no in-app text changed.
