# Importing an SSH host whose identity matches this machine strips its identity without clearing its permission grants or credential choices

Reviewed commit: 29c9589e00b40d204151d2506bcbb6a967d2b2d6

## TLDR

When you move your Farhelm configuration onto a machine that was previously registered as a remote SSH host on the old
machine, Farhelm clears that remote host entry's recorded machine identity so it will not collide with this machine, but
leaves all of its "without asking" permissions and saved credential choices attached to the entry. If you follow
Farhelm's own Duplicate-host prompt to point that entry at a different machine (or if the SSH alias resolves to another
machine on the new laptop), Farhelm silently binds the entry to that other machine with no identity-mismatch prompt,
grants it all five "without asking" permissions (including running Farhelm commands and opening links without approval),
and automatically pushes the saved GitHub and API credentials onto that machine.

## Details

Bucket: `highest`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Importing an SSH host whose identity matches this machine strips its identity without clearing its permission grants or credential choices

Reviewer record `config-bundle-store-apply-tests/f1` (finding, log line 1); location:
`crates/farhelm-helm/src/store/config_bundle.rs:2720`.

Reviewed commit: 29c9589e00b40d204151d2506bcbb6a967d2b2d6 (still present at pinned tip
eb65f30ac97ace103892d916d4adaabb1ef9858b) Suggested bucket: highest Confidence: confirmed proposed_drop: none
possible_cover: none

TLDR: When you move your Farhelm configuration onto a machine that was previously registered as a remote SSH host on the
old machine, Farhelm clears that remote host entry's recorded machine identity so it will not collide with this machine,
but leaves all of its "without asking" permissions and saved credential choices attached to the entry. If you follow
Farhelm's own Duplicate-host prompt to point that entry at a different machine (or if the SSH alias resolves to another
machine on the new laptop), Farhelm silently binds the entry to that other machine with no identity-mismatch prompt,
grants it all five "without asking" permissions (including running Farhelm commands and opening links without approval),
and automatically pushes the saved GitHub and API credentials onto that machine.

Details:

- Location: `crates/farhelm-helm/src/store/config_bundle.rs:2716-2745` at `eb65f30ac97ace103892d916d4adaabb1ef9858b`
  (lines 255-275 of `source.patch` / lines 2743-2772 at `29c9589e00b40d204151d2506bcbb6a967d2b2d6`) in `apply_contents`.
