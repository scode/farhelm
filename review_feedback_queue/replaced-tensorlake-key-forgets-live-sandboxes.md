# After the Tensorlake key is replaced, Delete can forget sandboxes that still run in the old account

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A user saves a Tensorlake API key for a different account or project while sandboxes exist. If Tensorlake answers 'not
found' for them under the new key, Farhelm says they were deleted outside Farhelm and advises deleting the host. Delete
then reports success and removes the entry, while the sandbox, its files, its agents and its snapshots stay in the old
account and keep billing. Deleting or rebuilding a recipe can drop its cloud resources the same way.

## Details

Bucket: `high`. The strongest consequence (losing the only entry for a sandbox with the user's files and agents after a
confirmed deletion that deleted nothing) needs Tensorlake to answer 404 for another project's sandbox ID, which nobody
has shown. Under the established-route rule that makes it high; one status request with a second project's key that
answers 404 would move it to highest.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-tensorlake-2/f1`, `helm-tensorlake-1/f1`, `helm-tensorlake-3/f3`,
`helm-tensorlake-4/f4`, `helm-tensorlake-5/f6`, `helm-environment-1/f1`. Source and contract analysis only, unless the
text says otherwise.

Coverage check when recorded: R-DNXCK and R-X5F51 cover only a retained leftover cleanup, where the outcome is a
refusal. R-BPR6W gives the deletion advice for a sandbox 'Tensorlake no longer has', which is not this case. R-2665F
describes dropping a builder ID or retired snapshot on a 404 without considering a changed key. R-RKQ1M and R-QAZZH list
what a save changes and mention no check. FILTER.md's unestablished-route filter may be raised for the 404 premise; the
code itself is written on that assumption for leftovers, and the pending-create branch does not need it.

Location: `crates/farhelm-helm/src/tensorlake/hosts.rs:675`.

`delete_binding` (`hosts.rs:613-702`) reads whatever key is saved now (`hosts.rs:618`) and treats NotFound as proof.
`terminate_sandbox` NotFound is accepted at `hosts.rs:675-678`, `wait_until_terminated` accepts NotFound at
`hosts.rs:730`, `list_snapshots` then lists the new account's namespace so the `sandbox_id` filter at 685 matches
nothing, and `hosts.rs:701` attests SandboxDeleted, which lets the store forget the row. The pending-create branch does
the same after the settle window (`hosts.rs:661-669`). `check_sandbox` maps the 404 to missing() (`hosts.rs:579`, text
at 109-114), whose words tell the user to delete the entry. Nothing ties a host row to the key it was created under:
`Config::saved` (`tensorlake/config.rs:56-82`) replaces the key with no check against existing rows, and the row's
binding holds only sandbox, id and pending time. The same module already recognizes the hazard for leftovers:
`orphans.rs:44-45` says 'A missing sandbox under another key says nothing about whether the original account's snapshots
are gone', keeps a key digest and refuses (`orphans.rs:53-60`, R-X5F51, R-DNXCK). Host rows have no equivalent.

Route: Settings > Tensorlake (or Credentials) Save with the other account's key; Hosts > Delete sandbox. Both are
shipped controls.

How to verify: use the fake API in `hosts_tests.rs` with a per-key sandbox set, plant a row with a saved id, replace the
key, remove the host, and assert the row stays. By source, the row goes.

Fix: record the admitting key's digest (or an account identity) with the sandbox id or pending create; when the current
key's digest differs, do not accept 404 as absence, keep the row and say the original key is needed. A rotated key for
the same account must still work, so a digest mismatch should only stop 404 from counting as proof. The Missing status
text needs the same qualification.

Confidence: likely. Unverified premise: Tensorlake answers 404, not 401 or 403, for a sandbox id or name outside the
key's namespace. By name that is the natural answer; `orphans.rs:44` assumes it for ids too. A 401/403 would become Auth
(`api.rs` `from_status`) and keep the row.

Routes. All read whichever key is saved now:

- Hosts, Delete sandbox, and deleting the last session of a sandbox session: `delete_binding`, as above. The user is led
  there by missing() (`hosts.rs:115-120`), which `check_sandbox` returns on a 404 at the host's next connection attempt.
  A connected host is not checked until it reconnects.
- Automatic retry at helm start: if deleting a session's sandbox failed earlier, `finish_sealed_environment`
  (`crates/farhelm-helm/src/hosts.rs:1663` onward) remembers a seal, `ConnectionManager::start_registry` loads it
  (`crates/farhelm-helm/src/manager.rs:1850-1860`), and `spawn_seal_finisher` and `finish_pending_seal`
  (`crates/farhelm-helm/src/sessions/sandbox.rs`) retry without a user action (R-TDR5H, R-9D4GG, R-5PPA5). Under the new
  key the retry succeeds and the entry and its Retry disappear. The user's own Retry reaches the same code.
- Builder and preparer sweep: `crates/farhelm-helm/src/tensorlake/build.rs:1237-1288` accepts NotFound, finds no
  snapshots under the new key, then clears `builder_sandbox_id` or `preparer_sandbox_id`.
- Recipe snapshots: `delete_retired` (`build.rs:1294-1331`) drops each ID on NotFound, and `clean_tensorlake`
  (`build.rs:1352-1439`) moves the current and prepared snapshots there first, after which the recipe is deleted. Those
  IDs are the only record of the snapshots.
- Pending creates: `reconcile_builder` and `reconcile_preparer` (`build.rs:1009`, 2032) and `delete_binding` settle a
  create older than 15 minutes as absent on a 404 by name. This branch looks up a name, not another account's ID, so it
  does not depend on how Tensorlake answers for foreign IDs; it involves a sandbox that never finished setup, so no user
  work.

A configuration import is not a route: `destination_blockers`
(`crates/farhelm-helm/src/store/config_bundle.rs:3159-3209`, test at 5525) refuses while an environment host or a recipe
with recorded artifacts exists, because that would leave them running and billing with nothing in Farhelm pointing at
them. So only the Settings Save path lacks a guard. The key form shows no warning about existing sandboxes
(`crates/gui/farhelm-gui/src/settings/tensorlake_key.rs:290-296`, 422). Keys belong to a project by the product's own
Test message ('Check that the key belongs to the Tensorlake project you want sandboxes in', expected in
`crates/farhelm-helm/src/tensorlake/tests.rs:1172`).

What each status does (`crates/farhelm-helm/src/tensorlake/api.rs:273-281`): 401 and 403 become Auth, every removal call
then returns a refusal, the row and the recipe records stay, and `check_sandbox` reports 'could not ask Tensorlake', so
there is no defect. 404 becomes NotFound and gives the behavior above.

Evidence on the unverified premise: the reviewers searched the specs, docs, lore, efforts, scripts and the helm's tests
and fakes, and nothing records what Tensorlake answers for another project's ID. `http.rs:36-38` quotes 'Sandbox not
found' as a real error body without saying whose sandbox. The fake in `e2e.rs:97` answers 401 for any key but the
accepted one, which models a bad key, not another project's valid key. `orphans.rs:44-45` assumes that a sandbox can be
missing under another key. One read-only request with a second project's key would settle it.

It would break R-ZSN74 (`CONTRACT/tensorlake-hosts.md`), 'forgetting the entry only after both succeed', and R-HMJBJ
(`crates/farhelm-helm/src/environment/CONTRACT.md`), which wants provider-confirmed cleanup evidence before a row is
forgotten. Containers have the matching guard: R-KWVGX requires the recorded machine and account before absence counts.

The fix also needs a rule for rows created before a key digest is stored, and applies to builders, preparers and
snapshots as well as hosts. A warning or refusal at Save while such resources exist would help too. To verify, extend
`startup_finishes_a_remembered_seal_on_a_suspended_sandbox` and the removal tests in `hosts_tests.rs` with a fake that
answers 404 for IDs of another key.

Possible cover: R-DNXCK and R-X5F51 cover only a retained leftover cleanup, where the outcome is a refusal. R-BPR6W
gives the deletion advice for a sandbox 'Tensorlake no longer has', which is not this case. R-2665F describes dropping a
builder ID or retired snapshot on a 404 without considering a changed key. R-RKQ1M and R-QAZZH list what a save changes
and mention no check. `FILTER.md`'s unestablished-route filter may be raised for the 404 premise; the code itself is
written on that assumption for leftovers, and the pending-create branch does not need it.
