# Spec manifests: splitting hosts/terminal broke terminal-runtime contract routing for grid and agent_kind

Reviewed commit: 9341d19e04200aec635069311525e008c6272875

## TLDR

No runtime bug, but splitting `hosts/terminal` out of `hosts` omitted `hosts/terminal` from `depends` in
`grid/CONTRACT.md` and `agent_kind/CONTRACT.md`, disconnecting those callers from terminal-runtime rules.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Splitting hosts/terminal out of hosts broke terminal-runtime contract routing for grid (grid_stream.rs) and agent_kind (agent_screen.rs)

Reviewer record `spec-mod-core/f5` (finding, log line 21); location: `crates/farhelm-supervisor/src/grid/CONTRACT.md:3`.

Revision adding second missed external dependent (`crates/farhelm-supervisor/src/agent_kind/CONTRACT.md` via
`agent_screen.rs`) after exhaustive workspace scan of all 25 symbols re-exported from `hosts/terminal`.

Reviewed commit: 9341d19e04200aec635069311525e008c6272875 Suggested bucket: other (spec-routing regression in maintainer
spec tree: mirrors spec-mod-gui/l1; editing `service/grid_stream.rs`, `service/grid_stream/tests.rs`, or
`agent_screen.rs` no longer routes `hosts/terminal/CONTRACT.md` despite directly importing and exercising its runtime
API and contract) Confidence: confirmed proposed_drop: none possible_cover: none Caveats: Neither `grid/CONTRACT.md` nor
`agent_kind/CONTRACT.md` was touched by commit `9341d19e`, which is the bug: `#5461` moved the 28 terminal-runtime rules
out of `hosts/CONTRACT.md` into `hosts/terminal/CONTRACT.md` and updated `depends` in 8 other dependents
(`direct_agent`, `service`, `service/core`, `host_handover`, `host_launch`, `status`, `sweep`, `farhelm`), but missed
both `grid/CONTRACT.md` and `agent_kind/CONTRACT.md`. (Checked `launch/CONTRACT.md` too: `service/launch_artifacts.rs`
only mentions `HostStatus`/`HostTerminal` in doc comments and does not import `hosts/terminal`.) TLDR: Splitting the
terminal host runtime contract out of `hosts` into `hosts/terminal` forgot to update the `grid` and `agent_kind`
manifests, so editing the grid stream (`service/grid_stream.rs`) or agent screen runner (`agent_screen.rs`) no longer
routes any of the terminal-runtime contract rules they directly consume and test. Details: Because
`exports = ["crates/farhelm-supervisor/src/hosts/terminal"]` on `hosts/CONTRACT.md` governs visibility only and does NOT
transitively route child `CONTRACT.md` files to dependents of the parent, two external dependents of `hosts` lost
routing to `hosts/terminal/CONTRACT.md`:

1. `crates/farhelm-supervisor/src/grid/CONTRACT.md:3` declares
   `depends = [..., "crates/farhelm-supervisor/src/hosts", ...]` without `hosts/terminal`, while owning
   `crates/farhelm-supervisor/src/service/grid_stream.rs` and
   `crates/farhelm-supervisor/src/service/grid_stream/tests.rs` (`grid/CONTRACT.md:42-49`):
   - `service/grid_stream.rs:6,143` explicitly cites `crate::hosts::terminal`.
   - `service/grid_stream.rs:188-189,253` imports `EmulatorRef`, `HostStatus`, `HostTerminal`, `InputFate`,
     `InputSequence`, `Liveness`, `NoticeSubscription`, and `MAX_PASTE` (all `hosts/terminal` items re-exported through
     `hosts/mod.rs:101-106`).
   - `service/grid_stream/tests.rs:23,1551` directly imports `crate::hosts::terminal::test_host` and
     `crate::hosts::terminal::DEFAULT_SCROLLBACK_LINES`.
   - `hosts/terminal/CONTRACT.md` lists `service/grid_stream/tests.rs` in `enforced_by` for three moved rules:
     `R-VE2JB`, `R-P686G`, and `R-Z2KD2`.
2. `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md:3` declares
   `depends = [..., "crates/farhelm-supervisor/src/hosts", ...]` without `hosts/terminal`, while claiming
   `crates/farhelm-supervisor/src/agent_screen.rs`:
   - `agent_screen.rs:66,114,157,194-197,204,238,276` directly imports and calls `Adoption`, `HostTerminal`,
     `HostTerminalOptions`, and `HostTerminal::adopt(...)`.

How to verify: Run `python3 -B scripts/spec-for crates/farhelm-supervisor/src/service/grid_stream.rs | grep hosts` and
`python3 -B scripts/spec-for crates/farhelm-supervisor/src/agent_screen.rs | grep hosts`; both list only
`crates/farhelm-supervisor/src/hosts/CONTRACT.md` (`hosts/terminal/CONTRACT.md` is absent).

Fix: Add `"crates/farhelm-supervisor/src/hosts/terminal"` to `depends` in both
`crates/farhelm-supervisor/src/grid/CONTRACT.md:3` and `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md:3`.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-mod-core/f5` (finding), group `spec-mod-core`, findings log line 21
