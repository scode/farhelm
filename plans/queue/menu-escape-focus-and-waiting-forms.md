# Goal: safe focus, a key guard after menus close themselves, and clear waiting launch forms

You are the executing agent for the Farhelm plan `menu-escape-focus-and-waiting-forms`. Build it as a linear stack of
four draft PRs, unattended, following this file and `plans/.agents/executing.md`, "Executing one plan".

Four small problems in the desktop app are fixed:

1. When a focused **Keep sessions running** button disappears, keyboard focus can land on a button that launches,
   deletes or discards something. It should land on a harmless one.
2. When a sidebar or host menu closes by itself, an Enter or Escape meant for it can reach the agent in the session
   behind it.
3. A launch form that comes back with a pending confirmation loses that confirmation when it is pressed while another
   launch is still starting.
4. **Replace session**, **Restart session** and the notice that brings waiting forms back do not say which session they
   are about, and the notice calls a pending question a failure.

This is UI work only: no protocol, database, command-line or persisted-format change. It depends on no other plan.

## The checkout

This goal runs inside a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or
jj workspace containing the session's working directory (a `.git` file counts as well as a `.git` directory). It counts
as the project when any of its remotes points at `scode/farhelm`, over SSH or HTTPS, with or without `.git`.

Your first action is to confirm that. If the nearest checkout is not one of this project, stop before the resume
protocol, write nothing (no log either), do not try an enclosing checkout, and say that the goal has to be started from
a checkout of the project. Below, "the checkout the executing session runs in" means this checkout, and every repository
path is relative to its root.

Statements here about what the code does today were read at planning. Recheck them on the base you build on.

## Resume protocol and working log

The working log is `log.md` in the plan's record, `plan/menu-escape-focus-and-waiting-forms`. After claiming the plan,
run `cargo xtask records path plan/menu-escape-focus-and-waiting-forms` from the checkout root; it prints the record's
directory. Then invoke the `agent-resumeable` skill with the absolute path of `log.md` in that directory.

- If the log exists, an earlier session started this work. Read all of it and the record's `notes/`, check it against
  the open PRs and the VCS state, and resume where it stopped. Do not start over.
- If it does not exist, this is a fresh start.

Keep and push the record as `plans/.agents/outside-files.md`, "Files outside the repository" and "When records are
pushed", say. Never create a log beside the checkout or in the repository.

## Execution mode: no-workhorse

The maintainer chose no-workhorse mode explicitly.

- Do not send any unit of your own decomposition of this work to a weaker model or a lower effort than your own.
- Do not invoke, load or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If galaxy-brain is already
  active when you start, this file is the maintainer's instruction to stop it.
- Sub-agents at your own model and effort are fine, and worth considering when they would finish the work sooner without
  costing quality. Concurrent agents that might conflict can work in separate jj workspaces or worktrees whose results
  you merge. You own the stack and every PR.
- When a sub-agent's model is not available natively, launch it through the `scode-harness-shellout` skill.

These sub-agents are required by `plans/AGENTS.md`, "Sub-agents this file requires", and are exempt from the rule above
against delegating:

- the resume check;
- the cold read of a Blocked question, and of the delivery report;
- the spec-compliance review, one reviewer per shard;
- the user-facing text review at the end of the plan, on the model that `.agents/user-facing-text-review.md` fixes.

The review gate below keeps the model and effort it demands. The scope reassessment review runs at your own model and
effort.

## Resource watchdog

Mandatory. Right after the resume protocol, and before the first delegation or slow build, start the watchdog bundled
with the `scode-build-goal` skill, and keep it running until the plan closes. Do not write your own. It is the Deno
script `scripts/watchdog` next to that skill's `SKILL.md`. Find the installed skill at run time, resolve symlinks in the
script's path, and record the result in the log. The script's module docs describe each subcommand's output.

- **Status file.** `farhelm-plan-menu-escape-focus-and-waiting-forms-watchdog.json` in the parent directory of the
  executing checkout, found the way `scode-build-goal`, "Placing the files", derives it. Never put it in the record's
  directory. Pass it as an absolute path.
- **What it watches.** Pass each of these to `sample` as `--path`: the checkout's root, the home directory, the system
  temporary directory, the directory holding the status file, your scratch directory, and any worktree or build
  directory you later create on another filesystem (restart the sampler with it added). Sample every 60 seconds, with
  the script's default alert levels.
- **Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Whenever either is re-armed or restarted, stop the other and arm both again, observer first, then run `check`. An
  expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex.** Through the `skillette-codex-wake-on-exit` mechanism (load the `skillette` skill and follow that entry),
  arm `watchdog observe --status <file> --exit-on-event` first and then the sampler, as two separate runs, then run
  `check` and keep working. The observer exits with status 10 on the first new event or on a heartbeat going stale. On
  that callback, acknowledge it and arm a fresh observer; after a `STALE`, also stop the hung sampler with
  `wake-on-exit stop`, act on any alert in its `stdout.log`, and arm a new one. Then run `check` and act. Stop your own
  runs only through their handles. Wake-ups arrive when a turn ends, and only in an interactive session with a connected
  client; a `codex exec` session uses the fallback.
- **Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
  sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
  file on a timer, lengthen the interval, or count a process-exit notification as delivering alerts from a sampler that
  is still running. Without `deno` there is no watchdog, which counts as a dead monitor: launches pause until it is
  installed.
- **Verification.** In each session, before starting the real monitors, prove the mechanism on new throwaway status
  files in your scratch directory with `--interval 5`, run the same way as the real ones: a sampler with
  `--synthetic-alert` delivers an `ALERT`; a sampler killed through the `pid` in its status file is reported as an exit;
  and a sampler with `--stall-after 2`, watched by its own observer armed first, produces `STALE` within two sample
  intervals of the sample it missed. Then stop the throwaway runs.
- **Acting on it.** Run `watchdog check --status <file>` before every new workload launch and at natural boundaries (a
  sub-agent returning, a PR finished, a handoff).
  - A shortage (`ALERT`, `WORSE`, or `check` reporting a resource short) is an instruction to act: launch nothing new,
    remove finished worktrees and build caches this run owns, wait for or stop the sub-agent most likely responsible,
    and resume only once `check` passes. If nothing you own frees enough, log it as a blocker and keep launches paused.
  - A monitoring failure (`STALE`, `ERROR`, a monitor exit, or `check` failing on heartbeat age or an unreadable source)
    pauses launches until monitoring works and `check` passes. Restart a dead or hung sampler, stopping a hung one first
    so that two never write the same status file. A sampler that dies again before writing a sample, or a source still
    unreadable after a restart, is logged as a blocker and not retried before the next natural boundary.
  - `RECOVERED` and `FRESH` need only that `check`.
- **Lifecycle.** Log the monitor handles, the status and watched paths and the delivery mechanism, and carry them in
  every handoff note. When the status file's heartbeat is still fresh at the start of a session, stop the earlier
  session's monitors first, through the handles in the log or else the `pid` in the status file. Ignore callbacks from
  runs this session did not arm. A resumed session runs `check` before its first launch. Stop the monitors when the plan
  closes.

## Where the requirements come from

Four sources, in order of authority. Do not let the last one pass for one of the others.

### 1. The TODO entries, verbatim

`pf-001`:

> **Move keyboard focus to a harmless control when "Keep sessions running" disappears.** When a focused **Keep sessions
> running** button vanishes after lingering turns on — and the user has not already moved focus elsewhere — move
> keyboard focus to a safe, non-launching, non-side-effecting control instead of falling back to the nearest button:
> **More options** on the Agent tab of New session, a harmless non-launching control on the Command tab (not Cancel,
> since a stray Enter discards the draft), and **Refresh** in Settings → Containers (instead of falling onto a leftover
> container's Delete button or the next host's logout-setting button). Fix both places in one small standalone change
> following the same safe-focus rule as the open launcher Settings-button TODO, without waiting for that entry's
> custom-agent work. From plans `warn-sessions-end-at-logout` and `sandbox-setup-recovers`.

`pf-019`:

> **Ignore unmodified Escape and Enter briefly after any menu closes by itself.** Whenever an auto-closing menu
> (session, group, marked-session, right-click context, or host menu, on both Mac and Linux) closes on its own and
> returns keyboard focus to a session, ignore unmodified Escape and Enter presses for half a second unless another key
> or click happens first. From plan `menus-act-on-what-you-chose`.

`pf-020`:

