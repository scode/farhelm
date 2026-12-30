+++
kind = "area"
scope = "Session-owned Tensorlake sandboxes: launch gating and confirmation, creation phases and failure cleanup, idle/suspend, Clone/Replace/restart in a sandbox, last-session Delete and the seal, toolbar Suspend/Resume"
+++

# Sandbox sessions

This part covers sessions that run in a Tensorlake sandbox created for them from a recipe: how such a launch is offered,
confirmed and created, what happens when it fails, idling and suspension, which session actions stay in the sandbox, and
how Delete removes the sandbox with its last session. Recipes and their snapshots are in the environments-recipes part,
Tensorlake hosts added by hand in the tensorlake-hosts part, and container sessions in the environments-containers part.
"The sandbox's Farhelm" means the supervisor running inside the sandbox.

## Summary

**What a sandbox session is**

- R-QNERE: A sandbox session is an ordinary session in a named Tensorlake sandbox made from a recipe for that launch,
  using ordinary host machinery; ordinary creates from the GUI or other hosts' agents cannot target its session-owned
  host.
- R-E8CPJ: A sandbox's host has no permanent rail icon, is not an ordinary launch destination and is hidden from outside
  agents' host listings.
- R-PKRT6: Hosts lists a sandbox with ordinary diagnostics and controls. Sidebar attention and updates include it. The
  main window counts sandboxes that may be billing and links to Hosts, with no controls of its own.
- R-9V9W1: A sandbox session's host label is `<recipe> sandbox`, with the cube mark in session metadata.

**Launching in a new sandbox**

- R-X40DV: After New sandbox, Recipe lists options with a cube mark. When the loaded catalog has no compatible base,
  explain recipes and offer a single Open Settings → Recipes in Destination. A launch refusal can have its own button
  (R-9BKQW). Show size only for Tensorlake-capable bases. No snapshot, a snapshot larger than the recipe's disk, no API
  key or no readable SSH key disables a recipe. A container-only recipe stays unavailable with its reason and no size.
  For a missing snapshot, a separate Build snapshot or Retry action warns about billing, requires the saved API key and
  readable SSH key, and starts or joins the Settings operation only on explicit activation. Show the same progress,
  failure and Retry, with a path to Recipes when blocked. Never build on implicit submission, change the target or
  launch on completion. When a finished build loses its button or a Settings update, close or account read (R-9BKQW)
  removes a Settings button on the setup line, the empty recipe guidance or a refusal, keep Open Settings → Recipes even
  with every snapshot ready. If focus was there or would return there, move it to Open Settings → Recipes, never Build
  snapshot or Launch. Recipe choices show the optional display label alongside the immutable name. Before new creation,
  flag a disk smaller than the snapshot and point to Rebuild snapshot.
- R-DHHS2: New sandbox says in one line which Tensorlake setup is missing and links to Settings → Tensorlake, which
  holds the key-registration command. Farhelm cannot check registration, so once the API key and Farhelm's SSH key are
  there, the line says to register the SSH key until a recipe has a built snapshot.
- R-8N38Y: A sandbox session launch never starts a missing software snapshot build; Add host keeps its build-if-missing
  behavior.
- R-HD03Q: The sandbox launch action's accessible name includes "new <recipe> sandbox".
- R-CTE70: A note by the destination explains the sandbox is per session, bills while running, Suspend stops CPU/memory
  billing, last Delete removes it. When the helm's current estimate for a launchable recipe includes preparing its
  snapshot, a second note says the launch may do that first, with the wait, the billed temporary sandbox and the
  reasons, even if the creation question is skipped.
- R-G5A4N: In a new sandbox, managed checkout uses the default checkout folder or else the sandbox home; Folder is fixed
  to the home, without Browse or recents.
- R-1FQYB: Launching asks "Create a sandbox for this session?" with size, pricing, suspension, both idle timeouts and
  deletion warnings. Cancel creates nothing. The question discloses possible billed preparation even when currently
  unnecessary. Confirmation covers the named recipe, place, session ownership, size and disclosed work, excluding a
  missing software build. Cancel has focus. The summary says deleting the last session deletes the sandbox and
  identifies the disconnected timeout.
- R-NHF77: Missing or mismatched confirmed scope, including size, refuses before registration or billing. The launcher
  keeps the draft and asks again with current facts on the next press.
- R-H5QV0: On user launcher paths, only "Create Tensorlake sandboxes without asking" skips the sandbox question
  (templates, quick launches and GUI Clone use the same path); agent new-environment launches use their approval card
  instead (R-VC2HW). Enabling that setting authorizes a user's launch that skips the question to use the chosen recipe's
  current saved size without pinning a pre-press preview (detail); a launcher skip sends no confirmed size, applies to
  one attempt only, survives no reuse through refresh, and requires the provider's current authorization at admission.
- R-708AY: Before any billed launch work (preparing a fresh snapshot or creating the sandbox) the helm records the
  session-owned host and a name starting `farhelm-sess-<helm tag>-`.
- R-KGN2Y: The helm creates the sandbox from a fresh prepared snapshot with a 30-minute idle timeout and automatic
  resume off, then connects normally.
- R-NV79D: Tensorlake's idle timeout for session sandboxes is fixed at 30 minutes after disconnect. The creation
  switch's note and the launcher's help for a new sandbox explain it alongside Farhelm's configurable timeout while
  connected.
- R-XVXMX: Sandbox launch progress names Preparing, Creating a sandbox, Starting Farhelm in the sandbox, then session
  launch, each with elapsed time; no placeholder session is shown. The active preparation step shows its message and
  reason accessibly even without a place host. Until Tensorlake has started the sandbox, the creating step's message
  says what Farhelm is waiting for: while the create request is out, that it can take several minutes when Tensorlake is
  busy, and after that Tensorlake's reason for the wait, or that the sandbox has yet to start if it gives none.
- R-EDWSR: The sandbox launch task belongs to the helm; closing a client cancels neither it nor its cleanup.
- R-5J4XP: If SSH later refuses the key, launch fails with the registration remedy and tries to delete the new sandbox
  and snapshots (accepted gap in detail).

**When a launch fails**

- R-DS5H8: When a new sandbox launch fails before confirmed session creation, try to delete only that sandbox and its
  snapshots. Show "Not launched." unless the sent create has no usable answer and cleanup fails too. Then say the
  session may have started and tell the user to check Hosts before deleting or launching again. Explain what cleanup
  failed and why without assuming the sandbox still exists.
- R-F4YP1: That cleanup may end an agent that had started before its create reply was lost (known gap).
- R-7EY82: Failed cleanup or a helm crash leaves the named sandbox visible in Hosts, or under Sandboxes not on this helm
  without a host record, for explicit deletion (known gap).
- R-QXVS1: After confirmed creation, an agent, clone or hook failure is an ordinary session error.
- R-5TXJT: Nothing resumes, continues or cleans up an interrupted sandbox launch at helm startup; transparent recovery
  is not promised (known gap).

**Idling and suspension**

- R-AM9XZ: While connected, Farhelm automatically suspends an idle billed sandbox (session-owned or standalone)
  regardless of jobs in extra shell tabs, after the configured timeout (default 30 minutes, adjustable or off in
  Preferences) and a fresh live check (blocking activity and timer resets in detail). Known or uncertain background work
  blocks suspension. After disconnect Tensorlake's idle timeout still applies (30 minutes for session sandboxes, 24
  hours for standalone on Usage Credits).
- R-G76VW: If the helm vanishes while the gateway keeps the connection open, the environment's remote helper exits so a
  leaked SSH session cannot keep the sandbox running.
