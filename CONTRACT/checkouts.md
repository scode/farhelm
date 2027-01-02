+++
kind = "area"
scope = "Managed checkouts: concept and destination control, working-copy root and post-clone command, exact-path preview and naming, GitHub clone via repo cache, spares, recovery after interruption, repository suggestions, ownership limits, power-loss allowance"
+++

# Managed checkouts

A managed checkout is a repository clone Farhelm makes for a session. This part covers choosing one in the launcher,
where checkouts go and what runs in them, the exact-path preview and naming, the clone through the host's repository
cache, ready checkouts prepared ahead of time (spares), recovery after an interrupted create, repository suggestions,
and what Farhelm owns and does not defend. What happens after the last session leaves a checkout (the trash) is in the
checkouts-trash part.

## Summary

**The concept**

- R-CHMWY: A managed checkout is a repository clone Farhelm made for a session, as opposed to an ordinary directory the
  user supplied; "managed checkout" is its user-facing name.
- R-XZFKC: Interfaces do not assume GitHub is the only repository source: wherever a repository is selected or
  requested, its source is explicit (such as `gh:` or `--gh`).
- R-A06K5: A checkout request creates no branch or worktree workflow. Later session operations never infer one, even
  when a Git worktree elsewhere depends on the checkout.

**Checkout marks**

- R-DCGP6: Rows with a current checkout association show a branch glyph and the repository instead of the directory;
  compact rows put the glyph after the name.
- R-P3HF5: The checkout mark's tooltip names the repository and actual path; on an ordinary host it says the directory
  moves to the trash when its last session is deleted.
- R-HBSSH: On a session-owned sandbox or container, the checkout tooltip explains permanent removal on Delete.
- R-9P5YP: The session view shows the checkout mark beside its directory.
- R-ANVG2: Sessions using another session's checkout (or its subdirectories) carry the mark too; requesting a checkout
  at launch does not establish current membership.

**Choosing a checkout in the launcher**

- R-XAFRE: The launcher and template editor share one segmented destination control: folder (folder glyph) or managed
  checkout (branch glyph).
- R-A5CD9: Selecting managed checkout reveals a repository field and explains the directory's lifetime. Clicking into
  the focused field or pressing Up or Down reopens its closed suggestions; leaving the field closes them, but switching
  apps does not (detail).
- R-9T3AG: Empty, invalid or unselected repository input cannot launch, and never falls back to a previous folder.
- R-R5P4D: Choosing a repository suggestion, or `gh:owner/repo` in the composer, explicitly requests a new checkout on
  the selected host, for both launch kinds.
- R-CPPQK: Selecting a folder or editing the ordinary directory returns to an existing-directory launch without changing
  the agent choice.
- R-KBF6F: In managed-checkout mode the Folder line shows the preview's effective path read-only, or a pending or error
  state while no path is available.
- R-RQJD1: The folder segment deliberately leaves checkout mode and restores the prior editable path, Browse and recent
  folders.
- R-H68JG: Typing into the checkout path cannot turn a managed checkout into an existing-folder launch.

**Clone, Replace with and the command line**

- R-KEN4X: Clone of a managed-checkout session starts on a new checkout of that repository, preferring current
  association over launch provenance; subdirectory sources clone to the top level.
- R-ZBF54: Clone of other sessions and plain Replace start from the source's actual directory, except that a Clone that
  opens on a new environment starts in its home; a Clone of a session without a managed checkout needs an explicit
  repository, saved setup or template to use a checkout.
- R-J31VM: Replace with keeps the source's directory and cannot choose a managed checkout; when the directory is in one,
  the launcher marks and names it and says the replacement keeps working in it.
- R-06X43: For a session on an ordinary host, `farhelm agent clone` keeps its existing-directory behavior; a clone of a
  sandbox or container session starts in its new environment instead (R-PQX7A).

**Checkout folder and post-clone command**

- R-5NQ1W: The helm owns the working-copy root and optional post-clone command, set globally with per-host overrides.
- R-04S18: A session's own sandbox or container uses its configured checkout folder (home as fallback) with no setup
  needed; installed hosts need a configured folder.
- R-CNYS2: Default folder and all-hosts post-clone command are set in Settings → Checkouts or the CLI; per-host folders
  in host settings; per-host post-clone overrides are CLI-only.
- R-78J8P: The default checkout folder is resolved at launch, never copied into a host when it is added.
- R-GG4C8: Checkout Settings save each field explicitly, show a refusal's reason, clear on all-whitespace save (the
  command keeps all other spacing and newlines), show a disabled command as empty, and never rewrite stored values on
  open.
- R-8AK1X: Configuration replies the GUI reads may hold the default folder, a host's own folder and the all-hosts
  command, never per-host command overrides.
- R-1NYXP: A missing checkout root and its parents are created on the target host at the first checkout with the
  ordinary umask; configuration and preview create nothing.
- R-B9MTB: Root paths: symlink ancestors resolve canonically; unresolved `..` in a missing suffix, dangling symlinks, a
  path in or below one of Farhelm's trash or ready-checkout folders and a resolution changed since preview are refused;
  `~` expands on the host.
- R-6ZYVA: Clearing a per-host override restores inheritance; an empty post-clone override explicitly disables the
  inherited command.
- R-M0BRM: A retry keeps the accepted checkout configuration. Current folder trust and enablement can still prevent a
  Claude (Farhelm) start (R-83Q6H, R-VMD4Q).

**Setting up the folder from the launcher**

- R-HMS9P: When the installed host has no checkout folder in effect, the managed-checkout destination offers an
  explicit-save folder field that sets the default.
- R-V8TGG: A refused launcher folder save keeps the edit for correction and reloads the stored folder under R-C4076.
  Keep the draft and any changed default available together even when setup ends.
- R-S17GV: A successful save, a reload finding a different folder, or closing Settings while setup is needed rechecks
  setup and refreshes the preview in place; a refusal stays visible even if the field goes away.
- R-395MX: Selecting a repository before folder setup does not hide the setup field.
- R-HFWQP: A host with its own checkout folder keeps it and is never offered launcher folder setup.
- R-PDMY7: The template editor keeps its ordinary destination control, without the folder setup field.

**Preview and naming**

- R-2FHV4: Before Launch is available, the composer shows the exact host and path of a managed checkout (exceptions:
  R-Q2JT9, R-97RXT, R-K1GXQ).
- R-Q2JT9: On a verified host that offers Resume, a fresh GitHub checkout says the folder is picked when the host is
  ready; one press wakes it, previews and creates (visible New and Clone require the wake shown at press time, R-MQ2SJ).
  Without a verified installation, Folder explains why no checkout can be created; an already-read recent checkout setup
  survives the installation suspending (details).
- R-97RXT: Marking a template ⚡ or giving it a number key is consent to its managed-checkout destination: it previews
  and launches without showing the path first.
- R-K1GXQ: A recipe-target launch's recipe, place, repository and naming are accepted up front; after connecting, the
  helm previews on the new installation without a second confirmation.
- R-XQPXE: A recipe-target destination conflict before acceptance fails the launch, cleans up the environment and shows
  "Not launched."; on an existing host a lost race re-shows New.
- R-QHP63: A launch waiting for its managed-checkout preview starts nothing if the preview fails or something it depends
  on changes (a numbered name out of sight excepted, in detail), and the launcher shows a refusal alert with the reason;
  a later press of Launch that is refused ends it too, and shows its own reason instead; if the user's own edit canceled
  it, a plain line says so, unless that edit was itself a press of Launch that shows its own result (detail).
- R-0BJ2W: A recipe-target launch validates the display title and first checkout directory name before starting the
  environment.
- R-7WKAX: A checkout preview creates no directory and reserves nothing.
- R-784JA: An unnamed checkout gets the lowest free positive `repo-N` as directory and title; naming it after quick
  launch changes only the title.
- R-E5V41: An explicit title keeps its display spelling while the path is `repo-` plus its lowercase ASCII slug
  (details).