> **Keep a reopened waiting launch form's pending confirmation visible while another launch is busy.** When reopening a
> waiting launch form that already holds a pending confirmation (running without permission checks or creating a billed
> sandbox) while another launch is starting, keep the confirmation visible so the user can see why the first launch
> stopped, disable its launch-starting buttons with the same wait message as the Launch button (keeping Cancel active),
> and re-enable them once the busy launch ends so one click starts the session — never queuing consent to run
> automatically later. From plan `menus-act-on-what-you-chose`.

`pf-021`:

> **Name the original session in "Replace session" and "Restart session" forms and the shared waiting notice.** Make
> **Replace session** and **Restart session** forms — and the shared waiting notice that reopens waiting launch forms —
> clearly name the original session they will replace or restart so multiple waiting forms cannot be confused. Addresses
> `review_feedback_queue/restart-with-form-names-no-session.md` and coordinates with
> `review_feedback_queue/launch-notice-calls-question-a-failure.md`. From plan `menus-act-on-what-you-chose`.

(The `pf-` names are planning labels for these four entries. They appear nowhere in `TODO.md`.)

### 2. What the maintainer decided

Chosen directly: no-workhorse mode, the review gate below, the release note answer at the end of this file, and
authorization for every spec update that follows from this plan.

Proposed as defaults at planning and accepted as proposed. Do not reverse these silently:

1. **No waiting for `launcher-focus-and-custom-id`.** `pf-001` says not to wait for that work. If that plan lands first,
   the cost is a small rebase.
2. **On the Command tab, focus goes to Save as template.** It is the only control there that neither launches nor
   discards the draft.
3. **The key guard covers only the menus `pf-019` lists.** Other popups that can close by themselves stay as they are,
   including the session header's Restart and Replace menus and the list of all tabs. Guarding everything would eat an
   Enter after, say, a sign-in popover goes, which nobody asked for.
4. **Launch says why while a confirmation is kept.** While another launch is busy, pressing Launch sends nothing, keeps
   the confirmation and shows the wait message beside it, because a refused action has to say so where the user is
   looking.
5. **Editing the form still takes a kept confirmation away,** since it asked about the launch as it was.
6. **The waiting notice's wording is made true here.** It tells a failed start, replace or restart from a pending
   question or choice. An existing rule already requires that, and it closes
   `review_feedback_queue/launch-notice-calls-question-a-failure.md`.
7. **A failed Restart is "a problem restarting" the session,** because the app cannot tell a refused restart from one
   whose answer was lost.
8. **One shared notice per kind,** naming the newest form. How many more wait is shown beside it and is not read out on
   its own.
9. **The original session is shown by its current title,** or, once it has left the list, by the title it had when the
   form opened.

### 3. What the repository requires

- The rules under "Must honor" and "Must change" in "Spec compliance" below.
- `AGENTS.md`, "Code rules", "Tests and validation", "Frozen material", "Sharing the machine with other agents", "Agent
  scratch space" and "Claude Code shell commands".
- `AGENTS.md`, "The live install is off-limits": take no state-changing action against the machine's own Farhelm, at any
  point, for any reason.
- `plans/AGENTS.md`, "Editing rules": code PRs never touch `plans/` or the user-facing docs pages.

### 4. What the planner proposes

The outline and the mechanisms named under "The PR stack" are planner proposals. Challenge one when a smaller design
meets sources 1 to 3. A substantial departure goes through "Scope reassessment".

## Implementation outline

Medium size: roughly 500 to 760 changed lines without tests and spec text. That is an estimate, not a target. The risk
sits in two shared places: the keystroke and focus guard (PR 2), and the state behind waiting-launch notices (PRs 3 and
4).

Build on these existing mechanisms instead of beside them:

| Need                                | Existing mechanism                              | Change                                                   |
| ----------------------------------- | ----------------------------------------------- | -------------------------------------------------------- |
| Safe focus in Settings → Containers | `choices::RefreshFocus::take_over`              | Reused as it stands.                                     |
| Safe focus in the launcher          | The branch inside `a_build_row_went`            | Extracted into one helper that takes its target.         |
| Ignoring keys after a close         | The single `MovedOn.closing` slot in `focus.rs` | One new kind of close in the same slot, no second guard. |
| Disabled answers with a reason      | `prompt::Answer::disabled_while`                | Reused as it stands.                                     |
| Waiting until a button is seen      | `inline.wait_for_frame`                         | Reused; one new occasion for it.                         |
| Host text in words                  | `HostText`, `HostSentence`                      | Reused as they stand.                                    |
| Waiting-launch notices              | Four fixed `Notice` variants                    | Replaced by one variant that carries data.               |

New: an observer on the launch slot (nothing observes it today), an opt-in flag on the popover, and a small function
that updates a posted notice in place. No new persistent state and no new subsystem.

### Out of scope

- Any other self-closing popup (decision 3), and plain Replace's own YOLO question, which has no launcher.
- The inline setup question, and what Launch does beside it.
- What a host change, or a template applied while another launch is busy, does to a waiting confirmation.
- How today's guard against a second Escape counts the press it swallows.
- User-facing docs pages and docs screenshots.

## The PR stack

Four PRs in this order. Bookmarks are `plan/menu-escape-focus-and-waiting-forms/<nn>-<short-name>`. Paths without a
directory prefix are under `crates/gui/farhelm-gui/src/`. The titles are suggestions. "Must change" numbers refer to
"Spec compliance".

### PR 1: `01-lingering-safe-focus`

`fix(gui): move focus to a safe control when Keep sessions running hides`

**Acceptance (`pf-001`).** When the focused button goes, focus is on **More options** (Agent tab), **Save as template**
(Command tab) or **Refresh** (Settings → Containers), unless the user already moved it. A following Enter launches
nothing, deletes nothing and keeps the draft.

**Settings → Containers** (`settings/containers.rs`)

- Add `lingering_drawn: HashSet<i64>`, written only in `render()`, for hosts whose warning was drawn.
- In `follow()`, after `lingering::settle_refusals`, if a drawn host no longer warns (warning cleared, host gone, or
  list unreadable), call the existing `refresh_focus.take_over(cx)`, and keep only the hosts that still warn, so that it
  fires once and not on every push.
- In `check()`'s refusal callback, setting `section.refused` hides every host row without running `follow()`. When
  `lingering_drawn` is non-empty there, call `take_over` too and clear the set.

**Launcher**

- Extract `Launcher::recover_disappeared_control(&self, target: &FocusHandle, window: AnyWindowHandle, cx: &mut App)`
  from `a_build_row_went` (`launcher/view/recipe_build.rs`): the existing branch between `focus::recover_in_layer_to`
  and `layers::return_instead_to` (R-RW94D). `a_build_row_went` calls it with its own target. If your base already has
  an equivalent helper from `launcher-focus-and-custom-id`, reuse that one, giving it an explicit target, instead of
  adding a second.
- Do not share the helper with Settings; `choices::RefreshFocus` already owns that side.
- Add `more_options_focus` (wired in `launcher/view/more_options.rs`) and `save_template_focus` (wired in
  `launcher/view/save.rs`).
- Record the chosen container host's drawn warning only in `render()`. In `RecipeBuilds::new`'s push observer, after
  `settle_refusals`, when the drawn warning is gone, recover once, to `more_options_focus` on the Agent tab or
  `save_template_focus` on the Command tab.
- No fallback to Cancel. The warning is drawn only for a new container in New or Clone, where **Save as template** is
  always drawn.

Why **Save as template** is safe: every other Command-tab control launches on Enter (R-YPHS5, R-D5KC3), and Cancel and
Close discard the draft. Enter on **Save as template** only opens an inline panel. While that panel is open the button
is drawn busy, keeps focus and ignores Enter.

**Files:** `settings/containers.rs`, `launcher/view.rs`, `launcher/view/{placement,more_options,save,recipe_build}.rs`;
tests `launcher/environment_view_tests.rs`, `settings/containers_tests.rs`.

**Specs:** must change 1 to 3.

**Tests**

- Agent tab: the focused button goes, focus is on **More options**, and Enter launches nothing. This replaces the
  current expectation in `the_lingering_button_leaves_focus_in_the_launcher_when_it_goes`.
- Command tab: focus is on **Save as template**; Enter opens its panel and keeps the draft.
- Focus elsewhere stays put. With Settings over the launcher, closing Settings lands on the safe target.
- Containers: with a leftover's Delete and a second host's button both present, focus goes to **Refresh**. The same
  through the check-refusal path, and when a question covers the section. Focus elsewhere stays put, and an unrelated
  push moves nothing.

### PR 2: `02-auto-close-menu-key-guard`

`fix(gui): ignore Escape and Enter briefly after a menu closes itself`

**Acceptance (`pf-019`).** After a session, group, marked-session, right-click or host menu closes on its own and focus
returns to a session, on Mac and Linux, unmodified Escape and Enter reach nothing for half a second, unless another key
or a click comes first. Everything else about closing menus stays as it is.