- R-D7275: Every supervisor connection a current helm makes to an environment or ordinary SSH host ends after about two
  minutes without input from the helm, tunnels or not. Checks for setup, Update and uninstall on ordinary SSH hosts, and
  connections from older helms that omit the deadline, have no such limit (known gap).
- R-ZCW1J: Named sandboxes keep files on suspension, and snapshot storage still bills.
- R-4TF9J: A helm restart reconnects a running sandbox and leaves a suspended one suspended; Farhelm never resumes one
  automatically.
- R-0AT2H: Status decides manual Suspend's activity question and feeds the live auto-suspend check. A wrong reading can
  skip or add that question, or suspend an active session after the idle timeout. Suspend preserves frozen processes.
  Even with correct status, idle suspension can freeze running commands in extra shell tabs until Resume, and Settings →
  Hosts warns about it.

**Templates, Clone, Restart and Replace**

- R-43XN2: Recipe templates, Clone, quick launch and recent setups carry the immutable recipe name and place apart from
  host identity. A missing recipe, a missing place host or a non-home Folder makes that placement inapplicable. So are a
  container host's templates after a new identity is adopted for it (a reinstall included), after a configuration import
  strips its identity for matching this computer's (R-CC2S1), or after a check finds another machine or user account
  than the one recorded, at the saved address of an unused SSH container host with no recorded Farhelm identity. That
  lasts until the user picks a container host again, or an editor opened earlier saves the old one back (R-TSDZ2).
- R-SM6K2: Recent setups for a sandbox restore the recipe and place and obtain a fresh environment, never the old host.
- R-QFTN1: Clone of a sandbox session targets the recipe for a fresh sandbox with the source's launch and repository
  intent, never a disk copy.
- R-9Y3T0: With a sandbox session open, New preselects its recipe for a new sandbox with that sandbox's home Folder
  default, never the old host or folder.
- R-NNPK9: Restart, Restart with, Replace and Replace with stay in the existing sandbox.
- R-9XTR3: Replace in a sandbox creates the replacement first; removing the source is session-only and never destroys
  the sandbox or files.
- R-MSM0D: A failed or ambiguous sandbox Replace keeps the sandbox, names it and reports what is known. Leftovers or
  manual recovery are accepted.
- R-SQ92G: If the replacement is admitted first, Delete removes only the source and Replace succeeds even if it finds
  the source already gone. If Delete seals the sandbox first, creation fails and Replace reports the sandbox is being
  deleted.

**Delete and the seal**

- R-21Z2X: A user Delete of a sandbox session removes the sandbox only with its last session, or through the warned
  whole-sandbox Delete.
- R-CNY1E: No Delete decides from the helm's list, a cache or helm-side storage that a session is the sandbox's last
  one.
- R-NE49M: A connected Delete asks the sandbox's Farhelm, in one step after in-flight commands, to delete the session
  and seal if none remain.
- R-GF2WF: A sealed sandbox permanently refuses every new session and run from any source, with or without a helm (list
  in detail). Once the helm knows of the seal, it also refuses to Suspend or Resume the sandbox.
- R-TQ7SN: The seal survives a restart of the sandbox's Farhelm and is never lifted.
- R-CGF1W: The sandbox session Delete confirmation states both outcomes (the session and its checkout, permanently and
  not to the trash, or the whole sandbox if last) and is never skipped.
- R-T5Y4Q: A sandbox session's Delete confirmations are never skipped.
- R-KDK57: The Delete confirmation says it stops the session's running processes and closes its tabs, even in a sandbox
  or container that stays.
- R-NZZMZ: A non-last Delete removes only the session, discarding its checkout (unless shared), and reports how many
  sessions remain if known within 20 s.
- R-CWXNF: If it was the last session, the helm destroys the sandbox through the ordinary Tensorlake deletion path.
- R-3XMAB: A sealed sandbox's Farhelm reports the seal in every session listing, so the helm can finish deletion after a
  lost Delete reply.
- R-TDR5H: The helm saves the seal before its first destruction attempt and, after a restart, tries once to finish each
  remembered deletion.
- R-4S0RT: During deletion Hosts and the sidebar show the sandbox and its sessions as being deleted, with session
  actions unavailable. When a failed deletion leaves a seal record with a failure, Hosts shows the reason with **Retry**
  and the sidebar shows the reason and offers **Details** to open Hosts for retry. The session rows say **Delete
  failed**. Without a known seal at the start, a failed whole-sandbox Delete restores ordinary rows. The reason comes in
  the reply or, if late, the notices bell.
- R-DVKFK: Deleting the last two sessions at once can briefly show "the sandbox stays" for one Delete before the other
  seals; the list then corrects it (known gap).

**When Delete cannot ask the sandbox**

- R-T9JPD: If the helm cannot send the session Delete (e.g. suspended, needs update) nothing was decided; an unanswered
  sent Delete may still act.
- R-ADJTZ: When the helm cannot confirm an outcome and answers within 20 s with the whole-sandbox option, the window
  offers it if the user has not moved on.
- R-HE8FA: The whole-sandbox confirmation warns everything in the sandbox (incl. unlisted sessions), except any snapshot
  a recipe on this helm uses as its base, will be removed and that resuming/updating avoids it. A reconnect during
  session deletion replaces this offer with a fresh question about the session and what happens if it is last.
- R-9953G: Delete sandbox in Hosts always acts on the whole sandbox after its own confirmation, whether or not its
  Farhelm answers; it destroys the sandbox or, when no saved key can confirm that, may forget it after a second question
  (R-ZSN74).
- R-XTYXT: Sandbox and snapshot cleanup finish before the host and its session entries are forgotten, unless the user
  chooses to forget a sandbox no saved key can confirm (R-ZSN74); a failure within 20 s shows a reason and allows retry.
- R-GEPV5: A sandbox sealed then suspended or unreachable before the helm read the seal shows no sessions until reached;
  Delete sandbox in Hosts is the way out (known gap).

**Bounded replies**

- R-9DAVH: A session's sandbox Delete, the whole-sandbox Delete and Retry each answer within 20 seconds and carry on
  past that.
- R-1CJK0: A session Delete still running at 20 s answers that it may still delete the session (and sandbox). The
  desktop keeps that answer on the session as a neutral notice until the user dismisses it, the session leaves the list,
  its sandbox is being deleted or is gone, another action starts on the session, or the window resets. The list later
  shows the outcome, and the notices bell the reason if it failed or could not be confirmed.
- R-6T8VQ: A late "nothing decided" does not offer the whole-sandbox Delete at once; the next Delete offers it once the
  sandbox shows not connected.
- R-AJ1SR: A late whole-sandbox Delete shows the sandbox as being deleted. If it then fails, a sandbox known to be
  sealed when the Delete began shows the reason with Retry. Any other returns to its ordinary state, with the reason in
  the notices bell.
- R-7MKHY: A Retry still running past 20 s shows its outcome on the sandbox in Hosts, a new failure with its reason and
  Retry again.

**Bulk Delete**

- R-YKQTS: Bulk Delete sends one per-session Delete per marked session of a connected sandbox; its Farhelm takes them
  one at a time and the last one seals if nothing else remains.
- R-F6ZZ7: Offer whole-sandbox Delete once per sandbox while the helm cannot ask it. If the sandbox reconnects while the
  question is open, withdraw that offer and ask afresh about deleting only the selected sessions, including the
  last-session consequence. Identify each row's outcome.
