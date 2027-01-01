+++
kind = "area"
scope = "Recipe catalog, bases per provider, recipe editor and list, snapshot build and lazy preparation, build-sandbox ownership, orphaned sandboxes list, recipe conversion on upgrade"
+++

# Environment recipes

This part covers recipes: the helm-wide catalog of environment descriptions under Settings → **Recipes**, what a recipe
holds, how its credentials reach hosts, the recipe list and editor, Tensorlake snapshot builds and prepared snapshots,
and the **Sandboxes not on this helm** list. Named credentials themselves are in the environments-credentials part,
sandbox sessions in the environments-sandbox-sessions part, container sessions in the environments-containers part and
Tensorlake hosts in the tensorlake-hosts part.

## Summary

**The recipe catalog**

- R-X0WAW: Recipes live in one helm-wide catalog under Settings → **Recipes** and describe both session environments and
  Tensorlake sandboxes added as hosts.
- R-BDE4P: A recipe has a base, optional Ubuntu packages, Claude Code and Codex auth choices, an optional named GitHub
  token and outbound tunnels. Tensorlake-capable bases require a valid size. A container-only recipe needs no size. It
  keeps any saved size for a later switch back. Podman ignores it.
- R-88WM4: Base support: managed Ubuntu works on both providers; Tensorlake image/snapshot bases are Tensorlake-only;
  container images are Podman-only and offer no snapshot build; unsupported recipes show disabled.
- R-SJ36M: Farhelm builds on every supported base, adding packages, Claude Code and Codex before saving the snapshot or
  image used for hosts or sessions.
- R-M101V: Recipe names are lowercase letters, digits and hyphens (start with a letter, no trailing hyphen, ≤32 chars)
  and never change; duplicates and deleting in-use recipes are refused. Before Delete, show known referencing hosts and
  how to find them in Hosts. This preview is advisory. Any host reference blocks deletion, including suspended and
  session-owned hosts. On an in-use refusal show every blocking host from that check.
- R-3PHWN: A recipe can have an editable display label, shown beside its name in the editor, the recipe list and every
  recipe choice (Add host, New sandbox, New container and the template editor). Labels may repeat and a blank one clears
  it. Only the name identifies a recipe, including in references and approvals. Labels travel with configuration
  transfer and never affect snapshots, images or existing hosts.
- R-W34RE: Size edits affect only hosts created afterwards, base and package edits only hosts created after the next
  snapshot build; tunnels and credential selections are read when a host connects or is set up.
- R-BXNWF: Upgrading drops old recipe-embedded tokens rather than importing them; the user re-enters them in
  Credentials.
- R-Q2B1R: Upgrading converts package-installing recipes to the Managed Ubuntu base (packages and built snapshot kept),
  and image/snapshot recipes to that base with no packages or snapshot.
- R-D499R: Converted image/snapshot recipes show No snapshot yet with Build snapshot (or keep a recorded build failure
  with Retry); adding a host builds first.
- R-FY4NE: Hosts already created from converted recipes keep running, reconnecting, suspending and deleting as before;
  rerunning their setup builds no snapshot.

**Endpoints, tunnels and credentials**

- R-M2496: Each recipe endpoint is a base URL plus an optional named API endpoint credential from Settings →
  Credentials.
- R-CNNSD: The endpoint picker offers None and endpoint-token names and keeps the choice across URL edits; an
  unavailable choice stays visible but cannot be saved.
- R-Q5RRJ: A recipe tunnel makes an environment loopback port reach a host and port as seen from the helm's machine. In
  both recipe editors keep the direction and field labels visible on filled rows. Show the 32-tunnel limit beside Add
  tunnel, which focuses the new Inside port. When Save finds an invalid field, name its row and field and bring it into
  view whenever showing the failed form (R-MBG7X).
- R-NHFCJ: Recipes store only credential names (tokens live in the credential catalog); missing or wrong-kind
  credentials and deleting an in-use credential are refused.
- R-XT92Q: Replacing a named token pushes it to hosts already using it (including connections being acquired); others
  get it before their next connection is usable.
- R-64NN4: Each host serializes credential deliveries and remembers successes per setting: unchanged reconnects do no
  file work, and a later failure does not undo an earlier success.
- R-JP9V3: A failed credential delivery leaves the connection usable, turns the host's status and mark amber (a blocking
  red phase keeps its red, R-X5SGW) with a bounded, control-escaped, secret-free reason, and retries only on next
  connection or replacement. While connected, Hosts details and the host menu explain that **Retry** reconnects and
  retries delivery. See detail for required command diagnostics and settings parse locations.
- R-GS2BM: Saving a replacement commits first, waits at most 20 seconds for delivery, and reports
  `Saved <credential>, but couldn't deliver to <host>: <reason>` for failed or late hosts.
- R-T5PPV: Ending a host's connected phase cancels its pending credential pushes before further transport work.

**The recipe list**

- R-7Y32C: The list shows each recipe's name, display label (R-3PHWN), supported providers, base, package and tunnel
  counts. The Tensorlake account (even without an API key or a supported base) and each eligible container host
  (R-JGP9G) have separate rows under the recipe, each with build status, readiness, any reason it is unavailable and the
  applicable build action (R-S3PE0, R-M56KF, R-VBYPY). A container host's row also shows when its software image was
  built and the agent versions recorded for it, beside any preparation time. When Rebuild is available for a container
  host, its help says it updates Claude Code, Codex and the recipe's packages.
- R-JGP9G: Which container hosts get a per-place line follows fixed conditions (buildable, artifacts, failure, work,
  availability, cleanup) (list in detail).
- R-S3PE0: A container host's Rebuild is disabled when the place is unavailable or the base cannot run there, with the
  reason in hover help.
- R-T3ZJC: Tensorlake snapshot status is shown separately in the recipe list.
- R-S2K5X: A failed recipe list refresh keeps the rows, says they may be out of date, and offers **Retry loading**.
- R-4H0W7: Settings groups related controls and rows in cards with row separators, putting actions like Refresh, New
  recipe and Add in group headings.

**The recipe editor**

- R-RK2HF: The editor keeps Name, Software, Tunnels, GitHub and Agents in separate cards. Show the separate Size card
  only for Tensorlake-capable bases. Keep valid size edits across switches. Otherwise restore the saved size or editable
  defaults when switching back (layout in detail).
- R-KRYVV: When shown, the editor's Size card is labelled **Tensorlake sandboxes only**.
- R-S9FHB: The editor's Software block offers managed Ubuntu, Tensorlake image and snapshot bases, and a container image
  with login user, each with its providers, plus packages.
- R-XSY62: A custom base must run systemd as init, allow passwordless sudo, be Ubuntu or Debian with apt, include bash,
  curl and git, and (for a custom container image) already contain the configured login user; the build checks these
  first. The editor lists these requirements. If the login user is missing, name the account and point to **Container
  login user**. Report a missing `/sbin/init` in a custom container image as missing systemd.
- R-M1AFN: Editor help explains that Farhelm installs Claude Code and Codex with their official installers and saves a
  snapshot or image at that place.
- R-H6N07: The recipe editor replaces the list in place; leaving it by its own Back or Cancel with unsaved changes asks
  whether to save, discard or keep editing, and closing Settings includes the draft in the dialog's unsaved-changes
  question, except while the recipe's Delete is out (R-NS0X3; a save in flight: R-DBKX9). During a Settings save
  (R-2743Q), an eligible footer Save stays busy and the leave question disables Save with a reason and opens on **Keep
  editing**. If a closing Save reaches the recipe, Discard waits for that write and the question closes with the editor
  on success. This does not affect the editor in Add host.
- R-TCEW9: Recipe Delete confirms in the pinned footer; in either unsaved-changes question, Keep editing leaves it open
  and a Save that starts removes it (R-2805S).