**Which menus.** `Popover::menu` also builds the sign-in popover, tunnel list, notices, pickers, submenus and more, so
the guard is opt-in: a builder flag on the popover (for example `guards_auto_close`), off by default, set at exactly
three constructors:

- `session_list/menu.rs`: session and group menus, by button or right-click;
- `session_list/marking.rs`: the marked-session menu, from the bar or right-click;
- `hosts/menu.rs`: host menus, in Hosts and the rail.

**Which closes.** Add `CloseCause::AutoClosed` and `layers::close_auto`. For an opted-in menu these closes use it:

1. `RowMenu::close_after_drawing` (items or header changed).
2. The deferred close in `marks_projected` (`session_list/marking.rs`).
3. `HostMenu::unchanged`'s deferred close (`hosts/menu.rs`).
4. `SessionList::attention_moved` (`session_list/attention.rs`, R-M37S7): the attention list changed and closes the row
   menus and the marked-session menu. A progress tick still closes nothing and arms nothing (R-J1X1F).
5. `layers::close_later`, when the opted-in menu's subject or anchor goes.

A reset of the connection to the helm closes everything as an ordinary close and arms nothing.

`close_menu` and `close_marked_menu` are also what every chosen item, toggle and right press calls first. Those are the
user's own closes and stay ordinary, so give the automatic callers their own path instead of changing these two.
Planning traced the callers in `menu.rs`, `pins.rs`, `marking.rs`, `host_rail.rs` and `hosts/menu.rs` and found no sixth
route. Trace them again on your base.

**One guard slot.** `focus.rs` already has a single `MovedOn.closing: Option<Closing>`.

- Make `Closing` an enum: `Key { press, at, fresh_presses, voice_escape }`, with today's behavior unchanged, and
  `AutoClosed { at, caught: Option<KeyDownEvent> }`.
- Replace `focus::return_to`'s `held_only: bool` with `CloseGuard { Normal, HeldOnly, AutoClosed }`, mapped from
  `CloseCause` in both `close_taking` branches. A close by Escape keeps mapping to `Normal`, so it arms the Escape guard
  as today.
- Arm `AutoClosed` only when no focus-taking layer stays open, timed from the close itself. The last key press may be
  many seconds old.
- `enter_layer` ends `AutoClosed` for fresh presses, keeping only a `caught` key's held repeats, as it already does for
  `Key`. The existing places that clear `closing` (fresh press, click, input-method press) then cover it too. No second
  field, and no second call from `layers.rs`.

**The check.** `actions::intercept` tells `focus::note_press` whether the key is headed into a session: no focus-taking
layer open, and a terminal or direct-agent key context.

- Within `CLOSING_REPEAT` (500 ms, inclusive), an unmodified Escape or Enter there is swallowed and leaves the guard
  armed.
- The swallowed press still counts as moving on (R-8E0C9, R-X3YRT). Otherwise a launch that finishes just after it could
  switch sessions while the user types. `note_press` returns before `count += 1` today, so the new branch has to advance
  the count itself.
- A key that went down before the menu closed is already covered (R-TJPYT). A press this guard swallows is not, because
  it began where focus is now: when a click opened the menu, `last_press` is `None` and `key_held_from_elsewhere`
  answers `false`. So the guard remembers the press it swallowed in `caught`, and swallows that key's held repeats with
  no time limit, until a fresh press, input-method text or a click.
- Any other fresh key, a modified Escape or Enter, input-method text or a click ends the guard and acts normally. If
  focus returned to a control such as the row's ⋯ button, its Enter works.

**Comments to correct,** each citing the rule ID instead of restating the rule:

- `focus.rs`: the docs of `CLOSING_REPEAT`, `Closing`, `note_closing`, `return_to` and `enter_layer`, which describe a
  guard that only a key press arms.
- `layers.rs`: `CloseCause::Closed`, which covers a subject or anchor going today, and the docs of `close` and
  `close_as`.
- `session_list/menu.rs`: `RowMenu::unchanged`, which says its close is the one a chosen command makes.

**Files:** `focus.rs`, `actions.rs`, `layers.rs`, `session_list/{menu,marking,attention}.rs`, `hosts/menu.rs`; tests
`focus_tests.rs`, `layers_tests.rs`, `session_list/{menu_tests,groups_tests,context_menu_tests,marking_tests}.rs`,
`session_list/attention/tests.rs`, `hosts/menu/tests.rs`.

**Specs:** must change 4 to 13, 23 and 27.

**Tests**

- Each opted-in menu, with controls taking click focus (Linux) and not (Mac), for an item change and for the subject
  going; plus a menu closing with its submenu open.
- The attention-list close arms the guard. A progress tick closes nothing and arms nothing. Put these beside
  `menus_below_close_when_the_list_moves_and_stay_through_progress`.
- Escape and Enter are swallowed up to and including 500 ms, in a terminal and in a direct-agent session, and accepted
  after.
- A menu opened by a click closes itself; Enter (and Escape) goes down inside the half second and is held past it:
  nothing arrives. A fresh Enter after the half second goes through.
- A press the guard swallows advances the moved-on count.
- A session deleted elsewhere closes its open menu; a fresh Enter within the half second does not reach the next
  session's terminal.
- A typed character, Tab, Shift+Enter, Cmd+Escape, input-method text or a click passes and ends the guard. A new layer
  ends it.
- A `Popover::menu` that did not opt in arms nothing when its anchor goes. Use a session header menu, which pins the
  scope on a menu that sits over a session.
- The user's own closes keep today's behavior: a double Escape is caught, and Enter goes straight through.
- With focus on the ⋯ button, Enter works.
- A swallowed Escape neither cancels hands-free dictation nor puts focus help away.
- The marked-session menu stays open when only an item's description changes (must change 7), and closes when a launch
  on a marked session's host ends and Suspend returns (must change 27).

### PR 3: `03-busy-waiting-confirmation`

`fix(gui): keep waiting launch confirmation while another is busy`

**Acceptance (`pf-020`).** A reopened waiting form's pending YOLO or billed-sandbox confirmation stays visible while
another launch is busy. Its launch-starting buttons are disabled with Launch's wait message, and Cancel works. Once the
busy launch ends, one click starts the session. Nothing ever launches by itself.

- **Disable the answers** with `prompt::Answer::disabled_while`: `launch::another_busy(launcher_id, cx)` gives
  `LAUNCH_PENDING`. On the launcher's YOLO question that is all three of **Start YOLO session anyway**, **Start guarded
  session instead** and **Start, and don't ask again on this host** (the last would otherwise also write the host
  setting). On the sandbox question it is **Create and launch**. The setup question and plain Replace's YOLO question
  are untouched.
- **Notice the end of the busy launch.** Nothing observes the launch slot today, and an accepted environment create or a
  hidden quick launch ends without an operation-store change. Add a small `launch::observe_slot` and have `Launcher`
  hold the subscription. The slot observer and the existing store observer call one method, which notifies and compares
  with the last `another_busy` value.
- **Wait for a presented frame.** When that value goes from busy to free with a YOLO or sandbox confirmation open, call
  `inline.wait_for_frame(cx)`. `disabled_while` is read live at the press, so without this a press aimed at a button
  still drawn as disabled could start a session (R-G9KB0, R-XRNS6, R-YT23K, R-45WFZ).
- **Launch cannot wipe the confirmation, and says why.** Today a press reaches `Launcher::submit`, whose first act is
  `clear_press_result()`. One predicate, "another launch is busy and a YOLO or sandbox confirmation is open":
  - makes `press_at` stop before `submit`, next to the existing check for the open setup question. Unlike that check, it
    marks the press as refused (`pressed`), so the ordinary "Not launched." alert appears with the wait message. Every
    Launch press comes through `press_at`, Enter in a field included;
  - makes the footer draw that alert together with the confirmation. Today `question.or(alert)` hides the alert while a
    question is open. Draw it above the question, where a tall question cannot push it out of sight, as the source
    warning already is.

  Launch keeps its ordinary refused look, with the wait message as help; it is not drawn busy. When the busy launch
  ends, the method that calls `wait_for_frame` also clears `pressed`, so the alert goes. When nothing else is busy, a
  Launch press stays a new submission (R-2PHC8).
- **An edit still takes the confirmation away.** `Launcher::changed()` retires both questions. Keep that.

**Comments to correct:** `press_at`'s, on which open question owns the launch, and the footer's, on showing the question
"else the refusal".

**Files:** `launcher/launch.rs`, `launcher/view.rs`, `launcher/view/{yolo_question,sandbox_question}.rs`; tests
`launcher/{yolo_tests,sandbox_view_tests,replace_with_tests,pending_tests}.rs`.

