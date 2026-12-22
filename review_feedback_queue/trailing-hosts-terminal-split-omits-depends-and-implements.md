# Spec manifests: hosts -> hosts/terminal split omits depends edge, implements parts, and SHARED participant

Reviewed commit: 9341d19e04200aec635069311525e008c6272875

## TLDR

No runtime bug, but splitting `hosts/terminal` out of `hosts` omitted the parent-to-child `depends` edge, several
`implements` parts, and `SHARED/running-sessions` participation.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Related open item: `review_feedback_queue/trailing-manifests-omit-grok-and-delete-consent.md` separately tracks omitting
`sessions-delete` for `R-NNGTQ` on `hosts`/`hosts/terminal`, and `destructive-consent` on `hosts`.

Narrowed 2026-12-22: `hosts/terminal/CONTRACT.md` now carries `implements_rules = ["R-9BG71"]`, which settles its
`destructive-consent` part. The other parts, the `depends` edge and the participant are still missing.

### hosts -> hosts/terminal split omits hosts -> hosts/terminal depends edge, hosts/terminal implements parts, and SHARED/running-sessions participant

Reviewer record `spec-mod-core/l1` (finding, log line 7); location: `crates/farhelm-supervisor/src/hosts/CONTRACT.md:3`.

Closing lead l1 as a confirmed finding (note: dropping `crates/farhelm-proto` and `crates/farhelm-proto/src/grid` from
`hosts` and `hosts/terminal` was verified clean because no Rust file in `hosts/`, `hosts/terminal/`, or
`terminal_process.rs` imports `farhelm_proto`; likewise `grid/`, `agent_kind/`, and `launch/` do not reference
`hosts::terminal`, `HostTerminal`, or `terminal_process`).

Reviewed commit: 9341d19e04200aec635069311525e008c6272875 Suggested bucket: other (spec-routing/manifest honesty defect
in maintainer spec tree; no direct runtime bug, though edits to `hosts/agent_client.rs`, `hosts/mod.rs`, or
`terminal_process.rs` miss governing contracts during spec-compliance review) Confidence: confirmed proposed_drop: none
possible_cover: none Caveats: When editing `hosts/terminal.rs` or `hosts/terminal/checkpoint.rs`, content triggers
(`terminal-host-wire` / `running-sessions`) still happen to route `SHARED/running-sessions.md`, but editing
`terminal_process.rs` (claimed by `hosts/terminal`) does not fire those triggers and misses
`SHARED/running-sessions.md`. Similarly, `hosts/agent_client.rs` does not route `hosts/terminal/CONTRACT.md` at all.
TLDR: Splitting the terminal host runtime into `hosts/terminal` left out three spec-routing edges, so edits to the
agent-host client (`hosts/agent_client.rs`) miss the child-pinning contract it implements (`R-KQHJK`), and edits to
`hosts/terminal` (`terminal_process.rs`, `hosts/terminal.rs`) miss several product contracts governing Delete and
Restart. Details: In commit 9341d19e04200aec635069311525e008c6272875:

1. `crates/farhelm-supervisor/src/hosts/CONTRACT.md:3` sets
   `depends = ["crates/agent-host","crates/farhelm-common","crates/farhelm-supervisor/src/procs","crates/terminal-host"]`,
   omitting `"crates/farhelm-supervisor/src/hosts/terminal"`. However,
   `crates/farhelm-supervisor/src/hosts/agent_client.rs:699-723` directly implements
   `super::terminal::ReportsChild for AgentConnection` specifically to satisfy `R-KQHJK` (which moved to
   `hosts/terminal/CONTRACT.md`), and `crates/farhelm-supervisor/src/hosts/mod.rs:101-106` re-exports `hosts/terminal`'s
   public types. Running `python3 -B scripts/spec-for crates/farhelm-supervisor/src/hosts/agent_client.rs` confirms
   `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md` is not routed.
2. `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md:4` declares only
   `implements = ["terminal-core","terminal-tabs","session-status-row","durability-and-upgrades","process-cleanup","session-view"]`,
   omitting product parts whose promises its claimed code (`terminal_process.rs`, `hosts/terminal.rs`) and moved rules
   (`R-T7E3N`, `R-8570K`, `R-NNGTQ`, `R-KQHJK`, `R-2SM19`, `R-21907`, `R-CXYPQ`, `R-7GRHV`) directly govern:
   `sessions-delete` (`R-NNGTQ`, `R-KQHJK`), `sessions-restart` (`R-8570K`, `R-NNGTQ`, `R-KQHJK`), `session-creation`
   (`R-T7E3N`, `R-2SM19`), and `direct-agents` (`R-T7E3N`, `R-8570K`, `R-NNGTQ`, `R-KQHJK`, `R-2SM19`, `R-21907`,
   `R-CXYPQ`, `R-7GRHV`).
3. `SHARED/running-sessions.md:2` `participants` still lists `crates/farhelm-supervisor/src/hosts` but was not updated
   to add `crates/farhelm-supervisor/src/hosts/terminal`, so running
   `python3 -B scripts/spec-for crates/farhelm-supervisor/src/terminal_process.rs` does not route
   `SHARED/running-sessions.md`.

How to verify: Run `python3 -B scripts/spec-for crates/farhelm-supervisor/src/hosts/agent_client.rs` (misses
`hosts/terminal/CONTRACT.md`) and `python3 -B scripts/spec-for crates/farhelm-supervisor/src/terminal_process.rs`
(misses `SHARED/running-sessions.md`, `CONTRACT/sessions-delete.md`, `CONTRACT/sessions-restart.md`,
`CONTRACT/session-creation.md`, `CONTRACT/direct-agents.md`).

Fix: Add `"crates/farhelm-supervisor/src/hosts/terminal"` to `depends` in
`crates/farhelm-supervisor/src/hosts/CONTRACT.md` (or move `ReportsChild`/`pin_child` to `hosts/` if `hosts` should not
depend on `hosts/terminal`), add the missing product parts to `implements` in
`crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`, and add `"crates/farhelm-supervisor/src/hosts/terminal"` to
`participants` in `SHARED/running-sessions.md`.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-mod-core/l1` (finding), group `spec-mod-core`, findings log line 7