- R-KZRQX: If Podman reports no image for an interrupted capture, Delete asks again with **Delete anyway** and warns an
  image may still appear needing cleanup.
- R-VZESP: In Settings the recipe editor opens at its top with Back beside the title, and its actions sit in the pinned
  footer next to Close (details in detail).
- R-Y7AMH: Add host places its recipe editor's answers in its own pinned footer.
- R-XRPMG: The save-before-leaving question is centered over the dialog; keyboard navigation reaches the footer after
  the fields.
- R-NFSX3: In a very short window the whole framed recipe editor card scrolls when its header and footer cannot fit.

**Tensorlake snapshot builds**

- R-3SH20: For Tensorlake, every recipe supplies a built snapshot and, on first use, a prepared snapshot for new hosts
  or sessions.
- R-C9QCN: The UI calls recipe artifacts snapshots, never templates; "template" is reserved for launch templates.
- R-VBYPY: Saving a recipe never builds a snapshot; the list offers Build snapshot, Rebuild snapshot or Retry for the
  bases Tensorlake can run (R-M56KF), each needing a saved API key and Farhelm's registered SSH key.
- R-BVTTT: For a supported recipe missing its snapshot, New sandbox keeps selection disabled and offers a separate,
  explicitly invoked billed Build snapshot or Retry with the same checks, operation and status as Settings. Show the
  remedy when blocked. A build neither selects a target nor launches.
- R-M56KF: The recipe list shows a running or interrupted build and pending cleanup for every recipe; Tensorlake
  snapshot actions (Build snapshot, Rebuild snapshot and Retry) are available only for bases Tensorlake can run, and a
  container base's row says why it offers none (per-place container image Rebuild stays governed by R-7Y32C).
- R-045QW: One build per recipe runs at a time; a second click joins it, and different recipes build concurrently.
- R-ZK4YA: A build uses a billing builder sandbox `farhelm-build-<helm tag>-<recipe>` from the recipe's base and size,
  and stops at the first missing base requirement (steps in detail).
- R-1927H: While a build runs the recipe row names its step ("step 5 of 9") and, while the builder sandbox is being
  created or started, notes that this can take several minutes when Tensorlake is busy; afterwards it shows build time
  and agent versions, or, after a failure, the time it failed, the failed step and the reason with Retry.
- R-1Q83D: The recipe row warns when the base or packages changed since the build. For a Tensorlake-capable base it also
  warns when the disk is now smaller than the snapshot's. Before saving a smaller disk than the built snapshot needs,
  show both sizes and explain that new sandboxes require a compatible snapshot or a larger disk. After save, offer the
  explicit billed rebuild or retry in the recipe list. Surface the mismatch before new creation, including shortcuts,
  and check again after joining a build. For containers, each host's line and the launcher warn when the base or
  packages changed since that host's image was built (exceptions in detail), and launches keep using that image until a
  rebuild.
- R-9JRSS: A rebuild replaces the snapshot only once the new one is recorded, then deletes the old one; hosts already
  started from it keep running.
- R-ZT96Z: A failed build leaves the previous snapshot in use and deletes its builder and the builder's snapshots,
  except any snapshot a recipe on this helm uses as its base.
- R-0JKHE: Every builder and snapshot is recorded before anything else happens. The next build or recipe deletion cleans
  up leftovers, never helm startup. A snapshot a recipe on this helm uses as its base is kept (except the mid-build
  snapshot gap accepted in R-9ANMT). What the saved Tensorlake key cannot confirm stays recorded (detail). The row says
  when something awaits deletion.
- R-8T4SM: Changing a recipe's base keeps the built snapshot until a successful rebuild replaces it.
- R-9ANMT: Farhelm refuses to save a recipe that uses any recorded snapshot Farhelm built for a recipe (its own
  included) as its base (unrecorded builder and preparer snapshots and an accepted mid-build gap in detail).
- R-NEGBF: Sandbox cleanup checks for recipe saves on this helm before deleting each snapshot. A recipe saved first
  keeps its base. With no snapshots, skip the base check. If required recipe data is unreadable, stop and keep the
  cleanup listed for retry (columns in detail). While deletion is in flight or remembered as confirmed or unconfirmed,
  Farhelm refuses saves using that base, explains why and keeps the user's edits. Unrelated saves never wait for
  deletion. The helm remembers a limited number of outcomes until it restarts (conflicts and configuration import in
  detail).
- R-YTTP7: A sandbox at a recipe's build name is adopted only from an outstanding create request; a recorded sandbox ID
  permits cleaning up that sandbox alone.
- R-EVWJS: An unrelated sandbox at the build name and its snapshots are left alone; the build fails while the name stays
  occupied, and that sandbox is hidden from Sandboxes not on this helm while the recipe exists.
- R-JDKE0: Missing ownership records after an older installation or power loss leave the occupying sandbox needing
  explicit cleanup in Tensorlake (known gap).

**Deleting a recipe**