**Specs:** must change 14 and 16 (their PR 3 parts), 15, 17, 24 and 25.

**Tests**

- YOLO: the confirmation is visible; all three answers are disabled, with the wait message as help and in the accessible
  name; a press sends no launch and writes no host setting; Cancel closes it.
- Sandbox: the same for **Create and launch**.
- The busy launch ends: nothing launches by itself. A press before the new frame is on screen, or a click whose button
  went down before it, sends nothing. The next press launches once.
- The same when the busy launch is an accepted environment create, or a hidden quick-launch preparation.
- Launch, and Enter in a field, leave the confirmation in place while busy and show "Not launched." with the wait
  message beside it, also in a Replace with form. The alert goes when the busy launch ends. When free, Launch submits
  anew.
- An edit of the form takes a kept confirmation away while another launch is busy.
- Update `replace_with_tests.rs::a_waiting_forms_yolo_answer_does_not_launch_over_a_busy_one`, which expects the old
  wipe. If it is renamed, update its citation in R-G2CDR.

### PR 4: `04-name-session-waiting-forms`

`fix(gui): name the session in Replace, Restart and waiting notices`

**Acceptance (`pf-021`).** **Replace session** and **Restart session** name the original session, visibly and to
assistive technology, and so does the shared notice that brings waiting forms back. The notice never calls a pending
question or choice a failure. Two waiting forms for sessions with the same agent and folder can be told apart.

**The forms**

- Carry `source_title: Option<HostText>` in `Mode::ReplaceWith` and `Restart`, made with `HostText::from_host` where the
  session is read (R-7KPFS). A plain `String` would let raw host text through.
- `Launcher::source_title` returns the live title while the session is listed, else the recorded one. This is a named
  exception to the rule against keeping copies of pushed state (must change 26).
- Use it in the dialog's accessible title and in `launcher-mode-summary` under the command field, as `HostSentence`s:
  "Replace [title] — start a new session, then delete the old one" and "Restart [title] — resume this session with
  different settings". Untitled sessions keep today's sentence. The command field's placeholder does not change.
- The Name field does not serve this purpose: in Replace it is editable and names the new session.

**The notice**

- Replace the four unit variants (`LaunchNotStarted`, `LaunchMayStillStart`, `ReplacementStarted`,
  `EnvironmentLaunchUnknown`) with one `Notice::WaitingLaunch(Rc<WaitingLaunch>)`: the kind, what was tried (start,
  replace, restart), why it waits (refused, a question, more choices), an `Option<HostText>` name, and how many more
  forms wait behind it. Equality and hash use the kind alone, as `Notice::HostCommand` does with its host.
- The kind has a stable `id()` equal to today's variant names, used for the **Open launcher** and **Dismiss** element
  ids. The current ids come from `{notice:?}`, which would now contain titles.
- `notices.rs` defines the type and never imports the launcher; `launcher/launch.rs` fills it in.
- **Why it waits comes from what the launcher holds once the outcome is recorded,** never from which function brought it
  back. It is a question only when a YOLO, billed-sandbox or setup question is pending. It is "more choices" only when
  the templates applied but do not make a complete launch. In every other case it was refused:
  - a YOLO reply whose host was set up again meanwhile (`yolo_asked` then leaves a refusal and no question);
  - a refused template, an unread last folder or history, or the draft's own refusal;
  - a failed wake, a launch dropped for its checkout folder, or a sandbox proposal that is updating or could not be
    read.

  `come_back` records the reason with the form when it starts waiting. It is not worked out again later, because only a
  banner note that expires marks an incomplete quick launch.
- The name is the original session's for Replace and Restart. For New and Clone it is the name the form shows
  (`LaunchDraft::shown_name`), when that is not empty. The draft's stored name would be wrong for a Clone into a
  different repository, which ignores the copied title (R-42FHY). All four kinds carry it.
- A newly waiting form goes through `notices::post`, so it is announced and scrolled into view (R-AMCX3, R-PNXHJ), also
  when a notice of the same kind is already up.
- A rename, or another form becoming the newest after one is opened, goes through a new `notices::update_if_posted` of
  about ten lines. It replaces the content in place with the newest form's own recorded data, bumps no sequence, and
  never brings back a dismissed notice. New words, such as a renamed session or the next form's name, are read out once,
  politely, like any change of an announced sentence. Call it from `withdraw_idle_notices`, which already runs on every
  store push and every reopen. Do not model it on `show_recordings`, which posts again whatever is missing.
- One notice per kind names the newest form, the one **Open launcher** brings back. When others wait, "(+N more
  waiting)" is its own label beside the sentence, readable by assistive technology (R-R6TZG) but outside the announced
  sentence, so a change of the count alone announces nothing (R-AMCX3). `Banner::new` already takes any element, so the
  banner component does not change.

**Wording.** The meaning below is fixed. The final words come from the user-facing text review at the end of the plan.
`[name]` and `[title]` in this section stand for the session name, drawn as host text.