- R-V1F7P: Partway through a bulk Delete, a refusal leaves that row with its reason, while a 20-second bound reply to a
  session Delete leaves that row with the neutral notice of R-1CJK0 and holds back later rows for that environment with
  a carries-on notice. Neither ever becomes a whole-sandbox Delete without the warned confirmation.
- R-0KDNY: Whole-sandbox deletion moves nothing to the checkout trash and shows no archive cue or not-archived notice;
  checkout tooltip and Delete text explain sandbox destruction.

**Suspend and Resume from a session**

- R-WK9P2: A sandbox session's toolbar offers Suspend with a pause glyph immediately left of Stop and suspend, which
  condenses to Stop & suspend to fit beside a tunnel pill at 650 pixels (R-57121).
- R-W3T7H: Suspend freezes processes without stopping them and Resume continues them; both act on the whole sandbox,
  including leftover sessions.
- R-N0VYH: Session Suspend uses the host activity check. Stop and suspend exempts only freshly confirmed work on the
  clicked session or eligible marked targets, and only where Stop permits ending that work. The Stop warning about
  working agents, live shells and tabs applies independently unless skipped. Combine both in one question, including any
  mixed-selection warning.
- R-HE14H: While suspended, Resume is the filled primary control with a play glyph. Stop and suspend, Restart and
  Replace are disabled. Clone and Delete stay available.
- R-N6RSX: The suspended unavailable card says "Session suspended", explains preserved processes and snapshot-storage
  billing, and offers Resume.
- R-VX6TW: Hosts and the suspended session card show suspension progress, time and recorded cause. They leave migrated
  and externally observed suspensions unattributed. Repeating Suspend preserves the recorded cause.
- R-14BD4: Suspended sandbox rows have grey titles and a pause-marked Suspended badge.
- R-39JPZ: A sandbox session's row menu offers Suspend/Resume and explains that Clone creates a new sandbox.

**Stop and suspend**

- R-5Y41Z: Session-owned sandboxes replace plain UI Stop with Stop and suspend even without tabs. If ownership or
  provider is unresolved, withhold plain Stop and explain why. The helm refuses plain UI Stop on session-owned
  sandboxes. Standalone sandboxes and single-session agent Stop keep plain Stop.
- R-JNWNQ: Stop and suspend is the only stop control in the sandbox row menu and open-session header, even with session
  confirmations skipped. Its description and hover help, including on both marked surfaces, warn that other sessions
  freeze until Resume.
- R-CCZG5: Stop and suspend requests host Suspend only after all selected Stops finish cleanly. A failed Stop rules out
  recovery for the group. Otherwise incomplete cleanup or a failed Suspend offers activity-checked Suspend.
- R-KND66: If Stop and suspend has not finished within 20 seconds, the answer says it may still be running and that
  suspension requires every selected Stop on that host to finish cleanly.
- R-QNYE5: The desktop shows the helm's Stop-and-suspend deadline as a neutral notice in the row, menu and header until
  the user dismisses it, the host is suspended/deleting or another action starts.
- R-J29DE: A supervisor timeout during Stop and suspend appears as a Stop failure.

## Rules

### R-QNERE: An ordinary session in its own sandbox

The sandbox is named and created from a recipe for that launch. Its session-owned host uses the ordinary Tensorlake
connection, credentials, tunnels, updates and lifecycle machinery. Ordinary creates from the GUI or from agents on other
hosts cannot target the session-owned host row; its initial launch, internal Restart and Replace paths and creates from
its own agents use it (R-E9HP7).

enforced_by:
test:crates/farhelm-helm/src/store.rs::session_sandbox_registration_persists_ownership_without_changing_defaults, review

### R-E8CPJ: The sandbox's host stays out of the way

The sandbox's sessions appear under All.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::ordinary_agents_cannot_delete_or_target_other_environments,
review

### R-PKRT6: Managed like any host

Opening Hosts lists the sandbox with its ordinary diagnostics and applicable controls; updates, problems and progress
also appear in the existing sidebar attention area. Update all and automatic updates include it under their ordinary
rules. The aggregate count (R-K8ZS0) includes the sandbox while running or uncertain, even without a session. The count
links to Hosts and has no management controls of its own.

enforced_by: review

### R-9V9W1: The host label

The label is the recipe's name followed by "sandbox". Session metadata uses this label, including the hover summary card
and the unavailable-host card's own explanation where it names the host. The helm's version-mismatch advice (R-SD8RV)
and the troubleshooting line keep the exact resource name or alias where they name the host. For the host row in Hosts
and attention, see R-3YMM2.

enforced_by: test:crates/gui/farhelm-gui/src/session_list/summary_tests.rs::environment_summary_matches_the_sidebar,
test:crates/gui/farhelm-gui/src/session_pane/environment_tests.rs::unavailable_environment_names_the_recipe_and_troubleshoots_the_exact_host,
review

### R-X40DV: Choosing a recipe

When the loaded catalog has no compatible base, explain recipes and offer **Open Settings → Recipes**. The Destination
card has only one such button, even if the last recipe disappears while Settings is open. The launch refusal can have
its own button (R-9BKQW).

After **New sandbox** is chosen in the host picker, Recipe shows CPUs and memory for each base Tensorlake can run.
Without a built snapshot such a recipe is disabled with **No snapshot yet**. A missing API key, or an absent or
unreadable local Farhelm SSH key, also disables it. A saved size on a container-only recipe stays hidden.

A snapshot larger than the recipe's disk disables the recipe too, with the size it needs and where to rebuild. The
launcher's own Build snapshot is not offered then, since it only builds a missing one.

Leaving the dialog keeps the work running. Refresh readiness without replacing the draft. If another build finished
first, refresh instead of rebuilding. Check this at admission (R-327ED).

A finished build takes its button away. If the button had focus, focus goes to the launcher's **Open Settings →
Recipes** button, which stays, so that pressing Enter once more cannot start a sandbox. The same holds when the build
finishes behind Settings, or behind another dialog or menu over the launcher, and closing that would have returned focus
to the button. The same rule covers a Settings button disappearing from the setup line, the empty recipe guidance or a
refusal alert during the updates, close and account read in R-9BKQW. When a template shortcut itself removes the
control, R-ESBSE applies. Keep **Open Settings → Recipes** even when every snapshot is ready, whether or not the
disappearing button held focus. Only redirect focus if it would otherwise be lost. Neither **Build snapshot** nor
**Launch** is a fallback.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::first_recipe_returns_to_safe_control,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::sandbox_recipes_are_listed_with_their_mark_size_and_refusal,
test:crates/gui/farhelm-gui/src/launcher/environment_tests.rs::a_container_base_never_lists_sandbox_resources,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::entering_new_sandbox_chooses_the_first_built_recipe_and_names_the_missing_key,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::new_sandbox_before_setup_keeps_the_draft_and_sends_nothing,
test:crates/gui/farhelm-gui/src/launcher/environment_tests.rs::a_new_sandbox_is_refused_for_each_missing_prerequisite_in_the_old_order,
test:crates/gui/farhelm-gui/src/launcher/environment_tests.rs::a_snapshot_too_large_for_the_disk_refuses_a_new_sandbox,
test:crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs::a_missing_snapshot_is_built_beside_its_recipe_without_touching_the_draft,
test:crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs::enter_builds_only_on_the_build_button,
test:crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs::a_build_finished_behind_settings_leaves_focus_off_launch,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::a_recipe_fix_under_settings_keeps_enter_off_launch,
test:crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs::a_failed_build_offers_retry_and_a_refusal_says_why,
test:crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs::a_blocked_build_leads_to_settings_and_notices_the_fix,
test:crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs::closing_the_launcher_leaves_the_build_running,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_build_of_only_a_missing_snapshot_never_replaces_one

