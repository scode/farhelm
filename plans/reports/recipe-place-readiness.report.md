### What this was about

A recipe can run on several container hosts and on a Tensorlake account. Settings treated the account separately, and a
failure to remove a container image could be blamed on Tensorlake. Settings now shows the account and each eligible
container host under the recipe, with its own readiness, reason and action. If deletion leaves resources behind, the
recipe stays available for retry and names each provider that still needs cleanup.

### Things you should know

Settings and Add host show supported providers and both package and tunnel counts, even when zero. A container host may
have images from an earlier base. Those rows retain their history without promising reuse on an incompatible base.

A container image needs no sandbox size. Switching to one hides Size and keeps a saved allocation for later. Switch back
and the editor restores it, or offers editable defaults if there was none. Managed Ubuntu supports both destinations, so
it still needs a size. Existing hosts keep their allocations.

Port 22 stays reserved for the listener. Both recipe validation and the supervisor reject it. A tunnel may still connect
to port 22 at the other end.

### Open questions and possible follow-ups

I recommend planning Wave 3 on its own once the remaining Wave 2 work lands. One source of readiness now works even for
a destination with no host. That lets the launcher explain a refusal, but leaves a real difference in what a click does.
Add host can build a missing snapshot. New sandbox disables a recipe with no snapshot. Click Build snapshot in Settings
→ Recipes first. Once the snapshot exists, launching can prepare it automatically. The separate creation and launcher
plans own those decisions. Split launcher setup guidance from template and command-line placement work. Wait on the
broader Settings wizard until those flows settle, since the wizard needs to know which steps a user can complete in the
launcher.

Readiness also doesn't say which agents are installed. Managed Ubuntu installs Claude Code and Codex. A custom image may
supply others. I'd distinguish known installs from user-supplied software and explain unavailable choices before launch.
Installing on demand would support more agents but needs a decision on installation consent and credentials. This plan
leaves agent selection unchanged.

At the next docs refresh, qualify the sandbox guide's statement that every recipe has a size. Website pages are outside
code plans.

### PRs

