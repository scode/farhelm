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

### Landing

This was the only plan in the round. While it was being built, main gained the YOLO question for hosts that fell asleep
(#7531), one save at a time in Settings (#7530, #7535), refusals that name the conflicting Farhelm ID (#7532, #7536),
the faster way of landing a plan's PRs (#7510), the text of two new plans (#7186, #7542) and three test changes (#7539,
#7540, #7544). I read all of it against this plan, and so did an independent reader. They don't affect each other. A
chat connection refused over a duplicate Farhelm ID now names the conflict, but compaction only starts after a chat is
connected. The new live test for Claude (Farhelm) (#7539) looks for a few of its messages and commands, and this plan
keeps those as they were.

The rebase conflicted in `TODO.md` and in the list of past root rule changes, where main and this plan had edited
neighboring entries. I kept both sides. The rest of the plan came through unchanged.

The plan changes a root rule (you approved the wording at planning), so five independent readers reviewed the whole
rebased change again. The approved wording is intact. They found these problems, all from the plan, and I fixed them in
its PRs.

- You could press Stop right after choosing `/compact`, before the host had answered. Any unrelated update from the
  agent then made the desktop forget that Stop. If the connection dropped, nothing told you the Stop might not have gone
  through. Now the desktop remembers the Stop until the host accepts or refuses the compaction. If the connection drops
  first, the chat says the stop may not have gone through (#7537).
- Codex can start a turn of its own just before it receives the compaction. If the connection to Codex broke or output
  was lost while both were pending, that turn looked as if it was still running. If Codex refused the compaction because
  it was busy, the whole session ended. Now the turn ends and warns as usual, and a refusal only fails the compaction.
  While the compaction is pending, the desktop still can't stop that turn on its own (see the first leftover) (#7538).
- When Claude couldn't compact because of a usage limit, a spending limit or a hook, the desktop only said that
  compaction failed and that you could carry on. The chat now gives the reason, for example “Claude reached a usage
  limit.” Three messages for ordinary turns changed slightly so the same words fit both: “A hook stopped Claude.”,
  “Claude reached a limit and stopped.” and “The conversation exceeded Claude's context window.” (#7541)
- Pressing Stop just as Claude finished compacting could add a warning that work might continue, after the desktop had
  already said the conversation was compacted. That warning no longer appears then. It still does while the compaction
  runs (#7541).
- An update replaces the supervisor while sessions keep running, and saved sample sessions check that the new one can
  take over. None covered the new Claude adapter. I added two, an idle session with a reading and one caught in the
  middle of a compaction (#7541).
- Two written rules left out compaction. One says when a prompt sent by another agent is refused, a feature that is
  switched off for now. The other lists the warnings that stay on screen when the app never got an answer to a command.
  Both now cover compaction, and the behavior is unchanged (#7537).

Three fresh readers checked those fixes and found two gaps in the Codex one. The host still ignored a Stop aimed at the
earlier turn. The desktop rarely sends one, because its Stop goes to the compaction. And after a refused compaction the
desktop could wrongly offer or block a voice message until that turn ended. I fixed both, and two more fresh readers
found nothing wrong with the code. They asked for one rule sentence to match it. I corrected that sentence and a few
lists of tests myself, without another review.

One of the plan's own tests failed once while I checked the fixes. It reconnected before the host had saved the new
conversation, which Farhelm refuses on purpose. The test now waits for that save (#7538).

The Gemini wording review of the changed messages found nothing to fix.

Leftovers, all small:

- While Codex works on a turn that began just before the compaction arrived, Stop beside the prompt is aimed at the
  compaction and can't end that turn. You can stop the turn once the compaction finishes or fails. Stop on the session
  row ends the whole agent at any time. It's a rare overlap, and offering both stops beside the prompt needs a design
  choice.
- The docs don't mention `/compact` yet. Code plans don't edit them, so it's left for the next docs refresh.
- The effort's brief still describes compaction as future work in two places. The plan leaves that to your review of
  this report.
- I didn't run the check that starts the real Claude SDK against a scripted server. You approved it only for the first
  Claude (Farhelm) plan. The planning probe did compact a conversation and read its context with the real SDK. What
  nobody has run is Farhelm's own code for this against the real SDK. Nor did I run the new live test (#7539), which
  spends two turns on your Claude account and only runs when you ask. It would try an ordinary turn and Restart with the
  real SDK, but not compaction. Tell me if you want either one run.

On Linux x86-64 I ran the libraries of the protocol, helm, helm client, supervisor, desktop app and `farhelm` crates on
the rebased tree with the landing's fixes, plus the agent command tests and the end-to-end tests for direct agents,
prompts, host connections and a host on the previous protocol. 15,712 of 15,713 tests passed (run
`a2780529-ffaf-4ffe-ab42-a3a7cdf28958`, `cargo nextest run --locked --workspace --exclude farhelm-desktop -E …`).

The one failure was a test that deletes a session after a failed reconnect. It ran out of stack, every time. It needs
exactly as much without this plan, so the problem was already on main, and #7540 fixed it there while I was looking. I
then moved the plan onto that main. No product code changed in the move, so there I only reran what those three changes
touch: the test support crate, the supervisor’s session host and direct agent tests, and the end-to-end tests for direct
agents, the live-test guards and the stalled viewer. All 1,643 passed (run `a722b904-a183-4b8a-b46f-f2d0e5e3069e`),
including the one that had failed.

The test machine has no zsh, so the check that the host protocol survives a zsh login shell was skipped. This plan
doesn't touch that.

I took each code fix out again and saw its new test fail for the right reason (runs
`4c081ad6-3671-4b63-9b80-423e39aa465c`, `873e4cb3-bae8-4198-ada3-8dac2e6465e1` and
`d4d9e1c0-216f-4286-aecb-c66e1c5085e2`). The test with the missing wait failed in run
`d4214892-6496-4e3f-bd21-1b7f2925b7e8` and then passed 30 times in a row.

Three results come from the rebased tree before the fixes. The fixes don't touch the separate crate that packages the
desktop app or the scripts that talk to Claude's SDK, and no screenshot shows a message they changed. All 224 tests of
that crate passed (run `03700667-6035-4d3b-b33a-ed74b042c8ae`, `cargo nextest run --locked -p farhelm-desktop --lib`),
and so did the full screenshot comparison (run `69bac2e7-7d7c-41a2-be78-1e939af1acc8`,
`python3 scripts/check-gui-goldens.py`). Both Claude adapter suites passed their 103 tests against a fake SDK (run
`437519f0-8c1b-436e-acb6-bbb7e6f55f45`, `node --test …/claude-v2.test.mjs …/claude-v1.test.mjs`).

Clippy (`cargo clippy --locked --workspace --all-targets`) gives ten warnings on the plan's tree. None is on a line this
plan added or changed. They are in code that was already on main, and I left them alone.

`cargo fmt --check`, the test delay check, the changelog format check, `python3 -B scripts/spec-for check`,
`python3 -B scripts/todo-picker.py check`, `python3 scripts/check-agents-md.py` and `dprint check` on the Markdown this
plan changes all passed.
