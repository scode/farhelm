# Spec text errors in the helm's module specs

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

Spec text only; the code is right today. These helm module rules say something false or incomplete. The two with the
most weight: R-7D4YH's list of trust revocations that must reach FULL sync leaves out the own-host session grant (the
code and its test do it), and R-FZTH7 says only the delivery component touches the delivery record, while the schema 107
migration rewrites it with hard-coded JSON paths.

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The 6
sections below are the reviewers' records, copied from their findings logs; line numbers are against the reviewed commit
each names (the tip above unless a section says otherwise).

NOTE: Bare mentions of the old root specs in the copied records are spelled here as their frozen copies' paths
(`spec-lore/frozen/SPEC.md`, `spec-lore/frozen/SPEC_impl.md`), which the repository's spec checker requires; nothing
else in them was changed.

### R-7D4YH leaves the own-sessions permission out of the trust revocations written at FULL.

Reviewer record `m05/f3` (finding); location: crates/farhelm-helm/src/store/CONTRACT.md:38-39,73-80 (R-7D4YH).

Reviewer's TLDR: The spec lists the writes that must reach FULL sync before a revocation is acknowledged as 'host
removal, the host command permission, the YOLO setter, both browser-link permission setters, and preference patches that
set or clear tunnel consent'. The host's separate grant letting agents manage sessions on their own host
(own_sessions_without_asking, added by 35b04f124 before the range's base) is also a trust grant, is written at FULL, and
is checked by the enforcing test. A reader taking the list as complete could move that setter to NORMAL, after which a
power loss could bring back a grant the user had revoked; only the test stands in the way.

store.rs:8626-8640 set_own_sessions_without_asking calls call_full_sync_if(true, ...), with the doc 'Full sync preserves
an acknowledged revocation after power loss, as for fleet-wide authority'. The enforcing test
trust_revocations_commit_with_full_sync (store.rs:20640-20714) says 'Triggers witness all five host permissions', and
its trigger covers yolo_without_asking, commands_without_asking, own_sessions_without_asking, links_without_asking and
local_links_without_asking. The spec's singular 'the host command permission' names four of them. No product part under
CONTRACT/ states FULL sync for any permission (grep for 'power loss' / 'FULL'), so R-7D4YH is the only statement.
Migration: the old spec-lore/frozen/SPEC_impl.md:5662 said 'Host removal, host command, YOLO and both browser-link
permission setters'. There, 'host command ... permission setters' (plural) could be read as covering both command
grants; the migrated singular narrows it. Secondary, same area: remember_environment_seal (store.rs:7266-7275) also
writes at FULL, while R-ZVRRD (store/CONTRACT.md:36-37) names only R-7D4YH and R-P98PP as exceptions to NORMAL, and the
seal rules (R-TKV17, R-J8BDP) do not mention its sync level. That durability is unspecified, not contradicted. Fix: name
the own-sessions setter in R-7D4YH (or say 'all five host permission setters'), and optionally state the seal write's
FULL in R-J8BDP.

Reviewer's suggested bucket: other. The omission touches a consent grant, so highest was considered, but the code and an
existing test both enforce FULL for it, so a reader cannot reach the unsafe state without also deleting a failing test
assertion.

Confidence: confirmed.

proposed_drop: none.

possible_cover: none.

### The subscription-login upgrade breaks R-FZTH7's 'only the delivery component' ownership of the delivery record without the spec admitting it.

Reviewer record `m05/f4` (finding); location: crates/farhelm-helm/src/store.rs:432-492 (REMOVE_SUBSCRIPTION_LOGINS),
5470-5477; crates/farhelm-helm/src/credentials/CONTRACT.md:99-100,309-313 (R-FZTH7).

Reviewer's TLDR: The credentials spec tells a reader that each host's record of what credentials Farhelm delivered there
is read and written only by the delivery code. Since the subscription-login removal, the database upgrade also rewrites
those records with SQL JSON edits, and neither the credentials nor the store spec says so. A maintainer who changes the
record's JSON shape, relying on R-FZTH7, would not know that a migration step hard-codes the old shape
(`$.claude_environment.Subscription`, `$.codex_auth` and so on). Upgrading through schema 107 against a changed shape
could then miss stamps and leave a host whose launch credentials file keeps the Claude OAuth token, which R-VRQS8
promises to clear.

credentials/CONTRACT.md:99-100 summary: 'Each host's nonsecret delivery record (`hosts.tensorlake_credential_delivery`)
is read and written only by the delivery component'; :309-313 detail adds no exception (enforced_by: review).
store.rs:432-492 `REMOVE_SUBSCRIPTION_LOGINS` (added by df29491ef) runs five UPDATEs on
`hosts.tensorlake_credential_delivery` (json_set of claude_environment/codex_environment to null, claude/codex
Subscription to 'Absent', json_remove of codex_auth), applied in the schema 106->107 step at store.rs:5470-5477. Before
df29491ef the store only added or dropped the column (the column-add migration around store.rs:5102-5104, and test
fixtures). df29491ef edited credentials/CONTRACT.md but left R-FZTH7 unchanged
(`git show df29491ef -- crates/farhelm-helm/src/credentials/CONTRACT.md` touches no R-FZTH7 line). store/CONTRACT.md and
store/INTERNALS.md mention neither schema 107 nor R-VRQS8; the only spec of the step is product rule R-VRQS8
(CONTRACT/environments-credentials.md:73-75, 308-316), which the store's manifest now lists in `implements`
(environments-credentials, harness-claude, added by the same commit). Which side is wrong: the code's choice is
reasonable (an upgrade has to rewrite stored records without a connection), so the rule is the side to fix. Fix: give
R-FZTH7 an explicit exception for schema migrations (naming the 107 step and R-VRQS8), and have the store's INTERNALS
name the migration and the record fields it depends on, so a change to the delivery record's shape is checked against
it.

Reviewer's suggested bucket: other (spec soundness; today's code is consistent, the risk is a future shape change).

