+++
kind = "area"
scope = "Where a launch goes and what happens after Launch: host picker groups for New container/sandbox, folder resolution and check, default host, recents, remembered defaults only from user selections, hidden pending launcher, progress pill, navigating vs non-navigating completion"
+++

# Launcher: where a launch goes and what follows

This part covers where a launch goes (the Host picker's placement groups, the working directory, recent setups and
folders, the default host) and what happens once the user presses Launch: the hidden pending launcher, waking a host,
the progress pill and whether the new session opens. The launcher's layout, search and Enter rules are in the
launcher-composer part, launch templates and quick launch in the templates-quick-launch part, and the keyboard rule for
"the user has moved on" in the keyboard-focus part.

## Summary

**Placement**

- R-W2PMD: The Host picker lists ordinary hosts under Existing host and a New environment group offering New container
  (experimental) wherever it has a usable place and, once the hosts have arrived, New sandbox whatever its setup, tagged
  "needs setup" once the account has been read and has no API key or no readable SSH key.
- R-2D97P: New container shows Recipe and Container host (default: the last container host used while it is usable, else
  the first usable one); unusable-Podman hosts are disabled with a reason, and the note gives running work, host
  problems and checks priority. Show a current base incompatibility before build history or first-launch advice. Only
  promise readiness or a build for a known compatible recipe (ordering and read failures in detail). If the loaded
  catalog has no compatible base, explain what a recipe provides separately from the host note and link to Settings →
  Recipes. Repeat the link on a no-recipe launch refusal in that case.
- R-B0KFE: New sandbox shows Recipe with its built-snapshot and account prerequisites below; recipes the selected
  provider cannot support are disabled with a reason. Beside a supported recipe missing its snapshot, offer a separate
  billed Build snapshot or Retry action with Settings' prerequisites, shared progress, refusal and route to Recipes.
  Keep launch unavailable. Building never selects or launches a recipe. Use New container's guidance and refusal link
  when the loaded catalog has no compatible base (R-2D97P).
- R-RHA5A: Templates, Clone, quick launch and recent setups carry the recipe and place together; a missing recipe or
  removed place host makes that placement inapplicable.
- R-JWW47: The template editor offers placement through Runs on without checking readiness. It disables only recipes
  whose base the provider cannot run and existing hosts without a usable install identity (R-THHNS). A new environment
  cannot be saved without a recipe. In the launcher and template editor, an empty Recipe menu opens on one unavailable
  row giving the loading state, escaped read error or where to create the first recipe in Settings.

**The working directory**

- R-JH3ZF: The working directory is an existing directory on the target host, named by an absolute path or a `~` form
  (R-A9P49); relative paths are refused.
- R-A9P49: `~` and `~/<path>` resolve against the supervisor's own HOME (read once at supervisor start); without a
  usable HOME `~` is refused with a named error; `~<user>` is refused.
- R-4S0VS: `~` is expanded once, at creation, and the session stores the expanded absolute path.
- R-FB2G4: A fresh direct template launch defaults to `~` on the chosen host, including after a template changes hosts
  and when the result opens in New. Ordinary New uses the selected session's directory on that installation, else the
  newest plain-folder recent setup there, else `~`.
- R-QNDMB: Changing the host re-seeds a folder the user has not typed or picked in that draft; leaving a new environment
  first brings back the folder held before it, or loads the host's default when there was none; a recent-setups refresh
  never rewrites an open draft's folder.
- R-YE8RH: A remembered folder that does not exist is still prefilled, and the create is refused as for any missing
  folder.
- R-EJQPF: A folder taken from history or set by a template naming its host stays bound to that installation. If the
  host row changes installation, Launch refuses it with a fixed message until the host or folder is chosen again. New
  decides an untouched default again (detail). Save as template checks at opening, including while that default waits.
  It warns and refuses a mismatched pair until one field is unchecked or the user picks the host or folder again and
  reopens the panel. A Clone's own folder and one picked with Browse or typed are unbound (accepted, in detail).
- R-YX48Z: The helm itself refuses only a missing folder; a path existing on two installations may hold different work,
  which is why the launcher binds some folders to installations (R-EJQPF).
- R-YAFBF: The create form provides a directory picker and completer against the target host's filesystem.
- R-46T81: In New and Clone on an existing host, Browse shows progress, errors and one level beside editable Folder.
  Navigation leaves Folder alone (search and failed reads in detail). Use picks the resolved directory. Cancel discards
  only the browsing choice. Both return focus to Browse without launching. Show dot folders last. The supervisor gives
  other scanned folders priority before cutting the reply. Older supervisors may have omitted them.

**Recent setups and folders**

- R-5QZ93: The helm remembers bounded recent agent-launch setups and folders per target-install identity; a retargeted
  row cannot expose old history.
- R-Q6GC6: A recent row fills every saved choice and destination; Enter on its highlight from the empty field launches,
  unless filling the form drops a waiting template (R-4VP47) or the press would wake a host without meeting R-MQ2SJ; a
  query result only fills. After a recent setup fills the form, ignore any separate Enter or Launch click begun before
  the filled form appears.
- R-BMT37: Folder search uses the bounded history, never a recursive walk; browsing asks the supervisor for one bounded
  directory level.
- R-4KYS3: When a bounded scan skips child folders because their names aren't valid UTF-8, the supervisor reports the
  count encountered and a few bounded display-only examples with the listing. Browse shows them beside that level with
  advice to rename those folders. Other usable folders remain available within the listing limits. Older hosts may omit
  this diagnostic.
- R-CHJ9S: The Recent group appears in launcher results only when it has matches. Clicking a side-column setup keeps the
  previous filter while comparing setups against live history. Changing a filtered choice or placement, applying a
  template, picking a recent search result or resetting choices ends the comparison. Name and prompt edits keep it.
  Permission Undo restores it.
- R-ZW3TV: The folder field's dropdown lists up to eight recent folders and Home/Local home under Reset; typing filters
  by substring (details in detail).
- R-0XVZ2: Only arrow navigation highlights a folder entry; choosing fills the destination without launching; Local home
  also pins the local host.
- R-NE0C2: Escape closes the folder dropdown before the launcher; Tab, leaving the field, choosing or a submitting Enter
  close it (app switches leave it as it was); typing, Up/Down or clicking the focused field reopens it.
- R-N11FS: Managed-checkout mode has no folder dropdown.

**The folder check**

- R-S6C04: In plain-folder mode the launcher itself refuses an empty folder, a relative path and a `~<user>` path: it
  marks the field at once, says under it what to write instead, and refuses Launch, without asking a host or needing a
  connection.
- R-6S59J: In plain-folder mode on a connected host the launcher checks the folder 150 ms after edits stop and marks a
  missing or non-directory path.
- R-WEB5Y: The host folder check's warning is advisory and never disables Launch (a folder the launcher itself refuses
  does, R-S6C04); the supervisor still validates the folder at launch.
- R-E2B4V: The host folder check does not run for managed-checkout paths, on a disconnected host, or for a folder the
  launcher itself refuses (R-S6C04).
