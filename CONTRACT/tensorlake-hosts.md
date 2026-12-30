+++
kind = "area"
scope = "Tensorlake sandbox hosts: Add host form and setup from prepared snapshot, Suspend/Resume, launch on suspended host, Delete sandbox, reserved name prefixes, Tensorlake Settings section (key, SSH key, creation switch)"
+++

# Tensorlake sandbox hosts

A Tensorlake sandbox host is a host whose machine is a Tensorlake sandbox that Farhelm created. This part covers adding
one, its setup from a prepared snapshot, its status and dialing, Suspend and Resume, launching on a suspended host,
Delete sandbox, the reserved sandbox names, and the Tensorlake section of Settings. Ordinary host behavior is in the
hosts parts, recipes in the environments-recipes part, and sandbox sessions (a sandbox that belongs to one session) in
the environments-sandbox-sessions part.

## Summary

**Farhelm owns the machine**

- R-NA0CR: A Tensorlake sandbox host Farhelm created is not merely forgotten on removal, and its destination cannot be
  corrected.
- R-48K13: A Tensorlake host can belong to a sandbox session; it follows these host rules except where the sandbox
  sessions part gives sessions their own controls and consequences.
- R-ZSN74: Removing a recorded sandbox terminates it and deletes its snapshots, except any that a recipe on this helm
  uses as its base, forgetting the entry only after both succeed; a refused or keyless removal keeps it listed, unless
  no saved key can confirm the deletion and the user then chooses to forget it (detail).
- R-6ZWQB: If **Delete sandbox** fails after its 20-second reply, the notices bell says why and the sandbox stays
  listed. One already known to be sealed shows the reason with Retry in Hosts instead. If no saved key can confirm
  deletion, the notice points to **Delete sandbox** in Hosts. Only deleting again can offer to forget the entry.
- R-SQ526: With neither a saved sandbox ID nor an outstanding create, Delete removes only the entry, with or without a
  saved API key, without contacting Tensorlake or touching any same-name sandbox. The Hosts confirmation warns the user
  to check Tensorlake for leftovers if a crash or an older version lost the records.
- R-2GEDF: An outstanding Tensorlake create whose sandbox ID is unknown recovers its sandbox by exact recorded name
  without asking; cleanup then targets the recorded ID.
- R-8ZHNE: Hosts calls it **Delete sandbox**, offers no Uninstall, and always asks with a plain dialog that names up to
  five known sessions, counts the rest (or says more when truncated) and warns that every session goes.
  `Remove hosts without asking` never skips it.
- R-7S8S4: An agent's `farhelm agent host remove` of a Tensorlake sandbox host is refused: only the user deletes such a
  host's sandbox.
- R-B9R0S: In the configured Tensorlake account, sandbox names starting `farhelm-host-`, `farhelm-sess-`,
  `farhelm-build-` or `farhelm-prepare-` are Farhelm's reserved namespace.
- R-D3VYB: A reserved-prefix Tensorlake sandbox that no host, recipe build or preparation on this helm owns is a
  leftover; deleting a leftover asks for confirmation.

**Status and dialing**

- R-5BZGG: Before each connection attempt a Tensorlake host asks Tensorlake whether its sandbox is running, never while
  connected.
- R-EGQGR: Farhelm skips connection attempts while a sandbox is suspending or suspended. A suspending sandbox may still
  incur running charges. Only confirmed suspension or a failed resume shows grey **Suspended**. An existing ownership
  refusal takes precedence (detail).
- R-JGN2F: Farhelm re-checks a suspended sandbox each re-probe interval and reconnects when it runs again, but never
  resumes a sandbox on its own.
- R-BPR6W: A sandbox that Tensorlake no longer has, asked with a key known to reach it, makes the host unreachable with
  the advice to delete it. Under any other key its status stays unknown (R-MB905), and a failed connection advises
  saving the key it was created with or deleting the host.
- R-MB905: When Tensorlake cannot settle the status (no key, an outage, “not found” under a key not known to reach the
  sandbox, or a different sandbox of the same name), Farhelm dials the sandbox anyway, unless setup has not yet recorded
  where Farhelm is installed there (R-W601X).

**Suspend and Resume**

- R-8HXRD: Suspend and Resume require a saved sandbox ID or an outstanding create request; an ID resolved by name is
  saved before either action is sent.
- R-MQH4Q: Hosts offers **Suspend** for Tensorlake hosts unless suspended, suspending, resuming or shown as being
  deleted, a failed deletion waiting for Retry included (even with the supervisor unreachable); **Resume** is in the
  menu and the suspended row.
- R-0QQ0X: Suspend asks first unless the host is connected and a complete, fresh listing rules out work, including
  background work (Stop and suspend exception and accepted Codex child-permission gap in detail).
- R-D008V: The Suspend confirmation is titled **Suspend <host>?**, names up to five known sessions, counts the rest (or
  says more when truncated) and has Cancel and Suspend in the footer; close, Escape and Cancel dismiss without
  suspending.
