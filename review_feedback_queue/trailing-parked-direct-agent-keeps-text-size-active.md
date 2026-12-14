# A parked direct-agent set keeps text_size::any_terminal_open true with no open terminal

Reviewed commit: 930ba5d5143570a97a3b431d0746759f27aba642

## TLDR

While a background direct-agent view stays parked for a pending prompt or upload, text-size shortcuts remain active even
when viewing a session with no open terminal.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### A parked direct-agent set keeps text_size::any_terminal_open true on sessions with no open terminal

Reviewer record `queued-prompts/f2` (finding, log line 9); location:
`crates/gui/farhelm-gui/src/terminal/text_size.rs:140`.

Reviewed commit: 930ba5d5143570a97a3b431d0746759f27aba642 Suggested bucket: other (minor preference-write leak: requires
the user to press the terminal text-size shortcut while viewing a retired, interrupted, or unavailable session while
another direct-agent session is parked with queued work) Confidence: confirmed proposed_drop: none possible_cover: none
Caveats: This occurs even when the parked surface is legitimately parked (separate from `f1`, where an unpruned
deleted/retired/recovery parked set keeps it true even longer). When the user later returns to the parked session, its
`DirectAgentView::follow_text_size` will have tracked the stepped size, so the preference and that parked view do stay
consistent. TLDR: If you submit a prompt in a directly integrated agent session and switch to a retired, interrupted, or
unavailable session (which shows no terminal on screen, and for a retired session hides the text-size controls),
pressing the terminal text-size shortcut still changes the shared terminal text size and writes the preference to the
helm behind your back. Details: `main_view.rs:392-401` gates `IncreaseTerminalTextSize` and `DecreaseTerminalTextSize`
on `crate::terminal::text_size::any_terminal_open(cx)`. `any_terminal_open`
(`crates/gui/farhelm-gui/src/terminal/text_size.rs:140-147`) checks whether any weak entity enrolled in the global
`Terminals` registry (`DirectAgentView::new` at `crates/gui/farhelm-gui/src/direct_agent/view.rs:827` and
`AttachedTerminal::new` at `crates/gui/farhelm-gui/src/terminal/attached.rs:616`) still upgrades. Before commit
`930ba5d5143570a97a3b431d0746759f27aba642`, a `TerminalSet` existed only while mounted in `SessionPane`, so weak-entity
liveness matched "a terminal is open on screen" (R-WQ1JJ; see
`crates/gui/farhelm-gui/src/session_pane/header_tests.rs:3950-3952`, "with none open it has nothing to size and must not
write the shared preference behind the user's back"). Parking keeps the `TerminalSet`, its `DirectAgentView`, and any
shell tabs alive off-screen in `SessionPane::parked` (`crates/gui/farhelm-gui/src/session_pane.rs:682`), so
`any_terminal_open(cx)` stays `true` even when the currently displayed session has no mounted terminal (retired,
recovery card, or unavailable card). How to verify: Park direct-agent session A with a queued prompt, select retired
session B (where `text_size::GROUP_ID` is hidden and no terminal is mounted), and dispatch `IncreaseTerminalTextSize`;
observe `any_terminal_open(cx) == true` and a `PUT /api/preferences` write for `terminal_text_size`. Fix: Track
mounted/visible state rather than raw entity liveness for `any_terminal_open` (for example, have `SessionPane` or
`TerminalSet` record whether a set is currently mounted, or skip parked surfaces in `any_terminal_open`).

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `queued-prompts/f2` (finding), group `queued-prompts`, findings log line 9