| Situation                              | Named                                                                                                                         | Unnamed                                                                                          |
| -------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| New or Clone refused                   | "[name]" didn't start.                                                                                                        | Session didn't start. (today's)                                                                  |
| Replace refused, nothing started       | Couldn't replace "[name]".                                                                                                    | Couldn't replace the session.                                                                    |
| Restart failed, or its answer was lost | There was a problem restarting "[name]".                                                                                      | There was a problem restarting the session.                                                      |
| Question pending                       | "[name]" needs an answer before it can start (or restart, or be replaced).                                                    | A new session (or the session) needs an answer before it can start (or restart, or be replaced). |
| Quick launch incomplete                | not applicable                                                                                                                | A new session needs more choices before it can start.                                            |
| May still start                        | The host didn't confirm that "[name]" started (or restarted, or was replaced), so check the session list before trying again. | Today's sentence for a start; "restarted" or "was replaced" for the others.                      |
| Replacement started                    | The new session started, but "[name]" may still be there.                                                                     | Today's sentence.                                                                                |
| Environment outcome unknown            | Farhelm couldn't tell whether the new sandbox or container for "[name]" finished starting. Check Hosts before trying again.   | Today's sentence.                                                                                |

Restart does not say "couldn't": `RefusedLaunch::may_still_start` is set only for a 504, so a Restart whose answer was
lost another way looks the same as one that was refused, and the session may have restarted.

`main_view.rs`'s help on **Open launcher** follows suit: "to see why it didn't start" only for a refusal, and words
about answering for a question or a choice.

**Comments to correct:** the docs that name the four variants in `notices.rs`, `main_view.rs` and `launcher/launch.rs`,
the module docs and `RefusedLaunch` included.

**Cleanup.** This is the last code PR, so it also does everything under "TODO and review-queue cleanup".

**Files:** `launcher/draft.rs`, `launcher/view.rs`, `launcher/view/search.rs`, `launcher/launch.rs`, `notices.rs`,
`main_view.rs`; tests
`launcher/{view_tests,search_view_tests,replace_with_tests,restart_with_tests,launch_tests,pending_tests,entry_tests,checkout_tests,environment_launch_tests,sandbox_view_tests}.rs`
and `main_view_tests.rs`, plus `session_list/quick_switcher/template_list_tests.rs` and
`templates/{dispatch_tests,armed_tests}.rs`, which name the removed variants. When the launcher scenes change, also
`crates/gui/farhelm-gui/tests/goldens.txt`, updated and published as `plans/AGENTS.md`, "Trivial fixes go in the work,
not the report", and `.agents/validation.md` describe, after inspecting the change.

**Specs:** must change 14 and 16 (their PR 4 parts), 18 to 22, and 26.

**Tests**

- Both forms name the session visibly and in the accessible title, follow a rename, and keep the opened title once the
  session leaves the list. The notice keeps naming it then too. Two forms with the same agent and folder are
  distinguishable.
- Direction-changing and invisible characters are escaped in the dialog title, the summary line and the notice.
- Each row of the wording table, with the matching help on **Open launcher**. A Restart whose answer was lost gets no
  notice saying it could not restart.
- The reason is "refused" for each case listed above, "more choices" for an incomplete quick launch, and "a question"
  for a quick launch that stops at the billed-sandbox confirmation.
- A refused Clone into a different repository gives an unnamed notice; one into the source's repository names
  `<title>-clone`.
- A second waiting form of the same kind is announced, scrolled into view and counted.
- A rename, or opening the newest form, updates the notice in place without scrolling or a new sequence. The new words
  are announced once; a change of the count alone is not announced. A dismissed notice stays dismissed through both, and
  element ids do not change.
- A reset withdraws a notice that names a session (extend `a_reset_drops_every_waiting_form`).
- Extend `main_view_tests.rs::every_window_notice_is_announced_in_its_own_words`.

## TODO and review-queue cleanup

PR 4, the last code PR, removes all of these:

- the four `TODO.md` entries quoted under "The TODO entries, verbatim", whole, with their plan assignments;
- `review_feedback_queue/restart-with-form-names-no-session.md` and its entry in `review_feedback_queue/INDEX.md`;
- `review_feedback_queue/launch-notice-calls-question-a-failure.md` and its entry in `review_feedback_queue/INDEX.md`.

Read both queue items before building PR 4, and `review_feedback_queue/AGENTS.md` before editing there. If part of an
item is still true when PR 4 is done, narrow the item to that part instead of deleting it, and say so in the report. If
the stack fixes another queued item, the PR that fixes it removes or narrows that item. Add no new `TODO.md` entries.

## PR discipline

- Use the `jjstack` skill: one commit, bookmark and PR per change, in a linear stack.
- The base is `main@origin` as fetched at `plans/.agents/executing.md`, "Executing one plan", step 6, or this plan's own
  open PRs on a resume; never another plan's PRs. Once it is set up, stay on it. Do not rebase onto `main@origin`
  between PRs or before delivery, whatever lands meanwhile; the landing monitor does that once. If `main` moves in a way
  that matters to this stack, note it for the report.
- PRs are drafts. Never mark one ready and never merge one.
- Before every push of a plan bookmark, confirm the claim and push the records, as step 9 there says.
- Correct a PR by restructuring it, not by adding a correction above it, including PRs an earlier session built. Do not
  add code in one PR that a later one deletes.
- Never edit `plans/`. Its state moves only through the queue script.
- Never edit `website/src/content/docs/` or `scripts/docs-shots/`. Nothing here changes the custom-agent contract page,
  the one exception. For a gotcha a docs writer could not see from the diff and `CONTRACT/`, an optional pointer note
  may go in `website/docs-notes.d/`.
- Commit messages and PR titles follow `AGENTS.md`, "Conventional Commits". Each PR carries what `AGENTS.md`, "Changelog
  fragments", asks for.
- Fold small, obvious fixes into the owning PR, as `plans/AGENTS.md`, "Trivial fixes go in the work, not the report",
  says.

## Validation

Follow `AGENTS.md`, "Tests and validation", and the files it names, as they stand when you run. Expect narrow,
in-process GUI tests per PR, the source checks that apply to changed Rust tests and spec files, and the GUI goldens
check for PR 4 (and for any other PR whose rendered scenes change). Never run the whole test battery as a finishing
step.

## Review gate

Every PR passes this gate before it is finished. The maintainer demands this reviewer: **`opus` at `high` effort, a
single agent with fresh context**, meaning it starts with none of your conversation. This is a demand, not a suggestion.
Do not substitute another model or effort, and do not turn it into a swarm. Launch it yourself, natively with model and
effort set explicitly, or through the `scode-harness-shellout` skill, whose guides own the launch mechanics.

The reviewer has no other context, so the prompt gives it:

- the root of the checkout, which you fill in at run time;
- the PR's commit range or bookmark;
- this goal file's text, so it can judge the PR against the acceptance criteria;
- the file its findings go to, in your scratch directory;
- when the PR changes tests or fixtures, the full text of `.agents/test-authoring.md`, verbatim;
- this charter, in full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address what it finds before moving on: fix it in the owning PR, or record in the log why a finding is wrong. A finding
that would change the agreed scope goes through "Scope reassessment" and "Unattended fallback" first. Resolve this gate
before starting the PR's spec-compliance review, so that code fixes do not invalidate that review.

## Scope reassessment

Before implementing a substantial departure from the outline, get a fresh-context review, at your own model and effort,
with the charter below. Give it the TODO entries, the maintainer's decisions, the outline, the current diff, and the
proposed departure: what changed, why it is necessary, and which simpler alternative was ruled out.

Signs of such a departure include a second guard slot, a second notice store, a new observer framework, a mechanism that
does the job of an existing one, or a generalization the outline did not plan. These are examples, not a blacklist.
Repeated corrective reviews of the same component also call for reassessing whether it is needed before another repair
round. Reuse a review or checkpoint that can already answer the question instead of scheduling extra ones, and do not
review every helper.

A close call between reuse and duplication that planning did not foresee is a routine fork when every option stays
within the agreed scope: decide it after the reassessment and log it as DECISION. Otherwise the boundary in "Unattended
fallback" applies.

Give sub-agents bounded units within the outline. New mechanisms nobody approved are outside their task. When a
sub-agent finds it needs one, it leaves that part undone and reports the dependency, with its checks and incomplete work
stated honestly.

The charter, in full:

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
> product files or VCS state.

Name that private file, in your scratch directory, in the prompt. A reviewer cannot authorize weaker behavior.

## Decision logging

Log major design decisions in the working log as they happen, each labelled DECISION with the alternatives considered,
above all the ones that could reasonably have gone another way. The maintainer will ask for them later.

## Unattended fallback

Nobody watches this run's conversation, so nothing asked there is ever answered. Never ask the maintainer anything in
conversation: no direct question, no question tool, no approval or plan-mode prompt you could choose to raise, no
"should I also ...?", no menu of next steps, and no turn that ends waiting for a confirmation. That holds whatever a
skill or the harness's defaults encourage.

Every fork goes one of two ways:

- **You decide it and log it.** This covers routine implementation choices within the agreed scope. Take the option that
  best fits this plan, its `## Decisions` and the specs, log it as DECISION, and carry on. You may remove machinery the
  planner invented when the requested behavior and the repository's constraints still hold.
- **It is a block.** This covers a decision only the maintainer can make: a material scope expansion, a weakened
  guarantee, required behavior left out, or a rule change that needs the maintainer and is not covered below. Finish and
  push the independent, authorized work, then block as `plans/.agents/executing.md`, "Executing one plan", step 10,
  describes. A review finding or a log entry is not authorization.

Things the maintainer should know, and possible follow-ups, go into the report as statements. An optional idea is never
a reason to stop, ask or block. A later `## Decisions` entry in this file wins over anything it contradicts here. When
it reduces the scope, remove the excluded code and checks.

## Done criterion

The goal is achieved when every PR of the stack exists as an open draft and has passed its review gate, the stack
together meets the acceptance criteria above, and the latest `## Decisions` entry, if there is one, is satisfied.
Merging is not part of it.

Delivering the report is your closing step, not part of the goal: `plans/.agents/executing.md`, "Executing one plan",
steps 11 and 12. This stack changes in-app wording, so step 11's user-facing text review applies. It runs once, over the
whole stack, never per PR.

## Spec compliance

The maintainer authorized all spec updates that follow from this plan. That covers every edit under "Must change". None
of them changes a security boundary, a global principle or an approval condition, so none was put to the maintainer as a
question of its own: each is **routine**, following directly from the TODO entries and the settled decisions.

Execution reviews the work against this section per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11.
`.agents/spec-compliance-review.md`, "Repeating a review", decides whether a fix needs another pass. Verified local text
and spec corrections do not restart ordinary code review, scope reassessment or unaffected runtime checks.

A rule change not listed here that meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a
block. Any other unlisted rule edit the work turns out to need is made in the PR that needs it.

### Must change

One entry per rule. Each edit is a step of the PR named, the one whose code makes the old text false, and adds the new
or renamed tests to the rule's `enforced_by`. New rules get IDs from `python3 -B scripts/spec-for new-id`.

**1. R-8A4M7** — `CONTRACT/environments-containers.md`, summary and detail (PR 1, routine)

- Current: the summary ends "Lingering is not required, but Farhelm warns when it is off. The container check never
  turns it on; the user's button does, as may host setup and Update (R-JHYJ3)." The detail says that the launcher and
  Settings offer the button. Neither mentions focus.
- New, appended to the summary: "When that button disappears while holding focus (or would get focus back when a
  covering dialog or menu closes), focus moves to a safe non-launching control (**More options** on the launcher's Agent
  tab, **Save as template** on its Command tab, or **Refresh** in Settings → Containers, R-DNXMR) unless the user has
  already moved focus elsewhere."
- New paragraph in the detail: "When the button goes while it holds focus, focus goes to that control instead of the
  nearest one (R-KR9GC), so a stray Enter neither launches, discards the draft, nor presses another host's button or a
  container's Delete. Focus the user has already moved stays where it is."

**2. R-DNXMR** — `CONTRACT/environments-containers.md`, summary and detail (PR 1, routine)