- R-K7H20: Empty slugs, components over 200 bytes, and paths too long to archive later are refused (limits in detail).
- R-GMNHA: Existing files, directories and symlinks all occupy a checkout name.
- R-3AJV4: If another create wins the displayed path, Launch reports the conflict and re-previews, never auto-submitting
  or picking another directory; typed and fixed names get no suffix.
- R-M7QSN: A template base name takes the first free candidate from the base through `-2` to `-50`. A new base or a
  switch from an exact name starts a fresh preview. Reapplying the same numbered base on the same host and repository
  keeps its number. Past the cap the conflict shows, and a lost race needs another Launch click.
- R-YVWZJ: Clone into the source's repository defaults an untouched copied title to `<title>-clone`, then the lowest
  free `-clone-N` (N ≥ 2); editing the name disables suffixes.
- R-42FHY: Clone into a different repository, or of a source with no repository, ignores an untouched copied title, and
  an empty source title stays unnamed: the session gets the lowest free `repo-N`.
- R-W6DDZ: Whenever a checkout launch is unnamed, the name field shows the `repo-N` it will get as placeholder text.
- R-6F4CH: In Clone, choosing an existing folder again restores the source's directory and title, except that a new
  environment gives its home, and an existing host gives its default folder when the host was changed or the Clone
  opened on a new environment; choosing the source repository again restores the default name unless edited.

**The repository and the clone**

- R-V4HG8: Repository input is a GitHub owner/repository pair with a fixed grammar (no URL, branch or shell fragment);
  identity is lowercase (grammar in detail).
- R-TJCEE: The clone uses the constructed HTTPS GitHub URL with the target user's ordinary Git credentials, or, when a
  GitHub token is chosen for the host, with that token instead (R-AJ5AV); the token reaches it only as `GH_TOKEN`
  (R-865TB).
- R-V7A8S: On the ordinary clone path, the clone stage refreshes a per-host repository cache under the supervisor's
  state directory, then clones from GitHub using it. Caches unused over 30 days go at startup and in a roughly daily
  sweep. The daily sweep skips busy repositories, including those whose attempt has been pending for less than a day. A
  host's caches can be cleared from Settings.
- R-BH3YR: Concurrent checkouts of the same repository take turns on the cache.
- R-T14D8: Every checkout is independent: its origin stays the GitHub URL and removing the cache cannot break it.
- R-HQ05T: A cache failure fails the clone stage with the cache path in the error; there is no fallback to cloning
  without the cache.
- R-20EX4: Cache refresh, clone, configured post-clone command and agent run in that order in the session terminal (for
  a directly integrated agent, non-interactively with a quiet cache fetch and output shown as notices in the bounded
  transcript while starting and on failure, and hidden once the agent is ready); a failed stage stops later stages and
  keeps partial content.
- R-JVGRK: A checkout never runs a post-clone command that was not configured in Farhelm's checkout settings.
- R-EFW47: Farhelm disables automatic Git gc and maintenance for the Git commands a launch waits on; this command-local
  policy does not change the user's later Git commands or the configured post-clone command.
- R-B63VS: An explicit GitHub checkout request authorizes the cache refresh, clone and configured post-clone command, or
  updating an earlier independent clone.

**Ready checkouts (spares)**

- R-EPYQH: With Keep a checkout ready for faster launches on (default), a managed-checkout create may take a complete
  independent clone prepared earlier for that repository and host.
- R-YM25R: Spares live in the reserved hidden `<checkout root>/.farhelm-spares/<owner>/<repository>`; checkout naming
  treats that name as occupied.
- R-JC0B6: Each create freezes the spare switch and checkout root together with its post-clone command.
- R-P0G71: Taking a spare keeps the allocated directory's identity, fetches visibly in the terminal, moves the contents
  in and fast-forwards; the terminal says an earlier checkout is being updated (for a directly integrated agent, the
  fetch and fast-forward run non-interactively and quietly so ref lists and diffstats do not clutter startup notices,
  while the update line and any Git errors still show as notices while starting and on failure and hide once the agent
  is ready).
- R-ENNYF: With a spare, the post-clone command and agent still run only at launch in the final directory; any trust
  edit belongs to that agent's launch.
- R-DJZYG: A spare-based checkout visibly differs from a fresh clone: reflog, `FETCH_HEAD`/`ORIG_HEAD`, older file
  times, stale objects (known gap).
- R-N2WX2: For a spare, Git hooks and checkout filters ran at build time elsewhere; at launch they run only for the
  update, with `post-merge` not `post-checkout`, except that the check before it can run a clean filter (known gap).
- R-W02AG: A spare-based checkout keeps the GitHub origin and has no dependency on the cache.
- R-KTMR7: An empty, unexpected or structurally unusable spare, or one with changed or untracked files that the update
  would overwrite (ignored files aside), falls back to the ordinary cache-and-clone path before any content moves.
- R-303V6: A spare whose upstream branch was deleted, rewound or rewritten past the spare's commit falls back to the
  ordinary clone; Git 2.48 and later also detects a changed default branch, while older take-capable Git keeps its
  clone-time default branch if it still exists upstream (accepted gap in detail).
- R-SKGAD: Git below the spare take's required capabilities uses the ordinary clone.
- R-VVXAA: A failed spare fetch fails the clone stage visibly, without another clone or credential prompt.
- R-DZ855: A spare take failing after any entry has moved keeps the partial content and refuses automatic repetition.
- R-4PYXC: After each new managed-checkout launch's clone stage ends (even on clone failure), the supervisor makes one
  background cache and spare attempt, spares on or off.
- R-PG6DD: With the switch on, a checkout request also authorizes one low-priority spare build for repositories already
  requested on that host.
- R-7PAXE: The background attempt runs in the user's login shell with no terminal or credential prompts, at low CPU
  priority, with a deadline of about ten minutes.
- R-ZDHZA: In background spare builds, ordinary Git hooks and filters run; Farhelm's post-clone command, trust edit and
  agent do not.
- R-3FFNQ: When a spare is needed, the background attempt's cache refresh consolidates accumulated packs before cloning.
  When none is needed or preparing or building it fails, the attempt consolidates the cache on its own unless cancelled
  or out of time. Cleanup holds the cache lock, so a later launch of that repository can wait for it (known gap).
- R-YVD31: A background attempt's failure is logged. A failed build leaves no spare, so a later launch clones normally.
  After a failed preparation or build the attempt still maintains the repository cache unless cancelled or out of time.
- R-EXM5Q: One live supervisor builds one spare at a time per host; same-repository requests coalesce, and there is no
  automatic retry after failure.
- R-BWWFN: A spare becomes available only as a complete clone, and concurrent launches can take it only once.
- R-9D6XX: Turning spares off affects future creates. Switching them off directly, unlike importing the setting, also
  asks connected hosts, best effort, to discard unused spares and stop spare builds. The immediate discard skips busy
  repositories. Otherwise each spare goes after its repository's next clone stage on that host with spares off. A create
  at another root discards the old root's spare first. When cleanup fails, the spare stays recorded for a later attempt.
- R-DGW4M: Accepted creates and their retries keep their frozen spare and root choices. A host that accepts a discard or
  cache-clear request cancels spare builds still owed there.
- R-348NA: A launch that declines an opened spare or fails to use it before moving anything tries to rename the claim to
  private trash before going on. After a failed first move this requires a confirmed empty destination. Background
  cleanup deletes it, normally right after the launch. Startup removes remaining building, trash and claimed spare
  directories except claims in a live clone stage. Spares are evicted with their caches after more than 30 days unused,
  at startup and in a roughly daily sweep. The daily sweep skips busy repositories and every claim.
- R-RAE6N: Spare discard renames owned content to private trash names and uses identity-checked confined removal that
  never follows symlinks or crosses mounts; a copy it can't remove is retried later and stops neither the other cleanups
  nor the next spare (known gap: such copies can add up).

**Checkout settings**

- R-QRFJF: Settings' Checkouts section holds the saved **Default checkout folder**, a monospace multi-line post-clone
  command, the default-on **Keep a checkout ready for faster launches** switch, and **Cached repositories**, which
  clears a host's cached copies.