- R-HBM0E: Suspension preserves running processes and sessions; the card over a session on a suspended standalone host
  offers **Resume host**, and says that the session continues on resume if its last known status was Running, Waiting or
  Idle.
- R-655AB: Farhelm automatically suspends idle standalone and session-owned Tensorlake sandboxes after the timeout in
  Preferences, unless turned off, even with running jobs in extra shell tabs (blocking activity in R-AM9XZ).
- R-6HA0W: Farhelm shows **Suspending…** with a spinner and elapsed time until confirmation, then **Suspended** with
  completion time and recorded cause. An early failure reconnects and shows its error for an interactive request,
  logging only for idle auto-suspend. A suspension found underway shows when Farhelm noticed it without attribution.
- R-8AHAF: Resume shows **Resuming…**, with a spinner and elapsed time, during the Tensorlake call, then **Connecting…**
  while a fresh connection is established.
- R-XZHA5: A Suspend or Resume unfinished after 20 seconds answers that it carries on; the host keeps its transitional
  state, and a later failure ends as it would have.
- R-SQRNA: After the 20-second answer, the failure reason of a Suspend or of a Resume from Hosts or a session reaches
  only the helm log; the launcher's own Resume is tagged and its outcome reported back.
- R-Y79SG: While suspending or resuming, the host offers no competing lifecycle action and no host setup or update.
- R-5A7X4: Repeating Resume on an already-running, connected sandbox preserves its live sessions' connections.
- R-D5WNZ: In Hosts, the sandbox name, recipe and resources use the normal subdued details styling.

**Launching on a suspended host**

- R-6J06Y: A launch on a suspended host resumes it and waits for a fresh connection, retrying within one minute while
  another operation holds the host (failure cases in detail). It is refused, without a Resume, while the sandbox's setup
  has not recorded where Farhelm is installed.
- R-EZK2T: The launcher shows its own **Resuming** preparation through the provider call and reconnection (quick launch
  too), saying the session starts when the host is ready.
- R-TFC91: A failed launch preparation uses the launcher's refusal alert: **Restart error.** for Restart with, **Not
  launched.** otherwise.
- R-HPPWE: When the launcher's own Resume fails, the draft returns at once with the reason after **Resuming the host
  failed:**, however the failure arrived (cases in detail).
- R-B4C16: Only the launcher's own Resume is reported to the launch; another surface's Resume reaches it only through
  host state, and a host another surface is suspending or resuming stays unavailable for a new launch.

**Adding a sandbox host**

- R-Q7DTF: **Add host** offers **SSH** and **Tensorlake sandbox**; Podman containers are created only for sessions,
  through the launcher.
- R-Y8MF7: A sandbox needs a Name and a saved recipe; **New recipe…** edits and saves a recipe inside the dialog;
  without an API key the form points to Settings → Tensorlake. Add and setup rerun disclose possible generation of a
  missing SSH key before the probe, even when confirmation is skipped.
- R-KVEEM: The inline recipe editor opens at **New recipe**, focuses Name, keeps Cancel and Save in the pinned footer,
  and has no Recipes back button.
- R-QRKZW: Help under Name distinguishes the host name from the generated `farhelm-host-…` sandbox name. Recipe shows
  the base, package and tunnel counts, and size only for Tensorlake-capable bases. A container-only recipe stays
  unavailable with its reason and no size. Recipe choices show the optional display label alongside the immutable name.
  Before new creation, flag a disk smaller than the snapshot and point to Rebuild snapshot.
- R-HW2HV: Continue opens the setup confirmation **Create Tensorlake sandbox · `<Name>`** with size, numbered steps,
  Copy plan and a billing callout (contents in detail). The confirmation and Copy plan name the recipe and disclose
  permitted billed work, including any conditional build or preparation even if the current steps omit it. The summary
  names the recipe, who deletes the sandbox and which disconnected timeout applies, using recorded ownership on a rerun.
  Cancel has initial focus (R-YNKQ8, R-DJG9G). Only Add offers Back.
- R-AFB81: **Back** returns to Name and Recipe without creating anything; the next Continue obtains a fresh plan.
- R-2BNDN: Only **Create Tensorlake sandboxes without asking** skips the sandbox confirmation (setup reruns too); the
  ordinary host-setup preference neither skips it nor is changed by it. On Add, enabling it authorizes creating from the
  chosen recipe at its probed current saved size without pinning the form's pre-probe preview (detail). The helm
  distinguishes an answer from a skip when consuming the offer and rechecks the provider's current skip authorization on
  Add and rerun.
- R-7QNC4: Cancelling the sandbox confirmation retires the displayed creation offer immediately.
- R-198J4: A new Tensorlake host appears as soon as its setup run is accepted, before any snapshot or sandbox exists,
  and shows progress in the usual setup view. Its sandbox creation step carries the same wait message as a session
  launch (R-XVXMX).