### R-DHHS2: The Tensorlake setup line

The line shows whether or not a recipe is chosen. When the account could not be read, it gives that reason. Otherwise it
names the first thing missing: the API key, then a readable SSH key, then registration. Nothing is called missing before
the account has been read, and the registration reminder waits for the recipe catalog. A snapshot build connects with
the key, so a built snapshot shows that the key was registered at that time, not that a key created since is, or that
another Tensorlake account has it. A launch that Tensorlake refuses for its key names the remedy itself (R-HMWNP).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::the_setup_line_names_the_first_missing_step,
test:crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs::the_setup_button_leads_to_settings_and_gives_focus_back,
test:crates/gui/farhelm-gui/src/launcher/environment_tests.rs::only_an_account_read_and_incomplete_tags_new_sandbox,
review

### R-8N38Y: Launch never builds

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::recipe_session_preflight_never_builds_a_missing_software_snapshot

### R-HD03Q: The launch action's name

The name includes **new <recipe> sandbox** when the destination is a new sandbox.

enforced_by: review

### R-CTE70: The destination note

The note says that the sandbox is for this session, that it bills while running, that Suspend stops CPU and memory
billing, and that deleting its last session removes the sandbox and its files.

The preparation note is an estimate (R-623VR). Another launch can finish the preparation first, and a snapshot that
passes 24 hours reads stale only at the next re-read (R-W1BBG), so a launch can also prepare without the note.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::a_press_asks_before_creating_a_sandbox_with_cancel_focused,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::new_sandbox_says_when_a_launch_may_prepare_first,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::the_preparation_notice_is_for_a_built_sandbox_recipe,
review

### R-G5A4N: Folder and checkout in a new sandbox

Managed checkout uses the default checkout folder when set and the sandbox's own home otherwise, including when the
recipe's GitHub token is used for a private clone.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/environment_tests.rs::the_home_folder_is_fixed_while_a_recipe_is_chosen,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::new_environments_disable_folder_results_wide_and_narrow,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::new_sandbox_uses_global_repositories_without_the_source_hosts_checkout_folder

### R-1FQYB: The creation question

The inline question **Create a sandbox for this session?** names the recipe, CPU, memory and disk, links Tensorlake
pricing, and explains suspension, both idle timeouts (R-NV79D) and irreversible file deletion. The summary shared with
Add host (R-HW2HV) explains that storage still bills while suspended. The connected timeout defaults to 30 minutes,
adjustable or off in Settings → Hosts. The disconnected timeout is fixed at 30 minutes. **Create and launch** confirms
that scope as displayed.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::a_press_asks_before_creating_a_sandbox_with_cancel_focused,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::the_creation_question_scrolls_from_cancel_in_a_small_window,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::cancel_creates_nothing_and_keeps_the_draft,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::create_and_launch_sends_the_size_shown_before_a_catalog_edit

### R-NHF77: A changed size asks again

A change in whether disclosed preparation is needed does not itself invalidate confirmation.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::recipe_session_consent_refuses_stale_size_before_allocating,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::recipe_session_refuses_unbound_or_forged_consent,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::a_proposal_ahead_of_the_catalog_needs_a_fresh_press,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::create_and_launch_sends_the_size_shown_before_a_catalog_edit

### R-H5QV0: Only one setting skips the question

For user-initiated launches — the launcher, recipe templates, their quick launches and GUI Clone — only "Create
Tensorlake sandboxes without asking" skips the sandbox creation question. Agent-requested new-environment launches
(`create --recipe`, recipe templates, and agent Clone of a sandbox session) instead use the new-environment Allow/Deny
approval card as the creation confirmation (R-4DZPF, R-VC2HW).

When "Create Tensorlake sandboxes without asking" is enabled, the user has opted out of the sandbox creation question
for their own launches. A launch that skips the question is authorized at the chosen recipe's current saved size at
admission, without pinning a pre-press preview snapshot, including when it continues from an inline hook-setup answer.
Because no preview size is confirmed, a launcher skip sends no confirmed size. It applies to one attempt only, is never
granted by a later refresh while the launcher stays open, and still requires the provider's current skip authorization
at admission. A launch that still asks while the setting is on is bound to the size its question showed (R-NHF77).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/environment_tests.rs::only_a_sandbox_asks_before_creating_unless_its_setting_skips_it,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::the_setting_skips_the_question_with_an_unconfirmed_create,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::a_press_after_a_create_on_the_skip_setting_asks,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::clone_asks_when_the_proposal_withdraws_the_opening_skip,
test:crates/gui/farhelm-gui/src/launcher/environment_tests.rs::a_second_account_read_never_grants_the_skip,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::recipe_session_rechecks_skip_before_registration,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_sandbox_template_on_a_number_key_comes_back_to_ask_before_creating,
review

### R-708AY: Ownership is recorded before billed work

The helm records the session-owned host row and the reserved sandbox name before any billed work, including preparing a
fresh snapshot and creating the sandbox, so nothing billed exists that Farhelm has not recorded as its own. The prefix
is how leftovers are found under Sandboxes not on this helm.

enforced_by:
test:crates/farhelm-helm/src/store.rs::session_sandbox_registration_persists_ownership_without_changing_defaults, review

### R-KGN2Y: Creating the sandbox

The helm ensures a fresh prepared snapshot, creates the named sandbox with a 30-minute idle timeout and automatic resume
off, connects, uses ordinary credential delivery and tunnel setup, and creates the session. Credential and tunnel
problems keep their ordinary warning behavior.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::setup_retry_on_a_leftover_session_owned_row_keeps_the_idle_timeout,
review

### R-NV79D: A fixed idle timeout

The note covers both hosts and sessions (R-V9CHH). The launcher's help for a new sandbox explains both timers for
session sandboxes.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::sandbox_launch_help_distinguishes_the_two_idle_timeouts,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::setup_retry_on_a_leftover_session_owned_row_keeps_the_idle_timeout,
review

### R-XVXMX: Launch progress

Launch progress and errors reuse the existing operation surfaces. The progress names, in order:

1. **Preparing <recipe> for sessions…**, when needed, with the escaped step message and the first-use, rebuild, age over
   24 hours or version-change explanation;
2. **Creating a <recipe> sandbox…**, with an escaped message until Tensorlake has started the sandbox: while the create
   request is out, that it can take several minutes when Tensorlake is busy; after that, any reason Tensorlake gives
   (known capacity codes in plain words), or else that Farhelm is waiting for the sandbox to start;
3. **Starting Farhelm in the sandbox…**;
4. ordinary session launch.

enforced_by: test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::creation_progress_follows_the_wait_through_ssh,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_lost_create_reply_replaces_the_busy_note_before_recovery,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_start_timeout_uses_the_last_answer_even_if_later_checks_fail,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::recipe_session_progress_names_its_steps_in_sandbox_words,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::recipe_session_progress_leaves_selection_when_preparation_begins,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::the_pill_explains_a_sandboxs_preparation,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::the_pill_wraps_a_preparations_reason_instead_of_clipping_it

### R-EDWSR: The helm owns the launch

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::recipe_session_failure_cleanup_runs_after_the_202_and_retains_failed_cleanup,
review

### R-5J4XP: A refused key

Other failures keep their own reason.

Accepted gap: brief billing and visible failed cleanup.

enforced_by: review

### R-DS5H8: Cleaning up after a failed launch

