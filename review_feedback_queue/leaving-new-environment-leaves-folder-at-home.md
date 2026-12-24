# Leaving New sandbox or New container for the launcher's own host leaves the folder at \~

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

New opens in the folder of the open session, or the host's last-used one. If the user picks New container or New sandbox
in the Host menu and then picks the same host again, the folder is \~ and stays there. A typed folder or a Clone's
folder is lost the same way. New opened beside a sandbox or container session does this directly when the user picks
their own machine instead.

## Details

Bucket: `other`. The folder field and the launch action both show '\~' before the press, and the path is quickly entered
again. An agent can start in the home folder if the user misses it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-launcher-form-3/l2`, `gui-launcher-form-1/f3`, `gui-launcher-env-2/f1`,
`gui-launcher-search-3/f2`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-GHNGD ('Picking the host already chosen re-seeds nothing, so it cannot re-seed a Clone's
folder') matches the early return, but its purpose is to keep the draft's folder, which the environment visit has
already replaced.

Location: `crates/gui/farhelm-gui/src/launcher/view/host_picker.rs:318`,
`crates/gui/farhelm-gui/src/launcher/draft.rs:1511`, `crates/gui/farhelm-gui/src/launcher/draft.rs:1147`

Launcher::pick_host (host_picker.rs:318-329) computes default_folder for the host, calls
draft.choose_runs_on(ExistingHost), then draft.choose_host(host, folder). Entering the environment had replaced the
folder with an untouched '\~' (draft.rs place_on: Draft::load(ENVIRONMENT_HOME)) while draft.host kept the host.
choose_host (draft.rs:1134-1157) clears the target and returns early because self.host == Some(host), so neither
seed_folder nor folder_default = Pending runs and the computed default is dropped. If folder_default was already Settled
nothing re-decides it (history.rs settle_folder_default returns unless Pending). R-FB2G4 (CONTRACT/launcher-flow.md:228)
says the form prefills the folder for the target host with the selected session's directory, else the newest
plain-folder setup, else \~. Picking a different host and coming back does restore the default. The folder field does
show '\~', so it is visible before launch. environment_view_tests.rs
leaving_new_container_shows_the_drafts_folder_in_the_field pins '\~', though its stated purpose is only that the field
and the launch agree.

Verify: New beside a session in a project folder, pick New container, pick the same host, read the folder.

Fix: restore the folder held before entering the environment, or seed the computed default and re-arm folder_default to
Pending; update that test.

Confidence: confirmed by source; not executed.

Possible cover: R-GHNGD (crates/gui/farhelm-gui/src/launcher/INTERNALS.md:71), 'Picking the host already chosen re-seeds
nothing, so it cannot re-seed a Clone's folder.' It describes the early return, but its reason is to protect a folder
the draft still holds. Here the environment visit has already replaced that folder, so the rule protects only the '\~'
and the Clone's folder is lost anyway. The choose_runs_on doc in draft.rs ('with the folder left at `~`') is a comment,
not a rule.

#### Further routes

- New opened beside a container or sandbox session, with no detour. new_beside_open_session (entry.rs:114-124) makes a
  draft on the helm's own host with the default folder pending, then seeds the environment and '\~'. The launcher still
  reads the kept host's history, because chosen_host (view.rs:1349) looks only at draft.host, and settles the default
  while drawing (view.rs:2656). LaunchDraft::settle_folder_default (draft.rs:1175-1188) marks it Settled but seeds
  nothing while a target is set. The default is spent, and picking the helm's host gives '\~'. Only a pick made before
  the history answer is seeded correctly, so the result depends on timing. hook_question.rs:372 does check for a target
  first; the draw does not.
- Entering an environment by hand while the default is pending.
- Taking a recent environment setup (view/recents.rs:107), then picking the host.
- A template naming the draft's kept host, applied while an environment is chosen, unless it also names a folder
  (templates/apply.rs, step 5).
- Managed checkout chosen before the host's recent folders have loaded, then Folder. draft_tests.rs
  a_managed_checkout_neither_waits_nor_is_seeded pins that half as the old launcher's rule.

Tests that walk the path without checking the folder: clone_of_an_environment_session_starts_a_fresh_one_from_its_recipe
(entry_tests.rs), and the_chosen_segment_keeps_its_choices_and_existing_host_gives_the_host_back and
a_seeded_environment_has_the_segments_effects_and_chooses_nothing (environment_tests.rs).

Also relevant to the fix: do not spend the pending default while a target is set. R-QNDMB re-seeds an untouched folder
on a host change. R-WF938, R-9Y3T0, R-G5A4N and R-GMYWK fix the folder to the home only while the environment is chosen;
none speaks of leaving it. R-6F4CH and R-RQJD1 restore a folder after a managed checkout.