**Setup**

- R-5NZCP: A new Tensorlake host's setup builds the recipe snapshot if missing (or joins its running build), ensures the
  prepared snapshot, and creates the sandbox at recipe size with the maximum idle timeout and automatic resume off
  (reruns: R-Q9K79).
- R-3DFEJ: Each recipe's snapshot build first checks that its base boots systemd as init; setup refuses, with an
  explanation, a sandbox where systemd is not running.
- R-VPE1W: The supervisor starts on the sandbox's boot; setup connects and delivers credentials without installing
  Farhelm again.
- R-B2292: **Prepare snapshot** appears only when needed, with a fixed explanation that stays visible while waiting,
  including in folded progress.
- R-Q9K79: New hosts on every base use the snapshot path; reruns on existing hosts and Update keep the ordinary install
  path; interrupted creates recover their own saved facts (detail).
- R-BZABV: Claude Code and terminal Codex get recipe API endpoint authentication through Farhelm-launched processes. A
  Codex API endpoint precludes Codex (Farhelm) (R-JQ5EK).
- R-CVCVV: Credential delivery runs before each connection becomes usable and when a named token is replaced; updates
  rely on it; credential files are private from upload start.
- R-DMMTA: A sandbox whose user-supplied base already holds Farhelm supervisor state is refused, and Farhelm never
  connects to a supervisor whose copied state it refused.
- R-RHMWC: Failed or interrupted sandbox setup keeps host and sandbox listed. Until setup has recorded where Farhelm is
  installed, Hosts offers no Update and offers the setup rerun instead, also after the app restarts, unless work on the
  host is under way or Hosts shows the sandbox as suspended, changing state, being deleted or with a failed deletion; an
  unknown create outcome keeps the host listed until it settles or the user forgets it (R-ZSN74), and absence settles
  after 15 minutes, only under the key that sent the create.

**The Tensorlake section of Settings**

- R-DA67P: The Tensorlake section opens, above the API key, with a large red "EXPERIMENTAL:" warning, shown whether or
  not its settings load (wording in detail).
- R-RAVMJ: The Tensorlake API key is explicitly saved, shared helm configuration stored unencrypted (and said so); it is
  never returned except in an explicit opt-in configuration export, and settings replies report only whether one is
  saved.
- R-QAZZH: Tensorlake key Save stores or replaces a pasted key (whitespace trimmed), asking first when Farhelm could not
  confirm that the new key can see every recorded sandbox, build and snapshot. A blank field keeps the saved key.
  **Clear** asks first with Cancel focused. Explain that it removes the saved Tensorlake API key even with another key
  in the field. Do not repeat either value in the question. Only confirmation removes it.
- R-DHQA5: Tensorlake **Test** lists the account's sandboxes with the saved key, never unsaved text, and reports the
  count or the refusal inline.
- R-KXZ37: Until Farhelm's Tensorlake SSH key exists, the section offers **Create SSH key**; opening Settings never
  creates it.
- R-DG6BQ: Once the key exists, the section shows its one-time `tl sbx ssh keys add` command with **Copy**, and says
  Farhelm cannot check the registration.
- R-2TZG2: The helm tag is four lowercase letters or digits derived from the helm's registry, stable for the life of its
  state, and carried by its sandboxes' names.
- R-J3KXK: Recipes and their editor live in the separate **Recipes** section, not in Tensorlake.
- R-A3C6M: **Sandboxes not on this helm** keeps its heading and Refresh visible even when none are found.
- R-TCJM8: **Create Tensorlake sandboxes without asking** is off by default and saves only on helm acknowledgement;
  `Set up new hosts without asking` never covers sandboxes.
- R-V9CHH: The Tensorlake section explains Farhelm's configurable idle timeout while connected and Tensorlake's timeouts
  after disconnect (24 hours on Usage Credits for an ordinary host sandbox, 30 minutes for a session sandbox).

## Rules

### R-NA0CR: A sandbox host is two host-registry exceptions

It is the exception to two host-registry rules: removing it is not merely forgetting it, and its destination cannot be
corrected.

Why: Farhelm owns the machine and not only the entry.

enforced_by: review

### R-48K13: Hosts that belong to a sandbox session

The sandbox sessions part's exceptions include the failed-Replace case where several sessions remain in one sandbox.

enforced_by: review

### R-ZSN74: Removing a recorded sandbox

A removal Tensorlake refuses, or one made without a saved API key, leaves the host listed with the reason, and removing
it again finishes the job once the saved key reaches the sandbox. How the helm waits, sweeps and bounds each call is
R-PEHDG. A kept snapshot still costs money. Farhelm cannot see recipes on other helms, so a base only they use is
deleted. “Not found” counts as deleted only under a key known to reach the sandbox or snapshot. When Tensorlake answers
“not found” to a key not known to reach it or refuses that key access to it, or when the saved key is rejected or
missing, a second question offers to forget the entry and warns that the sandbox may still exist and cost money. No
setting skips that question, and an outage never leads to it.