- R-A4C2C: The ready-checkout switch's help names both cached copies Farhelm keeps, explains the switch's costs and
  caveats (disk, promptless preparation, file times, hooks, discard), and links the full caveats.
- R-457RG: **Cached repositories** in Settings → Checkouts lists every host except session-owned ones. On a connected
  host, one click on **Clear cache** cancels outstanding spare builds and clears repository caches and unused ready
  checkouts. It skips busy repositories and claims and leaves working checkouts and Trash alone (exception for old
  nested checkouts, R-B9MTB). Offline rows show the host state and disable the button unless a clear is pending. A busy
  button ignores presses and keeps focus. The host's row shows progress and the outcome (counts and failures in detail).
  If the host disappears or the list is unavailable, the card keeps that status without a button. Closing Settings drops
  the result but lets the clear finish. A configuration import that may have committed or a UI-session reset also drops
  the result.
- R-YW714: The folder and post-clone command help explain where and when each applies. The command's help says it runs
  in a non-interactive shell, that login-shell aliases and unexported shell functions aren't available, and to put tools
  on PATH or load functions in the command (details).

**Interrupted and failed creates**

- R-T6ZVQ: Once a checkout is allocated, failures keep the session and its checkout association for inspection and
  Delete.
- R-TNJT3: A completed checkout preparation lets ordinary Restart run without repeating the clone or post-clone command.
- R-9MZ90: Interrupted, missing, corrupt or ambiguous checkout preparation refuses automatic repetition.
- R-QE606: Retrying an accepted create with its original key reconciles the original allocation and configuration, even
  after a helm restart or configuration edit.
- R-RAZTM: Authenticated reconciliation returns the accepted result or a refusal that blocks the key from allocating for
  24 hours, after which it re-validates as new.
- R-PHCN9: An interruption after the directory was made but before its identity was recorded leaves ownership
  unestablished: recovery keeps a visible error session and never adopts or prepares the directory.
- R-TA5D5: Explicit Delete may retire such an unresolved session; the directory stays untouched, and Delete's result
  says so and names the preserved path.

**Repository suggestions**

- R-WX9YP: Only successful user-initiated managed-checkout launches add new repository suggestions; a confirmed
  configuration import replaces the whole history with the file's (R-YQD2C).
- R-4F17H: The helm shares repository history across all destinations, newest first, including new environments and
  offline hosts; removing a host keeps its repositories.
- R-B4VPF: The launcher filters repository history as you type and always offers a valid manually entered pair.
- R-4X34Q: Repository suggestions neither scan host folders nor search GitHub.
- R-5HJ9N: A saved repository setup remembers repository intent and agent choices; using it previews and creates a new
  checkout, never reopening its prior directory.
- R-DB50D: Fresh checkout creates do not add their paths to ordinary folder history; an explicit existing-directory
  launch still can.

**Delete**

- R-05NVN: When Delete archives a checkout after its last reference, it moves the directory intact without inspecting,
  resetting or cleaning repository state. The move can break linked worktrees elsewhere. Permanent deletion can lose
  commits they share with the checkout.

**What Farhelm owns, and what it does not defend**

- R-CAKMB: Farhelm has dedicated ownership of its managed checkouts, checkout roots, `.farhelm-trash` and
  `.farhelm-spares` (and anything in it once its parent is a checkout root). External dependencies are the user's
  responsibility and do not delay archiving or removal.
- R-NCW8M: Out-of-band manipulation of Farhelm-owned checkout paths (snapshot restores, kernel-level overrides, uncommon
  filesystems such as FAT) is unsupported and not detected (accepted).
- R-469DZ: The foreign-replacement guard protects ordinary replacement (folder removed and recreated, re-clone);
  replacing inside its check-then-move window is out of band.
- R-AT4SS: The guard does not extend inside `.farhelm-spares`: anything there Farhelm did not put there is out of band
  and may be adopted and deleted (accepted).
- R-K281D: The checkout out-of-band acceptance does not extend to the state directory or installation, nor weaken
  installer checksums, uninstall's app-bundle refusal, or symlink and canonical-path rules.
- R-QQNRA: Ordinary reboots and remounts on supported filesystems such as btrfs, NFS and overlayfs remain supported for
  managed checkouts recorded with a creation time (legacy and creation-time-less checkouts are refused if the device
  number changes: R-FE45V, R-WW17C).
- R-DAM8Y: A working-copy root writable by other local accounts is unsupported; keeping it user-only is the user's job,
  and Farhelm does not check owner or mode (accepted).
- R-CNXHS: A checkout root reachable from more than one host is unsupported: one host can archive and delete a checkout
  another host's session uses; Farhelm does not detect it (accepted).

## Rules

### R-CHMWY: What a managed checkout is

enforced_by: review

### R-XZFKC: The repository source is explicit

Examples are the launcher's `gh:` prefix and the command line's `--gh` flag.

enforced_by: review

### R-A06K5: No branch or worktree workflow

For example, a user may start another session in a linked worktree beside the checkout. The Git link alone gives that
session no reference to the checkout (R-QQ90R).

enforced_by: review

### R-DCGP6: The checkout glyph on rows

enforced_by: review

### R-P3HF5: The checkout mark's tooltip

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/details_tests.rs::the_checkout_mark_names_the_repository_and_explains_the_checkout,
review

### R-HBSSH: Environment checkouts