If an ordinary new launch fails before the helm has confirmed session creation, including a lost create reply, it
attempts to delete that newly created sandbox and its snapshots. It never destroys any other sandbox. Show **Not
launched.** with the reason even after a lost reply if cleanup succeeded. If the create went unanswered and cleanup
failed, name what cleanup failed and why without assuming the sandbox still exists (R-0NTQR).

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::recipe_session_task_publishes_success_and_cleans_a_connected_create_failure,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::recipe_session_failure_cleanup_runs_after_the_202_and_retains_failed_cleanup

### R-F4YP1: Cleanup after a lost reply

enforced_by: review

### R-7EY82: Leftovers stay findable

Resources whose cleanup failed or whose launch was interrupted are kept for explicit deletion: in Hosts when the host
record exists, otherwise discoverable by the reserved prefix under **Sandboxes not on this helm**.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::failed_session_sandbox_cleanup_stays_visible_for_explicit_retry,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::recipe_session_failure_cleanup_runs_after_the_202_and_retains_failed_cleanup

### R-QXVS1: After creation, failures are ordinary

The sandbox is not cleaned up for them.

enforced_by: review

### R-5TXJT: No recovery of an interrupted launch

enforced_by: review

### R-AM9XZ: Idle suspension while connected

An open supervisor connection counts as activity for Tensorlake. Farhelm times the whole host independently, starting
fresh on helm startup, connection or Resume. Active terminal and direct-agent input resets the clock. A focus event,
resize, pointer movement without a button or scrolling alone does not.

The full interval must pass after blocking activity clears. A disconnected host, a failed, pending or incomplete session
listing, provisioning, an in-flight session mutation (including an attachment upload, launch and single or grouped Stop
and suspend), an unanswered checkout Trash delete, an unanswered request to clear the host's cached repositories or an
approval pending for an agent on this host prevents auto-suspend. A pending approval counts on the asking host only. A
checkout Trash delete or a request to clear the host's cached repositories counts until the host answers or the request
fails. The discard sent when ready checkouts are turned off does not count. Neither does the Trash removal that
continues after the answer (R-69JHM). A suspension pauses it until Resume. The helm checks again with a fresh, complete
supervisor listing before suspending. Running and Unknown block, even if the session is marked blocked. A direct agent's
confirmed background work also blocks while Waiting. Incomplete information about child activity after a gap blocks even
when the parent reads Waiting or Idle. Otherwise Waiting, Idle, Exited, Error and Interrupted permit suspension. Input
in extra shell tabs still resets the timer. Processes in those tabs do not block suspension. A host with zero sessions
remains eligible. Traffic through outbound or localhost tunnels and file downloads are not activity signals, so a
sandbox used only through them can be suspended; its tunnel listeners stay and work again after Resume (R-8K2DW).

Accepted gap: in Codex (Farhelm), when only a subagent awaits permission and no other subagent or outliving command
runs, an active main turn reads Waiting without confirmed background work. That turn alone does not prevent automatic
suspension (R-ZHVGQ, R-N0Z5E, R-SCEC9).

An open voice recording counts on the target host just like an upload (R-2P4J5). The desktop app tells the helm when the
recording opens and ends. Opening the microphone and listening block idle suspension. A kept recording (R-3J7J9) does
not. The full idle interval starts over when the recording ends or is cancelled. If the window disconnects from the
helm, is displaced by a newer connection or the app quits, the recording stops counting even if the helm never got the
end message.

The desktop app stops the recording after ten minutes opening a microphone (including during a live switch) and keeps
earlier audio. This releases the hold and restarts the full idle interval (R-2P4J5). Once the first buffer arrives, the
recording limit counts audio samples. If the microphone then delivers no more samples for five seconds, the Mac app
stops recording, keeps the speech recorded so far and releases the hold. The full idle interval starts over. Pausing
between words doesn't trip this check. A working microphone keeps delivering samples even in silence.

When the helm goes away the two-minute silence limit still applies (R-G76VW). Tensorlake's disconnected fallback is 30
minutes for session sandboxes (R-KGN2Y) and 24 hours on Usage Credits for standalone hosts (R-5NZCP, R-V9CHH), even with
Farhelm's timer off.

enforced_by:
test:crates/farhelm-helm/src/environment/auto_suspend.rs::the_live_listing_decides_whether_to_freeze_the_host,
test:crates/farhelm-helm/src/environment/auto_suspend.rs::background_work_and_gaps_each_veto_idle_suspend,
test:crates/farhelm-helm/src/terminal.rs::term_ws_with_tab_and_lease_together_carries_both_on_one_attach,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_shell_job_changes_no_row_and_earns_no_hint,
test:crates/farhelm-helm/src/ui_channel_tests.rs::voice_recording_blocks_idle_until_stop_or_disconnect,
test:crates/farhelm-helm/src/sessions_tests.rs::a_trash_delete_on_a_slow_host_answers_at_the_bound_and_its_late_result_shows,
test:crates/farhelm-helm/src/checkout_config.rs::cache_clear_timeout_keeps_activity_until_the_reply,
test:crates/farhelm-helm/src/environment/auto_suspend.rs::late_activity_or_disabling_cancels_a_clean_listing,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_opening_times_out_in_an_inactive_window,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_lost_microphone_keeps_the_audio_to_send,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_live_switch_opening_times_out, review

### R-G76VW: A leaked connection cannot keep a sandbox running

The remote helper exits after the input-silence limit.

Why: a leaked SSH session must not keep the sandbox running, and billing, indefinitely.

enforced_by: test:crates/farhelm/tests/stdio_exit.rs::silent_open_stdin_exits_at_the_idle_limit

### R-D7275: Where the deadline applies

Current helms set the deadline on every environment supervisor connection and on every ordinary SSH supervisor
connection, with or without outbound tunnels (R-GFD8X). Until it passes, an agent's request can still wait on a
connection whose helm is gone (R-96PYD). When the helm's computer sleeps for longer, the connection ends and is made
again after it wakes. An agent's request that was waiting for the user's approval ends with it; one that would change
something reports its outcome as unknown (R-66SF7).

Provisioning checks on ordinary SSH hosts set no deadline (R-6E396). Older helms that omit the deadline leave the helper
waiting. Farhelm older than 0.36.0 refuses the option before the hello, so the helm then asks such a host once more
without it, only to learn its version (R-6E396); the host shows that it needs an update (R-HECB1).

enforced_by: test:crates/farhelm-helm/src/ssh.rs::tensorlake_stdio_always_passes_the_idle_option,
test:crates/farhelm-helm/src/access.rs::environment_stdio_is_unconditional_and_inner_exec_is_quoted,
test:crates/farhelm/tests/e2e/tcp_relays.rs::ssh_host_tunnels_follow_identity_and_the_live_connection,
test:crates/farhelm-helm/src/manager.rs::a_host_too_old_for_the_input_deadline_still_shows_its_version, review

### R-ZCW1J: Suspension keeps files

enforced_by: review

### R-4TF9J: No automatic resume

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_suspended_sandbox_is_never_dialed_and_resumes_by_itself, review

### R-0AT2H: Status and suspension