Confidence: confirmed.

proposed_drop: none.

possible_cover: the group reviewing the credentials module or the df29491ef code (m04/m06 or a code group) may report
the same R-FZTH7 conflict.

### The accepted-form command list is incomplete (the Podman check refresh answers 202).

Reviewer record `m04/f1` (finding); location: crates/farhelm-helm/INTERNALS.md:R-ZAP99.

Reviewer's TLDR: R-ZAP99 says the accepted form is reserved for the commands R-JC44E names (provisioning, host update,
recipe builds, environment session creates). POST /api/hosts/{id}/podman-probe (hosts::refresh_podman_probe) also
answers 202 Accepted.

crates/farhelm-helm/src/hosts.rs:1719-1727 returns StatusCode::ACCEPTED after starting a background refresh. It is
routed at crates/farhelm-helm/src/lib.rs:695, and the GUI sends it as a UI-channel command (ui_channel R-HV1DK: 'the GUI
asks for each check with its own command'; CONTRACT/environments-containers.md R-CNTV1). The other 202 sites
(provisioning/http.rs 231/267/310/388, hosts.rs:4806 rebuild_recipe, tensorlake/recipes.rs:741 build_recipe,
sessions/sandbox.rs:100) fall under the named categories, treating uninstall and take-over as provisioning runs. The
R-JC44E summary's 'every other command bounds its host wait' still holds, because the refresh does not wait on the host.
R-ZAP99's exclusivity claim is false. The list was carried over from spec-lore/frozen/SPEC_impl.md:362 unchanged, and
the route predates the range (04ffdbb35, 2026-11-11), so the inaccuracy was inherited. It is still a rule that is false
at tip. Impact: a reader trusting R-ZAP99 would not expect a 202 from this command. Per R-JXQ38 the GUI store keeps no
result for accepted work, and the outcome arrives through the pushed Podman places, so there is no behavioral harm.

Reviewer's suggested bucket: other (spec accuracy only; no security, data-loss or user-visible effect).

Confidence: confirmed (code read at tip).

proposed_drop: no, though low value; acceptable to merge into a summary-maintenance pass.

possible_cover: none known.

### R-DG7E9 says only startup, a lost connection or a resolved freeze earn a fresh retry ladder; edits, provisioning's attach and a Retry that respawns a retired actor do too.

Reviewer record `m05/l1` (finding); location: crates/farhelm-helm/src/manager/INTERNALS.md:60-61,287-290 (R-DG7E9) vs
crates/farhelm-helm/src/manager/CONTRACT.md:88-89,281-287 (R-H7FQC).

Reviewer's TLDR: A reader of the connection manager's internals is told a host gets the fast retry ladder only at
startup, after losing a live connection, or when a frozen state is resolved. Editing a host's connection settings,
provisioning's attach after starting a supervisor, and Retry on a retired host also grant it, and the same module's
contract (R-H7FQC) says so for edits. Someone making the code match R-DG7E9 would leave an edited or freshly set-up host
waiting 45 seconds between probes.

manager/INTERNALS.md:60-61 summary: 'a fresh active window comes only at startup, after losing a live connection, or on
resolving a freeze'; :289-290 detail: 'A fresh active window is granted only where something changed.'
manager/CONTRACT.md:88-89 R-H7FQC: an edit reconnects and 'the actor gets a fresh active window'; :286-287: 'The fresh
active window is the same treatment resolving a freeze earns.' Code: crates/farhelm-helm/src/manager.rs:1145-1157
(Nudge::fresh_window: 'A registry EDIT ... gets the ladder ... So is provisioning's attach'), manager.rs:4400-4410 (the
actor's doc lists 'startup, a connection that was up and was lost, the resolution of a freeze, and a registry edit'),
manager.rs:3454-3470 (retry_now_with_fresh_window for provisioning's attach), hosts.rs:1655-1678 (retry_host: a retired
actor 'starts on the full active-retry ladder'; R-2K0SM). Migration: R-DG7E9 carries I0527.3
(spec-lore/frozen/SPEC_impl.md around 5873-5886), which had the same three triggers, so the omission predates the
migration; migrating it put the contradiction between two rules of one module. Fix: add edits of connection fields
(R-H7FQC), provisioning's attach and a Retry that respawns a retired actor (R-2K0SM) to R-DG7E9's list, or point the
list at those rules.

Reviewer's suggested bucket: other (internal spec inconsistency; no user harm unless someone edits code to match it).

Confidence: confirmed.

proposed_drop: none.

possible_cover: none.

### R-0VR9F names the REST add path for the ensure-hosts file, which has its own registration code.

Reviewer record `m05/l2` (finding); location: crates/farhelm-helm/src/manager/INTERNALS.md:25-26,177-181 (R-0VR9F);
crates/farhelm-helm/src/manager/CONTRACT.md:7-10 ([[owns]] ensure.rs reason).

Reviewer's TLDR: A reader is told the startup ensure-hosts file registers hosts by running the same code as the REST
add. It does not: it runs its own all-or-nothing store batch, which re-implements the add's checks. A maintainer who
adds or changes a registration check on the REST add path, trusting the spec, would leave the ensure file without it.
The two also behave differently in visible ways: an already-registered destination is a silent no-op for the file but a
409 for the add, an existing entry is held only to the looser remote-path rule, and there is no per-add
reconcile-and-rollback (R-1A68K).

manager/INTERNALS.md:25-26 summary: 'applied once at startup through the REST add path'; :180-181 detail: 'applied
through the same registration path as a REST add, before serving begins'; manager/CONTRACT.md:10 [[owns]] reason:
'ensure-hosts file, the same registration path run at startup'. Code: crates/farhelm-helm/src/lib.rs:1491-1492 calls
`ensure::ingest`, which calls `HelmStore::ensure_ssh_hosts` (store.rs:8158-8270, one transaction). That batch repeats
`destination_is_usable`, `alias_collision`, the Tailscale destination check and `require_usable_remote_paths` from
`add_ssh_host_with_mode` (store.rs:7556-7613), and holds already-registered entries only to
`require_storable_remote_paths`. The REST handler `add_host` (hosts.rs:776-800) calls `add_ssh_host_with_mode` and then
`sync_registry` with rollback. ensure.rs:91-96 says 'A loop of individual adds could not promise that'. The wording
comes from the old I0547.1 (spec-lore/frozen/SPEC_impl.md:6085-6087), so it predates the migration; the migration also
added the stronger 'through the REST add path' wording to the summary. Fix: say the file is applied before serving by
one store transaction (`HelmStore::ensure_ssh_hosts`) that applies the add's validation to new entries and leaves
existing ones unchanged; fix the [[owns]] reason the same way.

Reviewer's suggested bucket: other (no user-facing effect today; the risk is a later check added to only one path; per
R-0VR9F, only the desktop's agent builds set the file).

Confidence: confirmed.

proposed_drop: none.

possible_cover: none.

### The store's deletion-proof rule names only Tensorlake rows and a proof type the store no longer takes.

Reviewer record `m05/f2` (finding); location: crates/farhelm-helm/src/store/INTERNALS.md:7-8,28-29,92-98 (R-SQ5AE and
the file preamble).

Reviewer's TLDR: A reader of the helm store's internals learns that the store refuses to forget a Tensorlake
environment's host row without proof the sandbox is gone, and nothing about container environments. The code applies the
same guard to Podman container rows, and also refuses to retarget them, so a reader changing removal or retarget code
for containers is told by the store spec that only Tensorlake is guarded.

store/INTERNALS.md:7-8 preamble: 'the deletion proof the store requires before forgetting a Tensorlake host row
(R-SQ5AE)'; :28-29 summary: 'The store forgets a Tensorlake host row only when handed a `SandboxDeleted` proof for that
row, and refuses to retarget such a row.'; :94-96 detail: '`remove_host_row` refuses a Tensorlake row without the proof
... A retarget of such a row is refused at the store as well (`DestinationManaged`)'. Code at tip:
crates/farhelm-helm/src/store.rs:8969-9008 `remove_host_row(host, deleted: Option<&crate::environment::Destroyed>)`
refuses `HostKind::Tensorlake | HostKind::Podman` when not proven (SandboxNotDeleted); store.rs:8402-8404 refuses
retargeting both with DestinationManaged. `SandboxDeleted` is now only the Tensorlake arm of `environment::Destroyed`
(crates/farhelm-helm/src/environment/mod.rs:800-801). The environment module hands this rule to the store:
environment/INTERNALS.md:9-10 says 'the stored seal and the deletion proof the store requires are the helm store's
(`crates/farhelm-helm/src/store`)', so R-SQ5AE is the one place that should state the guard for both providers.
Migration: R-SQ5AE carries I0673.7 (spec-lore/frozen/SPEC_impl.md:7586-7589), which was already Tensorlake-only; the
migration did not weaken it, but it placed stale text as the store's rule after Podman environments existed. Fix:
restate R-SQ5AE as 'the store forgets an environment host row (Tensorlake or Podman) only with an
`environment::Destroyed` proof for that row, and refuses to retarget one', update the preamble, and add a Podman test to
enforced_by.

Reviewer's suggested bucket: other (documentation under-statement; the code is stricter than the text and product rule
R-HMJBJ states the Podman obligation, so a reader is unlikely to be led into a data-loss mistake).

Confidence: confirmed.

proposed_drop: none.

possible_cover: crates/farhelm-helm/src/environment/CONTRACT.md R-HMJBJ ('the evidence is the row-specific `Destroyed`
proof the provider returns', beyond R-KWVGX) states the provider-level obligation for containers, but not that the store
enforces it or the retarget refusal.

### Commissioner lead: R-KKKEH's enforced_by path

Raised by the independent drop check: crates/farhelm-helm/src/provisioning/CONTRACT.md:1079-1080, R-KKKEH's
`enforced_by` cites `test:macos.rs::...` without the crate path, unlike the full paths used elsewhere. Not verified
beyond that reading.
