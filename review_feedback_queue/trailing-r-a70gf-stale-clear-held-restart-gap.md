# Spec text: R-A70GF accepted gap for dropping clear-held prompts on Restart is stale after b46c213c

Reviewed commit: 45a80602376498025d38ec1499f7227509cb2cc7

## TLDR

No runtime bug, but GUI rule `R-A70GF` still carries a stale accepted gap claiming Restart drops prompts held by
`/clear`, contradicting the newer Restart-refusal rules (`R-BPTZ2`, `R-BWGME`, `R-BQ832`).

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### R-A70GF's accepted gap for dropping clear-held prompts on Restart (added in 45a80602) is stale and contradicts R-BPTZ2/R-BWGME/R-BQ832 after b46c213c

Reviewer record `spec-accuracy/f3` (finding, log line 7); location:
`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:128`.

Reviewed commit: 45a80602376498025d38ec1499f7227509cb2cc7 (and interaction with b46c213c614a60f730f09db465a2e8504f5b707a
at tip ed4d8a9e425a8ac22f1a643d9286606d8dddab8b) Suggested bucket: other Confidence: confirmed proposed_drop: none
possible_cover: none Caveats: Spec-only contradiction at `ed4d8a9e`; shipped supervisor code (`b46c213c`) correctly
refuses Restart/Restart with while a running agent's `/clear` holds prompts. Could mislead future reviewers or code
changes into treating a clear-held prompt drop on Restart as an accepted gap. TLDR: The GUI direct-agent contract still
states as an accepted gap that Restart silently drops prompts the supervisor is holding behind an unfinished `/clear`,
contradicting the later fix (`b46c213c`) and supervisor/product specs that now require Restart and Restart with to
refuse while a running agent's `/clear` holds prompts. Details: Commit `45a80602376498025d38ec1499f7227509cb2cc7`
(#5431) added to `R-A70GF` in `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:128-129`:
`Accepted gap: a prompt the supervisor is holding until an unfinished /clear finishes is dropped without a warning when Restart replaces the agent.`
Six hours later, commit `b46c213c614a60f730f09db465a2e8504f5b707a` (#5456) fixed that behavior in
`crates/farhelm-supervisor/src/service/core/direct_agents.rs:852-922` (`clear_holds_restart`) and updated
`CONTRACT/sessions-restart.md:338-340` (`R-BPTZ2`),
`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:253-255,748-752` (`R-BWGME`), and
`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md:217-227` (`R-BQ832`) so that Restart and Restart with refuse
before detaching viewers (with or without consent) while a running agent's `/clear` still holds prompts. `b46c213c` did
not update `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:128-129`, leaving `R-A70GF` contradicting `R-BPTZ2`,
`R-BWGME`, and `R-BQ832` at `ed4d8a9e`. Only narrow subcases remain where Restart drops supervisor-held prompts without
a warning: (a) when the agent's host is already gone (`Link::Gone`), so nothing can deliver the clear-held prompts
(`direct_agents.rs:881-885`, `R-BQ832`), and (b) prompts held for non-clear reasons such as behind a pending permission
request on a Waiting agent stopped unasked (`R-S4ME6`, `R-ZHVGQ`, `R-BQ832`). How to verify: Compare
`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:128-129` against `CONTRACT/sessions-restart.md:338-340`,
`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:748-752`,
`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md:217-227`, and
`crates/farhelm-supervisor/src/service/core/direct_agents.rs:852-922` at `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b`.
Fix: Remove or narrow the stale accepted gap in `R-A70GF`
(`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:128-129`) to match `R-BWGME`/`R-BQ832` (noting that Restart
refuses while a running agent's `/clear` holds prompts, leaving silent drop only when the host is already gone or for
prompts held for non-clear reasons such as behind a pending permission request), and add a superseding entry in
`spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-accuracy/f3` (finding), group `spec-accuracy`, findings log line 7
