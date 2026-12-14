# Failed legacy settings cleanup skips clearing launch credentials on recipe hosts

Reviewed commit: c0aead1e2309b34d271fea94e75c8c40f95efae8

## TLDR

When legacy vendor-settings cleanup fails on a recipe host after an upgrade (or when both Claude and Codex cleanups fail
after Take over), Farhelm skips updating its own launch-credentials file and leaves the old Claude OAuth token or
previous helm's launch credentials active for new sessions.

## Details

Bucket: `highest`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Bucket uncertainty: borderline between `highest` and `high` (or `other` on the dual-failure Take-over path). Kept in
`highest` under the unattended trailing-review rule because the bug leaves a retired Claude OAuth token or previous
owner's launch credentials in Farhelm's own private `agent-credentials` file and keeps injecting them into new sessions,
contradicting `R-VRQS8` and `R-RCF9H` (the parent upgrade-cleanup defect #5313 was triaged `highest`). Triage can lower
it if pre-existing host credentials on a warning-bearing host are judged outside `highest`.

### Failed legacy Claude settings cleanup skips clearing CLAUDE_CODE_OAUTH_TOKEN from agent-credentials after schema 107/109

Reviewer record `host-cleanup/l1` (finding, log line 2); location:
`crates/farhelm-helm/src/provisioning/credential_delivery.rs:2163-2214`.

Reviewed commit: c0aead1e2309b34d271fea94e75c8c40f95efae8 Suggested bucket: highest (borderline with high: leaves a
retired Claude OAuth credential on the host in Farhelm's own private launch-credentials file and keeps injecting it into
new sessions, contradicting R-VRQS8/R-RCF9H; borderline because the credential was already on that host before upgrade,
but the parent upgrade-cleanup defect #5313 itself was triaged highest and this directly defeats its launch-file
cleanup) Confidence: confirmed Proposed drop: none Possible cover: none TLDR: After upgrading, if Farhelm cannot clean
up a recipe host's legacy `~/.claude/settings.json` file (for example because the file is malformed, unwritable, or a
symlink, or the remote home lookup fails), Farhelm also skips updating its own launch-credentials file when Codex's
settings did not change. As a result, a previously delivered Claude subscription OAuth token remains in Farhelm's own
launch-credentials file and continues to be injected into every new session, tab, and Restart on that host, even though
the upgrade contract says only a failed credential lookup defers launch-file removal and a failed settings cleanup
affects only `~/.claude/settings.json`. Details: In
`crates/farhelm-helm/src/provisioning/credential_delivery.rs:2163-2214` (`CredentialDelivery::apply_agent_environment`),
when `retire_legacy_settings(..., LegacySettings::Claude)` fails, lines 2167-2174 record the warning, set
`claude_stamp = None`, strip Claude's variables from `credentials.env` (keeping only `CODEX_ENDPOINT_TOKEN_ENV`), and
set `withheld = true`. However, line 2190 then gates the file write on:
`if record.claude_environment != claude_stamp || record.codex_environment != codex_stamp` Both schema 107
(`crates/farhelm-helm/src/store.rs:493-497`) and schema 109 (`crates/farhelm-helm/src/store.rs:5642-5651`) explicitly
set `$.claude_environment` to `null` (`None`), while schema 107 rewrites a legacy `$.claude` Subscription stamp to
`"Absent"` (lines 503-507). On the host's next connection, `record.claude_environment` is `None`. When
`retire_legacy_settings(Claude)` fails, `claude_stamp` is also set to `None`. Whenever `record.codex_environment`
already matches `codex_stamp` (the normal upgrade state when Codex is None or its endpoint did not change),
`None != None || false` evaluates to `false`, so `sync_file` is never called.

Consequently, Farhelm leaves the old `CLAUDE_CODE_OAUTH_TOKEN` inside Farhelm's own private `agent-credentials` file in
the supervisor state directory, and the supervisor keeps injecting it into new sessions, tabs, and Restarts (R-MQEMM)
for as long as `~/.claude/settings.json` cleanup fails—even if `~/.claude/settings.json` contains no OAuth token at all.

This contradicts both the updated product rule `R-VRQS8` in `CONTRACT/environments-credentials.md:87-91,362-370` (which
states that only a failed credential lookup leaves the shared launch file intact, while a failed
`~/.claude/settings.json` cleanup can leave the token in `~/.claude/settings.json`) and `R-5QXB1` in
`crates/farhelm-helm/src/credentials/CONTRACT.md:169-170` (which requires withholding that agent's entry in the launch
snapshot while keeping its stamp for retry).

Test gap: `c0aead1e23` added `CLAUDE_CODE_OAUTH_TOKEN` to `~/.claude/settings.json` in
`stamped_claude_cleanup_gates_only_its_launch_environment`
(`crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs:1029-1075`) and linked it to `R-VRQS8`, but that
test initialized `stamped` with `codex_environment: None` while the recipe selected a Codex endpoint (forcing
`record.codex_environment != codex_stamp` to be `true`) and never planted a pre-existing `CLAUDE_CODE_OAUTH_TOKEN` in
`agent-credentials` (`f.claude_path()`), so the skipped-rewrite bug went undetected.

How to verify: Plant a recipe host with `claude: "Absent"`, `claude_environment: None` (after schema 107/109),
`codex_environment` already matching the recipe (e.g., `Some(EndpointStamp::Cleared)`), and `CLAUDE_CODE_OAUTH_TOKEN` in
`agent-credentials`; fail `write-legacy-claude-settings` (or make `~/.claude/settings.json` invalid JSON); connect;
observe `agent-credentials` still contains `CLAUDE_CODE_OAUTH_TOKEN`.