- Current: "When a refresh or a finished Delete drops the container whose Delete has focus (or would get it back when a
  dialog or Delete question closes), focus goes to Refresh."
- New: "When a refresh or a finished Delete drops the container whose Delete has focus, or a host's **Keep sessions
  running** button disappears while holding focus (or either would get focus back when a dialog or Delete question
  closes), focus goes to Refresh."
- New sentence in the detail, after the one ending "…drops a container (R-F17SX).": "Focus also goes to Refresh when a
  host's **Keep sessions running** button disappears (R-8A4M7)."

**3. New rule** — `crates/gui/farhelm-gui/src/launcher/INTERNALS.md` (PR 1, routine)

- Current: no current rule.
- New: "When the drawn **Keep sessions running** button disappears, the launcher names **More options** (Agent tab) or
  **Save as template** (Command tab) through the disappeared-control helper that build rows use (R-RW94D). The host
  whose button was drawn is recorded only while rendering, so any update that removes it before the next frame is still
  noticed."

**4. R-REG31** — `CONTRACT/keyboard-focus.md`, summary and detail, plus `spec-lore/HISTORY.md` (PR 2, routine)

- Current: "After Escape closes the last open dialog or menu or cancels voice dictation, a held Escape or a second tap
  within half a second goes nowhere. Enter after a close goes to whatever has focus."
- New: "After Escape closes the last open dialog or menu or cancels voice dictation, a held Escape or a second tap
  within half a second goes nowhere. After a session, group, marked-session, right-click or host menu closes on its own
  and returns focus to a session, unmodified Escape and unmodified Enter go nowhere for half a second, nor does the rest
  of such a press if it is held longer, unless another key or click happens first. Otherwise, Enter after a close goes
  to whatever has focus."
- New paragraph in the detail: "A menu that closes on its own (R-2805S, R-M37S7) gives no warning, so an Enter or Escape
  meant for it could otherwise submit to or interrupt the agent. The half second counts from the close. A press it
  catches stays caught while the key is held, however long. Any other key, a modified Escape or Enter, text from an
  input method, a click, or a newly opened dialog or menu ends the half second. It applies only when focus is back in a
  session's terminal or anywhere in a directly integrated agent's surface, not on a control elsewhere, such as the
  button that opened the menu. Nothing else holds back a fresh Enter this way: not a menu the user closes, not a reset
  of the connection to the helm, which closes everything, and not another popup or menu that closes on its own, such as
  the session header's Restart and Replace menus or the list of all tabs."

**5. R-Y35VV** — `CONTRACT/keyboard-focus.md`, summary and detail, plus history (PR 2, routine)

- Current list of exceptions: "…plain Escape during active dictation, and the repeats of a key first pressed elsewhere
  (detail)."
- New: "…plain Escape during active dictation, the repeats of a key first pressed elsewhere, and the keys R-REG31's
  half-second after-close guard takes (detail)."
- Detail: "A fresh press counts at once, and a click ends the guard (R-TJPYT)." becomes "A fresh press counts at once,
  except as R-REG31 says, and a click ends the guard (R-TJPYT)." And "for R-REG31's Escape guard" becomes "for R-REG31's
  after-close guard".

**6. R-R42A3** — `CONTRACT/keyboard-focus.md`, detail only (PR 2, routine)

- Current: "Text that comes without a key press also ends the guards against a second Escape and held keys early
  (R-REG31, R-22S0V, R-Y35VV)."
- New: "Text that comes without a key press also ends the after-close and held-key guards early (R-REG31, R-22S0V,
  R-Y35VV)."

**7. R-2805S** — `CONTRACT/keyboard-focus.md`, summary and detail, plus history (PR 2, routine)

- Current: "Nothing closes a dialog, menu, popup list or confirmation it did not open, except when the thing it is about
  is gone, a session's or group's sidebar menu or a host's menu would show different items or shift them within it, an
  anchored question's anchor goes, or the connection to the helm resets (Settings Save and configuration import
  exceptions in detail)." The marked-session menu and the attention list are not mentioned.
- New summary: "Nothing closes a dialog, menu, popup list or confirmation it did not open, except when the thing it is
  about is gone, a session's or group's sidebar menu or a host's menu would show different items or shift them within
  it, the actions a marked-session menu offers change, the attention list above a sidebar menu changes (R-M37S7), an
  anchored question's anchor goes, or the connection to the helm resets (Settings Save and configuration import
  exceptions in detail)."
- Detail: leave the paragraph "The sidebar's menu for a session or group, and a host's menu…" as it is, and add after
  it: "The marked-session menu closes when the actions it offers change or, when a right press or Shift+F10 opened it,
  when fewer than two marked sessions are shown. A change only in the text under an item, or in the marked count, leaves
  it open. A change in the attention list closes the sidebar's menus below it (R-M37S7)."
- `enforced_by`: add `session_list/marking_tests.rs::the_marked_menu_closes_when_its_offers_change` and the new test
  that a changed description leaves the menu open.

**8. R-KR9GC** — `CONTRACT/keyboard-focus.md`, summary and detail (PR 2, routine)

- Current, in both: "a session's or group's sidebar menu, or a host's menu".
- New, in both: "a session's, group's or marked-session sidebar menu, or a host's menu".

**9. R-V4P1S** — `CONTRACT/keyboard-focus.md`, summary and detail (PR 2, routine)

- Current: "an open session, group or host menu" in the summary, and "a session's or group's sidebar menu, or a host's
  menu" in the detail.
- New: "an open session, group, marked-session or host menu" in the summary, and "a session's, group's or marked-session
  sidebar menu, or a host's menu" in the detail.

**10. R-B6QNX** — `crates/gui/farhelm-gui/src/focus/INTERNALS.md`, summary and detail (PR 2, routine)

- Current: "After Escape closes the last dialog or menu (a direct agent's slash menu included, a link display not) or
  cancels voice dictation, the interceptor swallows a second Escape within 500 ms inclusive. A fresh Escape can still
  dismiss a layer that takes focus and stayed open or opened in the meantime."
- New, appended to the summary: "After an opted-in menu closes itself, the interceptor also swallows unmodified Escape
  and Enter for 500 ms inclusive from the close, when the key would reach a terminal or direct-agent context and no
  focus-taking layer is open."
- New, appended to the detail: "The self-closing guard shares the one after-close slot and is timed from the close, not
  from the last key press. A swallowed press leaves it armed, counts as moving on (R-X3YRT), and has its held repeats
  swallowed too, also after the 500 ms, until a fresh press, input-method text or a click. Any other fresh key, modified
  Escape or Enter, input-method text or a click clears the guard. A new focus-taking layer ends it for fresh presses. A
  key that went down before the menu closed stays with R-TJPYT."

**11. R-X7RG1** — `crates/gui/farhelm-gui/src/layers/CONTRACT.md`, summary and detail, plus the module's history (PR 2,
routine)

- Current: "With no focus-taking layer, active dictation takes plain Escape after the half-second guard; otherwise a
  focused terminal keeps Escape unless dictation consumes the key under R-6VHWT (exceptions in detail)."
- New: "With no focus-taking layer, an Escape that the half-second after-close guard takes goes nowhere and closes
  nothing (R-B6QNX, R-REG31; a menu that closed itself can arm it too). Any other plain Escape goes to active dictation
  first, and otherwise a focused terminal keeps it unless dictation consumes the key under R-6VHWT (exceptions in
  detail)."
- Detail, first paragraph: "Once clear of capture, focus-taking layers and the after-close guard, plain Escape while
  dictation is active" becomes "Once clear of capture, focus-taking layers and the after-close guard (which a menu that
  closed itself also arms, for keys headed into a session: R-B6QNX, R-REG31), plain Escape while dictation is active".
  And "arms the 500 ms guard" becomes "arms the 500 ms Escape guard".
- Detail, at the start of "Exceptions": "An Escape that the after-close guard takes, whether the user or the menu itself
  did the closing, closes nothing, not even a tooltip, and leaves dictation that is opening or listening running, except
  that it still cancels a held modifier recording (R-6VHWT)."

**12. R-MJM9P** — `crates/gui/farhelm-gui/src/layers/CONTRACT.md`, summary and detail (PR 2, routine)

- Current: "(except an Escape taken by active dictation or by a direct-agent prompt editor or its form's buttons,
  R-X7RG1)" in the summary, and "An Escape taken by active dictation or by a direct-agent prompt editor or those buttons
  (R-X7RG1, R-DBDAA) leaves focus help up." in the detail.
- New summary: "(except an Escape swallowed by the after-close guard or taken by active dictation or by a direct-agent
  prompt editor or its form's buttons, R-X7RG1)".
