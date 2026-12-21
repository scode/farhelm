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