Fix: When `withheld` is true and an agent's existing launch stamp is `None` (unknown — e.g. because schema 107/109
invalidated it or delivery has never settled it), still rewrite/remove `agent-credentials` with the withheld snapshot
(e.g.
`if record.claude_environment != claude_stamp || record.codex_environment != codex_stamp || (warnings.claude.is_some() && record.claude_environment.is_none()) || (warnings.codex.is_some() && record.codex_environment.is_none())`),
or otherwise ensure withholding an unknown launch slot actually clears that agent's keys from `agent-credentials`. Add a
test covering a settled Codex stamp (or None) + failed Claude legacy cleanup + pre-existing `CLAUDE_CODE_OAUTH_TOKEN` in
`agent-credentials`.

### Take-over stamp reset can skip clearing agent-credentials on a recipe host when both legacy settings cleanups fail

Reviewer record `ssh-creds/f1` (finding, log line 10); location:
`crates/farhelm-helm/src/provisioning/credential_delivery.rs:2190`.

Reviewed commit: cd0d53c077b90d2ee8d0eb4122e0381fd3a4fa3b Suggested bucket: highest (borderline with other: leaves a
previous owner's agent-credentials file active on disk after a take-over reset, which is a credential-cleanup /
residual-credential failure, though the trigger is narrow — it only affects a recipe host that still has both unretired
Claude and Codex legacy stamps and where both legacy settings cleanups fail simultaneously, while the host continues to
show legacy-cleanup warnings; surfacing at the higher bucket per unattended bucketing rules) Confidence: confirmed
Proposed drop: none Possible cover: shares the same root cause at `credential_delivery.rs:2190` as cross-group
`host-cleanup`/l1 (schema 109 clearing `claude_environment` to `None` while Claude legacy cleanup fails). TLDR: After
taking over a recipe host that still has unfinished legacy Claude and Codex settings cleanups, if both legacy settings
cleanups fail, Farhelm skips removing or rewriting the host's launch credentials file and leaves whatever credentials
the previous Farhelm wrote there active for new sessions. Details:

- Commit `cd0d53c077b90d2ee8d0eb4122e0381fd3a4fa3b` moves take-over retry into `CredentialDelivery` and relies on
  `forget_delivered_files` (`crates/farhelm-helm/src/provisioning/credential_delivery.rs:1108-1139`) clearing
  `take_over_pending = false` once `FORGET_STATE_FILE_STAMPS_SQL` sets `claude_environment`, `codex_environment`, and
  `github` to `NULL` (`None`), transferring the work to ordinary delivery on unknown slots (`R-VFXDK`, `R-0FYHC`).
- In `apply_agent_environment` (`crates/farhelm-helm/src/provisioning/credential_delivery.rs:2155-2214`),
  `Option<EndpointStamp>::None` is overloaded for two distinct meanings:
  1. In `record.claude_environment` / `record.codex_environment`, `None` means the on-disk state file is unknown (never
     reconciled, invalidated by migration, or reset by Take over) and must be rewritten or removed.
  2. In local `claude_stamp` / `codex_stamp`, `None` means legacy settings cleanup failed (`retire_legacy_settings`
     returned `Some(reason)` at lines 2167-2174 and 2180-2188), so that agent's entry is withheld from `credentials` and
     its stamp must stay `None` for retry.
- Line 2190 gates `sync_file(AgentCredentials, ...)` on
  `if record.claude_environment != claude_stamp || record.codex_environment != codex_stamp`. When a recipe host has been
  reset by Take over (`record.claude_environment == None` and `record.codex_environment == None`) and both
  `retire_legacy_settings(Claude)` and `retire_legacy_settings(Codex)` fail (setting `claude_stamp = None` and
  `codex_stamp = None`), `None != None || None != None` evaluates to `false`.
- As a result, `sync_file` is skipped instead of removing the unowned `agent-credentials` file (since `withheld` removed
  both agents, `encode_agent_environment(&credentials)` would produce `None`, unlinking the file), leaving any
  credentials the previous helm delivered in `agent-credentials` active for new sessions while `take_over_pending` is
  already `false`.
- Note: Ordinary SSH hosts are unaffected because `transport.provisioning()` is `None`, so `retire_legacy_settings`
  (`2243`) never runs vendor cleanup and never returns a warning; and if only one agent's legacy cleanup fails after
  Take over, the other agent's `Some(stamp) != None` still triggers `sync_file`.
- How to verify: In `credential_delivery_tests.rs`, set up a recipe host with
  `record.claude = Some(EndpointStamp::Absent)` and `record.codex = Some(EndpointStamp::Endpoint { .. })`, seed an
  `agent-credentials` file from another helm, make both `~/.claude/settings.json` and `~/.codex/config.toml` fail
  `merge_settings` (e.g., invalid JSON/TOML), call `took_over` + `settle_take_over` + `connect`, and observe that
  `agent-credentials` is never unlinked.
- Fix: Trigger `sync_file` whenever either on-disk stamp is `None` (unknown) — e.g.
  `record.claude_environment.is_none() || record.codex_environment.is_none() || record.claude_environment != claude_stamp || record.codex_environment != codex_stamp`
  (except in `DeliveryPhase::Setup` where `codex_stamp` is intentionally `None` and `record.codex_environment` is
  `None`, so check `codex.is_some()` for the Codex unknown check:
  `record.claude_environment.is_none() || (codex.is_some() && record.codex_environment.is_none()) || record.claude_environment != claude_stamp || record.codex_environment != codex_stamp`).
  Note that when `withheld` is true and both agents are withheld, `bytes` becomes `None`, cleanly removing the stale
  `agent-credentials` file while keeping both stamps `None` for retry.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `host-cleanup/l1` (finding), group `host-cleanup`, findings log line 2
- `ssh-creds/f1` (finding), group `ssh-creds`, findings log line 10