Why: Suspend snapshots outlive their sandbox and keep billing.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::removal_terminates_then_sweeps_the_sandboxes_snapshots,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::removal_keeps_the_snapshot_a_recipe_uses_as_its_base,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_removal_that_cannot_read_the_recipes_deletes_no_snapshot,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_removal_that_cannot_finish_keeps_the_row,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::removal_is_idempotent,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::a_deletion_no_saved_key_can_confirm_keeps_the_host,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::an_ordinary_failure_never_offers_to_forget,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::hosts_offers_to_forget_a_sandbox_and_does_it_on_consent,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::consent_forgets_only_what_is_still_unconfirmed,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::a_sandbox_no_key_can_confirm_is_forgotten_only_after_a_second_question

### R-6ZWQB: A late Delete sandbox failure

When no saved key can confirm the deletion, the notice says so and points to Delete sandbox in Hosts. Only deleting
again can offer to forget the entry (R-ZSN74, R-V61JM).

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::a_late_unconfirmed_sandbox_deletion_points_back_to_hosts,
review

### R-SQ526: Rows with nothing to find the sandbox by

The ordinary Delete confirmation covers this local removal (R-QPNYR). There is no second question about forgetting an
unconfirmed sandbox (R-ZSN74).

The known gap is that a crash, power loss or older installation can lose both records. A name alone cannot identify a
leftover sandbox. The user handles any leftover explicitly.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::delete_after_definite_refusal_removes_only_the_entry_with_or_without_a_key,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::a_pending_create_of_any_age_blocks_keyless_deletion,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::a_deletion_no_saved_key_can_confirm_keeps_the_host,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::delete_sandbox_always_asks_naming_the_sandbox_and_what_goes_with_it,
review

### R-2GEDF: Recovering an outstanding create by name

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::removal_without_a_recorded_id_finds_the_sandbox_by_name,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_recovered_id_is_saved_before_terminating_so_a_retry_still_sweeps

### R-8ZHNE: Delete sandbox

The hosts panel calls this removal **Delete sandbox** instead of Remove. The dialog names the sandbox and says its files
and sessions will be gone. Whatever the sidebar's filter, it names at most five known sessions and counts the rest (or
says more when the listing is truncated). The names may be incomplete (R-QPZ8A), so the warning about every session
stays. With none known, or if they can't be read, the dialog shows only the warning.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::host_confirmations_name_sessions_outside_the_sidebar,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::delete_after_listing_failure_keeps_the_warning,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::delete_sandbox_always_asks_naming_the_sandbox_and_what_goes_with_it,
test:crates/gui/farhelm-gui/src/hosts/menu/tests.rs::a_sandbox_hosts_menu_offers_delete_sandbox_and_no_remove

### R-7S8S4: Agents cannot delete sandboxes

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::host_remove_refuses_a_tensorlake_host_without_a_card

### R-B9R0S: Reserved sandbox names

Beyond R-HXMHF (Settings lists unowned sandboxes with these prefixes): sandboxes with these prefixes are Farhelm's under
the reserved-namespace rule, and both that rule and the leftover listing include preparers (`farhelm-prepare-`).

enforced_by: review

### R-D3VYB: Leftover sandboxes

Beyond R-HXMHF (which sandboxes Settings lists as not on this helm): deleting such a leftover asks for confirmation.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::delete_asks_sends_the_sandbox_and_reads_the_list_again

### R-5BZGG: When Farhelm asks Tensorlake for status

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_running_sandbox_is_dialed_and_not_checked_while_connected

### R-EGQGR: Suspended sandboxes are not dialed

When Tensorlake reports a suspension in progress, Hosts shows **Suspending…** (R-6HA0W). The transition alone needs no
attention row (R-9Z36J). Whether the sandbox is still running remains uncertain (R-JKZVP), so the rail counts it as
possibly billing (R-K8ZS0). Farhelm keeps checking and reconnects if the sandbox returns to Running.

Once Tensorlake confirms suspension or reports a failed resume, the host shows grey **Suspended**. This holds whether
Tensorlake's idle timeout or anything else suspended the sandbox. Details show the recorded completion time and cause
(Suspend, Stop and suspend or idle auto-suspend). A migrated time with unknown cause stays unattributed. For an external
suspension they show when Farhelm noticed it without claiming to know who asked (R-VX6TW).

An existing ownership refusal stays visible through both stages, with **Take over** still available (R-QPEP8). It stops
automatic checks (R-Y54PP). If **Retry** finds the sandbox suspending, Hosts also shows **Suspending…** and withholds
competing actions (R-Y79SG). Another **Retry** checks again.

Known gap: after a first setup failed for another reason, Farhelm does not check that sandbox until a rerun finds it
suspended, the user suspends it in Hosts, or the app restarts. If Tensorlake suspends it meanwhile, Hosts shows it as
unreachable and offers the setup rerun instead of Resume (R-W601X).