Beyond R-0KDNY (a sandbox's checkout tooltip explains sandbox destruction): when the session runs on its own sandbox or
container, the checkout tooltip explains that the checkout is permanently removed on Delete, instead of the ordinary
host's move to the trash.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/details_tests.rs::the_checkout_mark_explains_an_environments_checkout

### R-9P5YP: The mark in the session view

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/details_tests.rs::the_checkout_mark_names_the_repository_and_explains_the_checkout

### R-ANVG2: The mark follows current association

The mark follows current association, not launch provenance.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::directory_browse_reports_canonical_managed_membership,
review

### R-XAFRE: One destination control

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::the_destination_switch_keeps_the_folder_and_typed_text_never_chooses,
review

### R-A5CD9: The repository field

The list opens when the user moves to the field and, while focused, on typing, a click, Enter, Up or Down. Reopening
keeps the text and chooses nothing, and a click leaves the caret where it landed. Down highlights the first suggestion
and Up the last. A held destination or a Restart setup save (R-5BEXS) keeps the list closed. Switching to another app is
not leaving the field: an open list stays open (with its highlight unless updates while away clear it), and a list
closed with Escape stays closed. Coming back to another control closes it.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::reopening_repository_and_switching_apps_keep_the_query,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::managed_checkout_hides_the_folder_until_a_repository_is_chosen,
review

### R-9T3AG: No launch without a repository

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_checkout_launches_only_with_a_repository_and_a_current_preview,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_gh_query_holds_launch_until_a_repository_is_chosen

### R-R5P4D: Choosing a repository requests a checkout

The launch kinds are agent and command.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::gh_search_offers_recent_repositories_and_a_valid_typed_pair,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_checkout_create_carries_its_preview, review

### R-CPPQK: Back to a folder

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_picked_folder_ends_checkout_mode_and_each_choice_counts

### R-KBF6F: The read-only Folder line

enforced_by: test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_refused_preview_says_why_and_shows_no_path,
review

### R-RQJD1: The folder segment leaves checkout mode

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::the_destination_switch_keeps_the_folder_and_typed_text_never_chooses

### R-H68JG: Typing never changes the destination kind

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::the_destination_switch_keeps_the_folder_and_typed_text_never_chooses

### R-KEN4X: Clone of a checkout session

This includes sessions opened in an existing checkout and replacements of the session that created it.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_clone_of_a_managed_checkout_starts_on_its_repository_named_clone,
review

### R-ZBF54: Clone of other sessions

A sandbox or container session is cloned into a fresh environment (R-QFTN1, R-AZ03K), which does not hold the source's
directory. A Clone whose environment cannot be identified opens on an existing host and keeps the directory (R-QNDMB).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::clone_prefills_the_sources_host_folder_title_and_launch,
test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::clone_of_an_environment_session_starts_a_fresh_one_from_its_recipe,
review

### R-J31VM: Replace with and a checkout

Replace with keeps the source's directory and cannot choose a managed checkout (the sessions-lifecycle part). When that
directory is in a managed checkout, a checkout mark and a line below Folder name the checkout and say that the
replacement keeps working in it with its changes.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_with_explains_the_sources_checkout_under_folder,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_with_of_an_unmanaged_source_has_no_checkout_hint,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_with_does_not_promise_a_repointed_checkout_folder

### R-06X43: `farhelm agent clone` and checkouts

For a session on an ordinary host, `farhelm agent clone` starts in the source's existing directory and does not adopt
the GUI's managed-checkout Clone rule (R-KEN4X). This covers ordinary hosts only: a clone of a sandbox or container
session gets a new environment and starts in its home, or in its own checkout of the source's repository (R-PQX7A).

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::clone_sends_the_source_launch_verbatim, review

### R-5NQ1W: The helm owns the checkout settings

enforced_by: test:crates/farhelm-helm/src/checkout_config.rs::checkout_host_overrides_win_per_field_while_null_inherits

### R-04S18: Environment checkouts need no setup

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::a_recipe_checkout_uses_its_environment_home_without_setup,
test:crates/farhelm-helm/src/sessions_tests.rs::create_with_valid_github_repo_without_a_root_points_to_settings

### R-CNYS2: Where the settings are made

The default checkout folder and the all-hosts post-clone command can be set or cleared under **Checkouts** in Settings
or with the command line. Each host's settings offers its own checkout folder. Per-host post-clone overrides remain
command-line only (`farhelm helm checkout-config --host`).

enforced_by: test:crates/gui/farhelm-gui/src/settings/tests.rs::one_checkout_save_writes_both_changed_fields_in_order,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::the_checkouts_section_sits_between_appearance_and_permissions_on_every_host,
test:crates/farhelm-helm/src/checkout_config.rs::get_separates_override_from_default_and_hides_hooks, review

### R-78J8P: The default is resolved at launch

enforced_by: test:crates/farhelm-helm/src/checkout_config.rs::get_separates_override_from_default_and_hides_hooks,
test:crates/farhelm-helm/src/checkout_config.rs::checkout_host_overrides_win_per_field_while_null_inherits

### R-GG4C8: Saving checkout settings

Saving an all-whitespace field clears it. The command field keeps all other spacing and newlines. An explicitly disabled
command displays as an empty field, but opening Settings never rewrites any stored value.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::the_folder_saves_an_edited_draft_trimmed_and_reads_it_back,
test:crates/gui/farhelm-gui/src/settings/tests.rs::the_post_clone_command_keeps_its_spacing_and_only_all_whitespace_clears_it,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_refused_folder_keeps_its_draft_and_reason_across_sections, review

### R-8AK1X: The GUI never sees per-host commands

The GUI's configuration routes expose only the all-hosts post-clone command.

enforced_by: test:crates/farhelm-helm/src/checkout_config.rs::get_separates_override_from_default_and_hides_hooks,
test:crates/farhelm-helm/src/checkout_config.rs::states_round_trip_without_exposing_or_changing_host_overrides

### R-1NYXP: Creating the root

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::missing_checkout_roots_are_empty_until_create_and_resolve_symlink_ancestors,
test:crates/farhelm-supervisor/src/service/core.rs::a_fresh_checkout_creates_exactly_one_directory_and_replays, review

### R-B9MTB: Resolving the root path

Existing symlink ancestors resolve to their canonical directory, while an unresolved `..` in a missing suffix and
dangling symlinks are refused. A root whose resolution changed since preview is refused. `~` expands on the target host,
using the supervisor's captured home.

A root whose resolved path is, or lies below, a folder named `.farhelm-trash`, `farhelm-archived-working-copies` or
`.farhelm-spares`, whatever the case of its letters, is refused too. An ordinary root that contains such a folder is
not. The setting itself is still accepted, since only the host can resolve it, so the refusal comes at the preview.

Accepted gap: the refusal covers new checkouts only. One that an earlier Farhelm already made in such a folder gets no
further protection, so permanently deleting the trashed checkout around it, or cleaning up the ready checkout around it,
can still delete it too.

Why: Farhelm deletes those folders' contents, so a checkout made there would be deleted with them.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::a_checkout_folder_inside_a_trashed_checkout_is_refused_with_only_retired_rows,
test:crates/farhelm-supervisor/src/service/core.rs::a_checkout_folder_that_contains_a_trash_folder_is_accepted,
test:crates/farhelm-supervisor/src/service/core.rs::checkout_folders_in_or_below_farhelms_own_folders_are_refused_however_they_are_reached,
test:crates/farhelm-supervisor/src/service/core.rs::missing_checkout_roots_are_empty_until_create_and_resolve_symlink_ancestors,
test:crates/farhelm-supervisor/src/service/core.rs::missing_checkout_roots_refuse_ambiguous_paths_reserved_names_and_changed_binding,
test:crates/farhelm-supervisor/src/service/core.rs::tilde_expansion_covers_every_form

### R-6ZYVA: Clearing against emptying an override

A cleared setting inherits from the global value; an empty post-clone override (as opposed to a cleared one) disables
the inherited command.

enforced_by: test:crates/farhelm-helm/src/checkout_config.rs::checkout_empty_post_clone_override_disables_a_global_hook,
test:crates/farhelm-helm/src/checkout_config.rs::checkout_host_overrides_win_per_field_while_null_inherits

### R-M0BRM: Changes apply to new attempts

enforced_by: review

### R-HMS9P: Folder setup in the launcher

The field is the same explicit-save field as in Settings. It explains that it sets the default for hosts without their
own folder, which can be changed later in Settings → Checkouts or overridden in each host's settings.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_host_without_a_checkout_folder_offers_the_setup_inline

### R-V8TGG: A refused launcher save

The retained edit is for the default. It does not determine the preview or make a host need setup.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_stale_inline_checkout_save_refreshes_the_preview_and_keeps_the_refusal,
review

### R-S17GV: After a launcher save

The launcher is not reopened.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_stale_inline_checkout_save_refreshes_the_preview_and_keeps_the_refusal,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_folder_saved_in_settings_ends_the_setup,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_folder_set_before_opening_a_refused_quick_launch_counts,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::closing_settings_rechecks_no_folder_that_is_not_needed,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::closing_settings_leaves_a_checkout_waiting_for_its_host_alone,
review

### R-395MX: The setup field stays

enforced_by: review

### R-HFWQP: Hosts with their own folder

enforced_by: review

### R-PDMY7: No setup field in the template editor

enforced_by: review

### R-2FHV4: The exact path before Launch

The exceptions are fresh GitHub checkouts on a verified host that offers Resume (R-Q2JT9), direct template launching
(R-97RXT) and recipe-target environment launches (R-K1GXQ).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_chosen_repository_is_previewed_before_it_launches,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_checkout_launches_only_with_a_repository_and_a_current_preview

### R-Q2JT9: Checkouts on a host that offers Resume

The composer says the folder is picked automatically when the host is ready, or named after the session when a name is
supplied. One press wakes the host, obtains a fresh preview and creates the session. In visible New and Clone that press
must meet R-MQ2SJ. Otherwise show the host state and wait for a fresh press. A direct template launch prepared out of
sight needs no displayed host state. If the resumable host has no verified installation, Folder explains why a checkout
cannot be created. An already-read recent checkout setup stays available in the command pane when that installation
suspends while the launcher is open.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::recent_checkout_enter_wakes_the_verified_host_before_previewing,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_checkout_click_on_a_connected_preview_cannot_wake,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::recent_checkout_enter_across_suspension_fills_without_waking,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::an_unverified_suspended_host_cannot_allocate_a_checkout,
review

### R-97RXT: Direct template launches consent to the destination

This includes a template combined in a quick-launch sequence. Such a launch obtains the same exact preview.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_quick_launch_into_a_checkout_waits_for_its_preview_out_of_sight

### R-K1GXQ: Recipe-target launches

The user accepts the recipe, place, repository and naming policy before the environment exists. After connecting, the
helm obtains the ordinary exact preview on that new installation and uses the existing admission rules. It never borrows
another host's preview, and never relaxes accepted-preview admission for ordinary installed-host launches.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_recipe_checkout_binds_its_new_machine_preview_before_one_create,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_preview_from_another_installation_is_refused

### R-XQPXE: A recipe target's destination conflict

For a recipe target, a destination conflict before session acceptance is a failed launch: Farhelm cleans up the new
environment and shows **Not launched.** with the conflict, rather than offering a preview for the destroyed host. On an
existing host, a lost race reveals New with the conflict and a new preview, rather than submitting again.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_lost_race_takes_a_new_preview_and_sends_nothing, review

### R-QHP63: A launch dropped while it waits for its preview

This covers a launch that woke its host (R-Q2JT9), a quick launch and an answered question. A numbered name that moves
on does not drop a launch held out of sight, which waits for the next preview (R-97RXT, R-M7QSN). A launcher that was
out of sight comes back, or waits behind its notice if the user has moved on (R-1ZYR9). The plain line stays through
further edits, until the next Launch press or template. An Enter that both edits the form and presses Launch shows no
such line: that press's own result, a launch or its refusal alert, takes its place. When the edit also drops a waiting
template, one line says that both are gone. This holds for such an Enter too, since it then launches nothing (R-4VP47).
A later press of Launch that is refused ends the wait without that line, and shows its own reason. Closing the form ends
the wait and says nothing.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_quick_launch_whose_preview_fails_is_shown,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_placement_round_trip_cannot_release_a_waiting_launch,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_quick_launch_whose_host_reconnects_is_shown_with_the_reason,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_woken_checkout_with_a_taken_typed_name_returns_to_the_form,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::another_preview_cancels_the_guarded_answers_waiting_launch,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_guarded_wait_does_not_follow_a_taken_base_name,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_reconnect_drops_the_guarded_launch_and_says_why,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_disconnect_drops_the_guarded_launch_and_names_the_host,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::an_edit_cancels_the_guarded_answers_waiting_launch,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::choosing_the_same_permission_keeps_the_waiting_launch,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_template_that_ends_a_waiting_launch_says_so_beside_its_banner,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::an_edit_that_drops_a_template_and_a_launch_says_both_on_one_line,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::enter_on_a_permission_during_the_wait_shows_only_its_own_result,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::enter_on_a_recent_setup_during_the_wait_shows_only_its_own_result,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::enter_on_an_unusable_recent_setup_ends_the_guarded_answers_wait,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::enter_on_a_container_setup_during_the_wait_launches_it_at_once,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::closing_the_launcher_cancels_the_guarded_answers_waiting_launch,
review

### R-0BJ2W: Recipe-target names are checked first

enforced_by: review

### R-7WKAX: Preview reserves nothing

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::missing_checkout_roots_are_empty_until_create_and_resolve_symlink_ancestors,
review

### R-784JA: Unnamed checkouts

The checkout keeps its original `repo-N` directory name when the session is named after quick launch.

enforced_by: test:crates/farhelm-proto/src/github_checkout.rs::numbered_name_fills_lowest_gap, review

### R-E5V41: Named checkouts

An explicit title at creation keeps its printable display spelling, while the checkout path uses `repo-` followed by its
lowercase ASCII slug; runs of characters outside letters and digits become hyphens. A title already starting with
`repo-` does not repeat that prefix.

enforced_by: test:crates/farhelm-proto/src/github_checkout.rs::titled_names_follow_the_naming_rule,
test:crates/farhelm-proto/src/github_checkout.rs::leading_punctuation_trims_to_a_single_hyphen,
test:crates/farhelm-proto/src/github_checkout.rs::dotted_repo_name_avoids_doubled_prefix

### R-K7H20: Name and path limits

A checkout path too long to archive later is refused: the archive location adds up to 65 bytes to it, and the whole must
stay within the system's path limit, 4096 bytes on Linux and 1024 on macOS.

enforced_by: test:crates/farhelm-proto/src/github_checkout.rs::prefix_only_title_is_refused,
test:crates/farhelm-proto/src/github_checkout.rs::over_200_byte_component_is_refused,
test:crates/farhelm-supervisor/src/service/core.rs::a_checkout_path_too_long_to_archive_is_refused_at_preview

### R-GMNHA: What occupies a name

enforced_by:
test:crates/farhelm-supervisor/src/working_copies.rs::allocate_conflicts_on_occupied_target_names_in_every_shape

### R-3AJV4: A lost race

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_lost_race_takes_a_new_preview_and_sends_nothing,
test:crates/farhelm-proto/src/github_checkout.rs::explicit_occupied_name_is_refused_not_suffixed

### R-M7QSN: Template base names

A lost-race base-name launch obtains a new preview and may advance to a later candidate. When a template changes the
base name's text, or switches a typed exact name or a fixed template name to an auto-numbered base name even with
unchanged text, the search starts over from the base and re-previews so an existing conflict advances to a free numbered
candidate. Reapplying the same already-numbered base for the same host and repository keeps its current number.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::an_advanced_base_survives_a_repeat_but_not_a_host_round_trip,
test:crates/farhelm-proto/src/github_checkout.rs::checkout_name_sequence_is_bounded_and_freezes_for_reconciliation,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_taken_default_name_moves_on_and_an_exact_one_stays,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::a_different_base_name_starts_its_own_numbering,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::an_exact_name_restarts_numbering_when_the_base_returns,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_matching_template_base_rechecks_a_taken_exact_name,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_base_restored_before_redraw_gets_its_own_preview,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_base_restored_after_a_folder_detour_gets_its_own_preview,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::a_fixed_name_mid_batch_starts_a_fresh_preview_for_the_same_base,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_base_matching_an_exhausted_candidate_gets_a_new_preview,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_taken_exact_name_reply_before_redraw_cannot_advance_a_new_base,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_taken_base_name_is_numbered_and_launched_out_of_sight,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_base_name_equal_to_a_clones_title_starts_its_own_numbering

### R-YVWZJ: Clone's default name

The copied title must be untouched and nonempty. The name field shows the effective name, and preview and launch use it
alike. Changing hosts or repositories restarts the suffix search. A lost-race launch re-previews and may advance the
default name, but still needs another click on Launch for the newly shown path.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_clone_of_a_managed_checkout_starts_on_its_repository_named_clone,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_taken_clone_name_is_previewed_again_with_the_next_suffix

### R-42FHY: When Clone's title is ignored

Such a Clone ignores an untouched copied title.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_checkout_ignores_an_untouched_copied_title,
test:crates/farhelm-proto/src/github_checkout.rs::empty_title_behaves_like_absent

### R-W6DDZ: The placeholder name

enforced_by: review

### R-6F4CH: Switching back in Clone

Clone's default name is `<source title>-clone` (R-YVWZJ). A changed host re-seeds the folder as anywhere else, and a
folder the user typed or picked stays (R-QNDMB). A sandbox or container session's directory is inside its own
environment, so a Clone that opened on a new environment never offers that path on an existing host. A Clone whose
environment cannot be identified opens on an existing host and does restore it (R-QNDMB).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_checkout_clones_folder_follows_where_it_launches,
test:crates/gui/farhelm-gui/src/launcher/folder_default_tests.rs::a_clone_of_a_sandbox_session_takes_the_hosts_default_on_a_host,
review

### R-V4HG8: The repository grammar

The owner has 1–39 ASCII letters, digits or hyphens, starts and ends alphanumeric, and has no consecutive hyphens. The
repository has 1–100 ASCII letters, digits, underscores, dots or hyphens, excluding `.` and `..`.

enforced_by: test:crates/farhelm-proto/src/github_checkout.rs::valid_identifier_is_lowercased_and_yields_clone_url,
test:crates/farhelm-proto/src/github_checkout.rs::length_edges,
test:crates/farhelm-proto/src/github_checkout.rs::malformed_classes,
test:crates/farhelm-proto/src/github_checkout.rs::refused_identifiers_yield_no_url

### R-TJCEE: The clone URL and credentials

The URL is built from the validated pair; Farhelm adds no credentials to the URL or Git's configuration, and a
Farhelm-managed GitHub token reaches the clone only as `GH_TOKEN` (R-865TB). Git reads it from there through the
settings of R-AJ5AV, which hold no credential themselves.

enforced_by: test:crates/farhelm-proto/src/github_checkout.rs::valid_identifier_is_lowercased_and_yields_clone_url,
test:crates/farhelm/tests/e2e/github_checkouts.rs::a_host_checkout_clone_receives_the_managed_github_token, review

### R-V7A8S: The repository cache

On the ordinary clone path, the clone stage first creates or refreshes the host's cache of that repository's branches
and tags, then clones from GitHub using its cached objects. The cache is always used on this path. It is removed after
more than 30 days without a successful checkout, at supervisor startup and by a roughly daily sweep on the host that
skips busy repositories, and it can be cleared per host from Settings → Checkouts.

enforced_by: test:crates/farhelm-supervisor/src/repo_cache.rs::stale_cache_is_removed_but_lock_survives,
test:crates/farhelm/tests/e2e/github_checkouts.rs::clearing_both_cached_copies_allows_a_fresh_checkout,
test:crates/gui/farhelm-gui/src/settings/checkouts.rs::clear_cache_keeps_focus_and_exposes_partial_failure,
test:crates/farhelm-supervisor/src/service/core.rs::spare_builder_daily_sweep_skips_pending_repositories,
test:crates/farhelm-supervisor/src/repo_cache.rs::fresh_cache_is_retained,
test:crates/farhelm-supervisor/src/launch.rs::d2_real_git_clones_with_a_commit_graph_in_the_cache

### R-BH3YR: Checkouts take turns on the cache

They are serialized per repository on one host, not run in parallel.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::concurrent_checkouts_serialize_cache_fetch_and_copy,
test:crates/farhelm-supervisor/src/launch.rs::d4_second_concurrent_launch_waits_for_the_lock

### R-T14D8: Checkouts are independent of the cache

enforced_by: review

### R-HQ05T: No fallback past a cache failure

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::cache_git_failure_has_no_plain_clone_fallback

### R-20EX4: Stages run visibly, in order

A failed stage prevents the later stages and keeps partial content.

Why: so progress, authentication prompts and failures are visible.

A directly integrated agent's session has no terminal to show them in, and its agent's protocol owns the pipes once the
agent starts. Its stages therefore run non-interactively, with Git's terminal prompts off (`GIT_TERMINAL_PROMPT=0`), so
a clone that needs credentials fails instead of waiting for input nobody can give; their output reaches the session's
surface as notices in the bounded transcript before the agent takes over the pipes (R-8SQ2T, R-PS4ZX). The notices show
while the agent starts and stay when a stage or the agent's own setup fails, since they then say what went wrong. If
output fills the transcript, its oldest entries go first and the drop is marked. Where a snapshot or the desktop app's
own bound cuts a longer transcript, a bounded number of the run's first notices still in it stay ahead of the newest
events. The cache refresh passes `--quiet` here so branch and tag lists do not clutter startup notices; Git's errors
still show. Once the agent is ready, or Farhelm loses its connection to an agent that was, they are hidden. After a
Restart, the notices of the earlier run are hidden and only the new run's show while it starts, also when the agent
continues its conversation by replaying it into the transcript.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::direct_cache_fetch_is_quiet,
test:crates/farhelm-supervisor/src/launch.rs::d1_fake_git_hook_agent_run_in_order_with_exact_argv,
test:crates/farhelm-supervisor/src/launch.rs::the_protocol_pre_step_parks_the_pipes_and_isolates_the_window_command,
test:crates/farhelm-supervisor/src/launch.rs::git_preparation_prompts_only_when_the_launch_has_a_terminal,
test:crates/farhelm-supervisor/src/launch.rs::d3_git_nonzero_exit_records_failed_clone_and_keeps_the_partial_checkout,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::startup_notices_hide_per_run_and_once_the_agent_is_ready,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_restart_starts_again_without_the_earlier_runs_startup_notices,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_load_keeps_the_runs_own_checkout_notices_ahead_of_its_replay,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_checkout_notice_during_a_load_survives_the_load_failing,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::startup_output_continues_past_forty_lines,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_long_replay_keeps_the_runs_startup_notices_in_a_failed_snapshot

### R-JVGRK: Only a configured command runs

Requesting a checkout is not permission to run a post-clone command: only one configured in Farhelm's checkout settings
runs.

enforced_by: review

### R-EFW47: No automatic Git cleanup while a launch waits

The commands are the cache refresh, clone, spare fetch and fast-forward that a launch waits on. This is a command-local
policy: it changes neither the user's later Git commands nor the configured post-clone command.

enforced_by: review

### R-B63VS: What a checkout request authorizes

Beyond R-V7A8S and R-20EX4 (the cache refresh, clone and configured post-clone command): the request authorizes those
steps, or the update of a spare (R-P0G71).

enforced_by: review

### R-EPYQH: Taking a ready checkout

A spare is used instead of cloning.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::spare_take_unchanged_avoids_cache_and_preserves_identity,
test:crates/farhelm-helm/src/checkout_config.rs::spare_schema_upgrade_defaults_on_and_preserves_a_saved_opt_out

### R-YM25R: Where spares live

enforced_by:
test:crates/farhelm-supervisor/src/working_copies.rs::infrastructure_names_are_occupied_even_before_they_exist

### R-JC0B6: Each create freezes its spare choices

Later configuration changes leave the create's own choices intact. R-DGW4M covers their one effect on the spare build it
still owes.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::spare_builder_frozen_gate_replay_and_restart_keep_later_policy,
review

### R-P0G71: How a spare is taken

Taking a spare keeps the newly allocated directory's identity, fetches from GitHub visibly in the session terminal,
moves the spare's contents into that directory, then fast-forwards there. A directly integrated agent's session takes a
spare the same way, non-interactively and with its output as notices, shown while the agent starts and on failure and
hidden once it is ready (R-20EX4). There the fetch and the fast-forward also pass `--quiet`, so ref lists and diffstats
don't fill the notices. The line saying an earlier checkout is being updated and Git's errors still show.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::direct_spare_update_is_quiet,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_unchanged_avoids_cache_and_preserves_identity,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_updates_refs_filters_and_hooks_in_final_folder, review

### R-ENNYF: Launch work stays at launch

Nothing of the launch's own work runs at spare build time.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::spare_take_updates_refs_filters_and_hooks_in_final_folder,
review

### R-DJZYG: A spare-based checkout looks prepared earlier

Such a checkout is a clone made earlier and then updated: its reflog records that clone and update, `FETCH_HEAD` and
`ORIG_HEAD` exist, unchanged files keep older modification times, and objects from branches deleted upstream can remain
until Git's own cleanup.

enforced_by: review

### R-N2WX2: Hooks and filters for a spare

The filters include Git LFS and process filters. The check for files in the way, made before the move, can also run a
clean filter, in the hidden folder.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::spare_take_updates_refs_filters_and_hooks_in_final_folder,
review

### R-W02AG: A spare-based checkout is independent

Beyond R-T14D8 (every checkout is independent of the cache): this holds for a checkout made from a spare too.

enforced_by: test:crates/farhelm/tests/spare_builder.rs::spare_builder_cli_real_clone_scrubs_after_login_and_dissociates

### R-KTMR7: Unusable spares fall back

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::spare_take_files_in_the_way_fall_back_to_real_clone,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_off_old_unknown_and_empty_decline,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_refuses_unsupported_git_layouts_before_fetch

### R-303V6: Upstream changes fall back

Accepted gap: with Git older than 2.48, a changed upstream default branch is not noticed for a spare whose old default
branch still exists.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::spare_take_deleted_branch_falls_back_to_real_clone,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_rewound_branch_falls_back_to_real_clone,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_default_branch_change_obeys_git_capability

### R-SKGAD: Old Git falls back

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::spare_take_off_old_unknown_and_empty_decline

### R-VVXAA: A failed spare fetch

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::spare_take_fetch_failure_never_clones_or_runs_later_steps

### R-DZ855: A failure after the move began

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::spare_take_rename_failure_boundary_retains_partial_checkout,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_interrupted_claim_is_not_restarted

### R-4PYXC: One background attempt per clone stage

The attempt runs whether or not a spare was taken.

enforced_by:
test:crates/farhelm-supervisor/src/service/spare_builder.rs::clone_gate_includes_failed_clone_without_promoting_other_failures

### R-PG6DD: The spare build a request authorizes

Beyond R-7PAXE (how the background attempt runs): with the default-on switch, an explicit GitHub checkout request also
authorizes one spare build for repositories the user has already requested on that host. Its failure is logged and
leaves the ordinary visible clone available.

enforced_by: review

### R-7PAXE: How the background attempt runs

enforced_by:
test:crates/farhelm/tests/spare_builder.rs::spare_builder_guard_deadline_precedes_clone_and_kills_rc_descendants,
test:crates/farhelm/tests/spare_builder.rs::spare_builder_password_required_fails_without_prompting_or_completion,
review

### R-ZDHZA: What runs in a background build

No Farhelm post-clone command, trust operation or agent runs in a spare. Ordinary Git hooks and checkout filters remain
the user's Git policy and run.

enforced_by: review

### R-3FFNQ: Cleanup can delay a launch

Known gap: a later launch of the same repository may wait for background cleanup.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::d2_real_git_consolidates_accumulated_cache_packs,
test:crates/farhelm-supervisor/src/service/spare_builder.rs::failed_spare_still_consolidates_once_without_publishing,
review

### R-YVD31: A failed build

enforced_by:
test:crates/farhelm-supervisor/src/service/spare_builder.rs::failed_spare_still_consolidates_once_without_publishing,
test:crates/farhelm-supervisor/src/service/spare_builder.rs::cache_pass_respects_stop_policy_and_deadline, review

### R-EXM5Q: One build at a time

Pending or running requests for the same repository coalesce.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::spare_builder_worker_serializes_repositories_and_scrubs_spawn,
test:crates/farhelm-supervisor/src/service/spare_builder.rs::coalescing_preserves_one_attempt_and_replaces_changed_policy_gate

### R-BWWFN: Spares are complete and taken once

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::spare_take_concurrent_launches_have_one_winner,
test:crates/farhelm-supervisor/src/spare_checkouts.rs::producer_records_before_publication_and_skips_occupied_slot

### R-9D6XX: Turning spares off

The switch is the global Keep-a-checkout-ready switch. For a create accepted with spares off, the background attempt
discards the spare instead of building one. The immediate discard skips busy repositories. A host the helm could not
reach gets no request when it reconnects, and importing a configuration with the switch off sends no request. Those
spares go after the repository's next clone stage on that host, once unused for 30 days, or with **Clear cache**.
Because of these fallbacks, a failed notification is only logged and never fails the save, an exception to R-0GZCQ.

enforced_by: test:crates/farhelm-supervisor/src/service/spare_builder.rs::a_missing_old_root_does_not_stop_the_attempt,
test:crates/farhelm/tests/e2e/github_checkouts.rs::clearing_both_cached_copies_allows_a_fresh_checkout,
test:crates/farhelm-helm/src/checkout_config.rs::switch_off_reaches_each_connected_host_without_waiting,
test:crates/farhelm/tests/e2e/github_checkouts.rs::switching_off_discards_only_the_ready_checkout,
test:crates/farhelm-supervisor/src/service/core.rs::spare_builder_disabled_spares_wait_for_clone_before_cleanup

### R-DGW4M: Frozen choices survive setting changes

The frozen choices are the spare switch and the checkout root, whatever the current setting. When the host receives the
discard or clear request, a cancelled build leaves only cache maintenance (R-SPY06). The launch's own choice to take a
ready spare stays, and the repository's next create owes its own build.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::spare_builder_frozen_gate_replay_and_restart_keep_later_policy,
test:crates/farhelm-supervisor/src/service/core.rs::spare_builder_clear_cancels_running_and_pending_builds

### R-348NA: Spare cleanup and eviction

This covers the declines of R-KTMR7 and R-303V6 and a failed spare fetch (R-VVXAA). Git too old for a take (R-SKGAD)
declines before claiming, so the spare stays ready. When the launch's background attempt merged into an earlier one
(R-EXM5Q), the copy goes with the repository's next cleanup. The rename is best effort. If it fails, the launch is
interrupted, the claim can't be opened as a folder or the destination is uncertain after a failed first move, the claim
stays for startup. The daily sweep skips busy repositories and every claim.

enforced_by: test:crates/farhelm-supervisor/src/spare_checkouts.rs::live_claim_survives_but_dead_generation_is_cleaned,
test:crates/farhelm-supervisor/src/spare_checkouts.rs::daily_sweep_skips_pending_and_uses_the_cache_clock,
test:crates/farhelm-supervisor/src/spare_checkouts.rs::runtime_sweeps_skip_locks_and_protect_every_claim,
test:crates/farhelm/tests/e2e/github_checkouts.rs::declined_spares_are_removed_after_concurrent_launches_and_failed_clones,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_trash_collision_keeps_claim_and_outcome,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_changed_destination_trashes_unused_claim,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_uncertain_first_move_keeps_claim,
test:crates/farhelm-supervisor/src/spare_checkouts.rs::cache_eviction_and_spare_retention_share_the_same_observation

### R-RAE6N: Discarding a spare

A copy that can't be removed doesn't stop the cleanup of the others or the preparation of the next spare. Each later
cleanup tries it again.

Known gap: a copy that Farhelm can't remove, for example because its folders are nested too deeply or write-protected,
stays and uses disk space, also after a supervisor restart. For such a repository each discarded, unfinished or declined
spare can add another, without a limit.

enforced_by:
test:crates/farhelm-supervisor/src/spare_checkouts.rs::undeletable_leftovers_stop_neither_the_cleanup_nor_the_next_build,
test:crates/farhelm-supervisor/src/spare_checkouts.rs::confined_spare_removal_keeps_mount_contents

### R-QRFJF: The Checkouts section

The post-clone command field sits below the folder, then the switch (R-EPYQH), then **Cached repositories**.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::the_spare_switch_saves_through_its_route_and_a_refusal_restores_it,
test:crates/gui/farhelm-gui/src/settings/checkouts.rs::clear_cache_search_needs_no_host_or_read,
test:crates/gui/farhelm-gui/src/settings/checkouts.rs::clear_cache_keeps_focus_and_exposes_partial_failure, review

### R-A4C2C: The ready-checkout switch's help

The help names the ready checkout in `.farhelm-spares` under the checkout folder, one extra checkout's disk space per
repository and host, which the switch controls, and the shared repository cache in `repo-cache` under the host's state
folder, which ordinary clones keep whatever the switch says. It explains promptless login-shell preparation, earlier
file times, and Git hooks and filters. It says that turning the switch off asks connected hosts to discard ready
checkouts right away, that busy repositories and offline hosts discard them after that repository's next checkout, that
both copies go after 30 days unused, and that a host's copies can be cleared below. It links the full earlier-clone
caveats (R-DJZYG, R-N2WX2).

enforced_by: review

### R-457RG: Clear cache

There is no confirmation, since the copies are Farhelm's own and can be downloaded again. It clears both copies also
while the ready-checkout switch is on. It cancels spare builds that are running or still owed to a launch (R-DGW4M), so
a checkout being cloned at that moment gets no ready copy. With the switch on, the repository's next checkout triggers a
fresh attempt (R-4PYXC, R-PG6DD). Copies an interrupted launch left claimed stay until the host's supervisor next starts
(R-348NA). R-B9MTB has the accepted gap for old checkouts made inside a ready-checkout folder.

The list does not measure sizes. An offline host shows its state. The button is disabled unless the host is connected or
a clear is pending. While a clear is pending, the button stays busy and keeps focus even if the host disconnects. The
outcome gives the repositories cleared, the busy ones skipped, and the number of failures with the first reason. A
refused or timed-out request shows its error there (R-0GZCQ, R-07RYQ).

If the host's row goes away, the card still shows the host's name and the pending clear or its result, without a button.
It distinguishes a removed host from a temporarily unavailable list. Closing Settings does not stop a clear, but drops
its outcome, an exception to R-0GZCQ. What could not be removed is in the host's log, and clearing again is harmless and
reports what is still left.

enforced_by: test:crates/farhelm/tests/e2e/github_checkouts.rs::clearing_both_cached_copies_allows_a_fresh_checkout,
test:crates/gui/farhelm-gui/src/settings/checkouts.rs::clear_cache_keeps_focus_and_exposes_partial_failure,
test:crates/gui/farhelm-gui/src/settings/checkouts.rs::clear_cache_focus_survives_host_changes,
test:crates/gui/farhelm-gui/src/settings/checkouts.rs::a_clear_failure_outlives_its_host_row,
test:crates/gui/farhelm-gui/src/settings/checkouts.rs::a_clear_failure_survives_an_unavailable_host_list,
test:crates/gui/farhelm-gui/src/settings/checkouts.rs::clear_cache_refuses_import_but_allows_close, review

### R-YW714: Folder and command help

The folder's help explains expansion on each host, first-use folder creation, and that the default applies to hosts
without their own folder, set in each host's settings. The command's help explains that it runs in each new checkout on
its host, after cloning and before the agent starts, that changes affect future checkouts only, and that command-line
host overrides keep their command. It also says that the command runs in a non-interactive shell, so login-shell aliases
and unexported shell functions aren't available, and to put tools on PATH or load functions in the command.

enforced_by: review

### R-T6ZVQ: Failed creates keep the session

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::a_host_start_failure_after_allocation_retains_the_error_session_and_ownership

### R-TNJT3: Restart after a completed preparation

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::d3_ready_restart_skips_clone_and_hook

### R-9MZ90: No automatic repetition

Farhelm refuses to repeat a preparation automatically when it was interrupted or its record is missing, corrupt or
ambiguous.

enforced_by:
test:crates/farhelm-supervisor/src/launch.rs::d3_clone_started_restart_is_refused_without_rerunning_anything,
test:crates/farhelm-supervisor/src/launch.rs::d3_corrupt_state_file_fails_closed,
test:crates/farhelm-supervisor/src/launch.rs::d3_absent_state_file_fails_closed,
test:crates/farhelm-supervisor/src/launch.rs::d4_killed_shim_never_repeats_the_hook_or_spawns_the_agent

### R-QE606: Retrying an accepted create

The key is the create's original idempotency key.

enforced_by: test:crates/farhelm/tests/e2e/create_idempotency.rs::a_completed_keyed_create_replays_after_a_reboot,
test:crates/farhelm-supervisor/src/service/core.rs::a_fresh_checkout_creates_exactly_one_directory_and_replays, review

### R-RAZTM: Reconciliation and its refusal

enforced_by: review

### R-PHCN9: An unestablished directory is never adopted

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::an_ambiguous_planned_checkout_never_adopts_a_foreign_directory

### R-TA5D5: Deleting an unresolved session

The directory stays for manual inspection, and Delete's result names it as the not-archived notice does (R-74JV4).

enforced_by:
test:crates/farhelm-supervisor/src/service/teardown.rs::deleting_an_unresolved_plan_names_and_preserves_the_unknown_path

### R-WX9YP: Which launches add suggestions

Agent-requested or failed launches add none. A confirmed configuration import replaces the history with the one the file
carries, so it can bring suggestions no launch here made and drops this machine's earlier ones, the removed hosts'
included (R-YQD2C).

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::only_user_checkouts_teach_global_repository_history

### R-4F17H: One shared repository history

An import replaces the whole history (R-WX9YP).

enforced_by:
test:crates/farhelm-helm/src/store.rs::global_checkout_repository_history_uses_new_admissions_and_survives_host_removal,
test:crates/farhelm-helm/src/sessions_tests.rs::github_repository_rest_preserves_recents_offline

### R-B4VPF: Filtering suggestions

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_valid_typed_pair_is_always_the_first_suggestion,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::repository_history_loads_on_open_and_enter_picks_a_filtered_match

### R-4X34Q: Suggestions come only from history

enforced_by: review

### R-5HJ9N: Saved repository setups

enforced_by: test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::a_checkout_setup_chooses_its_repository,
review

### R-DB50D: Checkout paths stay out of folder history

enforced_by: review

### R-05NVN: Delete leaves the repository alone

Beyond R-08S7B (the final reference moves the checkout into the trash): the move takes the directory intact, without
inspecting, resetting or cleaning its repository state. An external Git worktree can still point to the repository's old
path after the move. Permanently deleting the checkout from Trash can destroy commits made in that worktree if the only
copy is in the archived repository.

enforced_by: review

### R-CAKMB: Dedicated ownership

Farhelm owns the reserved spare container and anything already in it as soon as its parent serves as a checkout root,
including when that root defaults to the sandbox home.

Every session in the checkout or one of its canonical subdirectories holds a reference, even after exit (R-QQ90R). The
user is responsible for dependencies they or an agent create elsewhere (R-GQKEJ). A linked worktree, a symlink into the
checkout or a detached process using its files gives no extra reference. The dependency alone does not delay archiving
or removal. Working folder protections (R-RXSFZ) and the rules for cleaning up the session's own processes (R-690V3,
R-A2RY0) still apply.

