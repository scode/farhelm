# Spec text: tightening R-YRX91 summary dropped the 4096-byte github_token slot bound

Reviewed commit: 26f15b72e18f8c6c420a73599f9c97acb5a7d223

## TLDR

No runtime bug, but tightening `R-YRX91` in `crates/farhelm-proto/CONTRACT.md` dropped the 4096-byte `github_token`
bound without preserving it in its detail section.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Tightening R-YRX91 summary dropped the 4096-byte github_token slot bound without moving it to ## Rules

Reviewer record `spec-mod-core/f2` (finding, log line 10); location: `crates/farhelm-proto/CONTRACT.md:205`.

Reviewed commit: 26f15b72e18f8c6c420a73599f9c97acb5a7d223 Suggested bucket: other (spec regression: drops the
`github_token` 4096-byte wire-content bound from `R-YRX91` without moving it to `## Rules`; runtime code and tests
remain unchanged) Confidence: confirmed proposed_drop: none possible_cover: none Caveats:
`crates/SHARED/agent-credentials.md:19,42` still states the 1 MiB (`MAX_FILE_BYTES`) bound for `agent_credentials`, but
neither `crates/farhelm-proto/CONTRACT.md` nor `crates/SHARED/agent-credentials.md` states the `4096 bytes` cap for
`github_token`. TLDR: Tightening the `R-YRX91` summary in the protocol contract removed the `4096 bytes` size cap on
`SyncCredentialFile`'s `github_token` slot (and the explicit `1 MiB` figure for `agent_credentials`) while saying
`(bounds and semantics in detail)`, even though the rule's detail section never mentions the `github_token` bound.
Details: In commit 26f15b72e18f8c6c420a73599f9c97acb5a7d223, `crates/farhelm-proto/CONTRACT.md:205-207` shortened
`R-YRX91`'s summary from `its content is bounded per slot (1 MiB, equal to the supervisor reader's cap, and 4096 bytes)`
to `bounded content redacted in Debug ... (bounds and semantics in detail)` without updating `### R-YRX91` in
`## Rules`.

In `### R-YRX91` (`crates/farhelm-proto/CONTRACT.md`), the detail mentions only
`The agent-credentials bound equals the supervisor reader's own cap (MAX_FILE_BYTES in crates/farhelm-common/src/recipe_credentials.rs)`
and omits both `1 MiB` and the `4096 bytes` bound for `github_token` altogether.
`crates/SHARED/agent-credentials.md:73-91` (`R-EAJ19`, `R-EWAC4`) also does not state `4096 bytes`. Thus the wire bound
on `github_token` content was lost from the spec.

How to verify: Run `python3 -B scripts/spec-for expand R-YRX91` and observe that `4096` does not appear in either the
summary or the detail, despite `(bounds and semantics in detail)`.

Fix: State both per-slot content bounds explicitly in `### R-YRX91` (`1 MiB`, equal to `MAX_FILE_BYTES`, for
`agent_credentials`, and `4096 bytes` for `github_token`).

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-mod-core/f2` (finding), group `spec-mod-core`, findings log line 10