Why: a new ssh connection to a suspended sandbox is refused, and a new request on an old one hangs.

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_suspended_sandbox_is_never_dialed_and_resumes_by_itself,
test:crates/farhelm-helm/src/manager.rs::a_suspending_sandbox_waits_for_confirmation_or_running, review

### R-JGN2F: No automatic resume

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_suspended_sandbox_is_never_dialed_and_resumes_by_itself

### R-BPR6W: A sandbox Tensorlake no longer has

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_deleted_sandbox_is_unreachable_with_the_remedy,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::the_status_check_reads_not_found_by_the_key,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::a_sandbox_out_of_sight_stays_uncertain

### R-MB905: Dialing when Tensorlake cannot answer

This is when Tensorlake gives no answer, or one that does not show whether the sandbox still exists. A sandbox whose
setup has not recorded where Farhelm is installed is not dialed even then (R-DMMTA, R-W601X).

Why: rather than cutting off a sandbox that may be running.

enforced_by: test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::the_status_check_tells_answers_from_unavailability,
test:crates/farhelm-helm/src/manager.rs::an_unfinished_sandbox_is_asked_about_only_with_a_record_of_it,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::the_status_check_reads_not_found_by_the_key, review

### R-8HXRD: What Suspend and Resume need

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_uses_the_recovered_sandbox_id_before_mutating_and_on_retry,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_sends_no_mutation_if_recovered_id_cannot_be_saved

### R-MQH4Q: Where Suspend and Resume are offered

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/offers/tests.rs::suspend_is_offered_on_a_running_machine_until_its_deletion,
review

### R-0QQ0X: When Suspend asks

Suspend asks first when a session on that host is working, its status is unknown or stale, or activity cannot be checked
completely. Suspending without asking requires a connected host after the activity read and a complete listing with
conclusive non-working statuses. A connected host with a pending or failed session refresh still asks. An offline or
unknown host asks even when its cached listing is empty.

Confirmed background work counts even while a direct agent is Waiting. In Codex (Farhelm), when only a child awaits
permission, an active main turn can read Waiting without confirmed background work. That turn alone does not trigger the
Suspend question (accepted gap under R-SCEC9 and R-ZHVGQ). Uncertainty about child activity still asks, even when the
parent reads Idle. Stop and suspend exempts only the clicked session's confirmed work on a fresh reading. In bulk this
applies per host to each eligible marked session whose Stop allows ending a running agent. Skipped rows, Unknown, stale
status or incomplete child reports even on a target, every other session and the connection and listing checks still
count (R-N0VYH). An Idle session with complete observations does not by itself trigger the question.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::suspend_goes_at_once_when_every_session_there_is_idle,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::suspend_asks_when_a_session_works_or_its_activity_is_unknown,
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::only_conclusive_fresh_statuses_let_suspend_go_ahead,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::only_unconditionally_stopped_fresh_running_rows_are_exempt

### R-D008V: The Suspend confirmation

Its explanation sits below the heading, keeping the warning about active or unchecked sessions. Whatever the sidebar's
filter, the known session names follow R-8ZHNE's limits: at most five and a count of the rest (or more when truncated),
possibly incomplete, and left out when none are known or they can't be read.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::host_confirmations_name_sessions_outside_the_sidebar,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::suspend_names_are_keyboard_scrollable, review

### R-HBM0E: Suspension keeps sessions

On a standalone host, a session whose last known status was Running, Waiting or Idle reads **<host> is suspended. This
session will continue when it resumes.** Any other, an unclassified one included, reads only **<host> is suspended.**
R-N6RSX has the words for a session's own sandbox.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::resume_host_rechecks_the_registry_before_redraw,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::the_card_speaks_of_a_running_session_only_after_a_live_status,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::a_standalone_sandbox_card_explains_idle_suspension,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_suspend_resume_preserves_the_host_and_is_idempotent

### R-655AB: Automatic suspension

R-AM9XZ applies to both kinds of sandbox, including a standalone host with no sessions. Typing in extra shell tabs still
resets the timer.

enforced_by: review

### R-6HA0W: Suspend's progress

During Farhelm's own Suspend, **Suspending…** shows a spinner and how long ago Farhelm asked Tensorlake. On
confirmation, **Suspended** shows the time and cause as in R-EGQGR. An early failure reconnects without claiming the
sandbox is suspended. An interactive request shows the error. An idle auto-suspend failure goes to the helm log.

When Farhelm finds a sandbox already suspending, **Suspending…** says
`Found suspending at <time>. Waiting for confirmation.` With an ownership refusal (R-EGQGR), Hosts shows when Farhelm
noticed the transition without implying that automatic checks continue. Neither case gives a request time or claims to
know who asked (R-VX6TW).

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_outcomes_before_and_after_the_reply_bound_in_each_direction,
test:crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs::an_observed_suspension_has_no_request_time,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::a_changing_rows_dot_pulses_while_the_change_lasts, review