- New last sentence of the detail: "An Escape swallowed by the after-close guard (R-B6QNX), or taken by active dictation
  or by a direct-agent prompt editor or those buttons (R-X7RG1, R-DBDAA), leaves focus help up."

**13. New rule** — `crates/gui/farhelm-gui/src/layers/CONTRACT.md`, "Overlays and how they close", near R-KB711 and
R-SH3DN (PR 2, routine)

- Current: no current rule.
- New summary: "Auto-closing a menu that opted in (`layers::close_auto`: its items, header or offers changed, the
  attention list above it changed (R-M37S7), or its anchor or subject went) returns focus without asking its dismissal
  hook. When no focus-taking layer stays open, it also makes the after-close guard take unmodified Enter as well as
  Escape on their way to a session, timed from the close (R-REG31, R-B6QNX). No other close holds back a fresh Enter;
  one made with Escape arms the Escape guard as before."
- New detail: "The session, group, marked-session and host menus opt in, however they were opened. Every other
  `Popover::menu` caller stays ordinary when its anchor or subject goes, the session header's Restart and Replace menus
  and the all-tabs list included (as are sign-in, tunnels, notices and pickers), and so do dialogs and anchored
  questions. A reset of the connection to the helm is an ordinary close too. A submenu closes with its parent
  (R-9B0KF)."
- `enforced_by`: include the double-Escape test.

**14. R-G2CDR** — `CONTRACT/launcher-flow.md`, summary and detail, plus history (PRs 3 and 4, routine)

- Current: the detail says that while another launch is busy "only the notice brings a form back, which cannot launch
  until that ends", and "A notice opens the newest form behind it, and dismissing it keeps the forms." Neither the
  summary nor the detail says what happens to an open confirmation or what the notice names.
- New, appended to the summary in PR 3: "A YOLO or billed-sandbox confirmation in a form reopened while another launch
  is busy stays until the user cancels it or edits the form; its launch answers wait for that launch to end, and it
  never launches by itself."
- New, appended to the summary in PR 4: "The notice names the session of the newest form waiting behind it, when one is
  known, and says how many more wait."
- New in the detail, PR 3: "When a waiting form reopened while another launch is busy holds a pending YOLO or
  billed-sandbox confirmation, the confirmation stays visible, its launch-starting answers are disabled with Launch's
  wait message, and Cancel works. The answers are enabled again once the busy launch ends, so one click starts the
  session. Consent is never queued to launch later. An edit of the form still takes the confirmation away, since it
  asked about the launch as it was."
- New in the detail, PR 4: "A shared notice names the session of the newest waiting form behind it when one is known
  (R-1ZYR9), with a count when more wait, and updates in place as each form is opened."

**15. R-S5F31** — `CONTRACT/launcher-flow.md`, detail only (PR 3, routine)

- Current: "Nor can a waiting form opened meanwhile launch (R-G2CDR)."
- New: "Nor can a waiting form opened meanwhile launch, and a confirmation it holds stays as R-G2CDR says."

**16. R-Q8HQG** — `CONTRACT/session-creation.md`, detail only, plus history (PRs 3 and 4, routine)

- Current: every refused draft shows the alert, and "The notice shown to a user who has moved on makes the same
  distinctions." The summary stays true and does not change.
- New in the detail, PR 3: "While a reopened waiting form shows an open YOLO or sandbox confirmation and another launch
  is busy, a refused press shows the alert together with the confirmation, which stays (R-G2CDR)."
- New in the detail, PR 4, replacing the last sentence: "The notice shown to a user who has moved on makes the same
  distinctions, names the session when one is known, and tells a pending question, or a quick launch that needs more
  choices, from a failed launch, replace or restart. A launch that was refused or dropped is told as a failure even when
  it began as a quick launch or as an answer to a question. For a Restart with whose answer was lost, it does not say
  that the restart failed."

**17. New rule** — `crates/gui/farhelm-gui/src/launcher/launch/INTERNALS.md` (PR 3, routine)

- Current: no current rule.
- New: "The launcher observes the launch slot as well as the store, because an accepted environment create and a hidden
  quick-launch preparation end without a store change. When another launch stops being busy, an open YOLO or sandbox
  confirmation waits for a presented frame before its answers count (R-45WFZ, R-G9KB0). Only confirmations a launcher
  owns follow this; plain Replace's does not."

**18. R-9JKB8** — `CONTRACT/launcher-composer.md`, summary and detail (PR 4, routine)

- Current: "The launcher's command field is the header's first control, with mark, mode placeholder, Close, Return hint
  and per-mode help (details in detail)." in the summary, and "Replace with and Restart with keep their mode explanation
  below the field." in the detail.
- New, appended to the summary: "Replace with and Restart with name the original session in that help."
- New detail sentence: "Replace with and Restart with keep their mode explanation below the field and name the original
  session in it and in the dialog's accessible title: its live title while it is listed, else the title it had when the
  form opened, escaped as host text (R-07RYQ, R-TRNS6). An untitled session is not named."

**19. R-2YBBH** — `CONTRACT/sessions-lifecycle.md`, summary and detail (PR 4, routine)

- Current: "held agent type, host and folder stay visible."
- New: "held agent type, host and folder stay visible, and so does the session's name when it has one."
- New in the detail, after the first sentence: "The explanation below the command field names the session when it has a
  title, and the dialog's accessible title does too (R-9JKB8)."

**20. R-1ZYR9** — `CONTRACT/launcher-flow.md`, summary and detail (PR 4, routine)

- Current: "…otherwise a notice offers it." in the summary, and "Otherwise a notice offers it, and the launcher returns
  when the user opens that notice (R-JEQ5E)." in the detail.
- New summary: "…otherwise a notice, naming the session when one is known, offers it."
- New detail: "Otherwise a notice offers it. It names the original session for Replace with and Restart with, or a set
  session name for New and Clone, escaped (R-07RYQ), and tells failed starts, replaces and restarts from pending
  questions and incomplete quick launches. The launcher returns when the user opens that notice (R-JEQ5E)."

**21. R-JEQ5E** — `CONTRACT/keyboard-focus.md`, summary and detail, plus history (PR 4, routine)

- Current: "A launch that fails after the user moved on shows a notice; clicking it brings back the launcher with its
  draft and error." in the summary, and "The failure reopens nothing by itself." in the detail.
- New summary: "A launch that fails or needs a follow-up answer after the user moved on shows a notice naming the
  session when one is known, and how many more wait behind the same notice; clicking it brings back the launcher with
  its draft and message or question."
- New detail: "Neither reopens anything by itself. R-1ZYR9 and R-Q8HQG say what the notice names and tells apart."

**22. R-V5WP6** — `crates/gui/farhelm-gui/src/layers/CONTRACT.md`, summary and detail (PR 4, routine)

- Current: "The banners for an interrupted upload, for a download that reports in a notice (R-9XT34), for a refused tab
  close and for a host command (R-1AZV3) carry host text as `HostText`, or as a `HostSentence` already built from it,
  and draw it in a `HostSentence`."
- New summary: "The banners for an interrupted upload, for a download that reports in a notice (R-9XT34), for a refused
  tab close, for a host command (R-1AZV3) and for a waiting launch form (R-1ZYR9) carry host text as `HostText`, or as a
  `HostSentence` already built from it, and draw it in a `HostSentence`."
- New in the detail, before the last sentence: "A waiting launch's notice carries a session title as `HostText` when one
  is known: for Replace with and Restart with, the source session's live title or the one it had when the form opened;
  for New and Clone, the name the form shows."

**23. R-S0XCJ** — `CONTRACT/keyboard-focus.md`, detail, plus history (PR 2, routine)

- Current: "It covers new presses only, which count at once: unless the user clicks in between, …"
- New: "It covers new presses only, which count at once except where R-REG31's after-close guard takes them: unless the
  user clicks in between, …"

**24. R-2PHC8** — `CONTRACT/sessions-lifecycle.md`, detail, plus history (PR 3, routine)

- Current: "Pressing the launcher's own Launch button while a YOLO question is open is a new submission under the same
  terms."
- New: "Pressing the launcher's own Launch button while a YOLO question is open is a new submission under the same
  terms, except while another launch is busy: then nothing is sent, the question stays, and the launcher says why
  (R-G2CDR, R-Q8HQG)."

**25. R-45WFZ** — `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`, summary and detail, plus the module's history (PR 3,
routine)

- Current: the summary's list of what starts the wait reads "when it opens, after a reword or a change to its live
  warning or launch, after its owner puts something beside it that must be seen first, and after a refusal, whose reason
  must be on screen". The detail has the same closed list, without this case.
