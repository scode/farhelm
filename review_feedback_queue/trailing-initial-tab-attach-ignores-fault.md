# Restoring a shell tab whose first messages keep failing to decode never settles restoration because initial_tab_attach ignores self.fault

Reviewed commit: c0f21994ac9c836fa030331e7d3b2a7785bc9f2a

## TLDR

When Farhelm reconnects and restores a previously open shell tab whose stream stops permanently on the red "Terminal
stream error: an undecodable message" band before ever attaching, pending upload failure or interruption notices carried
across the reconnect stay withheld instead of showing in that tab.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Restoring a shell tab whose first messages keep failing to decode never settles restoration because initial_tab_attach ignores self.fault

Reviewer record `terminal-tabs-menus-streams/f2` (finding, log line 2); location:
`crates/gui/farhelm-gui/src/terminal/attached.rs:771-790`.

Reviewed commit: c0f21994ac9c836fa030331e7d3b2a7785bc9f2a Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: When Farhelm reconnects and restores a previously open shell tab whose stream stops
permanently on the red "Terminal stream error: an undecodable message" band before ever attaching, pending upload
failure or interruption notices carried across the reconnect stay withheld instead of showing in that tab. Details:
Before commit c0f21994ac9c836fa030331e7d3b2a7785bc9f2a, `AttachedTerminal::fail`
(`crates/gui/farhelm-gui/src/terminal/attached.rs:1279`) was only called when the grid model rejected a decoded
`GridOutput`, which could only happen after `StreamState::Attached` had already set `self.attachment = Some(...)`.
Commit c0f21994ac9c836fa030331e7d3b2a7785bc9f2a added
`TerminalEvent::ProtocolFault => self.fail(chrome::UNDECODABLE, cx)` (`attached.rs:1079`), which can now run on an
undecodable first binary message while `self.attachment` is `None` and `self.stream` is still `StreamState::Attaching`.
After 6 retries, the 7th fault hits the `None` arm of `AttachedTerminal::fail` (`attached.rs:1311-1315`), setting
`self.fault = Some("Terminal stream error: an undecodable message")`, `self.recovery = None`, and dropping `self.handle`
(so the stream's trailing `StreamState::Closed` is never delivered), while leaving
`self.stream == StreamState::Attaching` and `self.attachment == None`. However, `AttachedTerminal::initial_tab_attach`
(`attached.rs:771-790`) only checks `if self.attachment.is_some()` and then matches `self.stream`, where
`StreamState::Attaching => InitialTabAttach::Pending`, without checking `self.fault.is_some()`. As a result, when
`TerminalSet::follow_tab_attach` (`crates/gui/farhelm-gui/src/terminal/set.rs:1595-1612`) observes the stopped tab
during restoration (`Restore::Attaching(tab)`), `initial_tab_attach()` continues returning `InitialTabAttach::Pending`
forever even though the stream is no longer attaching or automatically reconnecting. `TerminalSet::restore` is never
cleared, so `TerminalSet::take_carried` (`set.rs:1619: if self.restore.is_some() { return; }`) withholds carried
attachment failures and interrupted-upload notices (violating R-P79B4 and `initial_tab_attach`'s own docstring at
`attached.rs:770`: "A stopped stream with an unrelated error keeps its own visible explanation and can receive carried
notices"). Verification: in a `terminal/set/tests.rs` test, restore a remembered shell tab with carried upload notices,
feed 7 undecodable first messages (`fake.attach(); fake.protocol_fault()` across the 6 rungs), and observe
`initial_tab_attach()` returning `Pending` and carried notices not delivered to the tab. Fix: in
`AttachedTerminal::initial_tab_attach` (`crates/gui/farhelm-gui/src/terminal/attached.rs:772`), treat
`self.fault.is_some()` as settled:
`if self.attachment.is_some() || self.fault.is_some() { return InitialTabAttach::Settled; }`.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `terminal-tabs-menus-streams/f2` (finding), group `terminal-tabs-menus-streams`, findings log line 2
