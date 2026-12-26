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

### Landing

#### What else landed

Two plans landed together in this round, this one second. The other is `ignore-remote-shell-startup-banners` (#6776,
#6784, #6797 and #6800).

Since this plan was started, main had gained eight other changes and eleven from the last round, besides the bookkeeping
of the plans:

- `keep-typed-messages` (#6763, #6766, #6769, #6770, #6771 and #6773), the move of many review findings into the user
  experience effort (#6796) and a note about an unreliable test (#6799).
- `host-setup-update-and-uninstall-follow-ups` (#6778, #6779, #6789, #6790, #6791 and #6792),
  `credential-delivery-follow-ups` (#6775, #6781, #6786 and #6787) and `tailscale-short-name-scoping` (#6782).

None of that deletes snapshots or saves recipes, so it adds no place that the new turn-taking between the two would
miss. The two limits under Leftovers remain. The greetings plan works in the same code that sets up a sandbox. The two
fit together: if a sandbox's startup files get in the way of a setup command, you see that plan's explanation, which
also has the exit status and the error output. Other failed setup commands get this plan's message, except those that
already had their own, such as a timeout, a refused key, or missing systemd or passwordless sudo.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read the two plans against each other and against what main gained. They found no bug, nothing that
breaks a rule and nothing that needs a decision from you.

The landing changed no code of this plan. It did two small things:

- In TODO.md, the five entries that this plan finishes are gone and everything main had added is kept. In the history of
  the rules, the entries of both sides are kept.
- A note for the docs writer lists what the pages on hosts and Tensorlake sandboxes get wrong about snapshots (#6802). I
  added it after the review, and nobody else has reviewed it.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
  The rule checker now gives 385 warnings instead of 381, and still no errors.
- The docs corrections that the report leaves to the next docs refresh now have a note there, so they won't be
  forgotten.
- The PRs are no longer drafts.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- The two limits that you accepted at planning. Importing a configuration can bring in a recipe whose base is just being
  deleted, and a snapshot chosen while a build is finishing it can still be removed later.
- A snapshot that is kept when its build sandbox is cleaned up can go on costing money, and Farhelm no longer tracks it.
  That follows from keeping it, and the note for the docs writer says so.
- A container whose setup never finished is usually shown as unreachable, and then a launch on it still gets the general
  message about connecting. The plan covered only hosts that a launch would otherwise wake. Nothing tracks it.

The reviewers noticed three more small things that I left alone. Nothing tracks them.

- If the cleanup of a build sandbox stops because a recipe can't be read, the message doesn't name the recipe. Only the
  log does. The old message was just as vague.
- One new test gives a small program one second to finish. On a very busy machine it could fail for that reason alone.
  Nobody has seen it happen.
- Two draft release notes, this plan's and an earlier one that isn't in a stable release yet, both say that a recipe's
  base snapshot is kept. I left both because the plan asked for a note of its own, and the notes are edited together
  before a release anyway. The older one also says that no snapshot is deleted if Farhelm can't read its recipes. Now
  only the deletions that are still to come stop. Whoever edits the release notes should merge the two.

#### Checks

Checks run now, on the two plans of this round together. What lands is the content of commit 27cf55b2. Merging gives the
commits new ids. Some of the large runs are from commits a little before it:

- 078e2356 is the first version after the rebase. After it, the landing changed one function, the check behind **Forget
  this host**, and its tests, one other test of the container checks, and the texts of two rules, and added two notes
  for the docs writer.
- 5275703a has all of that except the two notes.

On the test worker (Linux on arm64):

- On 078e2356: all unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6414 passed, 19 are
  ignored by design (run 01fb429f-d414-4e66-b69a-eef60159ade2).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed. The app's own code has not
  changed since.
- On 078e2356: the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49
  tests in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  b3e7033f-7c9c-4945-acd7-631975befe71). Every step of the second passed (run f9f2f197-23c1-4251-8f65-bc42954f199e).
- On 5275703a: the unit tests of the container checks, of forgetting a host and of changing its address,
  `cargo nextest run --locked -p farhelm-helm --lib` with a filter; 142 passed (run
  b71e4cae-98dd-4c08-8be4-9d9da15a0690). `cargo clippy --locked -p farhelm-helm --all-targets -- -D warnings` passed
  there too, which covers the code that the landing changed.

On two rented cloud machines (Linux on x86_64):

- On 27cf55b2: all unit tests of the helm, `cargo nextest run --locked -p farhelm-helm --lib`; 2750 passed, 2 are
  ignored by design (run f93b8c25-a9dd-4c42-a73b-612ae03fb28c).
- On 078e2356: all tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7868 passed,
  1 failed, 180 are ignored by design (run d6cbd4f3-6fde-4358-9c62-a976f2451688). The failure is the new test that
  imitated an old form of a host's reply. It is fixed and passes in the run above. One of those that passed checked
  nothing, because it needs zsh and the machine had none.
- On 078e2356: the app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  00a4e40e-4578-49a1-b578-23ed969f269a).

On the development machine:

- On 27cf55b2, these passed: `python3 -B scripts/spec-for check` (0 errors, also at each of the round's 7 commits),
  `python3 -B scripts/test-gui-agent.py` (the tests of the tool with which agents drive the app),
  `cargo fmt --all --check`, `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown formatting) on the changed files, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- On 078e2356: `python3 -B scripts/check-gui-lints.py` and `python3 scripts/check-crate-layering.py` passed.

Skipped:

- A Mac, a real Tensorlake sandbox and a real remote host with noisy startup files. The tests use stand-ins for all of
  them.
- The project's own on-demand CI. Landing does not require it.