- New in the summary, after "after its owner puts something beside it that must be seen first,": "after another launch
  that held a launcher confirmation's answers back ends,".
- New in the detail, after "(the line about a dropped template, R-5BEXS),": "each time another launch that held a
  launcher confirmation's answers back ends (R-G2CDR),".

**26. R-H800G** — `crates/gui/farhelm-gui/src/store/CONTRACT.md`, detail, plus the module's history (PR 4, routine)

- Current: "The exceptions: …", a closed list that ends with a host's open menu and has no launcher form.
- New, appended: "A Replace with or Restart with form keeps the title its session had when the form opened. The form and
  its waiting notice show that title only while the session is not listed (R-9JKB8)."

**27. R-PZA4M** — `CONTRACT/launcher-flow.md`, summary and detail (PR 2, routine)

- Current: "except an open session, group or host menu whose items it changes (R-2805S)".
- New: "except an open session, group, marked-session or host menu whose items it changes (R-2805S)".
- New, appended to the detail's second paragraph: "The marked-session menu closes too when the launch adds or removes
  one of its actions, such as Suspend on a host the launch held (R-ETMN8) or woke."

**History entries,** each citing this plan and the TODO entry it follows from, in the PR that makes the edit:

- `spec-lore/HISTORY.md`:
  - one for 4, 5 and 23: it narrows "Enter after a close goes to whatever has focus" of 2026-11-10 and "a new press
    still counts at once" of 2026-12-24, which `pf-019` asks for;
  - one for 7, 8, 9 and 27: the rules now name the marked-session menu, which already closed when its offered actions
    changed; the behavior did not change;
  - one for 14 and 24, one for 16, and one for 21.
- `spec-lore/crates/gui/farhelm-gui/src/layers/HISTORY.md`: one for 11, 12 and 13. A menu that closes itself gives no
  warning, so a key meant for it could reach the agent. The four menus now arm the guard, and other popups do not, since
  the TODO entry names only these.
- `spec-lore/crates/gui/farhelm-gui/src/prompt/HISTORY.md`: one for 25. The buttons are enabled again without a change
  of words, so without the wait a press aimed at a button still drawn as disabled could start a session.
- `spec-lore/crates/gui/farhelm-gui/src/store/HISTORY.md`: one line for 26.

### Must honor

- `INTERNALS.md`: R-STXSN R-SMCM7 R-F64VS R-4DGJ9 R-48XTJ
- `CONTRACT/global.md`: R-0GZCQ R-KJ5VF R-765KA R-BN9KY R-569FE
- security: R-07RYQ R-1X954
- destructive-consent: R-MSEN9 R-9BG71 R-T55JR R-SBZ3E R-HXPNJ R-CR7XB
- helm-connection: R-G9KB0 R-XRNS6 R-YT23K R-KD04V R-97RYH R-PFA82
- hosts-ui: R-M37S7 R-J1X1F R-JB20V R-1AZV3 (when those menus close does not change)
- keyboard-focus: R-1AA63 R-8E0C9 R-DK175 R-6V6DF R-DJG9G R-9K1CK R-RPNXY R-ZQ9X6 R-SDZ3R R-2J825 R-9GM3R R-R6TZG
  R-AMCX3 R-4PAGG
- session-list: R-0R196 R-0SXN6 R-5MDE7 R-3VDST R-YDSK5 R-SPMA1 R-XDAA9 R-14JB5
- session-identity: R-6P0SX
- terminal-core: R-QHKAV
- sessions-restart: R-75ND8 R-3XDE5 R-2S4A6 R-N3XXK R-ZHVGQ R-9H18Q
- sessions-lifecycle: R-DEXZZ R-NJQ00 R-FYHV7 R-V600X R-6S5D7 R-19H3A R-5ET5A R-VXX1F R-8885F R-FZD2N R-KAVJ2 R-XF9CS
- session-creation: R-EZ7S8 R-6F1W6 R-YQCPT R-VQ08N R-EGXWB R-MB1V6 R-6PA0Z R-VR614
- checkouts: R-42FHY R-YVWZJ
- settings-and-preferences: R-JAXZF R-9BKQW R-56SP9 R-2743Q R-A39SS
- tensorlake-hosts: R-TFC91 R-HPPWE R-6J06Y
- templates: R-MRGZF
- launcher-composer: R-ZVB57 (a refused Launch press says why, maintainer decision 4) R-YPHS5 R-D5KC3 R-ZHZ9W R-A646P
  R-E3V4R R-169ME R-BN12N R-QXVGM R-NY78N R-9RDJC
- launcher-flow: R-04C7G R-0762X R-ETMN8 R-X9EF2 R-C6E1B R-T99SW R-AVZ5E R-2D97P R-B0KFE
- launch-agent-options: R-1QBY8 R-V6G9Y R-W3WBW R-Y0FQK R-F8ZQN
- environments-containers: R-CWJ7Q R-TV9YX R-ADKGZ R-R6CE3 R-G5AX6 R-778KG R-ESEV3
- environments-sandbox-sessions: R-1FQYB R-NHF77
- environments-recipes: R-F17SX
- voice-dictation: R-2P4J5 R-6VHWT
- `farhelm-gui` module: R-6A4K7 R-RQX27; its INTERNALS: R-1CA9Z R-4K6V3 R-8MRC4 R-G645K
- `focus`: R-J71VR R-XBPQ5 R-GTEKC R-RW94D R-MGT79 R-60DWB R-8GH0R R-R3P45 R-9ZHBH; its INTERNALS: R-TJPYT R-WDPFA
  R-DYCFS R-X3YRT R-WRNKE
- `layers`: R-3G09N R-MRDFC R-D2GV0 R-KB711 R-SH3DN R-9B0KF R-RWZ0K R-X9JFN R-56JNK R-PQ8Y1 R-6E7NY R-DBKX9 R-6Z885
  R-HW2AY R-35JH4 R-EN4P4 R-P1QYF R-48FS7 R-M97AP R-53H0K R-HNHN8 R-PNXHJ R-AXZPT R-8JZA6 (R-HNHN8 and R-M97AP hold
  because the shared notice stays shared)
- `components`: R-7KPFS R-BHA03 R-3K9DF R-V21EK R-N9C6S R-95RYK R-TRNS6 R-NJES0 R-GN61V R-PPBCM R-XBXJ6 R-FD7CR R-YPT41
- `prompt`: R-2JEE1 R-CYFE7 R-6DWQA R-DT3YT R-TS3VJ R-2TZ5M R-QBE86 R-0G28N R-4F46F R-KB8RG R-930QX R-GYPW2 R-VMEW7
  R-HJR7J R-JGR7C
- `launcher/launch`: R-2ZPSB R-0AXBD R-M542Q R-ZAP3G R-WEMXD R-JKVMN R-397JH R-G1BPM R-EPZTY R-RH01T
- `launcher` INTERNALS: R-7EHPA R-84YN8 R-SK9D8; `launcher/search`: R-RJ347 R-S6TPM
- `templates` module: R-E3M68 R-QYKWR
- `store`: R-TA0MY R-J76YW R-XTSRJ R-1ASHS R-6HJWY R-51X61 R-NFHE1 R-NY4Y2
- `hosts`: R-9XYC5
- `session_list`: R-08Z5Q R-5939G R-M29V6 R-GR8HA R-WCVME R-GX1XF R-VBSGD
- `direct_agent`: R-P8XKC R-CZFGC R-67S0N
- helm `sessions`: R-JEEEJ R-WBB7X

### Planning checklist of concerns

- R-3BX7G supervisor wire, R-6D400 terminal and agent host wire, R-RDJKN release site and web, R-ZM4W8 persisted state,
  R-QMPWJ running sessions across builds, R-C5698 installer and updater layout: **no** to each. All work is in the
  desktop GUI's memory.
- What an older or newer component sees, persisted formats, format fixtures: **no**. GUI goldens of the Replace and
  Restart forms may change in PR 4.
- What survives a restart, or what a running session needs after an update: **no**. Waiting forms and notices already
  end with the UI session.
- Installer or updater layout, the Mac bundle, the release site: **no**.
- The CLI agents are taught, or what an agent sees in its terminal: **no**. The guard drops stray keys in the GUI before
  they are sent.
- Outbound connections, credentials, trust decisions, destructive actions: **yes**, for accidental billed or destructive
  launches and for host text in new places. Contracts opened: security, destructive-consent, keyboard-focus,
  environments-containers, launcher-flow, session-creation, environments-sandbox-sessions, components and prompt. All
  were routed. Every change narrows what a stray key or stale click can do, and none weakens a guard.
- A per-harness or per-provider branch outside the maps (R-48XTJ): **no**.

## Release note

No release note needed.