Manual Suspend can ask unnecessarily or skip a question on a mistaken reading. Even a fresh live listing can misclassify
a working agent as idle. The helm resets the timer on user input, but a quiet active session can still freeze. Resume
continues the frozen processes (R-S5M76). This risk is accepted. Conversely, a reading stuck at Running or Unknown, or a
direct agent unable to account for all its background work, keeps the sandbox running and billing while connected until
the reading changes or the user suspends it. The activity check uses session status, including for a shell session. It
does not sample jobs in extra tabs. Settings → Hosts says beside the idle timeout that a command in an extra shell tab,
even a quiet foreground one, can pause until the sandbox is resumed.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::suspend_asks_when_a_session_works_or_its_activity_is_unknown,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::suspend_goes_at_once_when_every_session_there_is_idle,
test:crates/gui/farhelm-gui/src/settings/tests.rs::idle_auto_suspend_saves_only_minutes_and_blocks_import_and_close

### R-43XN2: Recipe targets in templates

Recipe templates, Clone, quick launch and recent setups carry the recipe and its selected place (Tensorlake or a
container host) separately from an installed-host identity, never both. Missing recipes and missing place hosts are
inapplicable, and so is a recipe with a non-home Folder.

A container host's templates lose their place in the cases below. They then name no host, stay listed and are refused
when applied until the user picks a container host for them.

- The user adopts a new identity for that host. The templates change in the same step.
- A configuration import strips an SSH host's recorded identity because it matched this computer's (R-CC2S1). Every
  other imported host keeps its templates, including one that never had a recorded identity.
- A check finds a different Linux machine or user account than the one recorded, at the saved address of an SSH
  container host with no recorded Farhelm identity, while no containers, images or helpers remain there. Changing the
  address or the Tailscale setting in Farhelm is the user's own choice and disables nothing (R-T9NMW).

Accepted gaps: a host with a recorded Farhelm identity keeps its templates until a new identity is adopted for it, even
if another machine answers for Podman there in the meantime. A host with no recorded machine and account has nothing to
compare, so its templates stay enabled.

enforced_by: test:crates/farhelm-helm/src/store.rs::adoption_parks_container_templates_and_forgets_container_setups,
test:crates/farhelm-helm/src/store/config_bundle.rs::import_parks_only_the_colliding_hosts_container_templates,
test:crates/farhelm-helm/src/store.rs::moved_container_claims_disable_choices_at_full_sync,
test:crates/farhelm-helm/src/store.rs::container_choices_survive_protected_claims_and_route_edits,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::a_missing_recipe_or_removed_place_host_is_refused_with_nothing_applied,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::a_legacy_recipe_template_becomes_a_sandbox_target,
test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::a_clone_whose_recipe_is_gone_keeps_it_unavailable, review

### R-SM6K2: Recent setups

Recipe recent setups carry recipe and place, never the disposable host's install identity.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/environment_recents_tests.rs::an_environment_setup_shows_by_a_chosen_recipe_with_no_host_connected,
test:crates/gui/farhelm-gui/src/launcher/environment_recents_tests.rs::an_environment_setup_brings_its_own_destination

### R-QFTN1: Clone creates a new sandbox

Clone resolves the source to its recipe and creates a new sandbox from it.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::clone_of_an_environment_session_starts_a_fresh_one_from_its_recipe

### R-9Y3T0: New beside an open sandbox session

Beyond R-WF938 (New beside an environment session preselects its environment): this includes the quick switcher's New
row. The quick switcher's Quick launch row instead uses the quick-launch placement rule. A missing recipe stays
unavailable rather than silently choosing another host. The normal creation confirmation still applies.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::new_beside_an_open_environment_session_preselects_its_recipe_and_place,
review

### R-NNPK9: These stay in the sandbox

None of them creates a new sandbox.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/environment_tests.rs::restart_with_and_replace_with_keep_the_existing_environment,
test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::replace_with_of_an_environment_session_keeps_its_environment

### R-9XTR3: Replace never destroys the sandbox

Replace keeps the ordinary create-before-source-removal order. Its removal of the source is ordinary session deletion on
the sandbox's Farhelm, which never seals and never destroys the sandbox, and every failed or ambiguous outcome keeps the
sandbox and its existing files.

enforced_by: review

### R-MSM0D: A failed Replace

A failed or ambiguous Replace keeps the existing sandbox, reports what is known, and identifies its name.

Accepted gap: partial failures can leave several sessions, and rare failures may require manual data recovery. Farhelm
adds no transparent recovery to hide this case.

enforced_by: review

### R-SQ92G: Replace racing Delete

If a Replace's new session is admitted before a user Delete of its source, that Delete is not the sandbox's last and
removes only the source, and Replace's own removal of the source finding it already gone counts as success. In the other
order the sealed sandbox refuses Replace's create, and Replace reports that the sandbox is being deleted.

enforced_by: review

### R-21Z2X: The sandbox goes with its last session

A user Delete of a sandbox session goes to the sandbox's Farhelm and removes the sandbox only with its last session. The
warned whole-sandbox Delete (R-HE8FA) instead destroys the whole sandbox, including unlisted sessions and files, without
any proof of which sessions it holds.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_delete_with_other_sessions_left_keeps_the_environment,
test:crates/farhelm-helm/src/agent_requests.rs::the_last_sessions_delete_destroys_the_environment

### R-CNY1E: Only the sandbox knows its sessions

Why: only the Farhelm running inside the sandbox knows which sessions it holds; the helm's list can miss some (a Replace
whose reply was lost, sessions started there while the helm was not connected).

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_delete_with_other_sessions_left_keeps_the_environment,
test:crates/farhelm-helm/src/agent_requests.rs::the_last_sessions_delete_destroys_the_environment, review

### R-NE49M: Delete and seal in one step

When the helm is connected to the sandbox's Farhelm, Delete asks it, in one step that waits for the session's in-flight
Farhelm commands to finish, to delete this session and, if no other session of any kind remains (one still launching or
restarting counts), to **seal** the sandbox.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::the_last_sessions_delete_seals_and_refuses_every_new_session_or_run,
test:crates/farhelm-supervisor/src/store.rs::the_seal_counts_every_other_row_and_is_written_only_when_none_remain

### R-GF2WF: What the seal refuses

A sealed sandbox refuses, permanently, from any source and with or without a helm connected: creates, Replace's
replacement, agent spawns and creates, a retry of an earlier create that would launch, recovery of a managed-checkout
launch, Restart, Restart with and new terminal tabs. A replay that only answers for an existing session still answers
(R-KY294).

Once the helm knows of the seal, it refuses Suspend and Resume too, whether the deletion is in progress or failed, and
also after a helm restart once the seal is saved (R-TDR5H). Retry and status checks go on. A seal the helm has not read
yet blocks neither (R-GEPV5).

enforced_by: test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::sealed_sandbox_refuses_lifecycle_before_lookup,
test:crates/farhelm-helm/src/environment/podman/tests.rs::sealed_container_refuses_lifecycle_before_inspection,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::failed_unsealed_deletion_still_allows_resume_and_suspend,
test:crates/farhelm-supervisor/src/service/handlers.rs::the_last_sessions_delete_seals_and_refuses_every_new_session_or_run,
test:crates/farhelm-supervisor/src/service/handlers.rs::a_create_retry_after_the_seal_is_refused,
test:crates/farhelm-supervisor/src/service/handlers.rs::recovering_an_accepted_checkout_launch_after_the_seal_is_refused,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::setup_of_a_sealed_sandbox_is_refused_before_it_takes_the_host

### R-TQ7SN: The seal is permanent

enforced_by: test:crates/farhelm-supervisor/src/service/handlers.rs::the_seal_outlives_a_supervisor_restart

### R-CGF1W: The Delete confirmation

The confirmation says that the session and its checkout are deleted, the checkout permanently and not to the trash
unless another session uses it, and that if it is the last session in the sandbox, the sandbox, every process and file
in it and its snapshots, except any that a recipe on this helm uses as its base, are deleted too. Its action is **Delete
session**. Skip session confirmations does not skip it.