enforced_by: review

### R-NCW8M: Out-of-band manipulation

Farhelm adds no complexity to detect or defend against these changes.

enforced_by: review

### R-469DZ: The foreign-replacement guard

Replacing a folder inside the guard's check-then-move window is unsupported.

enforced_by:
test:crates/farhelm-supervisor/src/working_copies.rs::archive_move_fails_closed_on_a_foreign_object_at_the_source,
review

### R-AT4SS: Nothing in the spare container is protected

Anything in that container that Farhelm did not put there, including a spare or building folder removed and recreated,
is out of band, and Farhelm may adopt it and delete it. For example, a launch can take a replaced spare as its own, and
a later cleanup then deletes what the launch left behind. Everywhere else the guard applies as stated (R-469DZ).

enforced_by: review

### R-K281D: The limits of the acceptance

The ownership checks that still apply are installer checksum matching, uninstall refusing unknown app-bundle entries,
and the symlink and canonical-path rules. Tampering with the state directory has its own rule (R-YNHM8), which keeps
these checks.

enforced_by: review

### R-QQNRA: Reboots and remounts stay supported

R-W0T59 is the identity rule that makes this hold for checkouts recorded with a creation time. Checkouts recorded before
creation times were stored keep inode-and-device comparison (R-FE45V), and checkouts on filesystems that report no
creation time stay unconfirmed (R-WW17C), so a device-number change across a reboot or remount refuses those checkouts
rather than guessing.

enforced_by:
test:crates/farhelm-supervisor/src/working_copies.rs::a_changed_device_number_with_matching_birth_time_is_the_same_folder

### R-DAM8Y: A root other accounts can write to

Examples are a group-shared folder or a sticky, `/tmp`-style directory. The user keeps the root, and so its checkouts
and the trash inside it, where only the user can write. The ownership and archive promises of this part and the
checkouts-trash part assume no other account can create, replace, or take over entries in the root.

enforced_by: review

### R-CNXHS: A root shared between hosts

An example is a network mount that two hosts both see. Each host's supervisor knows only its own sessions.

enforced_by: review