- R-G6YCY: Recipe deletion cancels builds and preparation, cleans old machines and obsolete snapshots first, and checks
  current Tensorlake snapshots without deleting them. Spare recipe bases during sandbox sweeps under R-NEGBF (recorded
  snapshots follow R-9ANMT's accepted mid-build gap). When no ordinary failure or recent create blocks cleanup, one
  Tensorlake warning names all entries no saved key can confirm and explains that they may still exist and cost money. A
  missing container image can require a separate confirmation (R-KZRQX). Recheck on confirmation and ask again about
  newly unconfirmed entries. Once cleanup can proceed and all required consent is present, delete reachable current
  snapshots without rechecking bases (R-9ANMT) before removing the recipe. Forget only entries still unconfirmed that
  the user agreed to forget. Cancel preserves usable current snapshots. On ordinary failure restore surviving current
  snapshots with their matching source, rechecking uncertain deletions as described below. Keep the recipe on failure or
  while a recent create may still appear, and name the providers with cleanup left.
- R-KF51V: A recipe deletion still running after 20 seconds says it carries on; a later failure keeps the recipe and
  logs the reason only to the helm's log.
- R-6ZTX0: Until a recipe deletion ends, saving or building that recipe is refused.

**Prepared snapshots**

- R-E4J94: Preparation takes a second filesystem snapshot on top of the built snapshot, with Farhelm's supervisor
  installed and its user unit enabled to start at boot; login-manager and lingering preparation comes first, and setup
  recovery on an existing sandbox repeats it (detail).
- R-B3VGA: A short-lived `farhelm-prepare-<helm tag>-<recipe>` sandbox with the confirmed recipe's CPUs and memory and
  the built snapshot's disk size does the preparing; it bills while preparing and has a 15-minute idle timeout if the
  helm stops.
- R-11K9E: Before taking the snapshot, preparation stops the supervisor without disabling its unit, removes its whole
  state directory, verifies that no supervisor database or other state remains, and empties `/etc/machine-id`.
- R-FBT5C: Each host started from a prepared snapshot creates its own supervisor identity; copied supervisor state is
  never reset or accepted.
- R-R541Y: One prepared snapshot is current per recipe; it is stale only when over 24 hours old, the helm's Farhelm
  version differs, or the built snapshot changed.
- R-17BB3: Preparation is lazy: the first new host or session needing a fresh prepared snapshot prepares it, and
  concurrent requests join that preparation.
- R-N4FQN: Saving a recipe prepares nothing; there is no Prepare button or background renewal, and Rebuild still
  rebuilds the software snapshot.
- R-TE2SD: Preparation records the new snapshot before retiring and deleting its predecessor, then terminates its
  preparer and deletes its other snapshots, except any snapshot a recipe on this helm uses as its base.
- R-YT976: Failed or interrupted preparation cleanup keeps ownership recorded; recipe deletion cancels and cleans both
  build and preparation.
- R-VY8PB: A failed preparation retains the previous prepared snapshot's record but never reuses a stale one.
- R-P2A7C: The recipe row shows preparation status below built-snapshot status: Ready (with age, version, 24-hour
  policy), preparing (with a note while creating or starting the preparer sandbox that this can take several minutes
  when Tensorlake is busy), stale reason, or failure (with how long ago it failed) or interruption with retry
  explanation. If the built snapshot exceeds the selected disk, show the disk blocker instead of promising readiness or
  automatic retry on the next creation.
- R-VSMGA: For a base Tensorlake cannot run, the row promises nothing: idle it shows only "not prepared", and failed or
  interrupted attempts carry no retry explanation.
- R-B47CD: An idle row qualifies readiness as "last checked"; the helm always checks freshness before reusing a prepared
  snapshot.

**Sandboxes not on this helm**

- R-HXMHF: Settings lists Sandboxes not on this helm: sandboxes with Farhelm's reserved host, session, build or prepare
  prefixes that nothing on this helm owns; a session-owned leftover with a host row stays in Hosts instead.
- R-JMSXK: The repository's test-sandbox namespace farhelm-sbx- and sandboxes without Farhelm's reserved prefixes never
  appear in the list.
- R-PQ18N: Each unowned sandbox shows its creation time when available, last known state and "from another helm" when
  its name carries another helm's tag. Carry the known origin and last known state into the Delete question.
- R-AGMPB: Delete asks plainly before terminating an unowned sandbox and deleting its snapshots except any serving as a
  recipe base on this helm. Start on Cancel, name the originating computer if known, give the last known state and warn
  that work may still be active elsewhere.
- R-7JSJ7: Farhelm never cleans up an unowned sandbox automatically.
- R-JGA4K: Unfinished cleanup stays listed with its error and Retry cleanup (even across reopening Settings) until it
  succeeds or the helm restarts; running cleanup shows Cleaning up….
- R-F17SX: When a read of the list or a Delete's answer takes away the Delete or Retry cleanup of a listed sandbox that
  has focus (or would get it back when a dialog or Delete question closes), or turns it into Cleaning up…, focus goes to
  the list's Refresh, never to another sandbox's Delete.
- R-DNXCK: After the Tensorlake API key changes, retrying an unfinished sandbox cleanup requires restoring the key that
  started it (known gap).
- R-R0GSG: With a saved API key the section stays visible even when empty, with a small Refresh beside its heading.
- R-NQXPW: A read shows Checking…; an empty success shows "None found · checked HH:MM" in the viewer's local time.
- R-XAR5F: If discovery fails, Settings shows "Could not refresh sandbox list" above the sandboxes an earlier discovery
  found and still updates cleanup rows.

## Rules

### R-X0WAW: One helm-wide catalog

Recipes belong to the helm. They describe the environments Farhelm creates for sessions and the Tensorlake sandboxes it
adds as ordinary hosts.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/recipe_tests.rs::recipes_draws_the_pushed_catalog_and_reads_only_the_account_when_shown,
review

### R-BDE4P: What a recipe holds

The size is CPUs, memory in GB and disk in GB, all whole numbers. Managed Ubuntu needs a size even if the user only
launches containers. Switching to a container image keeps any saved size for a later switch back.

enforced_by: test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::wire_shapes_are_tagged_and_saves_are_strict,
test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::sizes_are_bounded_and_non_zero,
test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::recipe_size_follows_base_support,
test:crates/farhelm-helm/src/store/config_bundle.rs::scrubbed_bundles_keep_optional_recipe_sizes

### R-88WM4: Which providers each base supports

- Managed Ubuntu supports both providers, using the tensorlake/ubuntu-systemd image for Tensorlake and a digest-pinned,
  fully qualified Ubuntu image for Podman.
- A Tensorlake image name or snapshot ID supports Tensorlake only.
- A container image reference and login user support Podman only.

Recipes unsupported for a provider remain visible but disabled, with a reason. A container base offers no snapshot build
(R-M56KF).

enforced_by:
test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::shared_bases_preserve_stored_tags_and_provider_compatibility,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::container_bases_are_refused_before_tensorlake_resource_work,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::an_incompatible_recipe_stays_visible_and_blocks_continue,
test:crates/gui/farhelm-gui/src/settings/recipe_tests.rs::container_bases_explain_their_provider_and_offer_no_tensorlake_build

### R-SJ36M: Every base is built on

The recipe's packages, Claude Code and Codex are added before the software snapshot or image is saved.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::all_bases_build_their_selected_source_and_record_the_layers

### R-M101V: Recipe names

A recipe's name is lowercase letters, digits and hyphens, starts with a letter, does not end with a hyphen, is at most
32 characters, and never changes; renaming means creating a new recipe. Creating a recipe under a name that exists is
refused rather than overwriting it, and deleting a recipe a host uses is refused.

A saved recipe's editor lists the hosts the app knows use it, and Delete's question says how many there are. That list
can lag, so it never takes Delete away or stands in for the helm's check. A refusal lists the hosts that check found,
including any the editor had not shown. If the editor closed before the refusal came, the recipe's row in the list names
them instead. All of these name a host as its row in Hosts does, because the user deletes the hosts there. A host the
app has not heard of yet goes by the name the helm sent. After the 20-second reply bound a refusal reaches only the
helm's log (R-KF51V), and deleting again shows why. The recipe editor never deletes a host or detaches it from the
recipe.

Why: hosts refer to their recipe by name, and a suspended host needs the recipe again when it resumes.

enforced_by: test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::recipe_names_follow_the_sandbox_name_grammar,
test:crates/farhelm-helm/src/environment/recipes_tests.rs::create_refuses_an_existing_name_and_invalid_input,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_recipe_in_use_cannot_be_deleted,
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::the_editor_lists_the_hosts_using_its_recipe_before_delete,
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::a_delete_refused_over_hosts_lists_every_one_of_them,
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::a_delete_refused_over_hosts_after_the_editor_closed_names_them_on_the_row,
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::a_long_list_of_hosts_scrolls_above_the_answers,
test:crates/gui/farhelm-gui/src/settings/recipe_editor_tests.rs::a_saved_recipes_name_is_fixed

### R-3PHWN: Recipe labels

The name always comes first and stays visible, so two recipes with the same label can still be told apart. A label can
be in any script. It is drawn like other host text (R-07RYQ), so a right-to-left label cannot move or hide the name or
the size beside it. Screens that refer to a recipe already in use (a host, an approval, a setup plan) show its name
alone, and a launch template stores only the name.

Why: a name can't change because hosts and launch templates refer to the recipe by it. A label gives the user something
they can reword without touching any of them.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/recipe_editor_tests.rs::a_saved_recipes_label_changes_and_shows_beside_its_name,
test:crates/gui/farhelm-gui/src/settings/recipes/draft_tests.rs::labels_reopen_change_and_clear,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::labeled_recipes_are_offered_with_their_names_and_sent_by_name,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::labeled_recipes_are_chosen_by_name,
test:crates/farhelm-helm/src/environment/recipes_tests.rs::labels_change_nothing_but_themselves,
test:crates/farhelm-helm/src/store/config_bundle.rs::bundles_carry_recipe_labels, review

### R-W34RE: When recipe edits take effect

Base and package edits take effect only after the next snapshot build.

enforced_by:
test:crates/farhelm-helm/src/environment/recipes_tests.rs::updates_write_the_spec_and_never_the_build_state,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::replacement_defers_recipe_edits_until_the_next_connection,
review

### R-BXNWF: Embedded tokens are dropped on upgrade

This applies on upgrade from a release whose recipes embedded tokens.

enforced_by:
test:crates/farhelm-helm/src/environment/recipes_tests.rs::schema_75_drops_embedded_tokens_and_preserves_recipe_and_build_state

### R-Q2B1R: Older recipes are converted on upgrade

Recipes that reused an image or snapshot become that base (image or snapshot) with no packages and no built snapshot.

enforced_by:
test:crates/farhelm-helm/src/environment/recipes_tests.rs::schema_78_migrates_all_recipe_sources_without_changing_build_state

### R-D499R: Converted recipes without a snapshot

A converted recipe whose earlier build failed or was cut short keeps that failure and offers **Retry**, the same build.

enforced_by: test:crates/gui/farhelm-gui/src/settings/recipe_tests.rs::snapshot_status_follows_the_build_state, review

### R-FY4NE: Hosts from converted recipes keep working

enforced_by: review

### R-M2496: Recipe endpoints

enforced_by: test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::endpoint_urls_and_credential_names_are_checked

### R-CNNSD: The endpoint picker

The picker offers None and endpoint-token names, None being an explicit choice, and keeps the selected name across URL
changes. It points to Settings → Credentials for entering or replacing values. An unavailable draft choice stays visible
until the user chooses another or None; it cannot be saved as a missing reference.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/recipes/draft_tests.rs::named_endpoint_selection_survives_origin_changes_and_can_be_removed,
test:crates/gui/farhelm-gui/src/settings/recipe_credential_tests.rs::a_missing_choice_stays_visible_until_another_is_chosen,
test:crates/gui/farhelm-gui/src/settings/recipe_credential_tests.rs::the_editor_says_where_credentials_are_added_and_that_it_keeps_names,
test:crates/farhelm-helm/src/environment/recipes_tests.rs::endpoint_references_survive_url_changes_and_track_replacements

### R-Q5RRJ: Recipe tunnels

enforced_by: test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::tunnels_are_checked,
test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::tunnel_errors_identify_the_input_and_keep_the_plain_message,
test:crates/gui/farhelm-gui/src/settings/recipe_editor_tests.rs::saving_a_recipe_reveals_the_renumbered_tunnel_port,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::leaving_add_host_reveals_the_invalid_recipe_tunnel,
review

### R-NHFCJ: Recipes hold credential names only

Endpoint tokens belong to the credential catalog. Create and update refuse missing or wrong-kind credentials; deleting a
credential a recipe uses is refused.

enforced_by:
test:crates/farhelm-helm/src/environment/recipes_tests.rs::missing_and_wrong_kind_references_are_refused_atomically,
test:crates/farhelm-helm/src/environment/recipes_tests.rs::recipe_reference_admission_and_credential_delete_have_one_winner,
test:crates/farhelm-helm/src/environment/recipes_tests.rs::tokens_never_appear_in_replies,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::delete_is_unavailable_while_a_recipe_uses_the_credential

### R-XT92Q: Replacements reach hosts already using them

This covers a named endpoint token or GitHub token. Pending recipe edits do not change a live connection's selections.

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::route_replacement_covers_the_hook_publication_gap_and_reports_failures,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::replacement_defers_recipe_edits_until_the_next_connection

### R-64NN4: Deliveries per host

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_failed_gh_setup_keeps_the_file_and_retries_only_the_unfinished_slot,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::unchanged_reconnect_uses_durable_stamps_without_remote_work

### R-JP9V3: A failed delivery

The reason shows in the host's details: non-secret preparation, check, and helper steps preserve bounded,
control-escaped command stderr and exit status, and settings parse failures report the structural error kind and
location without quoting file contents or secret values; steps that carry Farhelm-managed secret bytes never include
those secret values. The next connection or credential replacement retries; there is no periodic retry, timer or
separate retry worker. While the host is connected, Hosts details point to **Retry** in the host's menu without
displacing the update advice for a **Too new** host (R-15A3P). Both the details and the menu explain that this
reconnects and retries credential delivery. Other phases omit that advice and keep their own wording. In particular,
**Retry** after a failed deletion still retries deletion (R-G9KB0, R-9JJ4R).

A host whose phase already waits for someone to act (a protocol skew, an identity or ownership refusal, a duplicate, a
retired entry, a stopped environment, a failed delete) keeps that phase's red status and mark; the warning still shows
in its details and hover words.

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::backend_failures_leave_saved_values_and_safe_warnings,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::credential_delivery_warning_does_not_abort_tensorlake_setup,
test:crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs::a_red_phase_stays_red_beside_undelivered_credentials,
test:crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs::only_connected_hosts_suggest_retry_for_credentials,
test:crates/gui/farhelm-gui/src/hosts/menu/tests.rs::credential_retry_changes_close_the_menu,
test:crates/gui/farhelm-gui/src/hosts/menu/tests.rs::a_credential_warning_never_relabels_deletion, review

### R-GS2BM: Saving a replacement answers in bounded time

Saving a replacement commits its value first, then waits at most the helm's 20-second host reply bound, counted from the
start of the save and including lock waits, rather than the SSH timeout. The Credentials overview (R-JTP60) reports
`Saved <credential>, but couldn't deliver to <host>: <reason>` if delivery to a selected slot fails or can't start. On a
sandbox or container, a new file that is in place while an old temporary copy of it could not be removed counts as a
failure here, and the reason says the new file is in place (R-42X20). A host still being delivered to when the bound
passes is reported as not delivered because it did not answer in time, while its delivery carries on until it finishes
or meets the SSH timeout and shows its outcome only in the host's warning.

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::the_save_route_answers_at_the_reply_bound_while_a_host_is_held,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::github_setup_waits_for_copy_cleanup_on_install_and_rotation,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_stalled_copy_check_reports_the_confirmed_install,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_stalled_host_is_reported_at_the_reply_bound_while_its_delivery_carries_on,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::replacement_deadline_includes_waiting_for_the_host_lock,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::a_replacement_sends_only_the_secret_and_shows_the_hosts_it_did_not_reach,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::only_resolving_the_reported_credential_clears_its_warning

### R-T5PPV: Disconnecting cancels pending pushes

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::last_connection_lease_cancels_an_in_progress_push,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::an_old_lease_cannot_cancel_a_second_live_connection

### R-7Y32C: What the recipe list shows

Settings → Recipes owns the catalog and editor. Each container host's Rebuild applies to that host alone. The account
row shows snapshot status (R-T3ZJC) and explains a missing API key or an unsupported base even when there is no account
entry in the place list. A container host's preparation is renewed without reinstalling the agents, so its row keeps the
software image's build time and its recorded Claude Code and Codex versions beside the preparation time. A version that
was not recorded is left out. When Rebuild is available, its help says that it also updates Claude Code, Codex and the
recipe's packages (R-S3PE0 covers a disabled Rebuild).

enforced_by:
test:crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs::a_host_line_keeps_the_build_time_and_agent_versions_beside_preparation,
test:crates/gui/farhelm-gui/src/settings/recipe_tests.rs::summaries_follow_the_mockup,
test:crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs::account_actions_follow_the_pushed_place,
test:crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs::the_pushed_places_draw_a_line_per_container_place_with_its_hosts_name,
test:crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs::a_places_rebuild_is_accepted_under_the_recipes_key_and_the_push_shows_it_building

### R-JGP9G: Which container hosts get a line

- On a base shared by several providers, a container host gets a line once it can build there, has artifacts or a
  recorded failure there, or has running or interrupted work there.
- Container-only bases also show unavailable registered container hosts.
- After a host is removed, its row stays only while work is active there or resources still need cleanup.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs::the_pushed_places_draw_a_line_per_container_place_with_its_hosts_name,
review

### R-S3PE0: A disabled Rebuild says why

enforced_by:
test:crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs::an_unavailable_place_explains_its_disabled_rebuild

### R-T3ZJC: Tensorlake status has its own line

It is shown separately from the per-place container lines.

enforced_by: test:crates/gui/farhelm-gui/src/settings/recipe_tests.rs::the_snapshot_lines_are_named_by_their_place,
review

### R-S2K5X: A failed refresh

enforced_by:
test:crates/gui/farhelm-gui/src/settings/recipe_tests.rs::an_unreadable_catalog_keeps_the_rows_and_retry_loading_asks_again

### R-4H0W7: Cards in Settings

The Containers delete question opens inside the leftovers card.

enforced_by: review

### R-RK2HF: The editor's cards

The Name card also holds the optional display label (R-3PHWN). The software choices are a two-by-two grid. Each agent's
mark precedes the mode and fields for its credentials.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/recipe_editor_tests.rs::each_base_card_shows_its_fields_and_keeps_every_bases_text,
test:crates/gui/farhelm-gui/src/settings/recipes/draft_tests.rs::container_sizes_survive_base_changes_without_inventing_one,
review

### R-KRYVV: Size is Tensorlake-only

enforced_by: review

### R-S9FHB: The Software block

Ubuntu packages are offered for every base.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/recipe_editor_tests.rs::each_base_card_shows_its_fields_and_keeps_every_bases_text,
test:crates/gui/farhelm-gui/src/settings/recipes/draft_tests.rs::all_bases_reopen_with_their_packages

### R-XSY62: Custom base requirements

Beyond R-3DFEJ (a snapshot build checks for systemd init first): the custom-base note in the editor lists the full set
of requirements (systemd as init, passwordless sudo, Ubuntu or Debian with apt, bash, curl and git). For a container
image it also says that the login user must already exist in the image. The build checks all of them first and stops
naming the missing requirement. For a missing login user it names the account and points to **Container login user** in
the recipe. A custom container image without `/sbin/init` cannot start, so the build reports that failure as missing
systemd.

enforced_by:
test:crates/farhelm-helm/src/environment/podman/tests.rs::missing_init_reports_systemd_and_settles_only_an_absent_helper,
test:crates/farhelm-helm/src/tensorlake/build_script.rs::readiness_names_the_container_or_sandbox_that_failed,
test:crates/farhelm-helm/src/environment/podman/failure_tests.rs::only_a_silent_login_lookup_exit_two_names_the_missing_user,
test:crates/farhelm-helm/src/tensorlake/build_script.rs::readiness_refuses_the_first_missing_requirement,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::base_requirement_failures_stop_before_installing_and_keep_the_old_snapshot,
review

### R-M1AFN: The editor's install help

enforced_by: review

### R-H6N07: Leaving the editor

The editor replaces the list in place. Leaving it with unsaved changes by its own Back or Cancel asks whether to save,
discard or keep editing. Closing Settings includes the recipe draft in the dialog's unsaved-changes question. While the
recipe's Delete is out, the draft is left out of that question and does not hold Settings open. If the Delete fails
after Settings has closed, the edits are gone. Accepted, because the user has just agreed to delete the whole recipe
(R-NS0X3).

If a page or closing Save is running in Settings, the leave question explains why Save is unavailable. It opens on
**Keep editing** (R-YNKQ8) and enables Save again if the question is still open when the sequence ends. If the close
starts saving this recipe while the question is open, Discard becomes unavailable for the duration of that write
(R-DBKX9). Success removes the question with its editor (R-2805S).

enforced_by: test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::recipe_save_and_leave_wait_for_a_page_save,
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::the_leave_question_goes_with_the_recipe_saved_by_close,
test:crates/gui/farhelm-gui/src/settings/recipe_editor_tests.rs::new_recipe_opens_the_editor_in_place_and_back_returns_to_the_list,
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::every_way_out_asks_first_and_keep_editing_stays,
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::a_close_from_another_section_shows_recipes_first,
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::a_close_while_the_delete_is_out_closes_at_once

### R-TCEW9: Delete in the footer

Keep editing in either unsaved-changes question leaves an unanswered Delete confirmation open, and a Save that starts
takes it away (R-2805S's exception).

enforced_by:
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::delete_asks_then_deletes_under_the_recipes_key,
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::keep_editing_keeps_an_unanswered_delete_question,
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::the_leave_questions_save_takes_an_unanswered_delete_question_away,
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::a_close_save_takes_an_unanswered_delete_question_away

### R-KZRQX: Delete anyway

The footer asks again and offers **Delete anyway**; the question warns that an image could still appear on the container
host and need cleanup later.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::an_unconfirmed_recipe_capture_requires_delete_anyway

### R-VZESP: The editor in Settings

The editor opens scrolled to its top, with Back beside its title. Its actions sit in the pinned footer next to Close.
While the delete question is open it replaces that footer row. Refusals and progress stay visible above the footer.
Switching Settings sections hides the editor and its actions.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/recipe_editor_tests.rs::the_editor_opens_at_its_top_from_a_scrolled_list,
test:crates/gui/farhelm-gui/src/settings/recipe_editor_tests.rs::switching_sections_hides_the_answers_and_keeps_the_open_editor,
review

### R-Y7AMH: The editor in Add host

The editor's question rows go in Add host's own pinned footer.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::new_recipe_opens_the_editor_with_focus_in_name_and_pins_its_answers

### R-XRPMG: The leave question and Tab order

enforced_by:
test:crates/gui/farhelm-gui/src/settings/recipe_editor_tests.rs::tab_from_the_editors_fields_reaches_its_pinned_cancel_then_save,
review

### R-NFSX3: A very short window

Beyond R-45V35 (host dialogs scroll their whole card in a window too short for them): the recipe editor's framed card
follows the same rule.

enforced_by: review

### R-3SH20: Built and prepared snapshots

A prepared snapshot is the one new hosts or sessions start from.

enforced_by: test:crates/farhelm-helm/src/tensorlake/build_tests.rs::ensure_snapshot_joins_a_build_and_then_reuses_it,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::concurrent_consumers_join_and_fresh_reuse_creates_nothing

### R-C9QCN: Snapshots, not templates

enforced_by: review

### R-VBYPY: Saving never builds; the list offers builds

The recipe list offers **Build snapshot** while a recipe has none, **Rebuild snapshot** once it has one, and **Retry**
after a build failed or was cut short by the helm stopping.

Why: a build bills.

enforced_by:
test:crates/farhelm-helm/src/environment/recipes_tests.rs::updates_write_the_spec_and_never_the_build_state,
test:crates/gui/farhelm-gui/src/settings/recipe_tests.rs::snapshot_status_follows_the_build_state,
test:crates/gui/farhelm-gui/src/settings/recipe_tests.rs::without_an_api_key_build_is_unavailable_and_says_why,
test:crates/gui/farhelm-gui/src/settings/recipe_tests.rs::without_a_readable_ssh_key_build_is_unavailable_and_says_why,
test:crates/gui/farhelm-gui/src/settings/recipe_tests.rs::retry_replaces_a_snapshot_only_when_the_recipe_has_one,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::the_build_route_refuses_what_it_cannot_build_and_joins_a_running_build

### R-BVTTT: Building from New sandbox

The session launcher offers the build (R-X40DV, R-B0KFE); Settings → **Recipes** owns it. Saved recipes never build by
themselves (R-VBYPY), so a user who meets an unbuilt recipe in the launcher needs a way to build it there.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs::a_missing_snapshot_is_built_beside_its_recipe_without_touching_the_draft,
test:crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs::enter_builds_only_on_the_build_button,
test:crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs::a_failed_build_offers_retry_and_a_refusal_says_why,
test:crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs::a_blocked_build_leads_to_settings_and_notices_the_fix,
test:crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs::a_build_started_in_settings_is_the_launchers_too

### R-M56KF: Build state for every recipe

Adds to R-ZK4YA (a build uses a billing builder sandbox from the recipe's base and size). The list shows a running or
interrupted build and pending cleanup for every recipe. Managed Ubuntu, Tensorlake image and snapshot bases offer
Tensorlake's Build snapshot, Rebuild snapshot and Retry. A container base offers none of those Tensorlake snapshot
actions: its row warns that the base cannot run on Tensorlake, and the helm refuses a Tensorlake snapshot build for it
before any Tensorlake work. Per-place container image Rebuild on compatible container hosts stays governed by R-7Y32C
and R-S3PE0.

Why: a snapshot build runs on Tensorlake, which cannot run a container base.

enforced_by: test:crates/gui/farhelm-gui/src/settings/recipe_tests.rs::snapshot_status_follows_the_build_state,
test:crates/gui/farhelm-gui/src/settings/recipe_tests.rs::container_bases_explain_their_provider_and_offer_no_tensorlake_build,
test:crates/farhelm-helm/src/environment/podman/tests.rs::a_place_reports_unfinished_work_without_losing_the_previous_image,
test:crates/farhelm-helm/src/environment/podman/failure_tests.rs::rebuild_keeps_a_helper_record_until_it_publishes_both_images,
test:crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs::a_host_line_keeps_unfinished_work_beside_the_image_and_cleanup,
review

### R-045QW: One build per recipe

enforced_by: test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_second_start_joins_the_running_build,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::the_build_route_refuses_what_it_cannot_build_and_joins_a_running_build,
test:crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs::a_build_started_in_settings_is_the_launchers_too, review

### R-ZK4YA: What a build does

A build creates a builder sandbox named `farhelm-build-<helm tag>-<recipe>` from the recipe's base at the recipe's size;
it bills while it runs. The build then, in order:

1. refuses to go on unless systemd is the sandbox's init, passwordless sudo works, apt is available, and bash, curl and
   git exist, naming the first missing requirement;
2. installs the recipe's packages with apt;
3. installs Claude Code and Codex with their official installers, each downloaded completely over HTTPS before it runs;
4. links both onto every default `PATH`;
5. empties /etc/machine-id so each host gets its own;
6. takes a filesystem snapshot and waits until Tensorlake reports it completed;
7. records it;
8. terminates the builder and deletes the builder's other snapshots, except any snapshot a recipe on this helm uses as
   its base.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_build_records_its_snapshot_and_leaves_nothing_else_billing,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::builder_cleanup_keeps_a_base_on_success_and_failure,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::builder_names_fit_tensorlakes_rules_and_stay_out_of_the_harness_namespace,
test:crates/farhelm-helm/src/tensorlake/build_script.rs::readiness_refuses_the_first_missing_requirement,
test:crates/farhelm-helm/src/tensorlake/build_script.rs::agents_come_from_downloaded_official_installers,
test:crates/farhelm-helm/src/tensorlake/build_script.rs::readiness_requires_systemd_and_preparation_empties_the_machine_id,
review

### R-1927H: Build progress and outcome on the row

enforced_by: test:crates/gui/farhelm-gui/src/settings/recipe_tests.rs::snapshot_failure_shows_the_local_minute,
test:crates/gui/farhelm-gui/src/settings/recipe_tests.rs::only_the_running_builds_line_carries_the_pulse,
test:crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs::the_build_wait_note_lasts_until_the_sandbox_starts,
test:crates/gui/farhelm-gui/src/settings/recipe_tests.rs::snapshot_status_follows_the_build_state,
test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::build_status_is_tagged_and_steps_are_numbered_in_order

### R-1Q83D: Out-of-date and disk size warnings

Save never rebuilds, since a rebuild bills. The larger snapshot stays until a rebuild has succeeded, so after a failed
one a larger disk makes the recipe usable again at once. Add host builds only a missing snapshot, and refuses a disk too
small for the one it has before it registers a host, at Continue and again at Create. A rebuild that is still running
does not lift that refusal, nor a session launch's. Setup of a host that is already registered joins the rebuild instead
and checks its result. Existing hosts keep the disk they were made with.

A container host's warning also shows beside an old-image, unfinished-work or failure text. In the launcher an
unavailable host or running work takes its place. It is left out where the base cannot run in containers, and does not
suggest a rebuild while the host is unavailable or work on the recipe is running there.

Why: a host cannot start from a snapshot larger than its disk.

enforced_by: test:crates/gui/farhelm-gui/src/settings/recipe_tests.rs::snapshot_status_follows_the_build_state,
test:crates/gui/farhelm-gui/src/settings/recipe_editor_tests.rs::a_disk_smaller_than_the_snapshot_is_explained_before_save,
test:crates/gui/farhelm-gui/src/launcher/environment_tests.rs::a_snapshot_too_large_for_the_disk_refuses_a_new_sandbox,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::a_hidden_quick_launch_on_a_too_small_disk_shows_why,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::a_disk_smaller_than_the_snapshot_blocks_continue,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::an_add_probe_refuses_a_snapshot_too_large_for_the_recipes_disk,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::a_snapshot_that_outgrew_an_offered_plan_refuses_before_registration,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::recipe_session_refuses_oversized_snapshot_before_registration,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_rebuild_on_a_smaller_disk_is_joined_and_then_used,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_joined_build_too_large_for_the_new_disk_is_refused,
test:crates/gui/farhelm-gui/src/settings/recipe_tests.rs::a_too_large_snapshot_keeps_its_warning_without_an_api_key,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_failed_smaller_rebuild_keeps_the_old_snapshot_and_the_refusal,
test:crates/farhelm-helm/src/environment/podman/tests.rs::a_place_says_when_its_recipe_changed_since_the_image_was_built,
test:crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs::a_host_line_says_when_the_recipe_changed_since_its_image_was_built,
test:crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs::a_host_line_keeps_unfinished_work_beside_the_image_and_cleanup,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::the_note_says_when_the_recipe_changed_since_its_image_was_built

### R-9JRSS: Rebuilds replace safely

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_rebuild_deletes_the_old_snapshot_only_after_recording_the_new_one

### R-ZT96Z: A failed build

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::builder_cleanup_keeps_a_base_on_success_and_failure,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_failed_step_cleans_up_and_keeps_the_previous_snapshot

### R-0JKHE: Everything billed is recorded first

The next build or recipe deletion retries cleanup of recorded leftover machines and retired snapshots that the saved
Tensorlake key can confirm, sparing snapshots a recipe on this helm uses as its base (except the mid-build snapshot gap
accepted in R-9ANMT). A current snapshot kept or restored after a stopped deletion remains in use under R-G6YCY.

A build or preparation machine that this key cannot confirm stays recorded without stopping a build or preparation. So
does a request for one whose outcome is still unknown after 15 minutes, and so does a retired snapshot. Later builds and
the recipe's deletion try them again.

A builder or preparer snapshot kept only as a base still costs money. If no recipe records it as its own, Farhelm stops
tracking it when the machine is cleaned up and never deletes it later.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::builder_cleanup_keeps_a_base_on_success_and_failure,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::preparer_cleanup_keeps_a_base_on_success_and_failure,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::recovery_sweeps_a_recorded_builder_and_keeps_recorded_snapshots,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_retired_snapshot_that_cannot_be_deleted_stays_listed_and_is_retried,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_builder_found_by_name_is_recorded_before_it_is_terminated,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::a_leftover_of_another_account_is_set_aside_and_deleted_later,
review

### R-8T4SM: A base change keeps the snapshot

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::switching_to_an_image_keeps_the_snapshot_until_rebuilt,
test:crates/gui/farhelm-gui/src/settings/recipe_tests.rs::base_changes_keep_the_snapshot_and_build_actions

### R-9ANMT: Farhelm's own snapshots are not bases

This covers any recipe's current or retired snapshot.

A snapshot a builder or preparer took that no recipe records yet (it is still being completed, or the helm stopped
before recording it) can still be selected as a base until its cleanup claims it. Once saved, that cleanup spares it
like any other base (R-6982A).

Accepted gap: if the build or preparation records that snapshot as its own, a later rebuild, preparation or deletion of
that recipe deletes it without rechecking recipe bases. Copying an unfinished internal snapshot from Tensorlake for use
as a base is unsupported. Sparing recorded snapshots during retirement or deletion would leave untracked Tensorlake
charges.

Why: Farhelm deletes those snapshots when their recipe moves on.

enforced_by: test:crates/farhelm-helm/src/tensorlake/build_tests.rs::reusing_a_snapshot_farhelm_built_is_refused,
test:crates/farhelm-helm/src/environment/recipes_tests.rs::a_claimed_retired_snapshot_still_names_its_owner,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::builder_cleanup_keeps_a_base_on_success_and_failure,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::preparer_cleanup_keeps_a_base_on_success_and_failure

### R-NEGBF: Snapshot deletion and recipe saves

This covers every deletion of a sandbox that has a host entry (from Hosts, with its last session, or after a failed
launch), deleting a leftover under **Sandboxes not on this helm**, and automatic cleanup of temporary build and
preparation sandboxes. A sandbox without snapshots is cleaned up without checking recipes for bases. When it has
snapshots and any recipe's settings cannot be read (for a build or preparation sandbox, any recipe's settings or build
record), Farhelm deletes no further snapshot and keeps the host, leftover or machine listed for a retry.

A deletion Tensorlake definitely refused does not block later saves, unless an earlier attempt ended unconfirmed. A
conflict counts as unconfirmed because it can mean another deletion is under way. The helm remembers only a limited
number of finished deletions, and only until it restarts. Once forgotten, a deletion no longer blocks saves.

Configuration import bypasses this check. An import during a leftover's deletion can bring in a recipe based on a
snapshot that is then deleted. A host's or recipe's own cleanup already blocks the import (R-CC2S1).

enforced_by:
test:crates/farhelm-helm/src/tensorlake/snapshot_cleanup_tests.rs::each_snapshot_takes_its_turn_with_recipe_saves,
test:crates/farhelm-helm/src/tensorlake/snapshot_cleanup_tests.rs::interrupted_snapshot_deletions_refuse_saves_as_unconfirmed,
test:crates/farhelm-helm/src/tensorlake/snapshot_cleanup_tests.rs::snapshot_delete_answers_decide_which_bases_can_be_saved,
test:crates/farhelm-helm/src/tensorlake/snapshot_cleanup_tests.rs::cleanup_reads_only_the_recipe_columns_its_snapshots_need,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::recipe_session_task_publishes_success_and_cleans_a_connected_create_failure,
test:crates/gui/farhelm-gui/src/settings/recipe_editor_tests.rs::a_snapshot_deletion_refusal_keeps_the_edited_recipe,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::a_snapshot_deletion_refusal_keeps_the_new_recipe_in_add_host,
review

### R-YTTP7: What establishes ownership of a builder

A sandbox matching a recipe's build name is recovered (adopted) only from an outstanding create request. A build start
without either an outstanding create request or a recorded sandbox ID does not establish ownership.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_new_build_leaves_an_unrequested_same_name_sandbox_untouched,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::an_unreadable_create_reply_adopts_the_builder_by_name,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::sweeping_a_saved_builder_does_not_adopt_a_different_name_occupant,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::interrupted_preparation_requires_pending_create_for_name_recovery

### R-EVWJS: An unrelated sandbox at the build name

The sandbox stays hidden from **Sandboxes not on this helm** while the recipe exists, so it must finish or be removed in
Tensorlake before a retry can build.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_new_build_leaves_an_unrequested_same_name_sandbox_untouched,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::deleting_an_interrupted_start_leaves_an_unrequested_builder_untouched,
review

### R-JDKE0: Lost ownership records

Known gap: ordinary write durability is kept, with no extra durability measures, so a legacy row or a power loss that
loses both the recorded builder ID and the pending-create marker leaves the occupying sandbox needing the same explicit
cleanup in Tensorlake before a retry can build.

enforced_by: review

### R-G6YCY: Deleting a recipe cleans up first

Deleting a recipe cancels its running build and preparation. Spare recipe bases during build and preparation sandbox
sweeps under R-NEGBF. Deletion of recorded retired and current snapshots skips the base check, with the mid-build gap
accepted in R-9ANMT. If cleanup fails, name the provider or providers with work left and keep the recipe with the reason
for retry. Keep it too if a build or preparation sandbox requested within the last 15 minutes may still appear. For late
failures see R-KF51V.

Before deleting current Tensorlake snapshots, reconcile build and preparation machines, retry obsolete cleanup and check
both current snapshots without deleting them. When no ordinary failure or recent create blocks cleanup, one question
names every Tensorlake entry no saved key can confirm and warns that it may still exist and cost money. If the same
cleanup first discovers an absent container image requiring consent, ask about Tensorlake first. A previously recorded
absence can prompt separately before cleanup runs again (R-KZRQX).

Leave reachable current snapshots out of the question and intact on Cancel. Recheck on confirmation and ask again about
newly unconfirmed entries. Once cleanup can proceed and all required consent is present, delete reachable current
snapshots without rechecking recipe bases (R-9ANMT) before removing the recipe, whether or not another question was
needed. Forget only entries still unconfirmed that the user agreed to forget. An outage never leads to that question.

On ordinary failure, restore each undeleted current snapshot, restoring a prepared snapshot only with its surviving
built source. Recheck Tensorlake after a lost deletion reply. While the outcome remains unknown, retain the evidence
needed to settle it and report the uncertainty. A confirmed deletion cannot be undone. A crash or failed local write can
still leave reconciliation pending. The initial confirmation can already have cancelled work or removed obsolete
resources or container images.

enforced_by: test:crates/farhelm-helm/src/tensorlake/build_tests.rs::deleting_during_a_build_cancels_it_and_cleans_up,
test:crates/farhelm-helm/src/tensorlake/snapshot_cleanup_tests.rs::each_snapshot_takes_its_turn_with_recipe_saves,
test:crates/farhelm-helm/src/environment/podman/failure_tests.rs::recipe_delete_names_each_failed_provider,
test:crates/farhelm-helm/src/environment/recipes_tests.rs::final_recipe_delete_names_remaining_providers,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_pending_create_with_nothing_under_its_name_settles_only_after_the_window,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::the_store_refuses_to_forget_a_recipe_with_billed_resources,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::deleting_a_recipe_offers_everything_unconfirmed_at_once,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::an_ordinary_failure_of_a_recipe_delete_offers_nothing,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::a_machine_question_preserves_both_current_snapshots,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::a_snapshot_lookup_outage_overrides_the_machine_question,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::a_recent_preparation_keeps_the_pair_under_its_own_key,
test:crates/farhelm-helm/src/environment/podman/failure_tests.rs::recipe_delete_keeps_current_snapshots_until_both_questions_are_answered,
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::a_recipe_is_forgotten_only_with_the_entries_the_question_named

### R-KF51V: A slow recipe deletion

A deletion still going after 20 seconds (such as one waiting for a build sandbox Tensorlake has not finished creating)
says it carries on. The recipe leaves the list once it is deleted. If the deletion then fails, the recipe stays, its
reason reaches only the helm's log, and deleting it again shows why.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_delete_waiting_for_a_create_answers_at_the_reply_bound_and_finishes_after,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_delete_that_fails_after_its_reply_keeps_the_recipe_and_logs_why,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::a_delete_says_why_a_machine_is_left_within_its_reply_bound,
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::a_delete_that_carries_on_closes_the_editor_and_the_row_says_so

### R-6ZTX0: No saves or builds during a deletion

The helm refuses the recipe's save and Build with 409 while the deletion runs.

Why: so a save cannot be accepted and then lost with the row.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_delete_waiting_for_a_create_answers_at_the_reply_bound_and_finishes_after,
review

### R-E4J94: What preparation adds

Before installing the supervisor, preparation uses passwordless sudo to start the login manager and enable lingering for
the sandbox user; ordinary setup recovery on an existing sandbox still does this before inspection.

enforced_by:
test:crates/farhelm-helm/src/provisioning/snapshot_preparer.rs::installation_keeps_the_linger_established_by_sandbox_preparation,
review

### R-B3VGA: The preparer sandbox

enforced_by:
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::preparation_uses_source_disk_and_replacement_retains_current_snapshots,
review

### R-11K9E: No supervisor state in a prepared snapshot

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_backend.rs::snapshot_cleanup_preserves_boot_install_and_removes_whole_state,
test:crates/farhelm-helm/src/provisioning/tensorlake_backend.rs::snapshot_cleanup_refuses_unverified_state_or_boot,
test:crates/farhelm-helm/src/provisioning/tensorlake_backend.rs::snapshot_cleanup_refuses_dangling_state_link,
test:crates/farhelm-helm/src/provisioning/snapshot_preparer.rs::failed_verification_returns_no_install_facts, review

### R-FBT5C: Each host gets its own identity

The prepared snapshot carries no supervisor state, so each host started from it creates its own supervisor identity.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::copied_state_failure_prevents_checkpoint_and_keeps_previous_record,
review

### R-R541Y: When a prepared snapshot is stale

enforced_by:
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::freshness_has_exactly_three_reasons_and_a_strict_age_boundary

### R-17BB3: Lazy preparation

enforced_by:
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::concurrent_consumers_join_and_fresh_reuse_creates_nothing,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::an_older_waiter_joins_renewal_already_started_by_another_waiter

### R-N4FQN: Nothing prepares ahead of use

enforced_by: review

### R-TE2SD: Preparation replaces safely

enforced_by:
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::preparer_cleanup_keeps_a_base_on_success_and_failure,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::preparation_uses_source_disk_and_replacement_retains_current_snapshots,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::every_preparation_ownership_record_requires_cleanup

### R-YT976: Preparation cleanup

A failed or interrupted cleanup keeps ownership recorded for a later preparation or recipe deletion to finish.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::recipe_deletion_cancels_preparation_and_cleans_both_roles,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::failed_preparer_record_leaves_pending_ownership_for_delete

### R-VY8PB: A failed preparation

enforced_by:
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::copied_state_failure_prevents_checkpoint_and_keeps_previous_record,
review

### R-P2A7C: Preparation status on the row

The recipe row shows preparation below its built-snapshot status:

- when the snapshot fits, **Ready for new hosts and sessions** with age, Farhelm version and the 24-hour policy, in the
  positive tone;
- a pulsing current phase and step count while preparing, noting while creating or starting the preparer sandbox that
  the wait can take several minutes when Tensorlake is busy;
- the reason when stale;
- the failed phase and how long ago it failed (updated every 30 seconds, with a local timestamp if the clock is
  unavailable), or an interrupted attempt, with the explanation that the next new host or session retries when the
  snapshot fits;
- when it does not fit, both disk sizes and the two ways out (rebuild, or a larger disk) in place of ready, stale or
  not-yet-prepared.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs::preparation_failure_ages_and_falls_back_to_local_time,
test:crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs::prepared_status_reports_all_phases_and_lazy_recovery,
test:crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs::prepared_status_explains_each_helm_stale_reason,
test:crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs::a_disk_too_small_for_the_snapshot_is_never_called_ready,
test:crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs::a_running_preparation_pulses_until_the_section_is_hidden

### R-VSMGA: No promise where the base cannot run

No new host or session there can start from such a recipe.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs::a_recipe_the_place_cannot_run_is_never_promised_a_preparation

### R-B47CD: Readiness as last checked

The helm checks freshness before every reuse, regardless of what the row shows.

Why: the displayed age can advance without a new helm read.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs::prepared_status_keeps_readiness_last_checked_and_ages_display_only,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::freshness_has_exactly_three_reasons_and_a_strict_age_boundary

### R-HXMHF: The Sandboxes not on this helm list

The list holds sandboxes whose names begin with `farhelm-host-`, `farhelm-sess-`, `farhelm-build-` or `farhelm-prepare-`
and that no host, recipe build or recipe preparation on this helm owns. Unregistered sandbox-session leftovers are
discoverable there by their reserved prefix. A session-owned host left after an interrupted launch or a refused cleanup
is not listed there: with its host row it stays visible and manageable in Hosts, with no session membership evidence
needed.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/orphans.rs::list_excludes_local_owners_and_harness_and_marks_other_helms,
test:crates/farhelm-helm/src/tensorlake/orphans.rs::only_product_names_have_creator_tags, review

### R-JMSXK: What the list never shows

enforced_by:
test:crates/farhelm-helm/src/tensorlake/orphans.rs::list_excludes_local_owners_and_harness_and_marks_other_helms

### R-PQ18N: What each listed sandbox shows

The tag identifies a helm. It does not give the computer's name.

enforced_by: test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::rows_show_their_state_and_cleanup,
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::delete_warns_about_another_helms_sandbox,
test:crates/farhelm-helm/src/tensorlake/orphans.rs::list_excludes_local_owners_and_harness_and_marks_other_helms

### R-AGMPB: Deleting an unowned sandbox

Use the selected row's state. The last discovery cannot tell the user whether the sandbox is still in use.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::delete_warns_about_another_helms_sandbox,
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::delete_asks_sends_the_sandbox_and_reads_the_list_again,
test:crates/farhelm-helm/src/tensorlake/orphans.rs::deletion_sweeps_only_its_source_and_refuses_non_farhelm_names,
test:crates/farhelm-helm/src/tensorlake/orphans.rs::deletion_keeps_a_recipes_base_and_waits_for_recipes_it_can_read

### R-7JSJ7: Cleanup is only on request

Only the user's Delete or Retry cleanup cleans one up.

enforced_by: review

### R-JGA4K: Unfinished cleanup

Accepted gap: the cleanup's state is not kept across a helm restart.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/orphans.rs::unfinished_cleanup_is_listed_and_retried_after_the_sandbox_is_gone,
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::rows_show_their_state_and_cleanup

### R-F17SX: Focus when a listed sandbox goes

The same holds when a dialog over Settings or a Delete question has focus at that moment and closing it would have
returned focus to that button. A button that is still there keeps focus, also when its row moves (R-ZQ9X6).

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::focus_follows_a_sandbox_and_goes_to_refresh_when_it_is_gone,
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::delete_asks_sends_the_sandbox_and_reads_the_list_again

### R-DNXCK: A cleanup belongs to its API key

enforced_by:
test:crates/farhelm-helm/src/tensorlake/orphans.rs::unfinished_cleanup_is_listed_and_retried_after_the_sandbox_is_gone,
review

### R-R0GSG: The section with a saved key

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::a_saved_key_reads_the_list_which_says_when_it_found_none

### R-NQXPW: Reading the list

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::a_saved_key_reads_the_list_which_says_when_it_found_none

### R-XAR5F: When discovery fails

A sandbox being cleaned up appears once, with its cleanup state. Its row goes away as soon as the Delete's answer says
that cleanup finished. If cleanup outlives that answer, the row goes away the first time the list is read after cleanup
finishes, even if discovery is still unavailable. If no read showed the cleanup while it ran, the row stays until
discovery works again.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::discovery_failure_keeps_discoveries_and_reconciles_cleanup,
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::a_failed_read_keeps_the_rows_and_a_refresh_recovers