- [#5878](https://github.com/scode/farhelm/pull/5878/changes) identifies the providers still holding resources after
  deletion.
- [#5880](https://github.com/scode/farhelm/pull/5880/changes) shows readiness and actions for each destination.
- [#5881](https://github.com/scode/farhelm/pull/5881/changes) asks for size only when a recipe supports sandboxes.

### Checks run, reused and skipped

On Linux, 691 selected tests passed at 75b7aa08, including recipe edits, scrubbed transfer, sandbox setup, agent launch
and editor transitions. The first build exposed a stale test call. The replacement exercises the HTTP edit route. A
keyboard test reproduced a fixed 40-Tab limit in the test helper. It passed in isolation and in the selection after
allowing a full circuit of the dialog.

The first screenshot comparison found the intended omission of the saved size on a Podman row. After the provider labels
changed, I inspected six light and dark captures from a full render. The selected Settings, launcher and Add host scenes
matched the updated references at 070a8e67. Only the screenshot manifest changed after the 691 tests. Clippy passed for
the helm, protocol and GUI at 849f8640, before documentation, wording and matching assertion changes. Formatting,
changelog, agent instructions, test delays and spec checks passed with existing warnings.

Two port checks on the original base 9e8adcb7 still apply because neither listener rule changed. The final selection
supersedes earlier overlapping checks and includes cleanup races and failed rebuilds. No runtime skip markers. Provider
tests used fixtures to exercise failures and races without billing an account. I skipped the full workspace and live
provider runs because the changes concern shared recipe state and UI, with no change to provider commands.

<details>
<summary>Recorded commands and run IDs</summary>

Linux, via `python3 scripts/record-test-run.py`. Nextest used four slots without retries. GUI captures used the software
renderer with up to four processes.

- Port checks passed `2f108af5-cf7e-437c-bbdc-dff2b9f0d21f`\
  `cargo nextest run -p farhelm-proto -p farhelm-supervisor --lib -E 'test(/claims_are_validated_all_or_nothing|stored_tunnels_fail_closed|tunnel.*(port|valid)|check_tunnels/)'`
- Compilation failed `f1f89b6a-a763-4775-9251-1b10ecefae84`\
  `cargo nextest run -p farhelm-helm -p farhelm-proto -p farhelm-helm-client -p farhelm-gui --lib -E 'test(/account_place_and_catalog_share|recipe|tensorlake|config_bundle|tunnels_are_checked|environment_ui|launcher::environment|sandbox|hosts::setup|hosts::add/)'`
- HTTP edit passed `dccf1bdc-692e-46ca-8fd4-9102da8ad780`\
  `cargo nextest run -p farhelm-helm -p farhelm-proto -p farhelm-helm-client -p farhelm-gui --lib -E 'test(=environment::recipes::tests::recipe_edits_preserve_dormant_size)'`
- Editor failure in 611 tests `90f5b0c3-7734-4933-b580-89c312b0202a`\
  `cargo nextest run -p farhelm-helm -p farhelm-proto -p farhelm-helm-client -p farhelm-gui --lib -E 'test(/an_allowed_environment_launch_runs_the_launch_task|account_place_and_catalog_share|recipe|tensorlake|config_bundle|tunnels_are_checked|environment_ui|launcher::environment|sandbox|hosts::setup|hosts::add/)'`
- Editor failure reproduced `e21120df-6c3a-4a19-81b9-be3efde91d9f`\
  `cargo nextest run -p farhelm-helm -p farhelm-proto -p farhelm-helm-client -p farhelm-gui --lib -E 'test(=settings::recipe_editor_tests::hiding_an_invalid_size_restores_the_saved_fields)'`
- Editor fix passed `c12bf7d9-b00b-4832-a01d-5fd562d674f5`\
  `cargo nextest run -p farhelm-helm -p farhelm-proto -p farhelm-helm-client -p farhelm-gui --lib -E 'test(=settings::recipe_editor_tests::hiding_an_invalid_size_restores_the_saved_fields)'`
- 691 passed `3ac01cf7-e41c-4644-9f3a-0863eafd3311`\
  `cargo nextest run -p farhelm-helm -p farhelm-proto -p farhelm-helm-client -p farhelm-gui --lib -E 'test(/environment::auto_suspend|environment::podman|an_allowed_environment_launch_runs_the_launch_task|account_place_and_catalog_share|recipe|tensorlake|config_bundle|tunnels_are_checked|environment_ui|launcher::environment|sandbox|hosts::setup|hosts::add/)'`
- Expected screenshot differences `24de0989-bb0e-4fbc-8eac-18ce3fe4c1c4`\
  `python3 scripts/check-gui-goldens.py --scene 'settings-recipe*' --scene 'launcher*' --scene 'host-add*'`
- Full render passed `cfb7665f-f130-42d8-bb06-bc3704f66ded`\
  `python3 scripts/check-gui-goldens.py --update`
- Comparisons passed `d1643b54-e211-49fe-a738-b3025dbb22f1`\
  `python3 scripts/check-gui-goldens.py --scene 'settings-recipe*' --scene 'launcher*' --scene 'host-add*'`

</details>

### Review outcome

Each PR had an independent Opus 5.5 review and a specification review with follow-up checks. The full stack review
caught missing provider labels and an incorrect promise of image reuse after switching bases. Independent delta reviews
checked the fixes and the related spec edits. Gemini 4 Neon reviewed user-facing text at high effort. I applied all five
wording recommendations, including keeping provider errors readable when displayed together, and verified them locally.

### Landing

#### What else landed

This plan was the only one in its round. Since it branched, main gained the dictation cancel hint (voice-cancel-hint)
and idle sandboxes suspending with jobs in extra shell tabs (sandbox-idle-shells). The landing monitor and a separate
reviewer each read those changes against this plan and found no interaction. The idle change edits other rules in the
same sandbox and Tensorlake spec files, and a different part of the shared helm code. Nothing in it uses the recipe code
this plan moved. The rebase applied without conflicts and left the plan's changes exactly as delivered. While the PRs
merged, main also gained a TODO-list entry about the launcher's model catalog (#5882). It touches no code.

Main moved to a new helm–supervisor protocol version, but this plan needs no bump of its own. Its changed recipe status
types travel only between the helm and the desktop app built with it. This plan and the idle-sandbox change updated
different screenshots, and a full screenshot comparison on the combined code passed.

#### The landing's spec review

It ran, because main had gained code since the plan branched, and was split across three reviewers. All three found that
the behavior matches the rules and the plan's approved rule changes. Two findings were about keeping future reviews well
informed:

- The plan moved two pieces of the helm's shared environment code out of the Tensorlake code. One is its in-memory
  record of running snapshot builds. The other is the per-recipe lock that stops a snapshot from being retired while a
  new sandbox is being created from it. The rules for both stayed in Tensorlake's internal notes. A reviewer of a later
  change to the moved code would therefore not be handed those rules.
- The environment module's index of decisions made per provider did not list the new one that names the providers a
  failed recipe deletion is waiting on.

The reviewers also confirmed a caveat. A configuration export from this version can include a recipe that only runs on
container hosts and has no size. An older Farhelm refuses that bundle on import. Farhelm makes no promise about moving
configuration back to older versions.

#### Fixes the landing made

Both fixes are code comments only, applied to the first PR. Neither needed another spec review: they add no spec files
to what a review reads, and the spec check passed.

- The moved code now cites the rules for the build record and the lock by their IDs (R-0KZF5, R-PXP5W, R-2AHN9, R-7VEFW,
  R-F9S5B). Every review searches the changed files for cited rules, so it will reach them.
- The environment module's per-provider index now lists the deletion refusal's provider names.

The reviewers proposed moving those rules into the shared environment module's notes instead. The landing monitor did
not, because every place that takes the lock or records a running build is in Tensorlake's build code. A review of that
code reads only Tensorlake's notes, so moving the rules would leave the same gap in the other direction.

#### Left for later

- The landing monitor left one code-organization follow-up. Nothing users see depends on it, and the plan can be
  approved as is. The plan moved the helm's recipe work registry into the shared environment code, where it admits work
  for both Tensorlake and container hosts and closes admission for a recipe's deletion. The Tensorlake build record and
  the snapshot lock came along with it, though only Tensorlake's build code uses them. The landing monitor recommends
  moving those two pieces back into the Tensorlake code and keeping the shared registry where it is. Their rules would
  then sit beside the only code that uses them. The other option, moving their rules into the shared notes, would leave
  Tensorlake's build code without them, as explained above. It was left because it is a choice about module boundaries,
  not a landing fix. The rule citations cover reviews until then.
- The executor's docs note still stands: the sandbox guide says every recipe has a size. The landing's reviewers add
  that the Settings guide still says Settings shows build status per host, but the Tensorlake account now has its own
  row. Code plans may not edit docs pages, so both wait for the next docs refresh. No docs note records them, so this
  report is the only record; ask for a follow-up entry at review if you want them tracked.

#### Checks

Checks run now, on the plan rebased onto the latest main, at 061f7251. The landed revision adds only the landing's code
comment fixes, so every run below still covers what landed.

- On an arm64 Linux test machine:
  - `cargo build --locked -p farhelm --bin farhelm` passed first. The helm's real SSH provisioning test installs that
    binary, and a library-only run does not rebuild it.
  - `cargo clippy --locked --workspace --all-targets -- -D warnings` and
    `cargo clippy --locked -p farhelm --bins -- -D warnings` passed. The first also compiles every end-to-end and
    integration target against the moved code.
  - The whole protocol, helm, helm client and desktop app library suites,
    `cargo nextest run --locked -p farhelm-proto -p farhelm-helm -p farhelm-helm-client -p farhelm-gui --lib`: 7500
    passed and 7 were skipped (run 2fd725ed-35f5-4cf1-af90-6af560b51ff3). They were run because the executor had run
    filtered selections. The 7 skipped tests are ignored by design: three run the screenshot comparison, which ran
    separately below, two write fixtures, and two are macOS-only provisioning cases.
  - The end-to-end TCP relay tests, `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^tcp_relays::/)'`,
    passed all 6 (run c6f4421b-77fd-4489-a177-6d70e6652a50). They build recipe tunnels from the protocol's recipe types,
    which the plan changed.
  - Neither run printed a runtime skip notice.
- On the landing machine:
  - The full screenshot comparison, `python3 scripts/check-gui-goldens.py`, passed. It checks every scene, so it covers
    the screenshots both changes updated. The first pass, at 061f7251, was by mistake not run through the test recorder.
    It was repeated through the recorder on the landed code, where it passed again (run
    9899fcea-22ef-4cc9-8ceb-5b5668716ba2).
  - `cargo fmt --all --check` and `python -B scripts/check-test-sleeps.py` with the isolated interpreter (319 delays,
    none without a reason) passed.
  - `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check` and
    `python3 -B scripts/spec-for check` (no errors) passed.
  - `dprint check` passed on the 23 changed Markdown files.
  - After the landing's comment fixes, `cargo fmt --all --check` passed again. So did
    `python3 -B scripts/spec-for check --warnings` on the two edited files (no errors, no warnings naming them).

Reused: nothing. The executor's runs are listed in its report above.

Skipped:

- The rest of the workspace and end-to-end battery. The clippy build compiles every target, and the four library suites
  cover every module the plan changed. The plan does not touch the supervisor.
- Live Tensorlake and real Podman runs. No provider command changed, and the executor skipped them for the same reason.
- A macOS run. The change has no macOS-only code.
- On-demand CI. Landing does not require it.
