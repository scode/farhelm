# Buttons that open Settings at the control a message names

## Goal

The TODO entry this comes from:

> Reconsider the first-use configuration experience for `gh:` launches when no working-copy root is configured. The
> first version refuses the launch and points to the CLI command; consider an inline GUI flow on initial use or another
> improvement that makes setup easier. Keep the general preference for CLI configuration of rarely changed settings.

The maintainer, when choosing it:

> For the planning page, can we consider whether we can easily have a system where we simply open the settings dialog at
> the appropriate place instead of having a completely separate flow with a separate dialog? It would be nice to do
> that, and if we can do that once, we can do it in various other places.

The entry's own problem is already solved: the session launcher shows an inline "Default checkout folder" field when no
folder is set. The maintainer was told that, and that ten messages in the desktop app only say in words which setting to
change. The answer, which is settled:

> Add the links, keep the folder field. Build the shared "open Settings at this control", and put a button in those ten
> places. The launcher notices the fix when you close Settings.

The maintainer then took one of the ten out (2026-12-23): the notice about a late Always allow answer, above the
approval cards, stays as it is. Nine are left.

Terms: **Settings** is the app's settings dialog. **Host settings** is a different dialog, one per host. The
**launcher** is the dialog that starts a session.

This plan runs after `sandbox-launcher-polish`, which has to be on main first: it changes the same launcher files, and
this plan uses the setup line it adds to New sandbox.

Acceptance criteria:

- Each of the nine messages in the table below has a button beside it that opens the right dialog, on the right page,
  with keyboard focus on the named control. When the control is not on the page (the key was created meanwhile, say),
  the dialog still opens on that page.
- The launcher under Settings keeps its draft. Closing Settings returns to it.
- After Settings closes, the launcher shows the new state without being reopened: a saved API key, a created SSH key, a
  changed recipe, and a custom agent with resumption turned on. If the "Default checkout folder" field was showing, a
  folder set in Settings instead also takes effect.
- The inline "Default checkout folder" field looks and behaves as it does today.
- The gear, the workspace-trust hint and the hook hint open Settings exactly where they do now.
- No button saves, builds, grants or launches anything. It only opens a dialog.

| # | Message today                                                                                                           | Shown in                                                          | Button                        | Opens, with focus on                                |
| - | ----------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------- | ----------------------------- | --------------------------------------------------- |
| 1 | "Save a Tensorlake API key in Settings → Tensorlake"                                                                    | Launcher, New sandbox                                             | Open Settings → Tensorlake    | the API key field                                   |
| 2 | "Create Farhelm's SSH key in Settings → Tensorlake"                                                                     | Launcher, New sandbox                                             | Open Settings → Tensorlake    | Create SSH key                                      |
| 3 | "Set a valid sandbox size in Settings → Recipes"                                                                        | Launcher, New sandbox                                             | Open Settings → Recipes       | that recipe's Edit                                  |
| 4 | "Snapshot needs N GB of disk. In Settings → Recipes, choose Rebuild snapshot or increase the disk size."                | Launcher, New sandbox                                             | Open Settings → Recipes       | that recipe's Edit                                  |
| 5 | "Recipe setup details are unavailable. Check the recipe in Settings and try again."                                     | Launcher, after Launch                                            | Open Settings → Recipes       | that recipe's Edit                                  |
| 6 | "This custom agent no longer supports resuming conversations. Turn on "Supports resumption" in Settings to restart it." | Restart with, and the Restart menu                                | Open Settings → Custom agents | that agent's "Supports session resumption" checkbox |
| 7 | "This custom agent was deleted. Register it again in Settings before restarting."                                       | Restart with                                                      | Open Settings → Custom agents | the Display name field of Add custom agent          |
| 8 | "Choose Adopt from this host's menu, or fix its SSH destination in Host settings. …"                                    | Hosts panel row details, and the card over an unreachable session | Open Host settings            | Edit beside SSH destination                         |
| 9 | "Couldn't turn off What's new popups. Try again under Settings → App."                                                  | Banner across the window                                          | Open Settings → App           | "Show what's new after updates"                     |

One more message shares message 6's code and gets the same treatment: Restart with on an agent whose registration is
gone says "This custom agent is no longer registered. Register it again to restart it." Its button is message 7's.
Registering the agent again makes the old session restartable only under the same ID and with "Supports session
resumption" turned on. Add custom agent suggests an ID from the display name and starts with resumption off, and nothing
there says which ID the session needs. That is today's behavior and stays.

## Decisions already made

- **The inline folder field stays** (maintainer). Nothing about it changes, including its note.
- **One mechanism for the Settings dialog** (maintainer). Generalize the one that already opens an agent's page at its
  trust switch. Do not add a second.
- **Links are data, never read from message text.** The code that decides a message also decides its link. Matching
  words would break the first time someone rewords a message.
- **Recipe links focus the recipe's Edit button.** "At this control" rules out the top of the page. Edit is where both
  the size and the disk are changed, and unlike Rebuild snapshot beside it, pressing it by accident bills nothing.