### R-8AHAF: Resume's progress

The elapsed time is how long ago Tensorlake was asked.

enforced_by: review

### R-XZHA5: The 20-second answer

The host keeps showing **Suspending…** or **Resuming…** until the operation ends. A failed Suspend then reconnects the
host, and a failed Resume leaves it **Suspended**.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_outcomes_before_and_after_the_reply_bound_in_each_direction

### R-SQRNA: Where a late failure goes

A late failure is one after the 20-second answer. The launcher's own Resume carries a request tag of its own, and the
helm reports that Resume's outcome to the launcher (R-HPPWE).

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_tagged_resume_publishes_its_late_failure_and_the_next_one_replaces_it,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::the_rows_resume_sends_the_hosts_resume_and_a_late_answer_is_no_failure

### R-Y79SG: No competing actions mid-transition

enforced_by: test:crates/gui/farhelm-gui/src/hosts/offers/tests.rs::a_suspended_host_is_not_offered_update_or_rerun,
review

### R-5A7X4: A repeated Resume keeps connections

It does not reconnect them.

enforced_by: review

### R-D5WNZ: Sandbox details styling

There is no separate type scale.

enforced_by: review

### R-6J06Y: Launching on a suspended host

While another operation on that host (a Suspend or Resume from elsewhere, setup, an update) holds it, the launch keeps
asking within the same minute it allows for the connection, and a Resume that finishes elsewhere meanwhile is enough. If
the host is suspended again while the launch waits, the launch fails at once and says so. If the host comes up in a
state that takes no launch (it needs a sign-in, has another version or an identity to decide on, for example), the
launch fails at once, or once its Resume is answered if that comes later, and points to Hosts, also for a version
mismatch that an automatic update may clear. Any other refusal fails it at once.

A sandbox whose setup has not recorded where Farhelm is installed cannot connect until setup is run again in Hosts
(R-RHMWC). Launching on a suspended one from New session, Clone or Replace with is refused with an explanation that its
setup hasn't finished, pointing to Hosts to resume it and run setup again.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_busy_wake_retries_then_fails_on_a_new_suspension,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_host_that_stays_busy_ends_the_launch_after_a_minute,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::an_unfinished_suspended_sandbox_is_refused_without_a_resume,
test:crates/gui/farhelm-gui/src/launcher/request_tests.rs::an_unfinished_sandbox_is_not_woken_by_a_launch,
test:crates/gui/farhelm-gui/src/launcher/request_tests.rs::an_unfinished_unreachable_sandbox_keeps_the_connection_refusal,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_wake_uses_the_fresh_connection_and_the_unsuffixed_host_name,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_woken_host_that_needs_the_user_points_to_hosts,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_host_that_needs_the_user_before_the_resume_reply_is_reported_with_it

### R-EZK2T: The launcher's Resuming preparation

enforced_by: review

### R-TFC91: A failed preparation's alert

enforced_by: review

### R-HPPWE: The launcher's own Resume fails

This holds whether the failure came in the reply or after the 20-second answer, came before the provider began
**Resuming…**, or repeated the diagnosis the host already showed.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_late_resume_failure_keeps_the_provider_diagnosis,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_repeated_sandbox_failure_returns_the_draft_at_once

### R-B4C16: Other surfaces' Resume

enforced_by: test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::the_launchers_resume_carries_one_tag_per_wake,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_failure_under_another_tag_is_ignored,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_host_already_changing_refuses_launch

### R-Q7DTF: The kinds Add host offers

Podman containers are never added as hosts there.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::the_kind_choice_swaps_bodies_keeps_the_ssh_draft_and_starts_the_sandbox_afresh,
review

### R-Y8MF7: The sandbox form

**New recipe…** opens the full recipe editor inside the dialog and saves the recipe under its name. The pointer to
Settings is an inline entry point that opens Settings at its Tensorlake section.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::only_the_tensorlake_setting_sends_the_plan_without_asking,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::the_tensorlake_skip_creates_without_asking_and_a_failed_read_asks,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::without_a_key_the_body_opens_settings_and_reads_the_account_again_when_it_closes,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::a_done_save_chooses_the_new_recipe_and_returns_focus_to_recipe

### R-KVEEM: The inline recipe editor

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::new_recipe_opens_the_editor_with_focus_in_name_and_pins_its_answers,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::the_inline_editor_opens_at_its_top

### R-QRKZW: Name help and the recipe summary

Recipe uses the same control styling as Name. The summary sits beneath it and omits any dormant size.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::the_recipe_choice_offers_the_catalog_shows_the_summary_and_keeps_a_vanished_choice,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::an_incompatible_recipe_stays_visible_and_blocks_continue,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::a_disk_smaller_than_the_snapshot_blocks_continue, review

### R-HW2HV: The sandbox setup confirmation

