# See context usage after manual compaction

## What this was about

After summarizing a long conversation, you had to send another message to find out how much room you had. In supported
Codex (Farhelm) and Claude (Farhelm) sessions, choose `/compact` in the slash menu. When the summary is ready the
context meter shows an estimate, marked with `~`. Hover for the counts. Summarizing can cost tokens. Checking the result
makes no extra model call.

## Things you should know

Upgrade the helm and supervisors together. The previous protocol cannot connect to protocol 133.

The choice must appear before Enter can run it. A quick Down and Enter can reveal the choice without running it. A
message brought back from history stays a message. Start with an idle chat and no pending choices or attached files. You
can edit the next draft while you wait. Farhelm won't send it later on its own.

The maintainer approved showing estimates when the agent supplies enough evidence. When the editor says “Conversation
compacted. Context usage unavailable.” you can continue. If it says “The conversation may have compacted,” check the
conversation before going on. Repeating the command could summarize it twice. If the agent never settles the operation,
Farhelm limits the wait to 30 minutes and can end the connection to keep another prompt from going into an unknown turn.

- Codex can report a synthetic increase that looks like an estimate even below capacity. Farhelm uses the verified
  0.180.0 reporting sequence for estimates and leaves the meter blank on ambiguous or multiple reports. If lost output
  leaves background work unknown, Compact can stay unavailable for that session.
- Claude estimates against its effective window, which can be smaller than the model maximum. It refreshes after
  ordinary successful replies too. A new reply can overtake the measurement. In that case the earlier compaction still
  shows as successful. Claude sessions running the older adapter keep running without this action.

## Open questions and possible follow-ups

I recommend stopping here for these two agents and leaving Antigravity's own command alone. The effort's Antigravity
probe saw 146,577 tokens both at completion and on a separate usage check. That was the usage for the summary call in
tokens. The following prompt reported 57,977. Revisit in one focused probe when the agent offers a structured count of
the resulting context. Parsing the same usage report would give the wrong answer.

## PRs

- [#7537](https://github.com/scode/farhelm/pull/7537/changes) gives the desktop and host one operation that survives
  reconnects.
- [#7538](https://github.com/scode/farhelm/pull/7538/changes) checks Codex's reported estimate against the compaction it
  belongs to.
- [#7541](https://github.com/scode/farhelm/pull/7541/changes) asks the running Claude session for a summary of context
  usage.

## Checks run, reused and skipped

The combined desktop, protocol, helm, client and supervisor run passed 3,099 tests at `0dc085d3`
(bca245ee-ed71-4e21-a21b-a62661fffec0). I reused that coverage outside the paths changed during review. I also reused
the passing prior-version rejection test at the shared protocol step `ec0b73c0` (533de71f-e5a9-4b5b-ae2b-ef059111bcac).
The handshake and version have not changed since. Both Claude adapter suites passed all 103 tests with a fake SDK at
`a22880f4` (b7bc47a9-30aa-4878-bdfa-8d1938749cdc).

After review I reran the affected tests on the final tree (`a22880f4`, recorded at its empty child `ac76396e`). All
1,132 supervisor tests selected for direct agents, Pi, Claude and Codex compaction passed
(c64147b4-1350-4e58-8998-b468ee4ffcc9). All 109 desktop tests selected for slash commands, voice advice and compaction
passed (359c7ef7-21cd-4bec-b6e1-cc16f4c5eaa5). Earlier attempts exposed a missing Up key in the desktop test harness and
a supervisor fixture that accessed a private field. Both are fixed.

Formatting, whitespace, instructions, TODOs, changelog, test delay and spec checks passed. The spec checker reported 374
warnings, one more than before, for the Codex version check that depends on a real agent. I used recorded behavior and
simulated agents for repeatable tests of timing and lost replies. I skipped live vendor sessions, which require separate
authorization, and unrelated suites and Mac hardware checks because the changes exercise shared desktop and host code.

The recorder ran these commands on Linux, with four nextest slots and no retries for the Rust tests.

```sh
cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto -p farhelm-helm -p farhelm-gui -p farhelm-helm-client --lib -E 'test(direct_agent) | test(direct_stream) | test(protocol_version) | test(protocol_mismatch) | test(version_skew) | test(terminal_input_clears_the_mark) | test(attention_keeps_a_held_alert_from_being_sent) | test(only_counted_input_resets_host_idle_time_without_a_feed_bump) | test(a_helm_on_another_protocol_is_told_the_owner_and_changes_nothing) | test(claude) | test(pi_extension)'
cargo nextest run --locked -p farhelm --test e2e -E 'test(a_peer_one_protocol_version_behind_is_refused_before_it_can_attach)'
cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(direct_agent::) | test(pi_extension) | test(claude) | test(codex_compact)'
cargo nextest run --locked -p farhelm-gui --lib -E 'test(direct_agent::tests::slash_menu::) | test(voice_advice) | test(compact_)'
node --test crates/farhelm-supervisor/src/direct_agent/claude-v2.test.mjs crates/farhelm-supervisor/src/direct_agent/claude-v1.test.mjs
```

## Review gate

Each PR had an independent Opus review. The whole stack was reviewed for spec compliance, then verified via delta review
through `a22880f4`. The final review found no outstanding issues. Fixes included requiring a visible menu choice,
keeping Stop aimed at the right operation, preserving the original activity time on reconnect and handling a new reply
that arrives before compaction starts.

The Gemini wording review made the advice more specific about uncertain outcomes and pending settings. I took 15
suggestions and kept the required period in the menu description. A pending Codex setting needs a new turn because a
message sent mid-turn can steer the current one without applying the change.
