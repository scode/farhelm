# Spec text: R-D550Q misstates schema 109 scope and omits codex_login from schema 107

Reviewed commit: 064b172655c6ac1f2e3ac9cbb1306bafc133efa8

## TLDR

No runtime bug, but internal spec rule `R-D550Q` inaccurately describes schema 109 as clearing only Tensorlake hosts (it
clears all environment hosts including Podman) and omits `codex_login` from schema 107.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### R-D550Q misstates schema 109 as clearing only Tensorlake hosts (it clears all environment hosts including Podman containers) and omits '"codex_login"' from schema 107's credentials delete

Reviewer record `spec-accuracy/f1` (finding, log line 1); location: `crates/farhelm-helm/src/store/INTERNALS.md:55`.

Reviewed commit: 064b172655c6ac1f2e3ac9cbb1306bafc133efa8 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none Caveats: Internal module spec inaccuracy only; does not cause a runtime bug by itself, though
it could mislead someone modifying migrations or writing version-rewind fixtures for Podman containers or codex_login
rows. TLDR: The newly added helm store migration rule R-D550Q describes schema 109's credential-stamp reset as applying
only to Tensorlake hosts when it actually resets every environment host (including Podman containers), and mentions only
`"claude_login"` in schema 107's credential deletion when schema 107 deletes both `"claude_login"` and `"codex_login"`.
Details: In `crates/farhelm-helm/src/store/INTERNALS.md:52-61`, commit `064b172655c6ac1f2e3ac9cbb1306bafc133efa8` added
rule `R-D550Q`:

1. Lines 59-60 state:
   `replaying it is not a no-op: it clears any non-null stamp on a Tensorlake host, including one current delivery wrote.`
   However, the schema 109 migration in `crates/farhelm-helm/src/store.rs:5729-5736` runs
   `UPDATE hosts SET tensorlake_credential_delivery = json_set(tensorlake_credential_delivery, '$.claude_environment', NULL) WHERE tensorlake_sandbox IS NOT NULL ...`.
   As documented in `store.rs:553`, `tensorlake_sandbox` is shared across environment providers (both Tensorlake
   sandboxes and Podman containers). `R-D550Q`'s own cited test `crates/farhelm-helm/src/store.rs:19051`
   (`schema_109_refreshes_a_container_once_and_leaves_its_ssh_place_alone`) literally tests a Podman container, not a
   Tensorlake host, and the same commit fixed `R-SQ5AE` in the same file to say "a Tensorlake or Podman environment host
   row" instead of "a Tensorlake host row".
2. Line 55 states: `its credentials delete matches the serde-encoded kind ('"claude_login"')`, omitting
   `'"codex_login"'`, whereas `REMOVE_SUBSCRIPTION_LOGINS` at `crates/farhelm-helm/src/store.rs:514` runs
   `DELETE FROM credentials WHERE kind IN ('"claude_login"', '"codex_login"');`. How to verify: Inspect
   `crates/farhelm-helm/src/store.rs:513-546`, `5721-5740`, and `19051-19118` against
   `crates/farhelm-helm/src/store/INTERNALS.md:50-65`. Fix: Update `R-D550Q` in
   `crates/farhelm-helm/src/store/INTERNALS.md` to say
   `matches the serde-encoded kinds ('"claude_login"', '"codex_login"')` and
   `clears any non-null stamp on an environment/recipe host (Tensorlake sandbox or Podman container, wherever tensorlake_sandbox IS NOT NULL), including one current delivery wrote`.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-accuracy/f1` (finding), group `spec-accuracy`, findings log line 1