The centered setup confirmation replaces Add host, with the size beneath the title and the numbered setup steps and Copy
plan in the body. One callout says the sandbox bills while running and storage still bills while suspended, links to
Tensorlake pricing, and explains both idle timeouts. Farhelm's timeout while connected defaults to 30 minutes and can be
changed or turned off in Settings → Hosts. Show the lifetime that applies to the offer, including on a rerun. A
standalone sandbox stays until the user deletes it and has a disconnected idle limit of 24 hours on Usage Credits. For a
session sandbox the limit is 30 minutes and deleting the last session deletes the sandbox (R-NV79D, R-21Z2X).

The offer binds the recipe, place, ownership, generated or recorded target, resource limits and permitted work. A build
requires disclosed permission even if the snapshot disappears. Preparation may become necessary after the offer. Its
source disk must fit the offered disk. Execution keeps the frozen definition and rechecks eligibility.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::a_session_owned_rerun_discloses_the_sessions_lifetime,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::setup_retry_on_a_leftover_session_owned_row_keeps_the_idle_timeout,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::the_smallest_window_keeps_copy_plan_and_the_answers_reachable,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::continue_asks_for_the_plan_and_the_question_shows_its_size_steps_and_billing,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::the_usage_credits_sentence_wraps_inside_the_billing_callout,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::tensorlake_probe_is_free_and_validates_outer_fields,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::the_pricing_link_opens_tensorlakes_pricing_page

### R-AFB81: Back from the confirmation

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::back_reopens_add_host_with_the_fields_kept_and_continue_asks_for_the_edited_name

### R-2BNDN: Only the sandbox switch skips the confirmation

When **Create Tensorlake sandboxes without asking** is on, the user has opted out of confirming each creation. On Add
host, Continue probes the chosen recipe, which freezes its current saved size in a one-use offer (R-E9DEE). A skip
submits that offer without comparing it with the recipe size the form showed at Continue, so a recipe edited in between
creates a sandbox of the size the probe found. A setup rerun keeps the existing host's recorded facts, its size included
when one was recorded (R-E9DEE, R-Q9K79). A confirmation that is shown stays bound to the offer it displays (R-HW2HV).

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::setup_rechecks_skips_before_registration_or_rerun,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::a_revoked_skip_on_the_offer_requires_an_answer,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::only_the_tensorlake_setting_sends_the_plan_without_asking,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::the_ssh_setup_preference_never_sends_a_sandbox_plan,
review

### R-7QNC4: Cancel retires the offer

The offer cannot be accepted later.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::cancel_and_escape_on_the_question_create_nothing, review

### R-198J4: The host appears at once

Its details show the sandbox name, recipe, CPU and memory. Its sandbox creation step carries the same wait message as a
session launch (R-XVXMX).

enforced_by: review

### R-5NZCP: What setup creates

It builds the recipe's snapshot if missing, or joins a build already running, ensures its prepared snapshot, and creates
the named sandbox from it at the recipe's size, with the plan's maximum idle timeout.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::new_hosts_from_image_and_snapshot_bases_build_before_create,
review

### R-3DFEJ: systemd as init

The refused sandbox is, for example, one created from an image a recipe reused before recipes always built snapshots.
The readiness check's own requirements are R-6VAHC.

enforced_by: review

### R-VPE1W: No second install

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::prepared_clone_waits_for_ssh_before_admission_and_delivery,
review

### R-B2292: Prepare snapshot

The explanation reads **Farhelm prepares a snapshot on first use, after a rebuild or Farhelm update, or when the
prepared snapshot is more than 24 hours old.**

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::lazy_preparation_explains_its_wait_and_fresh_cache_skips_installation,
test:crates/gui/farhelm-gui/src/hosts/tests.rs::the_step_list_explains_snapshot_preparation_and_no_other_step

### R-Q9K79: Snapshot path and install path

Rerunning setup against an existing host keeps ordinary user-manager preparation, inspection and installation. An
interrupted initial create first recovers that create's saved installation facts rather than using the recipe's latest
prepared snapshot. Hosts created before recipes always built snapshots still skip snapshot building on setup recovery.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::managed_add_uses_preparation_and_rerun_installs_on_the_same_sandbox,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::prepared_create_recovers_its_exact_install_facts_after_restart,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::rerun_of_an_existing_sandbox_skips_building_even_without_a_recipe_snapshot

### R-BZABV: Recipe authentication for the two first-class agents

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::claude_endpoint_setup_delivers_only_to_the_host_before_attach,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::codex_none_enters_setup_without_an_endpoint, review

### R-CVCVV: When credentials are delivered

Beyond R-JP9V3 (a failed delivery leaves the connection usable and retries only on the next connection or replacement):
delivery runs before each connection becomes usable and when a named token is replaced, updates do not deliver
credentials themselves but rely on that connection-time delivery, and credential files are private from the start of
upload.

enforced_by: review

### R-DMMTA: Copied supervisor state is refused