Why: it may destroy the sandbox.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::a_connected_sandboxs_delete_asks_its_farhelm_and_says_what_stays,
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::the_header_and_the_shortcut_always_ask_an_environment_delete

### R-T5Y4Q: Delete always asks

This holds whatever the Skip session confirmations switch says. The same promise appears in R-CGF1W (the confirmation's
wording) and R-KZ5JW (in the destructive-consent part, for every environment session).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::the_header_and_the_shortcut_always_ask_an_environment_delete,
review

### R-KDK57: Delete names what it stops

enforced_by: review

### R-NZZMZ: A Delete that is not the last

Only the chosen session is removed, with its checkout discarded rather than moved to the checkout trash (unless another
session still uses that checkout). The result says the sandbox stays and how many other sessions it holds, as its
Farhelm counted them, when that answer comes within 20 seconds.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::a_delete_with_other_sessions_left_removes_only_that_one_and_counts_the_rest,
test:crates/farhelm-supervisor/src/service/teardown.rs::environment_deletes_discard_or_abandon_only_a_checkouts_last_reference

### R-CWXNF: The last Delete destroys the sandbox

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::the_last_sessions_delete_destroys_the_environment

### R-3XMAB: The seal is reported in listings

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::a_sealed_supervisor_reports_the_seal_even_when_its_listing_fails,
test:crates/farhelm-supervisor/src/service/handlers.rs::a_sealed_listing_too_large_for_a_frame_still_reports_the_seal,
test:crates/farhelm-helm/src/agent_requests.rs::a_listed_seal_is_finished_by_the_helm_and_a_failure_waits_for_retry

### R-TDR5H: The helm remembers the seal

The one attempt after a helm restart is made as soon as the helm can take the host, including for a sandbox it cannot
reach.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::startup_finishes_a_remembered_seal_on_a_suspended_sandbox,
test:crates/farhelm-helm/src/store.rs::schema_89_remembers_only_the_first_seal_attempt_until_host_removal

### R-4S0RT: Showing a deletion

While deletion runs, Hosts and the sidebar attention area show the sandbox as being deleted, and its sessions show as
being deleted with their actions unavailable. When a failed deletion leaves a seal record with a failure, Hosts shows
the reason with **Retry**, and the sidebar attention area shows the reason and offers **Details** to open Hosts for
retry. A session's row says **Deleting…** while the deletion runs and **Delete failed** while a failed deletion waits
for Retry. A compact row says it in the name of its mark and in the row's description. After a failure awaiting Retry
the mark's hover help points to Hosts.

A whole-sandbox Delete without a known seal at the start returns the sandbox and its rows to their ordinary state on
failure. A timely failure gives the reason in the reply (R-XTYXT), a late one in the notices bell (R-AJ1SR).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/compact_tests.rs::a_compact_row_says_its_sandbox_is_being_deleted,
test:crates/gui/farhelm-gui/src/session_list/compact_tests.rs::a_compact_row_says_its_containers_delete_failed,
test:crates/farhelm-helm/src/agent_requests.rs::a_listed_seal_is_finished_by_the_helm_and_a_failure_waits_for_retry,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::failed_deletes_show_the_reason_and_open_hosts_for_retry,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::the_bars_stop_and_delete_are_unavailable_while_every_marks_environment_is_being_deleted,
review

### R-DVKFK: Two last Deletes at once

Known gap: deleting a sandbox's last two sessions at once (from the window and an agent, say) can briefly show "the
sandbox stays" for one Delete just before the other seals it.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::two_deletes_of_the_last_two_sessions_end_with_one_deleted_and_one_sealed,
review

### R-T9JPD: When the Delete cannot be sent

A sent request that goes unanswered may still be running, or may already have deleted the session and sealed the sandbox
if it was the last.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::a_delete_that_cannot_be_decided_offers_nothing_but_the_warning

### R-ADJTZ: Offering the whole-sandbox Delete

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::a_rows_unasked_delete_offers_the_whole_sandbox_delete,
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::an_unasked_answer_after_the_user_moved_on_stays_on_the_row

### R-HE8FA: The whole-sandbox Delete's warning

The confirmation warns that every session, process, file, checkout, unpushed change and snapshot in the sandbox, except
any snapshot that a recipe on this helm uses as its base, will be removed, including sessions Farhelm does not list
because they were started while it was not connected, and that resuming or updating the sandbox first lets Farhelm
delete just this session. **Delete session and sandbox** proceeds. It works while the sandbox is suspended or
disconnected, through the ordinary Tensorlake deletion path. If the sandbox reconnects while the user decides on a
session's Delete, withdraw the whole-sandbox offer and ask afresh about session deletion, including what happens if it
is last.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::a_new_connection_replaces_the_headers_unasked_offer,
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::a_suspended_sandboxs_delete_is_the_warned_whole_sandbox_delete,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::session_delete_destroys_the_whole_suspended_sandbox_with_explicit_consent,
review

### R-9953G: Delete sandbox in Hosts

Host Delete sandbox always uses the whole-sandbox removal path and its own confirmation.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::delete_sandbox_always_asks_naming_the_sandbox_and_what_goes_with_it,
test:crates/gui/farhelm-gui/src/hosts/menu/tests.rs::a_sandbox_hosts_menu_offers_delete_sandbox_and_no_remove,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::a_sandbox_no_key_can_confirm_is_forgotten_only_after_a_second_question

### R-XTYXT: Cleanup before forgetting

A later failure is covered by the bounded-reply rules (R-AJ1SR). Only **Delete sandbox** in Hosts offers to forget a
sandbox (R-ZSN74). When a session's Delete, a bulk Delete or **Retry** ends because no saved key can confirm the
deletion, the sandbox stays listed and the reason names **Delete sandbox** in Hosts.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::the_rest_removal_deletes_the_sandbox_before_forgetting_the_host,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::failed_session_sandbox_cleanup_stays_visible_for_explicit_retry,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::deletions_from_elsewhere_send_the_user_to_hosts

### R-GEPV5: A seal the helm has not read

enforced_by: review

### R-9DAVH: Deletes answer within 20 seconds

Why: the maintainer prefers bounded replies.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::an_environment_delete_answers_at_the_bound_and_its_late_answer_lands,
test:crates/farhelm-helm/src/agent_requests.rs::a_whole_environment_delete_answers_at_the_bound_and_carries_on

### R-1CJK0: A slow session Delete

The notice shows in the row, menu and header, after a bulk Delete too. A bulk action that skips the session starts
nothing on it and keeps the notice. A filter, a truncated listing or a failed read cannot establish absence.

The list then shows how the Delete ended, without the count of other sessions the sandbox holds. A Delete that decided
nothing leaves the session listed to delete again, with the reason in the notices bell (R-CP3RF). The notice stays on
the session then too, until one of the endings above.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::an_environment_delete_answers_at_the_bound_and_its_late_answer_lands,
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::a_504_at_the_bound_is_not_a_failure_but_a_refusal_shows,
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::a_slow_delete_waits_for_proof_the_session_is_gone,
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::a_slow_delete_yields_to_host_deletion_in_either_order,
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::a_reset_forgets_a_slow_delete,
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::a_replace_blocked_by_a_host_change_keeps_the_slow_delete,
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::an_unsent_plain_stop_keeps_the_slow_delete_notice,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_queued_delete_that_never_starts_keeps_only_a_still_current_notice,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::a_grouped_request_supersedes_a_held_siblings_notice,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::bulk_stop_keeps_a_slow_delete_on_an_excluded_session,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::a_busy_sibling_withholds_only_its_host