- **In the launcher, one button serves places 1 to 7.** They all reach the same alert ("Not launched. …" or "Restart
  error. …"), so the button goes there once.
- **The Restart menu gets one more entry** (maintainer, 2026-12-23), "Open Settings → Custom agents", under the greyed
  "Restart with…" entry when message 6 is why it is greyed (only for message 6, which is what the maintainer was asked
  about). A menu entry cannot hold a button, and the menu is where most people meet message 6: the launcher shows it
  only if the setting changed while Restart with was open, or before the list of agents had loaded.
- **The launcher's button appears in the alert after a press of Launch** (maintainer), not beside the reason in the
  Recipe control.
- **In New sandbox, the setup line's button opens at the missing key.** Plan `sandbox-launcher-polish` puts one line
  above the list of recipes without a snapshot, saying what Tensorlake setup is missing, with an "Open Settings →
  Tensorlake" button. While the API key or the SSH key is missing, that button gets this plan's link and lands on the
  control. The list's own "Open Settings → Recipes" button stays as it is. The maintainer had agreed that the list's
  button would lead to Tensorlake while a key is missing, before the two plans met. With the setup line there, that
  would be the same button twice in one panel, so the setup line's button does it.
- **Message 6 is corrected** to say "Supports session resumption", which is what the checkbox is called.
- **Opening Settings from the banner (9) takes the banner away**, as "Open launcher" does on the launch notices. Dismiss
  stays beside the button.
- **Message 5 goes away when Settings closes over the launcher that shows it.** A launcher waiting out of sight behind
  its "Session didn't start" notice keeps the message, because the notice says to open it to see why. It reports a press
  that is over and nothing re-checks it. If the recipe is still wrong, the next Launch says so again. The other launcher
  messages are worked out live and need nothing.
- **Any Settings close counts**, not only one opened by these buttons. The launcher already re-reads the Tensorlake
  account that way.
- **The checkout folder is re-read on a Settings close only while a managed checkout still needs that setup.** Each
  re-read makes Launch wait for a new preview, so nobody else should pay for it.
- **No button when it would lead nowhere:** message 8 on a host whose SSH destination cannot be edited.

## Implementation outline

Paths are under `crates/gui/farhelm-gui/src/`.

**The shared link (`settings.rs`).** Today `open_at_agent_trust` and `open_at_hook_setup` each call `open_dialog` and
then set `dialog.focus_on` to a `Handover` (a `Target`, the press's `Mark`, the window). `finish_handover` moves focus
when the control is available and gives up once the user presses something else. Add:

- `pub(crate) enum Link`: `TensorlakeKey`, `TensorlakeSshKey`, `Recipe(String)`, `CustomAgentResumption(String)`,
  `AddCustomAgent`, `WhatsNew`, `Trust(TrustAgent)`, `HookSetup(HookAgent)`. A private exhaustive method maps each to
  its `Section` and `Target`, so `Target` stays private to Settings.
- `Link::open(&self, opener, mark, window, cx) -> Option<LayerId>`: `open_dialog`, then move focus the way
  `open_search_target` does. If `search_target` already gives a handle, call `focus::focus_in_layer` with the window in
  hand; otherwise store the `Handover` for when the control appears. Do not call `finish_handover` from a click handler:
  it updates the window through its handle, which fails without a word while that window is already being updated, and
  the focus move is lost. Share one private method with `open_search_target`.
- `Link::button(&self, id, opener, help) -> Button`: label "Open Settings → " plus the page name, neutral tier, the
  opener's focus handle, and a click that takes a `Mark` and calls `open`. A caller that needs to do more on success
  (the banner) builds its own click handler over `open`.
- `open_at_agent_trust` and `open_at_hook_setup` become one-line calls. `open` (the gear) and `open_at` stay.

**New targets (`settings/search.rs`, `search_target` in `settings.rs`).** Settings search does not list these three;
they only resolve a focus handle.

- Create SSH key: `settings/tensorlake_ssh_key.rs` gives the button a focus handle, available only while the button is
  drawn. `settings/tensorlake.rs` passes it on as it does `search_focus`. The dialog already observes that view and
  calls `finish_handover`, which covers the wait for the account read.
- A recipe's Edit: `Target` is `Copy`, so the name does not go in it. `settings/recipes.rs` keeps an optional
  `(name, FocusHandle)` for the linked recipe, and `row` gives that handle to the matching `recipe-edit-<name>` button.
  The target resolves only while the pushed list has that recipe.
- Custom agents: `settings/custom_agents.rs` `Editor` gets a focus handle for the `custom-agent-resumption` checkbox and
  an accessor for it and for the Display name field. `Section::CustomAgent(id)` already falls back to Add custom agent
  when the agent is gone; the link then stays on that page.

`Link::TensorlakeKey` uses the existing `Target::TensorlakeKey(Place::Tensorlake)` and `Link::WhatsNew` the existing
`Target::Choice(Choice::ShowWhatsNew)`.

**Carrying links in the launcher.**

- `environment_ui.rs`: `Remedy` gains `fix: Option<Link>`, and its `words` become a `SharedString` so it can also hold
  the disk message. `tensorlake_refusal` sets the two Tensorlake links. `creation_refusal`, `disk_refusal` and
  `artifact_refusal` return `Remedy`, with `Link::Recipe` on messages 3 and 4 and no link on the others.
  `recipe_refusal` returns `Option<Remedy>`. `add_refusal`, used by Add host, keeps returning words. Provider decisions
  stay in this file's exhaustive matches.
- `launcher/destination_rows.rs` uses only the words.
- `launcher/request.rs`: `Refusal` becomes `{ words: Line, fix: Option<Link> }` with `From` conversions for reasons that
  have no link. `draft_refusal` returns `Option<Refusal>` so message 7 can carry `Link::AddCustomAgent`; the New wording
  beside it ("Choose Custom to keep running this command.") gets none. Fix the pattern matches in `launcher/view.rs`
  (Launch's hover help) and `launcher/view/checkout.rs` (`WAIT_FOR_PREVIEW`).
- `launcher/custom_registration.rs`: one method beside `restart_refusal` returns the link: `CustomAgentResumption(id)`
  when resumption is off, `AddCustomAgent` when deleted, none while the list is unread. `Launcher::refusal` attaches it.
- `Note::WakeRefusal` stores a `Refusal`, which gets a `From<HostSentence>`. `wake_refused` takes `impl Into<Refusal>`,
  so its other callers stay as they are, and message 5 in `launcher/view/sandbox_question.rs` passes one with the link
  for `body.recipe`. The direct constructions in `launcher/view/yolo_question.rs` need `.into()`.

**Drawing it in the launcher (`launcher/view.rs`).** The alert sits below the footer's buttons, so its button comes
after them in the Tab order. `refusal_alert` takes an optional button: the sentence, then the button on the same line,
wrapping below when there is no room, as `catalog_error_line` does with Retry. Only the `launcher-refusal` alert passes
one. The launcher stores one opener focus handle for it. Button id `launcher-refusal-fix`; help "Open this setting. Your
draft stays here."

**New sandbox's setup line (`launcher/view/placement.rs`, as `sandbox-launcher-polish` leaves it).** When the account is
refused with a link, its button opens through that link. Its id, label, help and focus handle stay. For an account that
could not be read, an unreadable SSH key and the reminder to register the key there is no link, and it opens the page as
that plan has it.

**Add host (`hosts/add/tensorlake.rs`).** The existing "Open Settings → Tensorlake" keeps its id, label, tier and
`settings_open` handling, and opens through `Link::TensorlakeKey`, so it now lands on the key field.

**The Restart menu (`session_pane/header.rs`, `launcher/entry.rs`).** `entry` exposes the link beside
`restart_with_unavailable`. `CaretMenu` draws a third `MenuItem` (id suffix `-settings`) under "Restart with…" when
there is one, with the description "Turn on resumption for this agent". The menu is built for exactly two items today
(`items: [FocusHandle; 2]`, `caret_choice(with: bool)`), so that shape changes. The new entry joins the Up/Down walk and
becomes the target of End and of `MenuStart::Last`, which opening the menu with Up uses. Choosing it closes the menu,
then opens Settings with the menu's caret as the opener.

**Noticing the fix.** Recipes, custom agents and hosts are pushed to the app, so those messages clear themselves. The
Tensorlake account is re-read by the observer of `settings::Closings` in `RecipeBuilds::new`. In that same observer:

- drop a `Note::WakeRefusal` that carries a link, only while this launcher is on screen (`self.layer.is_some()`). One
  waiting out of sight behind its notice keeps its reason (R-G2CDR, R-JEQ5E);
- only while the draft has a managed checkout that needs setup
  (`self.draft.checkout.is_some() && self.needs_root(cx) == Some(true)`; `needs_root` alone is also true for a plain
  folder), do what the inline field's `CheckoutUpdated` handler does in `launcher/view/checkout.rs`: return early while
  a hidden launcher's wake holds it, then `checkout.retry += 1`, `refresh_checkout_root()` and `cx.notify()`. Do not set
  `focus_after_setup`: focus belongs where Settings returns it. Share one method between the two.

**Host settings (`hosts/settings.rs`).** `open_settings` already lands on SSH destination's Edit, so message 8 only
needs buttons.

- Hosts panel (`hosts.rs`): a neutral button (id `host-open-settings-<host id>`) on its own line under the row's last
  detail line, at the same left padding. Its opener is the row's toggle, from `self.toggles`, as for the row's other
  inline buttons.
- Unavailable card (`session_pane/unavailable.rs`): `Notice` records whether to offer it; `draw` puts it under the
  explanation in the slot Resume and Sign in use (id `session-unavailable-host-settings`). When the host is asking an
  SSH question, the card's explanation is replaced and this button is not drawn.
- One helper next to `phase::remedy` answers whether a host gets the button: identity mismatch and
  `HostKind::edits_destination()`.

**The What's new banner (`main_view.rs`).** `UpgradeHighlightsOptOutFailed` gets a lead action before Dismiss, as
`open_launcher_banner` does (id `notice-open-settings`). Like Dismiss, it shows its help below (R-RKT1Z). Pressing it
withdraws the notice, so there is no button to return focus to: make the opener handle in the click handler, and focus
returns to whatever held it before. A comment there says why.

**Out of scope:**

- The late Always allow notice above the approval cards (the maintainer's choice). Its words and its code stay.
- Messages worded by the helm or a supervisor. The app would need a reason code on the wire to link them.
- Text that only says something can be changed later.
- References from one page of Settings to another, and between Settings and Host settings.
- Add host's greyed recipe options. The user has to pick another recipe there, and an option cannot hold a button.
- The two other host messages that mention an SSH destination (a duplicate host, an unverified identity).
- Filling in a deleted agent's old ID on Add custom agent.
- Anything on the wire, in a database or in the CLI.

## PRs

1. **`feat: link the what's new notice to its switch`**
   - Adds `Link` with `Trust`, `HookSetup` and `WhatsNew`, moves the trust hint and the hook hint onto it, and does
     place 9, the smallest use of it.
   - Spec: the new rule, with this message only, and its ID in the `farhelm-gui` manifest. `R-E34JP` joins
     `implements_rules` in the `farhelm-gui` and `layers` manifests, whose code draws that notice and holds its words. A
     dated entry in `spec-lore/HISTORY.md`, "Settings and shared preferences", records the maintainer's choice of
     2026-12-23 (add the links, keep the inline folder field), that the Restart menu gets an entry, and that the late
     Always allow notice gets no button. It cites the new rule, R-HMS9P and R-3TSBX.
   - Tests: the existing trust and hook entry-point tests in `settings/tests.rs` pass unchanged. In
     `whats_new/tests.rs`, the button opens App with focus on the switch and withdraws the notice; Dismiss still works.
   - Golden that changes: `upgrade-highlights-opt-out-notice` (raise its height if the button wraps).
   - Changelog fragment `settings-links.md`, `kind: added`. Later PRs edit it.
2. **`feat: link launcher refusals to the setting that fixes them`**
   - Places 1 to 5, New sandbox's setup line and Add host's existing button, with the API key, SSH key and recipe links,
     and everything under "Noticing the fix".
   - Spec: the new rule's launcher messages, R-E3V4R, R-S17GV and R-28N2Z, and the new rule's ID in the `launcher` and
     `launcher/launch` manifests.
   - Tests, in the launcher's existing environment, sandbox and recipe-build tests: for each of the five, the alert's
     button opens the right page with focus on the named control and the draft is unchanged after Escape; a refusal with
     no link draws no button; with the account still being read, focus reaches Create SSH key once the read answers, and
     stays put if the user pressed a key first; message 5 is gone after Settings closes over the launcher; a quick
     launch refused with message 5 and waiting behind its notice still shows it after Settings is opened from the gear
     and closed; Tab reaches the alert's button after the footer actions. Extend the setup line's test: its button lands
     on the API key field or Create SSH key while that is what is missing, and with an unreadable SSH key it only opens
     the page. `a_blocked_build_leads_to_settings_and_notices_the_fix` and
     `a_failed_second_account_read_replaces_an_old_remedy` keep passing unchanged. In `launcher/checkout_tests.rs`: with
     the setup field showing, save a default folder in Settings and close it; the field goes away without reopening the
     launcher, focus is not moved to Repository, and Launch waits for the new preview. The same holds for a quick launch
     waiting behind its "Session didn't start" notice while Settings is opened from the gear. With a plain-folder draft
     on a host whose history says it needs a checkout folder, or with the launcher hidden behind an accepted wake,
     closing Settings asks for nothing. Extend
     `closing_settings_opened_from_add_host_returns_focus_where_it_was_in_add_host` with focus on the key field.
   - Golden: new scene `launcher-refusal-opens-settings` (message 2 in the alert).
3. **`feat: link a custom agent's restart refusal to its settings`**
   - Places 6 and 7 with the extra message below the table, the corrected checkbox name, and the menu entry.
   - Spec: the new rule's custom agent messages, and R-3TSBX. `src/settings/custom_agents` gains
     `crates/gui/farhelm-gui/src/store` in `depends`, which its code already uses, and `crates/farhelm-proto/src/launch`
     too if `spec-for check --warnings` still names it.
   - The wrong checkbox name is a queued review finding. Read `review_feedback_queue/AGENTS.md`, then remove
     `review_feedback_queue/trailing-custom-agent-supports-resumption-label.md` and its `INDEX.md` entry.
   - Tests, in `launcher/restart_with_tests.rs` and the header's tests: both links and their focus; the menu entry shows
     for message 6 only and is reachable with Up, Down and End, and by opening the menu with Up; turning the checkbox on
     and saving clears the refusal with Restart with still open.
   - Goldens that change: `launcher-custom-restart-blocked` (wording) and `launcher-custom-restart-menu` (wording and
     the new entry; raise the scene's height if it no longer fits).
4. **`feat: link host messages to host settings`**
   - Place 8.
   - Spec: the new rule's changed-host-identity message, and R-NBDPZ.
   - Tests: the button in the Hosts panel and on the card opens Host settings on SSH destination's Edit, only for an
     identity mismatch on an SSH host.
   - Golden: an identity-mismatch case added to the existing `session-unavailable` scene. The Hosts panel's button is
     covered by its test.
   - Removes the TODO entry quoted above.

## Validation

What matters is the tests listed above, run narrowly by module, and the pictures.

**Goldens.** In every PR that draws something, render the touched scenes with `scripts/check-gui-goldens.py --scene`,
give the visual reviewer the whole `target/gui-goldens/changes/` directory with the button descriptions from this plan,
then run one full `--update`, inspect every changed scene, and run `scripts/gui-goldens.py publish`. Any scene outside
the ones named above that changes is a finding, not something to accept. Publish before rebasing, or run `--update`
again after. PR 2 adds a scene, so also run `python3 -B scripts/test-gui-screenshot-batch.py`. The commands and their
requirements are in `.agents/validation.md`. If the machine cannot read or push the picture storage, follow the plan's
rule for a missing requirement; do not edit the manifest by hand.

**On a Mac.** A Mac does not give a button keyboard focus when it is clicked. Focus goes back to the opener only if the
opener held it when the dialog opened, and otherwise to whatever held it before the click. Cover that on Linux with
`focus::set_click_focuses_controls(false)`, as
`closing_settings_opened_from_add_host_returns_focus_where_it_was_in_add_host` does. A Linux session cannot check the
real desktop. Do not wait for a Mac: list in the delivery report, as not done, clicking each button and closing the
dialog with Escape on a Mac.

The new wording (button labels, help, the menu entry's descriptions and message 6) goes through the user-facing text
review once, at the end. If the new behavior is worth a docs page change, leave a note in `website/docs-notes.d/`.

## How to run this plan

This section is addressed to the session executing the plan. `plans/.agents/executing.md`, "Executing one plan", governs
claiming, pushing, blocking, delivering and closing; where it and this section differ, it wins.

**Checkout.** The goal runs inside a checkout of `scode/farhelm`: the nearest Git worktree or jj workspace containing
the session's working directory, with a remote that points at that GitHub repository. Confirm that first. If it is not
one, stop before anything else, write nothing, and say that the goal must be started from a checkout of the project.
Every repository path here is relative to that checkout's root.

**Working log and resuming.** The working log is `log.md` in the plan's record, `plan/settings-links-at-control`. After
claiming the plan, `cargo xtask records path plan/settings-links-at-control` prints the record's directory
(`plans/.agents/outside-files.md`, "Files outside the repository"). Invoke the `agent-resumeable` skill with that log's
path. If the log exists, read it all, check it against the open PRs and the version-control state, and carry on from
there. If it does not, this is a fresh start. Record progress as it happens, and log every consequential design choice
as a `DECISION` entry with the alternatives considered.

**Execution mode.** No-workhorse. No unit of this work goes to a weaker model or a lower effort than the executing
session's own. Do not invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already
active, this plan is the maintainer's instruction to stop it for this run. Sub-agents at the session's own model and
effort are fine where they finish the work sooner without costing quality, in separate worktrees or jj workspaces if
they could conflict; the executing session merges their results and owns the stack and every PR. Exempt from the rule
about models are the review gate below and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", lists, the
spec-compliance review and the user-facing text review among them. A sub-agent whose model the harness cannot launch
natively goes through `scode-harness-shellout`.

**Resource watchdog.** Before the first delegation or build, start the `scripts/watchdog` script from the
`scode-build-goal` skill's own directory (path with symlinks resolved), and keep it running until the plan closes. Its
status file is `farhelm-plan-settings-links-at-control-watchdog.json` in the parent directory of the executing checkout.
Resolve all paths to absolute ones when starting it.

- Run `watchdog sample --status <file>` with `--path` for the checkout, the home directory, `/tmp`, the status file's
  directory, the session's scratch directory, and any worktree or build directory on another filesystem. Keep the
  default 60-second interval and alert levels.
- In Claude Code, run `watchdog observe --status <file>` under the Monitor tool first, then the sampler under a second
  Monitor, both at the maximum timeout, and re-arm both together when either expires. In Codex, run
  `watchdog observe --status <file> --exit-on-event` and then the sampler as two runs of the
  `skillette-codex-wake-on-exit` mechanism, and arm a fresh observer after each event. Then run
  `watchdog check --status <file>`.
- First prove the mechanism in each session on throwaway status files with `--interval 5`: `--synthetic-alert` must
  deliver an `ALERT`, a killed sampler must be reported as an exit, and `--stall-after 2` must produce `STALE`. If the
  harness has neither mechanism or it fails this test, log that, run the sampler as a plain background process, and rely
  on `check`. Never poll the status file on a timer. Without `deno` there is no watchdog, and launches wait until it is
  installed.
- Run `check` before every new workload and at natural boundaries. On a shortage, launch nothing new, remove worktrees
  and build output this run owns, stop the delegate most likely responsible, and resume only when `check` passes. On a
  monitoring failure, pause launches until monitoring is restored; stop a hung sampler before starting another.
- Record the monitor handles and paths in the log. A resumed session stops an earlier session's monitors (through the
  logged handles, or the `pid` in a status file whose heartbeat is fresh) before starting its own.

**Stack and PRs.** Build a linear stack of small, reviewable draft PRs with the `jjstack` skill, on `main@origin` or on
this plan's own open PRs when resuming, never on another plan's PRs. Bookmarks are
`plan/settings-links-at-control/<nn>-<short-name>`. Do not rebase onto `main@origin` during the run or before delivery.
When a PR needs correcting, restructure it rather than adding a correction on top; that includes this plan's PRs from an
earlier run. Never mark a PR ready and never merge. Never edit `plans/`. Commit messages, PR text, changelog fragments,
documentation passes and validation follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and
validation", and the files they name.

**Review gate for every PR.** Before a PR is finished, have its changes reviewed by one fresh-context agent on Opus at
high effort (`opus`, `high`). This model and effort are the maintainer's explicit demand. The reviewer starts with none
of the executing session's conversation. Give it the checkout root, the PR's commit range, this plan file, a findings
file in the scratch directory, and this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> plan's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, each with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no
> version-control state.

When a PR changes tests or fixtures, also give it the full text of `.agents/test-authoring.md`. Resolve the findings
before moving on, and before launching a spec-compliance review of the same PR.

**Scope reassessment.** Before building anything that departs substantially from the implementation outline (a new
subsystem, persistent state, compatibility layer or protocol, a second mechanism for a job an existing one does, or a
generalization the outline does not plan), and before a third round of fixes to the same component, get a fresh-context
review at the session's own model and effort. Give it the request, the decisions, the outline, the current diff, what
would change and why, the simpler alternative ruled out, a findings file, and this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or version-control state.

**Unattended fallback.** Nobody is watching this run. Never ask the maintainer anything in conversation: no question
tool, no optional question, no offer of more work, no turn that ends waiting for a confirmation. Every fork goes one of
two ways:

- A routine choice within the agreed scope is decided, logged as a `DECISION`, and built. That includes dropping
  planner-invented machinery when the requested behavior and the rules still hold.
- A material expansion of scope, a weakened guarantee, a required behavior left out, or a rule change that needs the
  maintainer and that `## Spec compliance` or a `## Decisions` entry does not approve is a block
  (`plans/.agents/executing.md`, "Executing one plan", step 10). Finish the independent work first. A review finding or
  a logged decision never authorizes one of these.

Things the maintainer should know and possible follow-ups go into the report as statements.

**Done.** The goal is achieved when every PR listed above exists as an open draft and has passed its review gate, the
stack together meets the acceptance criteria, the last code PR removes this plan's TODO entry, and the latest
`## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, "Executing one plan", steps 11 and 12), not part of the goal.

## Spec compliance

### Must honor

- R-7GS15: the gear still opens Sessions on its first switch; trust hints still open at the trust switch.
- R-JAXZF, R-DK175, R-60DWB: when Settings or Host settings closes, focus returns to where it was before it opened, to
  the button only if the button held focus. R-KR9GC: if that control is gone and a dialog is still open, focus goes to
  the closest remaining control in it. R-S0XCJ: with no dialog open, it goes home.
- R-GF2M4, R-35JH4, R-1AA63: Settings and Host settings open only on the user's press, never by themselves.
- R-V4D20, R-895Y0, R-FZ5CF, R-MGT79, R-J71VR, R-RW94D: focus moves go through the coordinator and stop once the user
  moves on.
- R-G2CDR, R-1ZYR9, R-JEQ5E: a launcher waiting behind its notice keeps its draft and error.
- R-MQ2SJ: a launcher hidden by a wake is left alone.
- R-H7CQF, R-QHP63, R-6J06Y, R-TFC91, R-HPPWE: a wake refusal without a link stays after Settings closes.
- R-RKT1Z, R-PNXHJ: help shows below a banner's buttons, and the banners keep their height limit and scrolling.
- R-1DHJ0, R-ZVB57: Restart's other reasons keep their words, and refusals stay beside Launch.
- R-4YYYY: at phone width a link shows the section, not the list.
- R-1FQYB, R-NHF77, R-CTE70, R-NV79D, R-5J4XP, R-DMAPJ, R-6NSQC, R-428V4, R-HMWNP, R-C2J4H: the billing question, the
  key's registration and the launch prerequisites are untouched.
- R-NR1D5, R-NS0X3, R-DBKX9, R-KB711, R-VJ0D4: closing Settings or Host settings still waits for saves and asks about
  unsaved changes.
- R-AP3N5: App is listed only with an active updater.
- R-2KR14, R-JTDBW: Settings search behaves as before. R-ZN25R, R-2FHV4: Launch waits for the new preview after a folder
  re-read.
- R-H5QV0: re-reading the Tensorlake account never turns on skipping the billing question.
- R-VBYPY, R-1Q83D, R-8N38Y, R-X40DV: nothing here builds or rebuilds a snapshot, and the build offer never launches.
- R-NEN0F, R-DRFP1, R-ZXKT0: a mismatch still offers Adopt or fixing the destination; identity-unverified offers no
  Adopt, and a sandbox, whose destination is fixed, gets no button.
- R-G8CKR, R-FDMZZ, R-48RSY: Host settings keeps its sections, frame and drafts.
- R-Y8MF7, R-KXZ37: Add host's pointer opens Settings at Tensorlake, and opening Settings never creates the SSH key.
- R-DWXAQ: the hook hint opens Settings at the setup switch.
- R-KJ5VF, R-0GZCQ: controls for one operation behave the same, and every failed operation shows an actionable error.
- R-BVTTT, R-B0KFE: a blocked build still shows its remedy, and the list of recipes without a snapshot still leads to
  Recipes.
- R-DHHS2, as `sandbox-launcher-polish` leaves it: what the setup line says, and when. Only where its button lands
  changes.
- R-HMS9P, R-V8TGG, R-395MX, R-HFWQP, R-PDMY7: the inline folder field is unchanged and stays out of the template
  editor.
- R-QXVGM, R-169ME: launcher refusals keep the warning colors and their place below the actions.
- R-Q8HQG: the alert keeps "Not launched."/"Restart error." leads.
- R-46TP5, R-GAJC1, R-CTR2H: the greyed "Restart with…" entry stays, with its reason as tooltip and description.
- R-TB8SP, R-9GM3R: one entry is highlighted at a time, and Escape and Tab still close the Restart menu and return
  focus.
- R-0B625: Restart with still says why a conversation cannot be resumed.
- R-08DR0, R-RVVD7: the unavailable card stays home, one calm card with cause, remedy and diagnostics.
- R-SWD0C, R-4J7VJ, R-NJES0, R-BHA03, R-07RYQ: button tiers, required labels and help, and host text always escaped.
- R-M97AP, R-48FS7: notices keep their existing styles, and only the notice center decides what shows.
- R-E34JP: the failed opt-out still produces a window notice that says how to retry.
- R-48XTJ, R-0GR9Q, R-H9ZJQ: provider words and links stay in `environment_ui.rs`, by exhaustive match. R-MGEX3: a
  recipe link carries the recipe's name, not its label.
- R-X0YPF, R-9ADRH, R-128QJ, R-H36J6, R-H4WEE: registering a custom agent, its ID, and what a change to it does to
  existing sessions stay as they are. R-6HFD1, R-0S0W2: while the list of agents is unread, no button claims that one
  was deleted.
- R-FX96Y, R-RR75A: the trust hint's buttons still land on that agent's switch. R-WJQWR, R-RFQ5K, R-XN6RH: the banner's
  button opens the What's new switch and does not write it.
- R-8E0C9: a focus move that finishes late first checks that the user has not moved on. R-RBT5F, R-WNTDZ: a refresh
  never changes typed text or moves focus. R-1Q5TH: the page behind a dialog stays inert. R-9B0KF: closing a layer
  closes the layers opened from it.
- R-S5F31, R-B4C16: a hidden, submitted launch stays busy, and only the launcher's own Resume is reported to it.
- R-C4076: saving a checkout folder in Settings stays guarded against a changed value.
- R-W4PPP, R-A06TZ, R-HHRNV, R-73S9R: the launcher's notices region stays reachable and scrollable by keyboard, with or
  without a button in it. R-EZ7S8, R-6F1W6: the plain warning line and the folder field's own mark get no button.
- R-RC5MA: a key activates the new menu entry only once its highlight is on screen.
- R-PJQMQ: the local host without a supervisor keeps the app's sentence as its only remedy. R-1DB87, R-9AFPY: while the
  host asks an SSH question, the card shows that and not the new button.
- R-N9C6S, R-R6TZG, R-SAMRN: host text only through `HostSentence`, messages available to assistive technology, and
  element IDs built from the domain ID, never an index.
- R-7RSVJ, R-HV1DK, R-898GY: the Tensorlake account stays a query that is asked again, pushed reads start nothing, and
  there are no optimistic updates.

### Must change

None of these needed the maintainer's approval. They describe the behavior the maintainer chose and touch no
security-critical or approval-gated rule.

- **New rule**, home `CONTRACT/settings-and-preferences.md`, beside R-7GS15. PR 1. Mint the ID with
  `scripts/spec-for new-id`.
  - Summary, as PR 4 leaves it: "The messages listed in detail have a button (a menu entry in the Restart menu) that
    opens Settings or Host settings at the control that addresses them, or on its page when that control is not there.
    It changes no setting, and the dialog underneath keeps its draft. When Settings closes, the launcher brings those
    messages up to date (limits in detail). Other messages may name a setting in words only."
  - Detail, as PR 4 leaves it: "The messages: the launcher's refusal after Launch for a missing Tensorlake API key or
    SSH key, or for a recipe whose sandbox size is invalid, whose disk is too small for its snapshot or whose setup
    details are unavailable; Restart with's refusal for a custom agent that was deleted or no longer supports
    resumption; New sandbox's setup line, while a key is missing (R-DHHS2); a changed host identity, where the SSH
    destination can be edited; and a failed What's new opt-out. In the Restart menu, only lost resumption has the entry
    (R-3TSBX)." Then a second paragraph: "The refusal about unavailable setup details goes away without a recheck, and
    the next Launch gives it again if it still holds; a launcher waiting behind its notice keeps it (R-G2CDR). Other
    settings keep their own rules: the checkout folder is reread only while its setup is needed (R-S17GV), and turning
    on sandbox creation without asking is never granted to a launcher that is already open (R-H5QV0)."
  - Each PR writes only what its code makes true: the words in brackets come in PR 3, the sentence on Settings closing
    and the detail's second paragraph in PR 2, "or Host settings" in PR 4, and each message with its PR, with its test
    in `enforced_by`.
  - Three modules implement this rule without implementing its part, so its ID joins their `implements_rules`:
    `crates/gui/farhelm-gui` (PR 1), and its `src/launcher` and `src/launcher/launch` (PR 2).
- **R-E3V4R**, `CONTRACT/launcher-composer.md`, PR 2.
  - Current summary: "Launcher Tab order is command field, Close, messages, body, footer; New, Clone and Replace with
    open in the command field, Restart with on Cancel."
  - Proposed summary: "Launcher Tab order is command field, Close, the field's messages, body, footer, then any button
    in a refusal below the footer; New, Clone and Replace with open in the command field, Restart with on Cancel."
  - The detail gains: "A button in a refusal below the footer comes after the footer actions." `enforced_by` gains the
    Tab order test.
- **R-3TSBX**, `CONTRACT/session-view.md`, PR 3.
  - Current summary: "Restart and Replace are split buttons: the main part does the ordinary action with its
    confirmation; the caret menu offers it and Restart with… or Replace with…."
  - Proposed summary: "Restart and Replace are split buttons: the main part does the ordinary action with its
    confirmation; the caret menu offers it and Restart with… or Replace with… (one more Restart entry in detail)."
  - Added at the end of the detail: "When Restart with… is greyed because a custom agent no longer supports resumption,
    the Restart menu has an entry under it that opens that agent's page in Settings." `enforced_by` gains the menu entry
    test.
- **R-NBDPZ**, `CONTRACT/hosts-ui.md`, PR 4. The detail gains, after the sentence that ends "diagnostics and
  provisioning progress.": "On an ordinary SSH host, a changed identity's remedy is followed by a button that opens Host
  settings." `enforced_by` gains the Hosts panel button test.
- **R-S17GV**, `CONTRACT/checkouts.md`, PR 2.
  - Current: "A successful save, or a reload finding a different folder, rechecks setup and refreshes the preview in
    place; a refusal stays visible even if the field goes away."
  - Proposed: "A successful save, a reload finding a different folder, or closing Settings while setup is needed
    rechecks setup and refreshes the preview in place; a refusal stays visible even if the field goes away."
    `enforced_by` of this rule and the next gains the new `launcher/checkout_tests.rs` tests.
- **R-28N2Z**, `crates/gui/farhelm-gui/src/launcher/recents/CONTRACT.md`, PR 2.
  - Current: "The launcher re-reads launch history on opening, on a destination connection change or when inline setup
    saves or reloads a different checkout folder, and waits for the refreshed revision before asking for a new preview
    (exceptions in detail)."
  - Proposed: "The launcher re-reads launch history on opening, on a destination connection change, when inline setup
    saves or reloads a different checkout folder or Settings closes while that setup is needed, and waits for the
    refreshed revision before asking for a new preview (exceptions in detail)."

### Concern answers

Concern triggers in the root `INTERNALS.md`:

- R-3BX7G (supervisor wire): no. The change is in the desktop app's drawing and focus code.
- R-6D400 (terminal and agent host wire): no, for the same reason.
- R-RDJKN (release site and feedback): no.
- R-ZM4W8 (persisted state): no. Links and openers live only while a dialog or notice does.
- R-QMPWJ (running sessions): no. Nothing touches a session or its host processes.
- R-C5698 (installer and updater layout): no. The banner about What's new is drawn differently; the updater is not
  touched.

Path-independent questions:

- Does an older or newer component see something different? No. No message, row or file changes.
- Does it change what survives a restart or what a running session needs after an update? No.
- Does it change the installer, the updater, the Mac bundle or the release site? No.
- Does it change the CLI agents are taught or what they see in a terminal? No.
- Does it add an outbound connection, a credential flow, a trust decision or a destructive action? No. It opens existing
  pages where the user still presses the switch. The approval cards and the notice above them are not touched.
- Does it add a per-harness or per-provider branch outside the allowed places? No. Provider links are in
  `environment_ui.rs`.

### During execution

The spec-compliance review runs on every qualifying PR and on the whole stack before delivery
(`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11), and `.agents/spec-compliance-review.md`,
"Repeating a review", decides when it is repeated. Each edit under "Must change" is made in the PR named there. A rule
change this section does not list is a block if it needs the maintainer.

## Release note

No release note needed.
