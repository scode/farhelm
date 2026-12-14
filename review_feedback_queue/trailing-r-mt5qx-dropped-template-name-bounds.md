# Spec text: tightening R-MT5QX summary dropped template-name doorway bounds

Reviewed commit: 26f15b72e18f8c6c420a73599f9c97acb5a7d223

## TLDR

No runtime bug, but tightening `R-MT5QX` in `crates/SHARED/agent-relay.md` dropped the template-name doorway bounds
without preserving them in its detail section.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Tightening R-MT5QX summary dropped the template-name doorway bounds without moving them to ## Rules

Reviewer record `spec-mod-core/f1` (finding, log line 9); location: `crates/SHARED/agent-relay.md:96`.

Reviewed commit: 26f15b72e18f8c6c420a73599f9c97acb5a7d223 Suggested bucket: other (spec regression: drops documented
doorway validation bounds from a shared contract; runtime code and tests remain unchanged) Confidence: confirmed
proposed_drop: none possible_cover: none Caveats: The runtime doorway check in
`crates/farhelm-supervisor/src/service/handlers.rs` (`validate_agent_verb_bounds_the_creating_verbs`) still enforces
these bounds; only the spec text lost them. TLDR: Tightening the `R-MT5QX` summary in the shared agent-relay contract
removed the numeric doorway limits on template names (`at most 64, each at most 128 bytes without control characters`)
without moving them into the rule's detail section, leaving the detail pointing to non-existent 'bounds above'. Details:
Commit 26f15b72e18f8c6c420a73599f9c97acb5a7d223 states that it moves 'any detail that previously lived only in
`## Summary` into `## Rules` first so no product obligation is lost'. In `crates/SHARED/agent-relay.md:96-98`,
`R-MT5QX`'s summary previously specified
`template names (at most 64, each at most 128 bytes without control characters)` and was tightened to
`templates ... (exact bounds in detail)` without editing `## Rules`.

In `crates/SHARED/agent-relay.md:484-500`, `### R-MT5QX` reads:
`It holds template names to the bounds above, and a --conversation value to what validate_named_conversation accepts...`
However, no rule above line 484 in `crates/SHARED/agent-relay.md` states the template-name count or
byte/control-character bounds (confirmed via `git grep -n -i template crates/SHARED/agent-relay.md`). The bounds
`(at most 64, each at most 128 bytes without control characters)` lived only in the summary and were silently dropped.

How to verify: Inspect `crates/SHARED/agent-relay.md:96-98` and `crates/SHARED/agent-relay.md:484-500` and compare
against commit `26f15b72e18f8c6c420a73599f9c97acb5a7d223^:crates/SHARED/agent-relay.md`.

Fix: State the exact template-name bounds
(`at most 64 template names, each at most 128 bytes without control characters`) explicitly in `### R-MT5QX`
(`crates/SHARED/agent-relay.md:487`) instead of the dangling 'to the bounds above'.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-mod-core/f1` (finding), group `spec-mod-core`, findings log line 9
