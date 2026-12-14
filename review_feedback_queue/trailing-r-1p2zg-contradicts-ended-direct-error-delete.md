# Spec text: R-1P2ZG still says sandbox/container Error sessions never delete with consent to stop their agent

Reviewed commit: af0c42880c254c3fcdebf10bbf2b1c2b64d6ff95

## TLDR

No runtime bug, but rule `R-1P2ZG` in `service/sweep/CONTRACT.md` still has an outdated sentence saying
sandbox/container Error sessions never delete with consent to stop their agent, contradicting `R-399SH` and `R-P529B`
for ended direct-agent errors.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### R-1P2ZG in sweep/CONTRACT.md still says sandbox/container Error sessions never delete with consent to stop their agent, contradicting R-399SH and R-P529B for ended direct Errors

Reviewer record `acp-failed-and-flags/f4` (finding, log line 7); location:
`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:385`.

Reviewed commit: af0c42880c254c3fcdebf10bbf2b1c2b64d6ff95 Suggested bucket: other (spec inconsistency within a rule
partially updated by this commit; no security or data-loss consequence because the connected environment Delete
confirmation explicitly covers stopping any running processes and tabs per R-KDK57) Confidence: confirmed proposed_drop:
none possible_cover: none Caveats: Affects only the specification text of `R-1P2ZG`; implementation in
`crates/gui/farhelm-gui/src/session_list/environment_delete.rs:259`, `crates/farhelm-proto/src/lib.rs:1538-1546`, and
`crates/farhelm-supervisor/src/service/handlers.rs:1605` matches `R-399SH` and `R-P529B`. TLDR: The supervisor's
undeletable-sessions rule (`R-1P2ZG`) was only half-updated when stopped failed Antigravity (ACP) sessions began
counting as ended: it still states that a sandbox or container session showing Error is never deleted with consent to
stop its agent, even though an ended direct Error (and any grid Error) now omits `failed_run` and deletes with that
unconditional consent. Details: In `af0c4288`, `crates/farhelm-proto/CONTRACT.md` `R-399SH` (line 500) and
`crates/gui/farhelm-gui/src/session_list/CONTRACT.md` `R-P529B` (line 441) were updated so that a connected environment
session Delete (`DeleteSessionOrSeal`) omits `failed_run` once a directly integrated agent's Error lists
`agent_ended: true`, which `handlers.rs:1605` maps to `DeleteGuard::Unconditional` (the same consent to stop any running
process, including an earlier run, that non-Error environment sessions use). Commit `af0c4288` also updated `R-1P2ZG` in
`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:378` to qualify the unidentified-run clause with "while the
listing does not show its agent ended", but left lines 385-386 unqualified: "A session in a sandbox or container is
deleted with consent to stop its agent unless its row shows Error (R-KDK57), and one showing Error can still be removed
with its environment (R-9953G, R-0RC7R)." That sentence is now false for a direct Error whose listing shows
`agent_ended: true` (as well as a grid session's Error, which never carries `failed_run`). Verification: compare
`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:385-386` against `crates/farhelm-proto/CONTRACT.md:500`,
`crates/gui/farhelm-gui/src/session_list/CONTRACT.md:441`, and
`crates/farhelm-supervisor/src/service/handlers.rs:1603-1607`. Fix: qualify `R-1P2ZG:385-386` to "unless its row shows a
directly integrated agent's Error whose agent is not shown ended (R-KDK57)".

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `acp-failed-and-flags/f4` (finding), group `acp-failed-and-flags`, findings log line 7
