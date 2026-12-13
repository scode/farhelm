# Ended Grok Build 2.x sessions say Restart 'never captured' instead of 'could not verify'

Reviewed commit: 65877eaec99edf83a8de31c8ac5019985cb8293a

## TLDR

When a Grok Build 2.x session exits or is interrupted without verified saved records, both the desktop UI (Restart
button tooltip, menu item, and recovery card) and the server's HTTP/CLI refusal claim Farhelm "never captured" the
conversation even when Grok reported its ID at startup.

## Details

Bucket: `other`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Ended Grok Build 2.x sessions say Restart 'never captured' instead of 'could not verify' on header, menu, and recovery card

Reviewer record `grok-gui/f1` (finding, log line 1); location: `crates/gui/farhelm-gui/src/session_list/restart.rs:279`.

Reviewed commit: 65877eaec99edf83a8de31c8ac5019985cb8293a Suggested bucket: other Confidence: confirmed Proposed drop:
none Possible cover: none TLDR: When a Grok Build 2.x session exits or is interrupted before Farhelm can verify its
saved conversation records, the Restart button tooltip, Restart menu item, and recovery card claim Farhelm 'never
captured' the conversation even when Grok reported its ID at startup and verification failed, disagreeing with the
adjacent 'Restart with…' item on the same session. Details: In commit 65877eaec99edf83a8de31c8ac5019985cb8293a,
`crates/gui/farhelm-gui/src/launcher/entry.rs:477-479` added a
`(Some((name, _)), true) if info.launch.reports_before_records()` arm in `not_captured_reason` so ended Grok Build 2.x
sessions say `Farhelm could not verify a saved conversation for this {name} session` (reflecting that Grok Build 2.x
reports an ID at startup before saved records exist or pass verification). In
`crates/gui/farhelm-gui/src/session_list/restart.rs:268-285`, `not_captured_clause` added the
`if info.launch.reports_before_records()` guard only to the running `(Some((name, timing)), false)` arm (line 270) and
omitted it on the ended `(Some((name, _)), true)` arm (line 279). Consequently, for any ended or interrupted Grok Build
2.x session with `RestartOffer::NotCaptured` and `PersistentHookSetup::Installed`, `restart::hover_help`,
`restart::menu_description`, and `session_pane/card.rs:313` emit
`Farhelm never captured this Grok Build 2.x session's conversation, so Restart can't resume it; Replace starts the session over.`
immediately followed by `verification_note` (`Farhelm must verify the saved records and the reporting process...`),
contradicting both what happened when a startup ID arrived without verified records and `entry.rs:477`'s wording on the
same Restart menu. How to verify: inspect `not_captured_clause` at
`crates/gui/farhelm-gui/src/session_list/restart.rs:268-285` vs `not_captured_reason` at
`crates/gui/farhelm-gui/src/launcher/entry.rs:468-485`, or add a unit test in `restart.rs` with an exited/interrupted
`grok_agent("grok-build")` with `RestartOffer::NotCaptured` and `PersistentHookSetup::Installed`. Fix: add a
`(Some((name, _)), true) if info.launch.reports_before_records()` arm in `not_captured_clause` (e.g.,
`Farhelm could not verify a saved conversation for this {name} session, so Restart can't resume it; {start_over}`) and
cover it in `restart.rs` tests.

### RestartOffer::unavailable_reason tells callers Farhelm 'never captured' an ended Grok Build 2.x session's conversation even when the ID was captured or evidence verification failed

Reviewer record `grok-core/f3` (finding, log line 11); location: `crates/farhelm-proto/src/lib.rs:1761-1765`.

Reviewed commit: 65877eaec99edf83a8de31c8ac5019985cb8293a Suggested bucket: other Confidence: confirmed Proposed drop:
none Possible cover: none (proto/supervisor refusal counterpart to grok-gui/f1 in
crates/gui/farhelm-gui/src/session_list/restart.rs:279; note that CONTRACT/session-view.md R-1DHJ0 and R-C34JG also
omitted a Grok Build 2.x carve-out for ended sessions and still prescribe 'was never captured' for non-direct reporting
agents) TLDR: When a user or agent tries to Restart an ended Grok Build 2.x session whose conversation ID was reported
at startup but whose saved files were never verified (or later failed verification), the server refusal falsely says
Farhelm never captured the conversation. Details: Commit 65877eaec9 added `RestartReadiness::GrokBuild`
(`crates/farhelm-proto/src/lib.rs:1828-1830`, `1882-1892`) specifically because Grok Build 2.x reports its conversation
ID at startup before saved records exist and requires exact record verification before offering Resume
(`CONTRACT/harness-grok.md` R-BJG3D, R-MJ1HM; `CONTRACT/sessions-restart.md` R-S249S). Under R-MJ1HM, missing or
mismatched saved files withdraw `RestartOffer::Resume` to `NotCaptured` while keeping the captured UUID. However,
`RestartOffer::unavailable_reason` (`crates/farhelm-proto/src/lib.rs:1754-1765`) still routes all non-DirectAgent ended
sessions through the single `(Some(name), Some(_), true)` arm:
`"Restart needs this session's own conversation, and Farhelm never captured this {name} session's conversation; Replace starts the session over"`.
This string is returned directly as the HTTP 409 Conflict / CLI refusal from
`crates/farhelm-supervisor/src/service/core.rs:13097, 13130, 13165` on plain Restart and non-named Restart with of an
ended Grok Build 2.x session (including when hooks worked, reported the UUID at startup, or previously verified it
before file loss/cap failure). Even the doc comment at `lib.rs:1724` notes that claiming "never captured" is false when
`NotCaptured` can stand for a session with an existing capture. `CONTRACT/session-view.md` R-1DHJ0 and R-C34JG were
updated for old Grok in 65877eaec9, but neither carved out ended Grok Build 2.x sessions. Verification: Call
`RestartOffer::NotCaptured.unavailable_reason(AgentKind::Grok, LaunchKind::Agent, true, &PersistentHookSetup::Installed)`
(currently pinned to the misleading string at `crates/farhelm-proto/src/lib.rs:6829-6834`). Fix: Add an arm for
`(Some(name), Some(RestartReadiness::GrokBuild), true)` in `RestartOffer::unavailable_reason` (updating the test at
`lib.rs:6829-6834` and `CONTRACT/session-view.md` R-1DHJ0 / R-C34JG) to state that Farhelm could not verify a resumable
conversation for the ended Grok Build 2.x session rather than claiming it never captured one, matching the fix needed on
the GUI side (`grok-gui/f1`).

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `grok-gui/f1` (finding), group `grok-gui`, findings log line 1
- `grok-core/f3` (finding), group `grok-core`, findings log line 11