### R-6T8VQ: A late "nothing decided"

While the sandbox stays connected but its Farhelm does not answer, **Delete sandbox** in Hosts is the way out, once the
earlier Delete has ended.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::the_lane_is_whole_only_when_a_current_read_lists_the_host_not_connected

### R-AJ1SR: A slow whole-sandbox Delete

A whole-sandbox Delete still running past the bound shows the sandbox as being deleted until it ends. If it then fails,
a sandbox already known to be sealed when that Delete began shows as being deleted with the reason and **Retry**.

Any other sandbox returns to its ordinary state, and the notices bell says that the deletion failed or could not be
confirmed, and why.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::a_whole_environment_delete_answers_at_the_bound_and_carries_on, review

### R-7MKHY: A slow Retry

enforced_by: review

### R-YKQTS: Bulk Delete in a connected sandbox

Each request is the per-session Delete of R-NE49M.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_connected_environments_marked_sessions_each_get_their_own_delete

### R-F6ZZ7: Bulk Delete in a sandbox the helm cannot ask

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::reconnect_before_a_bulk_answer_replaces_the_shared_delete,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::an_unconnected_environments_marked_sessions_share_one_whole_delete

### R-V1F7P: A bulk Delete never escalates by itself

A refusal leaves the refused row with its reason. When a per-session Delete reaches the 20-second reply bound without an
answer, that row keeps the neutral notice of R-1CJK0, and any remaining marked rows for that same environment are held
back with a notice that the earlier Delete carries on. Neither outcome ever escalates to a whole-sandbox Delete without
the warned confirmation.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_504_identifies_the_slow_delete_and_stops_its_environments_queue,
review

### R-0KDNY: No archive for a destroyed sandbox

The ordinary checkout archive cue and not-archived notice of managed checkouts do not apply.

enforced_by: review

### R-WK9P2: Suspend in the toolbar

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/environment_tests.rs::the_header_suspends_and_resumes_beside_stop,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_pill_at_650_pixels_condenses_the_actions_beside_it

### R-W3T7H: Suspend and Resume act on the whole sandbox

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_suspend_resume_preserves_the_host_and_is_idempotent,
review

### R-N0VYH: The same activity check as Hosts

The exemption covers Running and confirmed background work while Waiting. A skipped row or a Stop that must refuse a
live or working agent gets no exemption. A fresh activity reading cannot widen the consent given at the click (R-9BG71).
Unknown or stale status and incomplete child activity reports still prompt even on selected sessions. Every other
session and the connected host and complete, fresh listing requirements of R-0QQ0X still count. An Idle session with
complete observations alone needs no activity question.

Independently ask about a working agent, live shell or open terminal tabs on a Stop target unless session confirmations
are skipped (R-94YRK). Combine this with any required activity or mixed-selection warning in one question. Skipping the
Stop warning never waives those other warnings (R-HXPNJ).

enforced_by: test:crates/gui/farhelm-gui/src/session_pane/environment_tests.rs::the_headers_suspend_asks_after_its_read,
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::only_conclusive_fresh_statuses_let_suspend_go_ahead,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::only_unconditionally_stopped_fresh_running_rows_are_exempt,
test:crates/gui/farhelm-gui/src/session_pane/environment_tests.rs::tabless_stop_and_suspend_asks_about_its_own_work,
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::suspend_reads_its_hosts_own_listing_before_going_ahead

### R-HE14H: Controls while suspended

The row menu keeps Stop and suspend disabled too (R-KJ5VF). The narrow header still reads Stop & suspend.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::the_menu_offers_the_environment_commands_by_phase,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_pill_at_650_pixels_condenses_the_actions_beside_it,
test:crates/gui/farhelm-gui/src/session_pane/environment_tests.rs::the_header_suspends_and_resumes_beside_stop, review

### R-N6RSX: The suspended card

enforced_by: test:crates/gui/farhelm-gui/src/session_pane/environment_tests.rs::the_suspended_card_says_so_and_resumes

### R-VX6TW: Suspension wording

A confirmed suspension can come from Suspend, Stop and suspend or idle auto-suspend. A saved completion time without a
known cause still shows that time. For an external suspension, show when Farhelm noticed it instead.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::the_suspended_detail_and_the_names_are_the_providers,
review

### R-14BD4: Suspended rows

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::a_suspended_row_has_its_badge_and_a_stopped_container_never_does

### R-39JPZ: The row menu

enforced_by: review

### R-5Y41Z: Stop on a session-owned sandbox

Plain Stop would leave the sandbox running and billing. Withhold it with an explanation whenever the host's ownership or
provider is unresolved. Single-session agent Stop (R-CH25D) keeps its existing scope.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::plain_http_stop_refuses_only_the_session_owned_sandbox,
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::plain_stop_waits_for_the_host_registry,
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::the_menu_offers_the_environment_commands_by_phase,
review

### R-JNWNQ: Stop and suspend is the only stop control

The description and hover help say that other sessions freeze until Resume. A quiet host can proceed without a question,
so the control itself must explain the scope. On the marked bar and combined menu, plain Stop can appear alongside Stop
and suspend for other sessions but never targets a session-owned sandbox (R-X4PSX).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::stop_and_suspend_from_the_menu_describes_only_the_remaining_tabs,
review

### R-CCZG5: Suspend only after a clean Stop

For one session the helm marks incomplete cleanup with `StopAndSuspendCleanupIncomplete` and a failed Suspend after a
clean Stop with `StopAndSuspendSuspendFailed`. Both show the helm's explanation without a Stop prefix. The row offers
Suspend alongside it, and so does the open session: in the banner below its header, or on the interrupted or
missing-terminal card that shows the message in the banner's place (R-2DFP2, R-ZW3YM). Recovery checks host activity
afresh, including the clicked session, and never retries Stop. It clears when the host is suspended or deleting, or when
the user dismisses it or starts another action on the session. Dismissing the message leaves Suspend in the menu.

For grouped Stops, `SkippedCleanupIncomplete` and `Failed` after clean Stops offer the same recovery on each affected
row. Preserve the cleanup notice on each session that has one. If any Stop fails, `SkippedStopFailed` takes precedence
even over incomplete cleanup. Give no recovery button on that host. Show **Stop:** and the reason on failed rows. On
siblings explain why suspension was withheld without a Stop prefix, alongside any cleanup notice.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::only_post_stop_failures_offer_recovery,
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::both_post_stop_markers_offer_only_checked_suspend,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::the_card_offers_suspend_after_a_stop_that_suspended_nothing,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::stop_and_suspend_never_suspends_before_its_stop_finishes

### R-KND66: A slow Stop and suspend

One 20-second reply bound covers all selected Stops and Suspend on that host together. The work carries on after the
answer. Each targeted row shows the neutral notice (R-QNYE5). The rows and host show the current state.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::stop_and_suspend_answers_at_the_reply_bound_and_suspends_after

### R-QNYE5: The deadline notice

The notice shows even when the host phase is still unchanged. It clears when the host is suspended or deleting, or when
the user dismisses it or starts another action on the session.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::a_marked_stop_and_suspend_timeout_shows_until_the_host_suspends,
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::deletion_and_the_next_session_action_clear_stop_and_suspend_notices

### R-J29DE: A supervisor timeout is a Stop failure

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::stop_and_suspend_returns_supervisor_timeout_without_helm_marker,
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::an_unmarked_stop_and_suspend_timeout_is_a_stop_failure
