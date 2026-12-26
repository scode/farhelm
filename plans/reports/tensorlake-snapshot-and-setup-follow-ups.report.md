# Tensorlake snapshot cleanup and unfinished setup

## What this was about

Saving a recipe during sandbox deletion could leave it pointing at a missing snapshot. Cleanup used to check recipes
once, and automatic cleanup of temporary build sandboxes could miss recipe bases altogether.

On this helm, whichever happens first now decides each snapshot separately. A saved recipe keeps its base. Once cleanup
claims the snapshot, a conflicting save explains why it failed and keeps your edits. Other saves don't wait for
Tensorlake. This applies to Hosts, last-session deletion, failed launches, leftovers, builds and preparation.

Farhelm now reads only the recipe data an operation uses. A broken build record no longer prevents a tunnel from
opening. The recipe list still reports unreadable recipes. If cleanup can't read the settings it needs, it stops
deleting snapshots and stays listed for retry. By then the sandbox can already be gone. With no snapshots there's no
base check. Builders still need their own record.

## Things you should know

- When Tensorlake refuses the request outright, you can save again unless an earlier deletion was unconfirmed. A
  conflict, timeout or interruption can mean deletion is still underway. Farhelm refuses that base while it remembers
  the attempt. It remembers up to 4,096 settled snapshots until the helm restarts. Active attempts never age out.
- A snapshot spared during builder cleanup can keep costing money. Once its machine is cleaned up, Farhelm no longer
  tracks that spared snapshot for deletion. The exception applies to recipes on this helm only.
- The launcher used to say “Choose a connected host before launching” without explaining that setup was unfinished.
  Silent command failures could omit the exit status. **New session**, **Clone** and **Replace with** now direct you to
  Hosts to resume a suspended sandbox and finish setup without waking it on launch. If an unfinished container is shown
  as stopped, the advice is to delete it and start a new one. Normally the helm reports that container as unreachable,
  which still gets the generic connection message because the agreed change covered only hosts the launcher would
  otherwise wake. Setup command failures include the status or signal and keep stderr.

## Open questions and possible follow-ups

Two limits were accepted at planning. Configuration import can introduce a recipe during leftover deletion and lose its
base because import bypasses individual saves. Also, if you select a snapshot while a build is completing it and the
build then records it as its own output, later replacement or deletion can still remove it. Already recorded build
outputs remain unavailable as bases.

The next docs refresh should correct the blanket snapshot deletion claims in Manage hosts and Tensorlake sandboxes. They
already omitted the local recipe exception. Code plans leave those pages to the docs refresh.

## PRs

- [#6777](https://github.com/scode/farhelm/pull/6777/changes) Keep unrelated recipe reads working after a decode error.
- [#6783](https://github.com/scode/farhelm/pull/6783/changes) Coordinate snapshot deletion with recipe saves.
- [#6802](https://github.com/scode/farhelm/pull/6802/changes) Explain unfinished setup and snapshot cleanup.

## Checks run, reused and skipped

Recorded Linux nextest selections used four slots and no retries. Runs below are separate observations.

- At 98c7ed6e, 623 helm tests passed for recipe reads, agent requests and environment builds
  (a957320c-4ae4-4238-b8ee-1e1e707fb0b8). Reused for unchanged readers.
- A cleanup test exposed an unnecessary Podman ownership check when removing a sandbox host
  (14c89578-11bb-4b63-a138-9223ee7241d4). After restricting it to hosts that can run containers, that test passed
  (428060cd-eff1-4166-9b60-19e412e68e5d). At 3ddec8d8, all 472 selected helm tests passed including host removal
  (d8317dd1-0426-4109-b8eb-2f4c83fa8990). Reused for unchanged ownership and cleanup logic.
- Clippy caught three test functions included in ordinary builds. After adding test guards all three passed
  (e00f119b-8cd6-4087-9043-bbbb8885c897). One interrupted worker sync supplied no result. Both crates passed all-target
  Clippy at 9cfecb5d. Only message literals and expectations changed afterwards.
- Temporarily bypassing the retry guard made the new assertion catch a Tensorlake request
  (bfc4eb77-0bd0-461a-816c-d3950eb3f794). With the guard restored, 71 setup and retry tests passed
  (5b8b6df3-49c2-429a-824c-25c6e6ced63f).
- Reused passing results for 19 recipe editor tests at 18970eaa (d1800e1f-f1ba-49d9-86fd-e605e15961e4) and 1,122
  launcher, Hosts and deletion tests at 0f7d1cad (a9bb3017-5496-46c9-b4f5-bda82ba4ecf0). The full GUI update at a0c24792
  (c8f51f79-3d1a-4227-99e7-496b0d0e3904) passed and changed only the inspected light and dark delete confirmations. No
  later change affects those screens.
- At the final tip, 303 Tensorlake, setup and retry tests passed (998c045a-0b9d-416f-be66-6aca9dc1f930). Rust and
  Markdown formatting, test delay, fragment and TODO checks passed. The spec checker reported zero errors and 381
  warnings. Touched warnings concern live conditions, existing citations and an unrelated TODO.
- Skipped live Tensorlake calls and the full workspace suite. Scripted responses exercised conflicts, cancellation and
  lost replies deterministically. No installer or wire changes needed broader checks.

The recorder ran these child commands in the order the test runs appear above. The first selection served both the
reader check and the initial cleanup check.

```text
cargo nextest run --locked -p farhelm-helm --lib -E 'test(tensorlake) | test(environment::) | test(agent_requests::)'
cargo nextest run --locked -p farhelm-helm --lib -E 'test(=tensorlake::build::tests::snapshot_cleanup_tests::cleanup_reads_only_the_recipe_columns_its_snapshots_need)'
cargo nextest run --locked -p farhelm-helm --lib -E 'test(tensorlake) | test(environment::) | test(store::podman::) | test(removed_host) | test(place_removal)'
cargo nextest run --locked -p farhelm-helm --lib -E 'test(environment::build::) & test(snapshot_claim)'
cargo nextest run --locked -p farhelm-helm --lib -E 'test(=manager::tests::an_unfinished_sandbox_is_asked_about_only_with_a_record_of_it)'
cargo nextest run --locked -p farhelm-helm --lib -E 'test(tensorlake_backend) | test(tensorlake_add) | test(an_unfinished_sandbox_is_asked_about_only_with_a_record_of_it) | test(sandbox_setup_reports_command_status_and_stderr)'
cargo nextest run --locked -p farhelm-gui --lib -E 'test(a_snapshot_deletion_refusal) | test(recipe_editor_tests::)'
cargo nextest run --locked -p farhelm-gui --lib -E 'test(launcher::) | test(environment_delete_tests::) | test(bulk_tests::) | test(hosts::environment_tests::) | test(sandbox)'
python3 scripts/check-gui-goldens.py --jobs 16 --update
cargo nextest run --locked -p farhelm-helm --lib -E 'test(tensorlake_backend) | test(tensorlake::) | test(tensorlake_add) | test(an_unfinished_sandbox_is_asked_about_only_with_a_record_of_it) | test(sandbox_setup_reports_command_status_and_stderr)'
```

## Review outcome

One Opus High review per PR. The first spec review led to local corrections about recipe reads. The second PR passed an
independent follow-up review after routing and build fixes. The third added a decision record and clarified comments.
All three shards of the whole-stack review were clean at 9cfecb5d. The final Gemini 4 Neon High review through
Antigravity led to three wording fixes, verified locally. Two setup errors now also fit containers, and the cleanup
error identifies which helm checks recipes.