- Mechanism in shipped code:
  1. In `apply_contents`, when inserting each `BundleSshHost`, `host_identity` is cleared to `None` if it equals the
     destination's `local_identity`:
     `let host_identity = host_identity.as_ref().filter(|identity| Some(*identity) != local_identity.as_ref());`.
  2. However, `SSH_HOST_INSERT` still writes all five `permissions` (`yolo_without_asking`, `commands_without_asking`,
     `links_without_asking`, `local_links_without_asking`, `own_sessions_without_asking`) and `credentials`
     (`credentials_json`) verbatim from the bundle onto that now-identity-less row.
  3. Two direct shipped-code routes then transfer those grants and credentials to a different, unjudged machine `C`:
     - Route A (user follows Farhelm's own Duplicate remedy, R-JWFRY): The imported entry initially reaches this machine
       (`local_identity`), hits `FirstContactOutcome::Collision` (`crates/farhelm-helm/src/store.rs:9568`), and shows
       Duplicate, whose UI remedy asks the user to remove the entry or edit its destination and press Retry. Editing the
       destination via `update_ssh_destination` (`crates/farhelm-helm/src/store.rs:8790-8812`) updates only
       `destination` (and clears `sign_in_needed` / podman claim) without touching `host_identity`, permissions, or
       `credentials_json`. On Retry against host `C`, `record_first_contact`
       (`crates/farhelm-helm/src/store.rs:9567-9584`) sees `current == None` (instead of `Some(old_identity)`), hits
       `(None, None)` instead of `FirstContactOutcome::Mismatch`, and silently records `C`'s identity without invoking
       `adopt_identity` (`crates/farhelm-helm/src/store.rs:9727-9795`).
     - Route B (differing SSH config / DNS alias on the destination machine, zero user action after import): If
       `destination` was an SSH alias (e.g. `workstation`) or internal name that resolved to this machine on the old
       laptop but resolves to another machine `C` on the destination machine, `sync_registry()` immediately connects to
       `C`, `record_first_contact` hits `(None, None)`, and silently binds `C`.
  4. Upon `FirstContactOutcome::Recorded` (`crates/farhelm-helm/src/manager.rs:5995-6004`), `accepted_connection`
     transitions the host to `Connected`, which immediately runs credential delivery (`R-HK5RP`) and pushes every token
     named in `credentials_json` to machine `C`, while all five `*_without_asking` permissions take effect immediately
     for sessions on `C`.
- Why it is wrong: Every permission grant and host credential choice is scoped to the specific installation identity the
  user judged (`R-SFYZQ`, `R-NQMYN`, `R-KYHFQ`). The module's own classification comment (`config_bundle.rs:342-345`)
  relies on "Carried on SSH rows, which keep their identity" to justify preserving grants on SSH rows, and resets grants
  on the local row whenever its identity does not travel. Stripping `host_identity` on a colliding SSH row destroys the
  identity lock that makes `record_first_contact` require `adopt_identity` on a different machine, turning a formerly
  identity-bound grant into an unguarded first-contact grant that attaches to whichever host answers next.
- Caveats: Only affects an imported SSH host whose bundled `host_identity` equals the destination's `local_identity`
  (and that carried permission grants and/or credential choices in the bundle). The unit test
  `an_imported_host_claiming_this_machine_arrives_without_its_identity` (`config_bundle.rs:4020-4035`) only checks
  `host_identity` and does not assert that permissions or `credentials_json` were cleared.
- How to verify: Export a bundle (with credentials) containing an SSH host with `host_identity = "remote-identity-1"`,
  `commands_without_asking = 1`, and `credentials_json` selecting a token; import it into a destination whose local host
  has `host_identity = "remote-identity-1"`; inspect the imported SSH row's `commands_without_asking` and
  `credentials_json` (both remain set while `host_identity` is NULL), then call `update_ssh_destination` to another
  endpoint and `record_first_contact` with a new identity — it returns `Recorded` while keeping the grant and credential
  choices.
- Fix: In `apply_contents`, when `host.host_identity.as_ref().is_some_and(|id| Some(id) == local_identity.as_ref())`
  causes `host_identity` to be cleared to `None`, also reset all five `permissions` flags to `false` and `credentials`
  to `None` (matching `adopt_identity` / `R-NQMYN`), and update
  `an_imported_host_claiming_this_machine_arrives_without_its_identity` and `R-YQD2C` accordingly.

### Extension from trailing review through 2f628b96 (outbound tunnels)

Reviewer record `ssh-tunnels-store-proto/l1` (finding, log line 2; reviewed commit
`bbf7d5b08d2a41848e494c2537538477bb44a924`, `#5775`, verified at `2f628b9662b79546d68a7dcb68b49fe98d8840f3`); location:
`crates/farhelm-helm/src/store/config_bundle.rs:2753-2789`. Confirmed end-to-end by `ssh-tunnels-relay-runtime`
(`#5778`) and `ssh-tunnels-gui` (`#5782`).

- Suggested bucket: `highest`
- Confidence: `confirmed` (source and contract analysis)
- `proposed_drop`: none
- `possible_cover`: `crates/farhelm-helm/src/store/CONTRACT.md` `R-YQD2C` (describes clearing `host_identity` when equal
  to this machine's and installing validated tunnel lists, without acknowledging or accepting the security consequence
  of unpinning an already-identified host's outbound tunnels, credentials, and permissions onto another machine;
  `R-NQMYN` states the opposite per-installation trust principle)

Commits `#5775`, `#5778`, and `#5782` extended `SSH_HOST_INSERT` in `apply_contents`
(`crates/farhelm-helm/src/store/config_bundle.rs:2753-2789`) to also carry `tunnels_json` (per-SSH-installation outbound
TCP tunnels) when exported with `include_ssh_host_tunnels: true`. When an imported SSH host's exported `host_identity`
matches `local_identity`, `apply_contents` still clears `host_identity` to `NULL` while preserving `tunnels_json`
alongside `credentials_json` and all five `*_without_asking` permissions.

Cross-group checks confirmed both runtime and GUI routes:

- **Runtime (`ssh-tunnels-relay-runtime`):** After `apply_config_bundle` commits, `config_routes.rs:456` calls
  `sync_registry()` and immediately dials every imported SSH host with `watchdog_enabled = true`
  (`transport.rs:347-357`). If the destination reaches another supervisor `I_C`, `record_first_contact` sees
  `host_identity = NULL`, returns `FirstContactOutcome::Recorded` with no mismatch or adoption, and
  `connected_resources` (`manager.rs:6094-6135`) immediately claims and relays the carried outbound TCP tunnels to
  `I_C`, granting raw TCP access to services reachable from the importing machine.
- **GUI (`ssh-tunnels-gui`):** `ImportSummary` (`settings/transfer.rs:961-974`) counts that host's tunnels in
  `ssh_host_tunnels` / `ssh_hosts_with_tunnels` before import. If the entry initially reaches the local machine and
  enters `Duplicate`, its GUI remedy (`hosts/identity/phase.rs:696-706`) tells the user to remove Local (impossible) or
  change the SSH destination and press Retry; `change_ssh_destination` (`store.rs:8860-8970`) preserves
  `host_identity = NULL` and `tunnels_json` (`R-T9NMW`), so Retry against `I_C` binds `I_C` on first contact and claims
  the carried tunnels.

Fix note: In addition to clearing the five permission flags and `credentials_json`, clear `tunnels_json` to `NULL` when
stripping a colliding `host_identity` (and keep inspection/import tunnel counts truthful about what arrives).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `config-bundle-store-apply-tests/f1` (finding), group `config-bundle-store-apply-tests`, findings log line 1

Extended by trailing code review of `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3`
(run `bc158e91-4087-4905-a98a-97c000a09286`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `ssh-tunnels-store-proto/l1` (finding), group `ssh-tunnels-store-proto`, findings log line 2