The refusal comes during preparation, where the recipe row shows the failure, or on first ordinary setup. Prepared
snapshots carry no supervisor state, so each clone creates its own identity on boot. The refusal to connect holds after
the helm restarts too.

Why: it would copy another host's identity.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::copied_supervisor_state_refuses_before_installation

### R-RHMWC: Failed and unsettled setup

Rerunning continues against the same sandbox. Neither the rerun nor Update is offered while a setup or other work on the
host is under way, in the states where R-C4QBW, R-Y79SG and R-WP8W5 withhold them, or while Hosts shows a failed
deletion. A setup that fails after the install locations are recorded offers its rerun beside Update until a later setup
or Update replaces that run or the app restarts. Update also finishes the installation (R-12MHR). When a create's
outcome is unknown and the sandbox is not yet visible, setup and Delete sandbox keep the host listed until that request
settles or, once 15 minutes have passed, the user forgets the host (R-ZSN74). A later retry finds and cleans up a
sandbox that appeared after the failed reply. Absence settles only 15 minutes after the create request and only under
the key that sent it.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::an_unfinished_setup_stays_marked_across_a_restart,
test:crates/gui/farhelm-gui/src/hosts/offers/tests.rs::an_unfinished_setup_is_offered_again_without_a_run,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::an_unfinished_sandbox_is_set_up_again_without_a_retained_run,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::failed_prepare_keeps_ownership_and_rerun_continues_without_recreate,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::unresolved_create_blocks_delete_across_restart_until_sandbox_appears,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::settled_absence_and_definite_refusal_allow_delete,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::only_the_key_that_sent_a_create_settles_it_as_absent,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::rerun_under_another_key_builds_nothing_and_asks_for_the_first_key

### R-DA67P: The EXPERIMENTAL warning

The section holds the helm's Tensorlake account, for hosts and sessions that are Tensorlake sandboxes. The warning says
Tensorlake support is early and experimental and will change between releases, and makes the user responsible for
sandboxes not running, and not billing, when they do not want them to.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_tests.rs::the_warning_heads_the_section_and_a_failed_read_locks_it_until_a_retry

### R-RAVMJ: The API key's storage

The key is shared by every client and kept outside the shared preferences, like the ntfy token; the helm stores it
unencrypted in its state directory. Settings replies carry only `api_key_set`, never the key itself; the one answer that
carries the key is an explicit opt-in configuration export with credentials included, whose bundle file holds it.

enforced_by: test:crates/farhelm-helm/src/tensorlake/tests.rs::the_routes_keep_the_key_write_only, review

### R-QAZZH: Saving and clearing the key

The Save question names the entries the new key might not see. The Clear question identifies the saved key by its
purpose, even if the user has pasted a replacement.

enforced_by: test:crates/farhelm-helm/src/tensorlake/tests.rs::saves_keep_replace_and_clear_the_key_explicitly,
test:crates/gui/farhelm-gui/src/settings/tensorlake_key_tests.rs::a_key_that_may_lose_sandboxes_is_saved_only_after_the_question,
test:crates/gui/farhelm-gui/src/settings/tensorlake_tests.rs::clear_asks_about_the_saved_key_and_keeps_the_draft_on_cancel_or_refusal

### R-DHQA5: Test

enforced_by: test:crates/farhelm-helm/src/tensorlake/tests.rs::test_lists_sandboxes_with_the_saved_key

### R-KXZ37: Creating the SSH key

The key is Farhelm's own Tensorlake SSH key (the security part).

enforced_by:
test:crates/farhelm-helm/src/tensorlake/tests.rs::the_ssh_key_is_created_only_on_request_with_private_permissions

### R-DG6BQ: Registering the SSH key

The command is `tl sbx ssh keys add --name farhelm-<tag> '<public key>'`. It carries the public key's text, so it works
on any machine where Tensorlake's `tl` CLI is signed in. Farhelm cannot check the registration because an API key cannot
list SSH keys.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_tests.rs::create_ssh_key_shows_the_registration_command_and_copy_copies_it

### R-2TZG2: The helm tag

`<tag>` in R-DG6BQ's command is this tag. Its derivation is R-6ZDNE.

enforced_by: test:crates/farhelm-helm/src/tensorlake/tests.rs::the_helm_tag_is_short_stable_and_pinned

### R-J3KXK: Recipes are elsewhere

The Recipes section is in the environments-recipes part.

enforced_by: review

### R-A3C6M: The leftover list stays visible

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::a_saved_key_reads_the_list_which_says_when_it_found_none

### R-TCJM8: The sandbox creation switch

The switch shows only the stored choice.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_tests.rs::the_create_without_asking_switch_shows_only_the_stored_choice,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::the_ssh_setup_preference_never_sends_a_sandbox_plan

### R-V9CHH: The Usage Credits note

Changing the idle timeout in Settings → Hosts affects only Farhelm's own automatic suspension (R-AM9XZ).

enforced_by: review