- R-X1DWV: Inconclusive folder-check answers (permission, timeout, busy) show no warning; stale answers for an earlier
  host, connection or path are discarded.

**The default host**

- R-8X97J: Fresh direct template launches default to the helm's own host. Ordinary New defaults to the open session's
  install by recorded identity, else the helm's own host.
- R-DVF7R: A host that never identified itself is compared by row id alone, so its replacement by another identity-less
  install goes unnoticed (accepted gap), except for the container templates and recent container setups of an unused
  container host (R-43XN2, R-9E7MH).
- R-WF938: When the open session owns an environment, New preselects its recipe and place for a new environment with
  that environment's home Folder default.

**While a launch is pending**

- R-S5F31: A submitted launch hides the launcher while pending; the user can work elsewhere, but that launcher stays
  busy, and neither it nor a waiting form opened meanwhile (R-G2CDR) sends a second launch.
- R-0762X: Launches and host-registry changes exclude each other; Suspend and Resume are not host-registry changes.
- R-ETMN8: The window disables and refuses Suspend, Resume and Stop and suspend on a host its pending launcher
  submission targets or is waking. Plain Replace and Restart do not block them.
- R-X9EF2: Launches on other hosts that the launcher does not send (an agent's, a plain Replace or Restart), and Suspend
  and Resume elsewhere, proceed during a pending launch; host-registry changes (R-0762X), a host's Retry, Sign in
  (R-9ZQ3Y) and Take over, and its reconnecting settings saves (R-9XYC5) wait for every launch this window sent, on any
  host (a plain Replace or Restart included, an agent's not); same-host launches follow availability and the lifecycle
  lock.
- R-04C7G: Required confirmations remain modal until the launch is submitted.
- R-1ZYR9: A refused launch or follow-up question restores the same launcher and draft if the user has not moved on;
  otherwise a notice offers it, distinguishing a failure from a pending question or incomplete quick launch. It names
  the source for Replace with and Restart with, or the name shown for New and Clone, when known. After acceptance, offer
  Copy on the failed session even without an editor or Resume. If creation is confirmed but the session is unidentified,
  return the launcher or offer it by notice for Copy. New keeps the copy available too (R-P62NG).
- R-G2CDR: A failed or questioned launch waiting for the user comes back, with its draft and error, through its notice
  or, whenever that action is available, through the same action on the same session (New, Clone, Replace with, Restart
  with); any other of these four opens a fresh form and keeps the waiting one. A quick launch, template pick, sequence
  prefix or Cmd+J that only a waiting New form holds back brings that form back and applies no template. While another
  launch is busy, a reopened form keeps its YOLO or billed-sandbox confirmation until cancelled or edited. Its launch
  answers are disabled with Launch's wait message. Cancel works. Once the other launch ends, the answers work again on a
  fresh press. Nothing launches by itself. The notice names the session of the newest form waiting behind it, when one
  is known, and says how many more wait. Open launcher and Dismiss act only on the launch the notice showed when the
  press began, or do nothing (detail).
- R-80E9X: Switching to a session on another host does not change a submitted launch's destination.
- R-AVZ5E: The acted-on session's progress, actions, terminal attachment and row outcome settle as soon as the reply
  arrives.

**Waking a host**

- R-MQ2SJ: In visible New and Clone, a press may wake an existing host only if the frame on screen when the press began
  showed that same installation needed waking. If a wake is needed but was not shown for that installation, keep the
  draft, show the current state and wait for a fresh press. An accepted launch keeps the launcher hidden through a host
  wake; after reconnect it sends its create (fresh checkouts get a new preview first).
- R-VQZWW: Busy retries and connection waiting share one 60-second budget, paused by an accepted Resume and the
  provider's Resuming phase.
- R-H7CQF: When the 60-second wait expires, the launcher returns with its draft and says why; a later connection cannot
  start the expired launch.

**Progress and completion**

- R-E733N: After about two seconds pending (from the press for a hidden quick launch unless it woke a host), a
  non-interactive pill shows status and elapsed seconds. Choose the preparation step and any resolved ordinary host once
  when the pill appears. After dispatch show Launching, Restarting or Replacing with the captured host and any session
  name. For a new environment with live provisioning progress, show its step, elapsed seconds and any waiting
  explanation instead, including places without a host. Announce the status, each new step and each new explanation
  once, never the seconds or a step's message.
- R-C6E1B: A successful New or Clone opens its session only if its launcher opening is current and the user has not
  moved on (R-8E0C9) since their last answer.
- R-W38DZ: A quick-launch naming dialog waiting behind another dialog checks the moved-on rule again before opening.
- R-9DXX9: A launch that opens its session uses ordinary sidebar selection (closing Hosts), and terminal reveal decides
  focus. New (including quick launch) and Clone also clear each sidebar filter that hides the opened session.
- R-PZA4M: When New (including quick launch) or Clone identifies the session without opening it, the session only joins
  the session list, where a filter or Hosts can hide it (R-KYPFG). Selection, focus, panels, menus and dialogs stay as
  they were, except an open session, group, marked-session or host menu whose items it changes (R-2805S).
- R-KYPFG: When New (including quick launch) or Clone identifies the session without opening it, a display-only "Started
  “name”" pill shows for about four seconds and keeps nothing busy. It adds "(hidden by current filter)" when the
  sidebar host or status filter hides the new row.
- R-T99SW: Replace and Replace with started in the app open the replacement only while their source remains selected;
  Restart with never navigates.

**What sets future defaults**

- R-0S4WZ: Only the user's explicit GUI selections in a successful request set the remembered permission mode and
  New-dialog recent setups; never host replies, Replace copies or agent creates.
- R-DA72H: A GUI choice is recorded for defaults only once its create succeeds; the host's success decides.

**Agent-requested launches**

- R-FEC0R: With workspace trust (automatic, or Grok's own `--trust` or `--trust-folder` in Custom flags) on an agent
  create, spawn or clone into an existing directory, the card and launch use one canonical target-host directory.
  Retargeting the alias cannot redirect it. An agent's Replace does this for every launch, with or without trust. It
  uses the old session's recorded directory and refuses before asking if its folder now resolves elsewhere. A session
  with no recorded directory uses what its folder resolves to now. In that case the card never promises that the
  checkout stays. For user starts of Claude (Farhelm), show a successful folder check's resolved path in the trust
  warning. Pin the directory before dispatch even without a result, refuse a mismatch with the displayed path and keep
  the source binding on plain Replace.

## Rules

### R-W2PMD: The Host picker's groups

**Host** lists ordinary hosts under **Existing host**. Its **New environment** group offers **New container**
(experimental) wherever it has a usable place. It always offers **New sandbox**, so that a user can find it before
setting up Tensorlake. The row is tagged **needs setup** once the account has been read and has no API key or no
readable SSH key (R-DHHS2 says what the launcher then shows). A failed read and a missing snapshot give no tag. Before
the hosts arrive the menu only says that they are loading (R-BN12N). Choosing an environment puts its name in the same
picker; choosing an existing host there leaves the new environment.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::new_sandbox_is_offered_whatever_its_setup,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::new_container_needs_a_usable_container_host,
test:crates/gui/farhelm-gui/src/launcher/environment_tests.rs::only_an_account_read_and_incomplete_tags_new_sandbox,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::new_sandbox_before_setup_keeps_the_draft_and_sends_nothing,
test:crates/gui/farhelm-gui/src/launcher/environment_tests.rs::choosing_a_host_leaves_the_environment, review

### R-2D97P: New container's fields

When the catalog lists no compatible base, explain what a recipe provides and offer **Open Settings → Recipes**. Keep
this separate from the host note. With no recipe chosen in that case, the launch refusal offers the same link. The menu
explains an empty or unread catalog as in R-JWW47.

New container shows Recipe and Container host, defaulting to the last container host used while it is usable, else the
first usable one. Hosts with unusable Podman are disabled with their reason. For a chosen recipe, show running work
there first and any host refusal once, preferring the host's own reason to the place's (R-CWJ7Q). Otherwise give that
refusal or an active host check priority. Without a status, report a failed build-status read or, only until the first
answer, that the status is being checked. Next, if the current base cannot run in a container (R-88WM4), say so instead
of showing build history, rebuild advice or a generic absence. If the recipe is loading, unreadable or missing, explain
that condition before promising anything about a build. For a supported recipe, use even a status retained across a
failed refresh. Give its reason (failed or interrupted build, incomplete preparation or stale image) before ready or
builds on first launch (R-0YRVA, R-CNX5B, R-1Q83D). If a successful read has no status there, say the host doesn't offer
the recipe. While no recipe is chosen, the note gives at most the host's reason. There is no note about a container host
that is no longer listed.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::new_container_shows_its_rows_with_unusable_hosts_disabled,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::new_container_defaults_to_the_last_container_host,
test:crates/gui/farhelm-gui/src/launcher/destination_rows.rs::the_default_place_is_the_last_used_while_offered_else_the_first,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::the_note_follows_the_recipe_place,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::the_current_base_takes_precedence_over_container_history,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::a_ready_place_needs_a_current_recipe,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::the_note_gives_a_running_preparation_before_why_the_host_is_unusable,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::the_note_says_when_the_recipe_changed_since_its_image_was_built,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::the_note_gives_the_reason_when_build_status_cannot_be_read,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::without_a_recipe_the_note_gives_only_the_hosts_reason,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::no_note_once_the_container_host_is_gone

### R-B0KFE: New sandbox's fields

Show the same empty catalog guidance, menu explanations and launch refusal link as New container (R-2D97P). A compatible
base without a snapshot still counts as compatible.

New sandbox shows Recipe and keeps its built-snapshot and account prerequisites below it. Recipes the selected provider
does not support are disabled with a reason.

Join matching ongoing work and refresh when it finishes. Never turn a stale Build into Rebuild. Keep the draft and let
accepted work finish if the launcher closes.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::sandbox_recipes_are_listed_with_their_mark_size_and_refusal,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::entering_new_sandbox_chooses_the_first_built_recipe_and_names_the_missing_key,
test:crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs::a_missing_snapshot_is_built_beside_its_recipe_without_touching_the_draft,
test:crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs::a_build_started_in_settings_is_the_launchers_too,
test:crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs::closing_the_launcher_leaves_the_build_running,
test:crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs::other_destinations_offer_no_snapshot_build, review

### R-RHA5A: Recipe and place travel together

enforced_by:
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::a_missing_recipe_or_removed_place_host_is_refused_with_nothing_applied,
test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::a_clone_whose_recipe_is_gone_keeps_it_unavailable,
test:crates/gui/farhelm-gui/src/launcher/environment_recents_tests.rs::a_taken_environment_setup_shows_and_sends_its_placement,
review

### R-JWW47: Placement in the template editor

In both the template editor and launcher, opening Recipe by keyboard or click with no options shows one unavailable row.
Explain that recipes are loading, show a read failure with its escaped error, or say there are no recipes yet and where
to create one in Settings.

The template editor offers the placement choices through **Runs on**. It does not check readiness: a host with unusable
Podman stays choosable with its reason, New sandbox always shows, and a recipe without a built snapshot is offered. Only
a recipe whose base the provider cannot run and a host under Existing host without a usable install identity (R-THHNS)
are disabled. Saving New container or New sandbox with no recipe chosen is refused with the reason; whether the recipe
is ready is still not checked. In a template, New container starts on the first container host, not the last one used.

Why: a template only names a recipe and place for later launches, which check readiness themselves.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::recipe_popup_distinguishes_pending_and_failed_reads,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::hosts_without_a_usable_identity_explain_why_and_ignore_clicks,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::an_unidentified_host_cannot_claim_a_recorded_identity,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::a_saved_mismatch_shows_the_isolated_host_name_and_reason,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::an_unknown_host_identity_is_kept_as_retained,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::empty_recipe_menu_explains_where_to_create_one,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::recipe_menu_preserves_catalog_read_state,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::entering_an_environment_chooses_its_first_recipe_and_place,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::retained_choices_and_an_unusable_only_host_stay_in_reach,
test:crates/gui/farhelm-gui/src/templates/fields_tests.rs::a_new_environment_needs_a_recipe_and_its_own_home, review

### R-JH3ZF: An existing directory, named absolutely

The working directory is an existing directory on the target host, named by an absolute path. The `~` forms of R-A9P49
are also accepted. Relative paths are not.

Why: a relative path would resolve against the supervisor process rather than the client, and would shift meaning across
supervisor restarts.

enforced_by: test:crates/farhelm/tests/e2e/session_lifecycle.rs::create_with_relative_cwd_is_rejected

### R-A9P49: How `~` resolves

`~` and `~/<path>` resolve against the home of the user running the supervisor on the target host: concretely, the
supervisor's own `HOME` environment, read once at supervisor start. A supervisor with no usable `HOME` refuses `~` with
an error naming that, rather than guessing from an account database. `~<user>` forms are refused.

enforced_by:
test:crates/farhelm/tests/e2e/session_lifecycle.rs::create_with_tilde_cwd_expands_against_the_supervisors_home,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::create_with_tilde_user_cwd_is_rejected,
test:crates/farhelm-supervisor/src/service/core.rs::tilde_expansion_covers_every_form

### R-4S0VS: `~` is expanded once

The expansion happens at creation and the session stores the expanded absolute path, so the anti-drift property of
absolute paths (R-JH3ZF) still holds.

enforced_by:
test:crates/farhelm/tests/e2e/session_lifecycle.rs::create_with_tilde_cwd_expands_against_the_supervisors_home,
test:crates/farhelm/tests/e2e/create_idempotency.rs::a_pending_tilde_create_retries_from_the_stored_expansion

### R-FB2G4: The prefilled folder

Each host expands `~` to its own home. A direct template launch (R-JAC03) needs no history to decide the folder. Neither
a change of open session while the templates load nor a late history reply changes that default.

Ordinary New counts the session open when its folder is decided. If that session is on another installation, only
plain-folder launches on the target installation count toward the fallback. A fresh managed checkout does not count.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::new_opens_beside_the_open_session,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_session_opened_after_the_press_does_not_move_a_quick_launch,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_sequence_back_to_the_pressed_sessions_host_starts_at_home,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::an_open_new_follows_a_session_opened_while_its_folder_waits,
test:crates/gui/farhelm-gui/src/launcher/folder_default_tests.rs::new_waits_for_the_hosts_last_folder_and_starts_there,
test:crates/gui/farhelm-gui/src/launcher/recents_tests.rs::the_remembered_folder_is_the_newest_plain_folder_launch,
test:crates/gui/farhelm-gui/src/launcher/folder_default_tests.rs::a_failed_history_read_settles_on_home

### R-QNDMB: Re-seeding the folder

Choosing New container or New sandbox sets the folder aside, and choosing an existing host brings it back. If that is a
different host, a folder the user has not typed or picked is then re-seeded, as on any host change. A form that opened
on a new environment (New beside an environment session, or Clone of one) has no folder to bring back until an existing
host has been chosen once. It gets the host's default folder (R-FB2G4), never the path inside the source's environment.
A Clone whose environment cannot be identified does not open on one, and keeps the session's directory.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/draft_tests.rs::a_host_change_reseeds_only_an_untouched_folder,
test:crates/gui/farhelm-gui/src/launcher/environment_tests.rs::leaving_an_environment_brings_back_the_hosts_folder,
test:crates/gui/farhelm-gui/src/launcher/folder_default_tests.rs::new_beside_a_sandbox_session_keeps_a_folder_typed_on_a_host,
test:crates/gui/farhelm-gui/src/launcher/folder_default_tests.rs::a_clone_of_a_sandbox_session_takes_the_hosts_default_on_a_host,
review

### R-YE8RH: A remembered folder that is gone

enforced_by: review

### R-EJQPF: A history folder stays on its installation

A folder the user took from a host's history (a recent setup, a saved folder), a folder set by a template that also
names an ordinary host (R-N5PTQ), and New's folder from the open session or the history stay bound to the installation
they came from. Switching to a managed checkout and back does not end that. Once that host row names another
installation, a folder the user took, or a template set this way, is refused at Launch with "This host now connects to a
different machine or Farhelm setup than the one that folder came from. Choose the host or folder again before
launching.", said under the host too, until the user chooses the host or a folder again. Save as template makes the same
check when it opens, and refuses to save the replacement host and the old folder together until the user unchecks one of
them, or chooses the host or a folder again and reopens it. While open, it keeps the host identity and folder it
captured. New's folder, while untouched, is not refused at Launch but decided again for the new installation; until that
is done, Save as template treats it like any other folder from the old one.

Accepted: some folders in New and Clone are bound to nothing: a Clone's own folder, one picked with Browse or typed, and
one from a template that names no host. Replace with and Restart with keep their session's folder and act only on that
session. If the host's entry comes to mean another machine while the launcher is open with such a folder, or while a
refused launch waits to be pressed again, because the user changed its destination or accepted a new identity (R-NEN0F),
Launch starts the agent at the same path on the new machine, if that folder exists there (R-YX48Z), and says nothing
about where the folder came from. Why: accepting a new machine keeps the entry one logical host (R-MXNY1).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/folder_default_tests.rs::a_recent_setups_folder_refuses_launch_on_a_retargeted_host,
test:crates/gui/farhelm-gui/src/launcher/folder_default_tests.rs::a_saved_folder_from_search_refuses_launch_on_a_retargeted_host,
test:crates/gui/farhelm-gui/src/launcher/folder_default_tests.rs::a_default_is_decided_again_on_a_retargeted_host,
test:crates/gui/farhelm-gui/src/launcher/draft_tests.rs::a_default_from_a_retargeted_installation_is_decided_again,
test:crates/gui/farhelm-gui/src/launcher/draft_tests.rs::picking_a_retargeted_host_releases_a_hidden_default,
test:crates/gui/farhelm-gui/src/launcher/folder_default_tests.rs::picking_the_host_again_allows_saving_a_pending_default,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::a_moved_folder_saves_only_apart_from_its_host,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::an_open_panel_keeps_the_installation_and_folder_it_offered,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::reopening_after_a_host_or_folder_pick_allows_both_fields,
test:crates/gui/farhelm-gui/src/launcher/draft_tests.rs::a_history_folder_stays_on_its_installation,
test:crates/gui/farhelm-gui/src/launcher/environment_tests.rs::a_history_folder_keeps_its_installation_through_an_environment,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::a_templates_folder_is_bound_to_the_host_it_names

### R-YX48Z: Why folders are bound to installations

A path that exists on both installations may hold different work, and the helm refuses only a missing one. The
installation binding of R-EJQPF is what guards against launching into the other installation's same-named path. Folders
that rule leaves unbound have no such guard (accepted there).

enforced_by: test:crates/farhelm/tests/e2e/session_lifecycle.rs::create_in_missing_directory_errors, review

### R-YAFBF: A directory picker on the target host

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/browse_tests.rs::browse_lists_one_level_and_taking_a_folder_chooses_it

### R-46T81: Browsing before choosing a folder

In New and Clone, Browse shows progress, failures and the current level beside Folder on an existing host with an
editable folder. Search’s **Browse this path** applies the typed path before browsing. Opening a parent or child leaves
Folder alone. If that read fails, identify the failed path and keep the previous level available. Use picks the current
resolved directory. Cancel discards only the browsing choice. Both return focus to Browse without launching.

Show folders whose names start with a dot last. The supervisor gives other folders priority among scanned entries before
cutting the reply. An older supervisor may have omitted them.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/browse_tests.rs::browse_lists_one_level_and_taking_a_folder_chooses_it,
test:crates/gui/farhelm-gui/src/launcher/browse_tests.rs::browse_this_path_from_search_sets_the_folder_and_browses_it,
test:crates/gui/farhelm-gui/src/launcher/browse_tests.rs::a_refused_child_keeps_the_last_level_usable,
test:crates/gui/farhelm-gui/src/launcher/browse_tests.rs::a_pending_read_holds_the_form_until_cancel,
test:crates/farhelm-supervisor/src/service/core/tests/browse.rs::sorted_scanned_candidates_apply_item_and_byte_limits

### R-5QZ93: Recent history per installation

The helm remembers bounded lists of successful agent-launch combinations and used folders per target-install identity. A
retargeted registry row cannot expose the replaced install's history.

enforced_by: test:crates/farhelm-helm/src/store.rs::retargeted_host_starts_with_empty_create_history,
test:crates/farhelm-helm/src/store.rs::create_history_evicts_by_creation_sequence_before_arrival_order

### R-Q6GC6: Using a recent setup

A recent row fills every saved choice and destination. Clicking it fills the form. When the empty command field's
keyboard highlight is on that row, Enter also launches it through the ordinary Launch path. If the wake check in R-MQ2SJ
fails, Enter fills the form and waits for a fresh press. If filling the form drops a waiting template, that Enter
launches nothing (R-4VP47). A query result for a recent setup fills the form without launching. Ignore any separate
launch press begun before the filled form appears, even if the tab and permissions stayed the same. Showing it before
mouse-up doesn't count. This leaves Enter on the empty field's highlighted recent free to launch in that same press
under the checks above.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::a_click_fills_and_enter_launches,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::recent_fills_wait_for_the_new_folder,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::launch_without_waits_for_the_recent_wrapper,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::recent_checkout_enter_across_suspension_fills_without_waking,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_suspended_recent_checkout_can_replace_a_new_environment_in_one_press,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::enter_on_a_recent_setup_that_drops_a_template_launches_nothing,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_recent_setup_from_search_fills_and_launches_nothing

### R-BMT37: No recursive folder search

Folder search in the launcher uses the bounded recent-folder history, not a recursive filesystem walk. Explicit browsing
asks the selected supervisor for one bounded directory level.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/browse_tests.rs::browse_lists_one_level_and_taking_a_folder_chooses_it, review

### R-4KYS3: Folders omitted from Browse

When a bounded scan skips child folders because their names aren't valid UTF-8, the supervisor reports the count
encountered and a few bounded display-only examples with the listing. Browse shows them beside that level with advice to
rename those folders. Other usable folders remain available within the listing limits. Older hosts may omit this
diagnostic.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/browse.rs::directory_browse_counts_only_scanned_invalid_folders,
test:crates/farhelm-supervisor/src/service/core/tests/browse.rs::directory_browse_budgets_escaped_examples_with_children,
test:crates/farhelm-supervisor/src/service/handlers.rs::directory_browse_reports_only_invalid_folder_names,
test:crates/farhelm-helm/src/sessions_tests.rs::a_browse_body_and_its_reply_decode_on_the_other_side,
test:crates/farhelm-proto/src/lib.rs::directory_listing_warning_is_optional_within_one_protocol_version,
test:crates/farhelm-helm/src/sessions_tests.rs::browse_directory_routes_to_the_named_host_and_preserves_its_reply,
test:crates/gui/farhelm-gui/src/launcher/browse_tests.rs::skipped_folders_belong_to_the_last_readable_level,
test:crates/gui/farhelm-gui/src/launcher/browse_tests.rs::skipped_folder_examples_are_bounded_and_never_choices

### R-CHJ9S: The Recent group shows only with matches

Clicking a recent setup fills and marks it without narrowing the other choices in the side column. Further clicks keep
the original filter. Changes to agent, registration, model, effort, permission, folder, repository, host, recipe or
place resume live filtering. A name or prompt edit keeps the filter. A template, a recent search pick or Reset choices
clears it. Permission Undo restores the previous filter along with the draft and mark. Always use current history so
withdrawn choices disappear immediately.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::recent_clicks_keep_the_original_choices,
test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::permission_undo_restores_recent_choices,
test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::an_empty_template_ends_a_recent_comparison, review

### R-ZW3TV: The folder dropdown

The editable folder field opens a grouped dropdown when the user moves to it. While it has focus and the list is closed,
a click in the field, Up or Down opens it again (R-NE0C2). The list has: up to eight remembered folders, newest first,
under "Recent", and "Home" (~ on this host) and "Local home" (~ on this machine) under "Reset". An untouched prefilled
field shows the newest eight; typing filters by case-insensitive substring. Long labels keep the path's end, with the
whole path accessible and shown on hover.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/folder_list_tests.rs::reopening_folder_and_switching_apps_keep_the_filter,
test:crates/gui/farhelm-gui/src/launcher/folder_list_tests.rs::focusing_the_folder_lists_recent_folders_and_resets,
test:crates/gui/farhelm-gui/src/launcher/folder_list_tests.rs::recent_folders_filter_only_typed_text_and_keep_eight,
test:crates/gui/farhelm-gui/src/launcher/folder_list_tests.rs::a_folder_nobody_typed_does_not_filter_the_next_list,
test:crates/gui/farhelm-gui/src/launcher/folder_list_tests.rs::labels_keep_the_end_without_splitting_an_escape,
test:crates/gui/farhelm-gui/src/launcher/folder_list_tests.rs::a_folder_heading_keeps_focus_and_a_cut_row_shows_its_full_path

### R-0XVZ2: Choosing a folder entry

Hover does not highlight an entry.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/folder_list_tests.rs::a_replaced_folder_loses_its_hover_help,
test:crates/gui/farhelm-gui/src/launcher/folder_list_tests.rs::enter_takes_a_highlighted_row_and_otherwise_launches,
test:crates/gui/farhelm-gui/src/launcher/folder_list_tests.rs::local_home_moves_and_marks_the_host_chosen, review

### R-NE0C2: Closing the folder dropdown

Escape closes an open folder dropdown first, then can close the launcher. Tab, leaving the field and choosing close the
list. Typing, Up, Down or a click in the focused field reopens it. Reopening on a click keeps the text and the filter,
leaves the caret where the click put it, and highlights nothing. Switching to another app is not leaving the field: an
open list stays open and keeps its highlight unless an update while away may have changed its rows, and a list closed
with Escape stays closed. Coming back to another control closes it. An Enter that submits a launch also closes the list,
whether the launch is accepted or refused, leaving a refused launch's controls reachable.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/folder_list_tests.rs::reopening_folder_and_switching_apps_keep_the_filter,
test:crates/gui/farhelm-gui/src/launcher/folder_list_tests.rs::new_history_while_away_drops_only_the_folder_highlight,
test:crates/gui/farhelm-gui/src/launcher/folder_list_tests.rs::escape_and_tab_close_the_list_first,
test:crates/gui/farhelm-gui/src/launcher/folder_list_tests.rs::a_held_escape_closes_one_list_and_keeps_the_launcher,
test:crates/gui/farhelm-gui/src/launcher/folder_list_tests.rs::typing_filters_reopens_and_drops_the_highlight, review

### R-N11FS: No folder dropdown for managed checkouts

enforced_by: review

### R-S6C04: Folders the launcher refuses itself

These are the spellings R-JH3ZF and R-A9P49 refuse on every host. The check waits while New's folder default is
undecided (R-XH3G1) and does not apply to a managed checkout or a new environment. The supervisor still refuses the same
paths for Browse, the command line and agents.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/folder_check_tests.rs::invalid_folder_edits_warn_without_checking_the_host,
test:crates/gui/farhelm-gui/src/launcher/request_tests.rs::invalid_folders_refuse_launch_before_create,
test:crates/farhelm-proto/src/launcher.rs::folder_paths_are_checked_as_typed,
test:crates/farhelm-supervisor/src/service/core.rs::browse_and_launch_refuse_relative_and_empty_folders_alike

### R-6S59J: The automatic folder check

In plain-folder mode on a connected host, the launcher checks the folder 150 ms after the host or path stops changing. A
missing folder, or a path that is not a directory, marks the field and says so underneath, naming the host. The check is
separate from explicit Browse.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/folder_check_tests.rs::a_missing_folder_is_said_under_the_field,
test:crates/gui/farhelm-gui/src/launcher/folder_check_tests.rs::a_folder_refusal_marks_the_field

### R-WEB5Y: The folder warning is advisory

enforced_by: review

### R-E2B4V: Where the folder check does not run

Managed-checkout mode, or a disconnected host, withdraws the host check: no check runs and none of its warnings shows.
R-S6C04's warning still shows on a disconnected host.

enforced_by: review

### R-X1DWV: Inconclusive and stale answers

Of the host's answers, only a missing folder or a non-directory produces a warning. Permission errors, timeouts, busy
hosts and other inconclusive answers show none. A folder-check answer is used for neither completing a check nor display
unless the host, raw path, target installation and connection are all still current.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/folder_check_tests.rs::an_inconclusive_answer_says_nothing,
test:crates/gui/farhelm-gui/src/launcher/folder_check_tests.rs::checks_are_serial_and_a_stale_answer_is_discarded

### R-8X97J: The default host

Only ordinary New looks at the open session for this default (R-JAC03). "The host of the currently open session" means
the install the user was looking at. A row retargeted or adopted onto a different install after the session was selected
falls back to the helm's own host rather than silently aiming the create at the successor. The comparison uses the
registry's recorded install identity. It is made when New opens. After that New keeps its host entry, also onto a new
identity and when a refused launch is pressed again (accepted, R-505C2).

enforced_by: test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::new_opens_beside_the_open_session,
test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::new_without_an_open_session_starts_on_the_helms_own_host,
test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::new_does_not_follow_a_retargeted_host_row

### R-DVF7R: Hosts without an identity

R-8X97J's comparison protects exactly the installs that have a recorded identity. The separate check of a container
host's machine and account (R-31EF2) covers only that host's container templates, recent container setups and place as
the last container host used.

Why: absent identities carry no continuity evidence in either direction.

enforced_by: test:crates/farhelm-helm/src/store.rs::moved_container_claims_disable_choices_at_full_sync, review

### R-WF938: New beside an environment session

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::new_beside_an_open_environment_session_preselects_its_recipe_and_place

### R-S5F31: The pending launcher hides and stays busy

This includes Restart with and Replace with. While the request is pending the user can switch sessions, type in their
terminals and act on other sessions. The same launcher cannot accept a second launch or be replaced with another draft.
Nor can a waiting form opened meanwhile launch, and a confirmation it holds stays as R-G2CDR says.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::launching_sends_one_create_and_hides_the_launcher,
test:crates/gui/farhelm-gui/src/launcher/pending_tests.rs::the_window_keeps_working_while_a_create_is_out,
test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::new_waits_for_a_pending_launch_and_then_brings_back_its_refusal,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_waiting_form_cannot_launch_over_a_busy_one,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_waiting_forms_yolo_answer_does_not_launch_over_a_busy_one,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::the_waiting_sandbox_question_stays_cancellable

### R-0762X: Launches and host-registry changes exclude each other

enforced_by: test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::launch_waits_for_a_host_change,
test:crates/gui/farhelm-gui/src/launcher/environment_launch_tests.rs::host_changes_wait_for_the_whole_environment_create,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::an_import_is_refused_during_a_launch_and_refuses_launches_while_it_runs,
test:crates/gui/farhelm-gui/src/hosts/uninstall/tests.rs::open_uninstall_dialogs_wait_for_a_launch_that_starts, review

### R-ETMN8: Suspend and Resume wait for the launch on their host

While a pending launcher submission targets or is waking a host, the window disables and refuses Suspend, Resume and
Stop and suspend there. This applies in Hosts, in an environment session's row menu and top bar, on the post-Stop
Suspend recovery button and in a container's Stop question. The marked bar and combined marked menu exclude that host
too. Recheck after activity reads, when rewording a bulk question and at dispatch. Other hosts remain available
(R-X9EF2).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::a_launch_during_the_read_excludes_its_host,
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::a_launch_holds_its_hosts_stop_and_suspend_answer,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::a_launch_elsewhere_does_not_hold_suspend, review

### R-X9EF2: What proceeds and what waits during a pending launch

The launcher itself sends one launch at a time, whatever the host (R-S5F31).

While a launch this window sent is pending (R-XTSRJ), these host controls are disabled and say to wait for that launch:
the host menu's Retry and the same action on the unavailable-session card (**Try now**), the host menu's Adopt, Take
over, Re-run, Uninstall, Remove or Delete, and a remote host's Update; Update and Update all in Hosts and in the
attention list, and its Always update; **Sign in** where it would retry the connection (R-9ZQ3Y); Remove in a refusal
dialog; and the confirming answer of an open uninstall question. Other host controls whose work waits for launches, such
as Add in Add host, the answers of an open setup or removal question and the reconnecting settings saves, stay available
and give the reason when pressed. The desktop app's check for its own update stays available (R-TSR6T). A control that
is unavailable for another reason keeps that reason.

enforced_by: test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::a_launch_elsewhere_does_not_hold_suspend,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::try_now_shares_retry_availability,
test:crates/gui/farhelm-gui/src/hosts/menu/tests.rs::commands_that_wait_for_a_launch_are_greyed_and_say_so,
test:crates/gui/farhelm-gui/src/hosts/menu/tests.rs::an_open_menu_follows_a_launch_that_starts_and_ends,
test:crates/gui/farhelm-gui/src/hosts/menu/tests.rs::commands_greyed_for_another_reason_do_not_blame_the_launch,
test:crates/gui/farhelm-gui/src/hosts/menu/tests.rs::the_apps_own_update_check_waits_for_no_launch,
test:crates/gui/farhelm-gui/src/hosts/uninstall/tests.rs::open_uninstall_dialogs_wait_for_a_launch_that_starts,
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::sign_in_says_what_it_waits_for_on_every_surface,
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::a_question_can_be_answered_during_a_launch,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::update_actions_wait_visibly_while_a_launch_is_in_flight,
test:crates/gui/farhelm-gui/src/hosts/update/tests.rs::update_all_with_nothing_to_update_does_not_blame_the_launch,
test:crates/gui/farhelm-gui/src/hosts/uninstall/tests.rs::an_enter_meant_for_the_greyed_remove_does_not_remove_the_host,
review

### R-04C7G: Confirmations stay modal until submission

The launcher hides only after submission.

enforced_by: review

### R-1ZYR9: A failure brings the launcher back

A refusal or follow-up question restores the same launcher with its draft if the user has not moved on since submitting
it. Otherwise a notice offers it. It names the original session for Replace with and Restart with, or a set session name
for New and Clone, escaped (R-07RYQ), and tells failed starts, replaces and restarts from pending questions and
incomplete quick launches. The launcher returns when the user opens that notice (R-JEQ5E).

If the host accepts the session but the agent fails to start, keep the first message only in desktop memory. Say whether
it was undelivered or might have reached the agent. Never resend it automatically.

If a completed environment launch or a partial Replace with confirms creation without identifying the new session,
return the form for Copy when there was a first message. Offer it by notice instead if the user moved on. New also
offers Copy after the form closes. Treat delivery as uncertain.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::an_accepted_launch_keeps_the_first_message_on_the_failure_card,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::waiting_forms_follow_the_source_title_until_it_disappears,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_refused_checkout_clone_names_only_the_shown_title,
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_refused_launch_brings_the_launcher_back_with_the_helms_words,
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_refusal_the_user_moved_on_from_waits_behind_a_notice

### R-G2CDR: An unopened launch notice comes back

A failed or questioned launch the user moved on from waits behind a notice (R-1ZYR9). A waiting form does not make any
of the four actions unavailable: the same action on the same session brings it back; any other of the four opens a fresh
form, and every waiting form is kept until it is opened or the connection to the helm resets. While another launch is
busy (R-S5F31) or a host change is in flight (R-0762X), the four actions are unavailable and only the notice brings a
form back, which cannot launch until that ends. A notice shows the newest form behind it. Open launcher opens the form
shown when the press began, even if another launch has since taken over the notice. It does nothing if that form is gone
or the notice has changed more than once since the press began. A Dismiss begun on an earlier form leaves the newer
notice up. Dismissing keeps the forms. A launcher a template prepared out of sight also waits behind the notice, as a
New form (R-680DB). R-BSNBS says when the Cmd+J list stays closed.

When a waiting form reopened while another launch is busy holds a pending YOLO or billed-sandbox confirmation, the
confirmation stays visible, its launch-starting answers are disabled with Launch's wait message, and Cancel works. The
answers are enabled again once the busy launch ends, so one click starts the session. Consent is never queued to launch
later. An edit of the form still takes the confirmation away, since it asked about the launch as it was.

A shared notice names the session of the newest waiting form behind it when one is known (R-1ZYR9), with a count when
more wait, and updates in place as each form is opened.

A template shortcut, a template or the Quick launch row picked in the quick switcher, the sequence prefix or Cmd+J used
on the page while a New form waits brings that form back as New does, whether or not its notice still shows. No template
is applied, since it would overwrite the draft the error is about. While a launch is busy, a host change is in flight,
or a dialog or menu is open, a shortcut cannot bring that form back (R-QC80N, R-BSNBS). A busy page shows a refusal for
the sequence prefix and takes the keys through Enter or Escape (R-NJ651). Enter on a template, the Quick launch row or
the New session row in the quick switcher, or on a template in the template list, while a launch is busy or a host
change is in flight leaves that list open and shows the reason (R-SETXJ). A waiting Clone, Replace with or Restart with
form does not hold these back.

Why: a fresh draft for the same session and action would hide the error the user has not seen, and another session's
form could replace the wrong session.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::open_launcher_keeps_the_form_shown_at_mouse_down,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::dismiss_leaves_a_newer_launch_notice_up,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::open_launcher_ignores_a_press_across_two_changes,
test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::new_waits_for_a_pending_launch_and_then_brings_back_its_refusal,
test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::clone_brings_back_a_refused_launch_waiting_behind_its_notice,
test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::a_waiting_new_form_holds_quick_launches_until_it_is_back,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::a_new_pick_while_the_launcher_is_busy_stays_open_and_says_why,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_press_brings_back_a_waiting_new_form,
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::the_prefix_brings_back_a_waiting_new_form,
test:crates/gui/farhelm-gui/src/templates/rows_tests.rs::a_switcher_pick_brings_back_a_waiting_new_form,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/template_list_tests.rs::the_chord_brings_back_a_waiting_new_form,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_with_never_opens_another_sessions_waiting_form,
test:crates/gui/farhelm-gui/src/main_view_tests.rs::only_a_new_waiting_form_reveals_the_notice,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::two_refused_forms_can_both_be_reached,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::open_launcher_takes_the_newest_waiting_form_first,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::two_kinds_of_launch_notice_each_open_their_own_form,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_dismissed_replace_with_form_stays_and_blocks_nothing,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_waiting_form_cannot_launch_over_a_busy_one,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_waiting_forms_yolo_answer_does_not_launch_over_a_busy_one,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::enter_keeps_the_waiting_yolo_question_until_an_edit,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_hidden_preparation_ending_releases_the_yolo_question,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::the_waiting_sandbox_question_stays_cancellable,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::the_waiting_sandbox_answer_needs_a_frame_after_a_run_ends,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_reset_drops_every_waiting_form,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::a_waiting_restart_with_comes_back_only_through_restart_with,
review

### R-80E9X: The destination is captured at submission

enforced_by: review

### R-AVZ5E: The acted-on session settles with the reply

The acted-on session is, for example, Restart with's or Replace with's source.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_timed_out_replace_with_settles_its_row_before_the_launcher_returns,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::a_timed_out_restart_with_settles_its_row_before_the_launcher_returns

### R-MQ2SJ: The launcher stays hidden through a wake

In visible New and Clone, a press may wake an existing host only if the frame on screen when the press began showed that
same installation needed waking. If a wake is needed but was not shown for that installation, keep the draft, show the
current state and wait for a fresh press. This includes Enter on a recent setup. Showing the new state while the mouse
button is down does not count. A connected host needs no extra press.

The wake is R-6J06Y's. Once the host reconnects, an existing-folder launch can send its create, and a fresh checkout
obtains its preview on the new connection before sending it.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_wake_uses_the_fresh_connection_and_the_unsuffixed_host_name,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::new_and_clone_wake_only_a_host_shown_asleep,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::an_awake_host_needs_one_press,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_shown_wake_does_not_cover_a_replacement_installation,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_connected_frame_retires_the_previous_wake,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_stale_press_cannot_wait_for_the_setup_read,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_yolo_answer_cannot_wake_a_host_shown_connected, review

### R-VQZWW: One 60-second budget

A checkout preview can finish after the minute once the host has connected.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_busy_wake_retries_then_fails_on_a_new_suspension,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_host_that_stays_busy_ends_the_launch_after_a_minute,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::waiting_on_an_accepted_resume_does_not_spend_the_busy_minute,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_504_before_the_provider_phase_keeps_the_launch_preparing,
review

### R-H7CQF: An expired wait

A failure of the launch's own Resume (R-6J06Y) ends the wait before the minute does, with the same return of the
launcher and its draft.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_folder_wake_releases_the_draft_after_the_connection_deadline,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_host_that_stays_busy_ends_the_launch_after_a_minute,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_wake_refusal_reveals_the_draft_without_a_create,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_late_checkout_connection_cannot_spend_the_expired_press

### R-E733N: The progress pill

Once the launch request has waited about two seconds, a small pill at the bottom of the window shows a spinner and a
status: Launching, Restarting or Replacing, the captured host's name and elapsed seconds (updated about once a second),
plus the session name when supplied.

A quick launch prepared out of sight counts both the delay and elapsed time from the press that started it while it
stays hidden. Once New has been shown, or after a host wake (R-EZK2T), count from sending the create. Choose the
preparation text once when the pill appears. Show **Preparing checkout** for a pending checkout preview and **Preparing
launch** otherwise. Include the host only if templates have resolved by then and the draft has no environment target.
Leave the session name for dispatch. Switch to Launching without restarting the clock. Announce each status once. A host
wake shows its own pill instead.

The pill takes neither focus nor pointer input. It disappears when the launcher returns or closes; replies handled
within the threshold show no pill. Assistive technology gets one polite announcement when the status appears, not one
for each elapsed second.

For a new environment, use the accepted run's progress (R-XVXMX, R-778KG). Expose the escaped step and explanation to
assistive technology without announcing every tick. Each step is announced once, and so is an explanation when it
appears. A step's message (R-XVXMX) is named for assistive technology but not announced, because an image build can
change it many times a minute.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_slow_launch_shows_its_progress_pill_after_two_seconds,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_slow_checkout_counts_from_the_quick_launch_press,
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_quick_reply_shows_no_progress_pill,
test:crates/gui/farhelm-gui/src/launcher/environment_launch_tests.rs::the_progress_pill_names_the_runs_step,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::the_pill_explains_a_sandboxs_preparation, review

### R-C6E1B: When a new session opens

A successful New or Clone opens its session only while the submitted launcher opening is still current and the user has
not moved on (R-8E0C9) since their last answer to it. Quick launches use their dispatch as that answer until a later
launcher answer. Waking the host, preparing the create and automatic selection after Delete do not reset or advance the
count.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_launch_the_user_waited_for_opens_its_session,
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_launch_the_user_moved_on_from_moves_nothing, review

### R-W38DZ: A waiting naming dialog checks again

enforced_by: review

### R-9DXX9: A navigating launch

New (including quick launch) and Clone clear only the filters that exclude the session they open. The host choice, the
status filter or both can change. Filters that already show the session stay.

enforced_by: test:crates/gui/farhelm-gui/src/session_list/filters/tests.rs::a_launch_keeps_each_filter_that_shows_it,
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_launch_on_another_host_keeps_the_status_filter,
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_launch_keeps_waiting_when_the_pushed_row_is_blocked,
test:crates/gui/farhelm-gui/src/launcher/pending_tests.rs::a_launchs_success_leaves_the_keyboard_in_the_session_switched_to,
review

### R-PZA4M: A launch that does not navigate

This applies to New (including quick launch) and Clone when the launch identifies the session. If it can't,
first-message recovery can reopen the launcher (R-1ZYR9).

The session joins the session list, where a filter or the Hosts panel can hide its row (R-KYPFG). The selected session
and its remembered selection stay as they were, and focus, panels, menus and dialogs stay as the user left them. Any
quick-launch naming dialog is skipped.

The exception is a session's sidebar menu opened while the launch was pending whose Clone or Replace with… gives that
launch as the reason it is unavailable. The text goes when the launch ends, so the menu closes (R-2805S) and returns
focus as when the user closes it. A group's menu closes the same way in the rare case that the new session brings
another group into view, which adds a Move item. So does the menu of a host that the launch creates or wakes, whose
commands change when the host's setup ends or it resumes, before the launch itself ends. The marked-session menu closes
too when the launch adds or removes one of its actions, such as Suspend on a host the launch held (R-ETMN8) or woke.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/pending_tests.rs::started_explains_a_filter_chosen_while_launching,
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_launch_the_user_moved_on_from_moves_nothing,
test:crates/gui/farhelm-gui/src/launcher/pending_tests.rs::the_window_keeps_working_while_a_create_is_out,
test:crates/gui/farhelm-gui/src/launcher/pending_tests.rs::a_session_menu_closes_when_the_launch_it_waits_for_ends,
test:crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs::suspend_returning_after_a_launch_closes_the_marked_menu,
review

### R-KYPFG: The Started pill

When New (including quick launch) or Clone identifies the session without opening it, the pill says **Started “name”
(hidden by current filter)** if the host or status filter excludes the session. Otherwise it says **Started “name”**,
even when Hosts covers the list. The report does not keep the launcher or its draft busy. New and shortcuts can start a
fresh launch immediately.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/pending_tests.rs::started_explains_a_filter_chosen_while_launching,
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_launch_that_does_not_open_reports_started,
test:crates/gui/farhelm-gui/src/launcher/pending_tests.rs::started_in_hosts_leaves_the_source_remembered_and_offers_no_action

### R-T99SW: Replace and Restart with navigation

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_with_opens_its_replacement_only_where_the_source_was_open,
review

### R-0S4WZ: Only the user's own selections teach defaults

Only what the user explicitly selects in the GUI may affect the GUI's future defaults and suggestions: the remembered
permission mode and the recent setups the New dialog offers. Each is recorded from the user's own selection in the
request that succeeded, never from what a host replies or lists. A supervisor's create reply, the settings plain Replace
or Replace as guarded instead copies from a listed row, and anything an agent creates do not qualify, because none of
them is a choice the user made in the GUI.

enforced_by: test:crates/farhelm-helm/src/store.rs::only_an_explicit_selection_shapes_history_and_remembered_defaults,
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_with_settings_copied_from_the_source_remembers_nothing,
test:crates/farhelm-helm/src/sessions_tests.rs::remembered_defaults_follow_the_submitted_launch_not_the_reply,
test:crates/farhelm-helm/src/sessions_tests.rs::an_agent_environment_create_updates_the_cache_without_teaching_history

### R-DA72H: Recorded only on success

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_successful_structured_launch_remembers_its_permissions_choice, review

### R-FEC0R: Trusted agent launches pin the canonical directory

This applies when Farhelm applies automatic workspace trust to an agent's Create, Spawn or Clone of a terminal Claude,
Claude (Farhelm), terminal Codex, Codex (Farhelm), Muse, Pi, Antigravity (TUI) or Grok Build session in an existing
directory: the helm asks the pinned target supervisor for the canonical directory, and the approval card and the launch
use that same path, so retargeting the original alias (for example a symlink) cannot redirect the launch while it waits
for Allow. It also applies, with the switch off, to a Grok Build launch whose Custom permission flags pass `--trust` or
`--trust-folder` themselves before any bare `--`, because Grok then trusts that directory for good (R-NGR7Y). For Claude
(Farhelm) the launcher names the resolved folder in the trust warning when the folder check succeeds. The helm resolves
the typed path on the destination before dispatch even if the check hasn't answered. It refuses a mismatch with the
displayed result. Plain Replace keeps the source's binding. For other agents the supervisor admits a user-initiated
launch's directory at launch as usual.

Why: retargeting the original alias cannot redirect the launch during the wait for Allow.

An agent's Replace pins the folder whatever the agent, launch kind or trust setting, because its card says that the
checkout stays. The helm resolves the old session's listed folder on its host and compares the result with the directory
recorded when that session was created. The card and the launch use that directory. Without a recorded one the card
doesn't say that a checkout stays.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::trusted_agent_create_and_clone_pin_a_plain_alias_before_approval,
test:crates/farhelm-helm/src/workspace_trust.rs::the_users_own_lasting_trust_flag_pins_the_folder_with_the_switch_off,
test:crates/farhelm-helm/src/agent_requests.rs::agent_replace_checks_the_saved_directory_before_approval,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::agent_replace_refuses_a_redirected_pinned_folder,
test:crates/farhelm-helm/src/sessions_tests.rs::claude_create_pins_the_folder_shown_in_the_launcher,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::claude_consent_counts_input_during_the_save
