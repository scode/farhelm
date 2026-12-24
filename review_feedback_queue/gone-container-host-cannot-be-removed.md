# A container host that is gone for good can never be removed, nor can its recipes

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user launches one container session on a remote host. Later that machine dies, is returned, or is reinstalled.
Remove host is refused: Farhelm says to clean up the recipes on that host first. Nothing in Farhelm cleans up one host,
so the user deletes the whole recipe, and that is refused as well, because Farhelm cannot reach the machine to delete
its images. The dead host and the recipe stay in the lists for good.

## Details

Bucket: `high`. Losing a remote machine is ordinary, and afterwards the product has no way to remove the host or the
recipe or to import a configuration. No user data is lost, and other hosts and recipes keep working.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-environment-2/l7`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-S6JK2 requires the refusal, 'Why: it keeps the route available for confirmed resource
cleanup'. That reason assumes a route that can work again, and the rule does not mention a host that is gone.

Location: `crates/farhelm-helm/src/store/podman.rs:380`.

- Removing or retargeting a host is refused while any environment row names it as its place or any recipe records
  images, helpers or interrupted work there (`store/podman.rs`, `referenced_place_reason`; called first in the removal
  transaction, `store.rs`, `remove_host_row`). Every successful container launch leaves such a record, since the recipe
  keeps its software and prepared images.
- The only control that clears a place's record is recipe Delete, for all places at once. `clean_images`
  (`podman/build.rs`) runs each recorded place's cleanup, and drops that place from the recipe only when it succeeds.
  Its first remote command fails if the host cannot be reached, so the recipe is kept.
- `Delete anyway` does not help. That consent applies only to a tag which the host itself has just reported absent
  (`podman/build.rs`, `retire_images_unlocked`).
- A container session's own row cannot be deleted either: `Podman::destroy` (`podman.rs:1716`) needs an answer from the
  host for any container that has an ID. Only a row that never sent a create is forgotten without asking.
- A reinstalled machine at the same SSH address does not recover it when the place has a stored claim. Commands are
  bound to the recorded machine ID and account (`podman_probe.rs`, VERIFY_PLACE_AND_EXEC), so they are refused with
  `Restore the original destination, then try again` (`podman_probe.rs:66`). The original no longer exists. Retargeting
  to another machine is refused by the same check as removal.
- Configuration import is refused for as long as the recipe records anything to clean up (`store/config_bundle.rs`,
  `ConfigImportBlocker::RecipeArtifacts`).
- While it lasts, the list of leftover containers fails as a whole, because one unreachable place fails it.
- No forced removal route exists. Every shipped path that can drop the records was traced:
  - Host removal by the user (`hosts.rs`, `remove_host`), by an approved agent request (`agent_requests.rs:3946`) and by
    a whole-sandbox session Delete (`sessions/sandbox.rs:529`) all end in `forget_host_locked`, then
    `delete_registered_host` (`provisioning/service.rs:2981`), then `remove_host_row`, whose first statement is the
    refusal. The route takes only the host ID. The desktop sends no option or body (`hosts/remove.rs`,
    `remove_command`).
  - The proof of deletion that `remove_host_row` accepts is for environment rows. It is checked after the refusal, so it
    cannot bypass it.
  - The two rollbacks in `provisioning/tensorlake_add.rs` (494, 1101) remove only an environment row just registered.
  - Configuration import deletes ordinary SSH rows directly (`store/config_bundle.rs:3324`), but only after
    `destination_blockers` finds nothing in the same transaction, and recorded recipe images are one of its blockers.
  - Changing the destination or the Tailscale mode calls the same refusal (`store.rs:9165`, 9259, 9483).
  - The store refuses to delete a recipe that still records resources (`environment/recipes.rs`,
    `delete_tensorlake_recipe`). A place's record leaves a recipe only in `clean_images`, after its cleanup succeeded.
    The other direct host deletions found by search are in tests or in the export's scratch copy.
- Second case, a live machine whose address changed: the destination cannot be edited while the record exists, and the
  cleanup that would clear the record goes to the old address. Adding the machine as a new host does not help new work,
  since its claim belongs to the old entry (`store/podman.rs`, `PlaceClaim::Twin`). There is a way out here, outside
  Farhelm: point the old destination at the new address in the SSH configuration, and the recorded machine and account
  still match. Farhelm's refusal does not suggest it. This does not help when the machine is gone or reinstalled.

Route: Settings, Recipes, a recipe used on a remote container host; then Hosts, Remove, after that machine is gone; then
the recipe's Delete.

Why it is wrong: R-S6JK2 requires the refusal, `Why: it keeps the route available for confirmed resource cleanup`. That
reason assumes the route can work again; the rule does not mention a host that is gone. R-5P8XB (hosts-connection) says
the sessions of `a permanently gone host are disposed of by removing the host from the registry`, which is impossible
here. R-PW9YW expects that `a host may have been reinstalled or its storage removed`, but covers rechecking images, not
letting go of them. `no path may forget a billed resource` (`environment/INTERNALS.md`) gives billing as its reason, and
a container image on the user's own machine is not billed. The review found no known-gap or accepted note in the
containers and recipes parts, the environment module's CONTRACT and INTERNALS, or by keyword in `spec-lore/HISTORY.md`.
The user docs (`containerized-sessions.md:38`) state the refusal without a way out.

Tests: `place_removal_and_retarget_name_all_referring_containers` and
`recipe_artifacts_keep_their_place_reachable_until_cleanup`, by their names and R-S6JK2's list, pin the refusal. The
review found none for a place that never answers again.

Verify: with a recipe holding a prepared image at a place whose commands all fail to connect, follow `remove_ssh_host`
and then recipe Delete; both refuse, and a repeat changes nothing. Fix: an explicit, warned choice to forget what
Farhelm recorded on a host that cannot be reached or is no longer the same machine, naming the containers and images it
stops tracking; and a sentence in R-S6JK2 for that case.

Confidence: confirmed from source, not observed in execution.

Possible cover: R-S6JK2 requires the refusal, 'Why: it keeps the route available for confirmed resource cleanup'. That
reason assumes a route that can work again, and the rule does not mention a host that is gone.
