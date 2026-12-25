# Questions while adding a host stay put and can be answered

The questions, menus and messages around adding and managing a host do what they show: a stray click or a change
underneath no longer turns a press into another action, and what Farhelm refuses or drops is reported where you are.

## Goal

- After a click on the text of the take-over question, or of the question about discarding unsaved host settings, Enter
  cancels. (PR 1)
- When Add finds that another Farhelm manages the machine after you turned to something else, the dialog says that
  pressing Add again takes it over. (PR 1)
- The question to set up a registered host again goes away when that host is removed. (PR 1)
- An open host menu closes when its items change, so a click never lands on an item that moved there. (PR 2)
- A host menu never starts on Remove because Remove is the only command that can act. (PR 3)
- Retry does only what the menu said it would: it never repeats a deletion when it was drawn as a reconnect, or the
  reverse. (PR 3)
- Pressing **Review host** again while its own Add host dialog is open does nothing. When the dialog of another agent's
  request is open, the card says to finish that one, since closing it denies it. (PR 4)
- While a session is starting, the host commands that have to wait are greyed and say why. (PR 5)
- When a new host's setup doesn't start and Hosts isn't showing, a notice says so and opens Hosts. (PR 6)
- A "don't ask again" that could not be saved says so, with a button to the setting. (PR 6)
- A host command that is refused, or has to be chosen again, after you moved on gets a notice too. (PR 7)

## Outcomes

- `take-over-question-loses-cancel-focus.md`, `fix code`, PR 1. Set the same keep-focus option on both questions as
  their siblings do. Extend the existing take-over test with a click on the text followed by Enter.
- `add-host-hides-take-over-remedy.md`, `fix code`, PR 1. Add a sentence such as "Press Add again to take it over." in
  this case, with a test.
- `setup-question-outlives-removed-host.md`, `fix code`, PR 1. Pass the existing host-gone subject for registered
  targets in both setup questions, with a test. **Size gate:** if this fix goes over about 100 lines (code, tests and
  docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and brings the
  item back to the maintainer. Count this fix's own lines, not the whole PR's.
- `host-menu-items-move-under-click.md`, `fix spec+code` (R-2805S), PR 2. Close the host menu when its items change, as
  the queued plan does for session menus, and widen the rule's exception to it. The entry names freezing the items as an
  alternative. The rule states the behavior.
- `host-menu-opens-on-remove.md`, `fix code`, PR 3. Never start the menu on a destructive item: when only Remove can
  act, start on the first item drawn, as for any other busy host. Assert the starting item in the sign-in test.
- `host-retry-can-send-deletion.md`, `fix code`, PR 3. Let Retry carry what it meant when drawn, and do nothing if that
  no longer applies, as Re-run does.
- `review-host-double-click-advises-denying.md`, `fix code`, PR 4. Do nothing when the open dialog already belongs to
  this request. When it belongs to another agent's request, say to finish that one, since closing it denies it. Ignoring
  only the second click is not enough.
- `host-command-refusal-hidden-from-rail.md`, `fix code`, PRs 5 and 7. Disable these menu items during a launch, with
  the launch as their explanation, as Suspend and Resume already do. For the late refusals (moved on, or removal
  questions off), show the refusal as a notice or as the host's warning mark. The entry allows that as a second step.
- `refused-host-setup-silent-from-rail.md`, `fix code`, PR 6. When Hosts is not showing, post a clickable notice ("Host
  setup didn't start") that opens Hosts with the line. The same notice can serve the sidebar host commands.

Only `setup-question-outlives-removed-host.md` has a size gate.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

### By the maintainer, all on 2026-12-24

- An action that fails, is refused or is dropped says so where the user is looking: "Fix them all". It is reported where
  the user acted, or in the notifications if they moved on. "The only reason not to fix any such things would be a
  rarity/consequence versus extreme complexity tradeoff." (PRs 5 to 7)
- Stray input: "Go with the council's opinion.", which was to fix these. (the focus fix in PR 1, the starting item in PR
  3, and PR 2)
- Messages that are untrue or give advice that can't work: "Fix them all", each with the smallest correction that makes
  it true. (the take-over sentence in PR 1, and PR 4)
- Very rare cases: "Fix the 13 where Farhelm would act wrongly or leave you stuck, leave the rest". Retry on a failed
  sandbox deletion is one of the 13. (PR 3)
- The setup question's closing was recorded without asking, because R-2805S already requires it. (PR 1)

### By the planner

- **PR 2 closes the menu instead of freezing it.** The Completion criteria put that first, and it treats host menus as
  the session menus are treated.
- **An item that only becomes greyed or available does not close the menu.** Nothing moves then. The queued plan makes
  the same choice.
- **In PR 3, Up on the closed menu button still starts on the last command of an idle host.** That is Remove or Delete,
  and it is what every menu button in the app does; the user asked for the end of the menu. The outcome is about the
  state where nothing but Remove can act. In that state both Down and Up now start on the first item drawn.
- **PR 4 changes R-G4PW5.** It asks for a reason on the card also while a host is being probed, which is the case while
  the request's own dialog checks the host. The outcome wants no reason there.
- **PR 5 leaves Settings, Suspend, Resume and the desktop app's check for its own update alone.** Settings works during
  a launch, Suspend and Resume already wait for launches on their own host only (R-X9EF2), and the app's check touches
  no host.
- **PR 5 greys the same commands outside the menu too:** the row's Update button and Update all in Hosts, **Sign in**
  where it sends the menu's Retry, and **Remove** in the refusal dialog. The same command must have the same state
  everywhere (R-KJ5VF). The attention list's Update buttons already do this.
- **PR 7 uses a notice, not the avatar's warning mark.** The mark says "Setup or update needs attention", which would be
  untrue for Suspend, Retry, Uninstall or Remove. A result that raises the mark itself gets no notice as well. A mark
  left by an earlier result does not hold a notice back.
- **The notice opens Hosts and does not repeat the message,** which can be long host text. It names the host, so that
  two hosts' messages are told apart.
- **PR 6 also reports a "don't ask again" that could not be saved.** The setup finding names it for setup
  (`stop_asking`). The one for removal is lost in the same way, so it is included. The notice leads to the setting, as
  the one for What's new popups does.
- **Opening Add host still clears the lines at the top of Hosts that it clears today** (not the one of a Remove that
  wasn't started), and now their notice with them. The notice has said by then that the setup didn't start, and Add host
  is where the user would try again.
- **PR 7 also reports a command refused because other work or a launch started after the menu was drawn.** PR 5 makes
  this rare, but the message is otherwise only in Hosts.
- **An uninstall that starts and then fails is not covered.** It is recorded for triage as
  `failed-uninstall-reported-only-in-hosts`. The new rule neither covers it nor accepts it.
- **Small fixes share PRs 1 and 3.** The largest are about 45 lines, close to the limit of about 40. PR 1's three are
  all about the host dialogs' questions, and share their tests.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-2805S,
  R-9BKQW.

## Implementation outline

Everything is in the desktop app. Paths are relative to `crates/gui/farhelm-gui/src/`. No helm, supervisor, protocol or
stored state changes. New tests are added to the `enforced_by` of the rule they pin.

### PR 1: the questions of Add host and setup

- **Keep focus.** Add `.keeps_focus_on_empty_click()` to the questions in `ask_takeover` (`hosts/add.rs`) and
  `ask_discard` (`hosts/settings.rs`), as `hosts/remove.rs` and `hosts/setup.rs` do.
- **Say the way on.** In the reply handling of `hosts/add.rs`, the `Reply::TakeOver` arm for a user who moved on appends
  " Press Add again to take it over." to the sentence from `ownership_problem`. The arm for an agent's add and the setup
  rerun use the same function and stay as they are, because no take-over can be confirmed there.
- **Close with the host.** `confirm` and `confirm_creation` (`hosts/setup.rs`) pass `None` as the question's subject.
  For `Target::Registered`, pass `Subject::when` with `settings::gone`, as `confirm` in `hosts/uninstall.rs` does. One
  small helper on `Target` returns the subject for both. A new host and a new sandbox have no subject.

Tests. Extend `a_discovered_owner_requires_takeover_confirmation` (`hosts/add/tests.rs`): a click on the question's
text, then Enter, sends no take-over. The same for the discard question: the edits are still there. In
`hosts/add/tests.rs`, move on while the probe is out and let it report an owner: the dialog shows the new sentence, no
question opens, and pressing Add again asks. In `hosts/setup/tests.rs`, open the question for a registered SSH host and
for a registered sandbox, then push a host list without the host: each question closes and nothing is sent.

Rules: R-K8WN2, R-JM7S7, R-DJG9G, R-YNKQ8, R-V4P1S, R-0GZCQ, R-2805S, R-SH3DN, R-CYFE7.

### PR 2: the host menu closes when its items change

`HostMenu::render` (`hosts/menu.rs`) reads the host and its offers again for every frame. Follow what
`menus-act-on-what-you-chose.md` builds in `RowMenu` (`session_list/menu.rs`): remember the ordered list of item ids,
labels and descriptions first drawn. When a later draw gives another list, return the empty panel, as `render` already
does for a host that is gone, clear both action frames, and close the layer with `window.defer` and `layers::close`. The
empty frame has nothing to press. Closing returns focus as Escape does (R-DK175). If that plan left a small helper that
fits, use it. If it is private to `RowMenu`, the comparison of id, label and description may move to a small function
that both call, as both follow the same sentence of R-2805S. Do not build a general mechanism for all menus.

Not compared: whether an item can act, and its hover help. The header keeps the title and summary first drawn while the
menu is open: they can wrap, so a new build or a lost connection could otherwise move every item. Correct the module
docs, which say that an open menu follows the host.

Tests in `hosts/menu/tests.rs`: with the menu open, a pushed run takes Update and Re-run away: the menu closes, focus is
back where it was, and a click where Settings or Remove was sends nothing, on the changed frame and after it. A deletion
that fails while the menu is open changes Retry's description and closes it. A push that only greys items, and one that
changes the host's build, leave it open with every item where it was.
`an_open_menu_follows_its_row_and_closes_when_its_host_goes` changes only where it holds the menu open across an item
change.

Rules: R-2805S (changed), R-ZQ9X6, R-SH3DN, R-DK175, R-KR9GC, R-G9KB0, R-5NHH8, R-M37S7.

### PR 3: where the host menu starts, and what Retry does

- **Start.** `open_menu` (`hosts/menu.rs`) starts on the first command of its walk that can act. Mark Uninstall, Remove
  and Delete as destructive in that walk. When every command that can act is destructive, start on the first command
  drawn, whichever key opened the menu. Correct the comment that says this state cannot occur.
- **Retry.** The item already works out `deletes_again` to choose its words. Its click handler passes that value to
  `remedies::retry` (`hosts/remedies.rs`), which compares it with the host's state now and sends nothing when they
  differ. The menu still closes. After PR 2 a frame with the other meaning has no items, so no action frame is needed.
  `sign_in.rs` calls `retry` only for a host that needs sign-in, and passes the reconnect. Correct the module docs,
  which say that the phase at the press decides.

Tests. Extend `remove_starts_during_host_setup_sign_in_and_defers_ready_replay` (`hosts/setup/tests.rs`): the menu opens
on Retry, by click and by Up on its button. `down_and_up_on_a_closed_toggle_open_the_menu_on_its_first_or_last_command`
and `settings_waits_for_the_hosts_own_work_in_flight` stay as they are. In `hosts/environment_tests.rs`, press Retry on
a drawn reconnect after the store has the failed deletion but before a redraw (`test_support::click_before_redraw`):
nothing is sent. The reverse sends nothing either.

Rules: R-RKE1Q, R-4PAGG, R-G9KB0, R-DT3YT, R-2TZ5M, R-NX2GG.

### PR 4: Review host while a dialog is open

`Region::answer` (`approvals/region.rs`) drops the layer that `open_for_agent` (`hosts/add.rs`) returns. Keep it with
the request's id. When `open_for_agent` answers `NotOpened::AnotherDialog` and that layer is still open:

- same request: no refusal line, nothing else happens;
- another request that is still waiting: "Another agent's Add host request is open. Finish that one first: closing it
  denies it."

Every other case keeps today's words. That includes a dialog whose request was already allowed, since closing it then
denies nothing. Set the new words beside `NotOpened::reason`.

Tests, extending `approvals/host_add_tests.rs`: a second press on the card, at once, later, and while the dialog's own
probe is out, leaves the dialog, its edited fields and the request alone and shows no line. With two agents' requests,
opening the second while the first's dialog is open shows the new words. With an ordinary dialog open the words are
today's (`each_refused_open_says_why_in_its_own_words`).

Rules: R-G4PW5 (changed), R-XKQCM, R-DJJX6, R-V116B, R-3YG60, R-EN4P4, R-P0GA9.

### PR 5: host commands wait for a launch in the open

- In `hosts/menu.rs`, when `super::launch_in_flight(cx)`, draw Retry, Adopt, Take over, Re-run, Update, Uninstall,
  Remove and the provider's Delete as disabled, with the launch as hover help, the way Suspend and Resume use
  `host_lifecycle_refusal`. Reuse the attention list's words for this state (`LAUNCH_PENDING`, `session_list/menu.rs`)
  if they read right here. The items' own descriptions stay, so PR 2 does not close the menu when a launch starts.
- Only an item that could act otherwise takes the launch as its reason. This machine's greyed Update, and its greyed
  Re-run of a failed Update, keep their own words (R-TSR6T).
- `button` in `hosts/update.rs`, the Update of a host's row in Hosts, and Update all in `hosts.rs` are disabled with the
  same help.
- **Sign in** (`Action` in `sign_in.rs`) is disabled the same way when the host has no open question, since it then
  sends the menu's Retry. With a question open it only opens that question and stays available.
- **Remove** in the host refusal dialog (`hosts/refusal.rs`) sends the menu's Remove, so it is disabled the same way.
  The dialog redraws when a launch starts or ends, and Close stays available.
- Screen readers get the reason too. Hover help isn't read out, so each of these controls gets the accessible name the
  attention list uses, "Retry unavailable: wait for the pending launch to finish" (`waiting` in
  `session_list/attention.rs`, to be shared). `MenuItem` (`components/menu_item.rs`) gains the `accessible_name` that
  `Button` has. The drawn label and description stay, and PR 2 compares those.
- The uninstall question's answer uses `Answer::disabled_while` with the launch, as the Suspend question does.
- Apply it in one place that both `open_menu`'s walk and `render` read. Leave `offers::current_menu_offers` alone:
  `hosts/remove.rs` uses it too and has its own check for launches.
- The commands keep their own checks and lines, for a press that meets a launch the screen doesn't show yet.

Tests in `hosts/menu/tests.rs`: with a launch in flight, and with a sandbox still being created, each of these items is
greyed, its help and accessible name give the launch as the reason, a click sends nothing and the menu stays. The row's
Update button and Update all are greyed too. A remote host's menu starts on Settings, and Settings opens. This machine's
greyed Update keeps its own words, and the installed app's check for its own update stays available. Suspend on a host
that the launch doesn't use stays available. **Sign in** is greyed on a host that needs sign-in, and works on one with
an open question. An open uninstall question greys its answer when a launch starts, and an open refusal dialog its
**Remove**. When the launch ends the items work again. Tests that reach the panel's lines through the menu during a
launch call the command directly instead.

Correct the doc comment of `a_suspend_in_flight_leaves_new_available` (`session_list/environment_tests.rs`), which says
that host changes elsewhere proceed during a launch.

Rules: R-X9EF2 and R-B6TC1 (changed), R-9ZQ3Y, R-1DB87, R-0762X, R-ETMN8, R-KJ5VF, R-R6TZG, R-TSR6T.

### PR 6: a notice when a new host's setup doesn't start

**What exists.** `hosts/status.rs` knows whether Hosts shows (`State::open`). `setup::panel_lines` is the lines at the
top of Hosts. `notices.rs` posts and withdraws notices, and `main_view.rs` draws them as banners.
`Notice::UpgradeHighlightsOptOutFailed` already reports a "don't show again" that was refused, with a button to its
setting (`open_settings_banner`, `settings::link::Link`).

- **Setup.** Add `Notice::HostSetupNotStarted`: "Host setup didn't start. Open Hosts to see why." Its banner has **Open
  Hosts** and **Dismiss**, in the style of `open_settings_banner`, with the words in a text node of their own for screen
  readers. **Open Hosts** calls a new function beside `show_sessions` in `session_list.rs`, which uses `show_hosts`.
  Leave focus to what happens after other banners' buttons go away.
  - Post it, while Hosts doesn't show, where `submit_plan` falls back to the panel's line for a new host, and where
    `refuse_during_launch` does for a new host or sandbox (both `hosts/setup.rs`).
  - Withdraw it when Hosts opens (`status::opened`), when the line it was posted for is cleared or replaced (`show` in
    `hosts/setup.rs`), and on a reset.
- **Don't ask again.** Add a notice for a permanent answer that was not saved, from `stop_asking` in `hosts/setup.rs`
  and in `hosts/remove.rs`: refused by the helm, or not sent because another preference save was out. It is posted while
  Hosts doesn't show: "Couldn't turn off the question before host setup. Try again under Settings → Hosts.", and the
  same for removing a host. It is drawn by `open_settings_banner` with a new `Link` to that switch. It says everything
  itself, so opening Hosts doesn't withdraw it. It goes when it is opened or dismissed, or once the choice it is about
  is on, as its line in Hosts does. Correct the docs of `not_started` and its neighbours in `hosts/setup.rs` where they
  say when a line goes or that Hosts is the only place.

Tests, in `hosts/setup/tests.rs` and `hosts/remove/tests.rs` (or where `stop_asking` is tested today), with the main
view showing Sessions: press Set up, move on, refuse: the notice shows, and **Open Hosts** shows the panel with the line
and takes the notice away. A launch in flight gives the same. The same refusal with Hosts showing posts nothing. Opening
Add host, a later setup that starts, and a reset each withdraw the notice. A refused "don't ask again" posts its notice,
whose button opens Settings at that switch, and turning the switch on in Settings withdraws it. The same press while
another preference save is out posts the notice too. The buttons work from the keyboard. Add a golden scene only if the
existing banner scenes list every notice.

Rules: a new rule, R-TK8NV, R-GP73S and R-9BKQW (changed), R-V4P1S, R-0GZCQ, R-NCQ3X, R-JB20V, R-Y3802, R-48FS7,
R-M97AP, R-PNXHJ, R-R6TZG, R-S0XCJ, R-1AA63.

### PR 7: a notice for a host command

- **The notice.** Add `Notice::HostCommand` with the host's id and its name as the row shows it: the `HostSentence` that
  `row_name` returns, never flattened into `HostText` (R-N9C6S). `Notice` derives `Hash`, which `HostSentence` does not.
  The words: "A command on build-box needs another look. Open Hosts to check it." **Open Hosts** then uses
  `reveal_host`, which brings the row into view and focuses its menu button. For a refused Update all there is no host:
  "Update all didn't start. Open Hosts to see why.", opened as PR 6's is.
- **Post,** through one helper in `hosts/status.rs` that does nothing while Hosts shows or when the host is no longer
  listed:
  - a rerun's plan that is ready after the user moved on (`RERUN_MOVED_ON`, two places in `hosts/setup.rs`);
  - a refusal whose dialog did not open. `refusal::show_and_forget` returns whether it opened, and `hosts/remedies.rs`
    and `hosts/lifecycle.rs` post when it did not. The two refusals in `hosts/uninstall.rs` do the same.
    `hosts/update.rs` does not, because that refusal raises the warning mark itself;
  - `note` in `hosts/uninstall.rs` and `moved_on` in `hosts/lifecycle.rs`;
  - a command that was not started, in the three functions that write those lines: `not_started` and
    `remedy_not_started` in `hosts/setup.rs`, and `not_started` in `hosts/remove.rs`, whatever the reason. They get the
    host's id. `refuse_during_launch` for a registered host posts this notice, and PR 6's stays for a new host or
    sandbox.
- **Remove without asking.** `submit` in `hosts/remove.rs` gets the press's mark and window from `start_shown` and hands
  a refusal to `show_and_forget`. A user who stayed sees the refusal dialog, as for the other commands. This settles the
  TODO there. `without_asking_a_refused_removal_shows_under_the_hosts_row` changes with it.
- **Withdraw** a host's notice when Hosts opens, when a command is chosen in that host's menu, when its Update or Retry
  is started from another place, when the host is no longer listed (`status::follow`), and on a reset. It also goes once
  Hosts has no message about that host any more. A message is either the operation store's record under the host's key,
  which any other work under that key clears too (a Host settings save, the launcher's permanent YOLO answer), or a line
  at the top of Hosts. Those lines are shared by all hosts, so each also keeps the id of its host. Check it when such a
  line is cleared or replaced, and on every change of the operation store: `HostsPanel`, which lives while Hosts is
  closed too, observes the current store the way `session_list.rs` does. Update all's notice goes as PR 6's does.
- Correct the module docs of `hosts/refusal.rs`, `hosts/status.rs` and `hosts/remove.rs`, and the docs of the functions
  above and of `start` in `hosts/update.rs`, which say where such a refusal shows.

Not built: a copy of the message in the notice, a new kind of warning mark, or an observer that posts notices from the
operation store.

Tests, with the main view showing Sessions, one for each function that posts: the notice names the host and opens its
row. A Re-run whose plan arrives after the user moved on posts it although an old setup warning shows. A refused Update
raises only the mark. A refused Remove without a question opens the dialog, or posts the notice once the user moved on.
Choosing a command in the host's menu, and the host's removal, withdraw it. When an Update that starts on one host
clears the line about another, the other's notice goes too. A Host settings save that clears the row's message withdraws
the notice. The notice of a Remove that wasn't started stays when Add host opens, as its line does.

Rules: the new rule (widened), R-V5WP6 (changed), R-V4P1S, R-0GZCQ, R-6V03Q, R-QSNZS, R-3YMM2, R-N9C6S, R-RKE1Q.

The new words in PRs 1 and 4 to 7 get the user-facing text review.

Uncertain:

- Whether every open menu redraws at once when a launch starts. Suspend and Resume rely on it today; PR 5's test shows
  it.
- How often existing tests hold a host menu open across an item change (PR 2).

## PR stack

| # | Bookmark                     | Findings                                                                                                           | Size | Rule files                                                                             |
| - | ---------------------------- | ------------------------------------------------------------------------------------------------------------------ | ---- | -------------------------------------------------------------------------------------- |
| 1 | `host-questions`             | `take-over-question-loses-cancel-focus`, `add-host-hides-take-over-remedy`, `setup-question-outlives-removed-host` | 115  | none                                                                                   |
| 2 | `host-menu-closes`           | `host-menu-items-move-under-click`                                                                                 | 80   | `CONTRACT/keyboard-focus.md`, `spec-lore/HISTORY.md`                                   |
| 3 | `host-menu-start-and-retry`  | `host-menu-opens-on-remove`, `host-retry-can-send-deletion`                                                        | 70   | none                                                                                   |
| 4 | `review-host-again`          | `review-host-double-click-advises-denying`                                                                         | 60   | `CONTRACT/agent-cli-launch.md`                                                         |
| 5 | `host-menu-waits-for-launch` | `host-command-refusal-hidden-from-rail`, first part                                                                | 115  | `CONTRACT/launcher-flow.md`, `CONTRACT/hosts-ui.md`, `spec-lore/HISTORY.md`            |
| 6 | `setup-notice`               | `refused-host-setup-silent-from-rail`                                                                              | 105  | `CONTRACT/hosts-ui.md`, `CONTRACT/settings-and-preferences.md`, `spec-lore/HISTORY.md` |
| 7 | `host-command-notice`        | `host-command-refusal-hidden-from-rail`, second part                                                               | 145  | `CONTRACT/hosts-ui.md`, `crates/gui/farhelm-gui/src/layers/CONTRACT.md`                |

Sizes are lines with tests, without the bookkeeping. "None" leaves out test names added to `enforced_by`. PR 7 carries
the bookkeeping of `host-command-refusal-hidden-from-rail`, because only then is all of it fixed. PR 5's description
says so.

## Dependencies

- `menus-act-on-what-you-chose.md`: the outcome asks to close the host menu "as the queued plan will do for session
  menus". PR 2 follows the mechanism that plan builds and widens the exception to R-2805S that it adds.

Shared text only, no need to wait. Each works in either order: start from the text then on `main`, make only this plan's
change and keep the other plan's words.

- `always-ask-before-hidden-loss.md`: another sentence of R-2805S's detail.
- `ssh-sign-in-completes.md`: draws Tailscale's link in the sign-in form that Add host uses. It changes none of the
  questions or messages here.
- `host-commands-do-not-wait.md`: answers that a removal or a repeated deletion carries on stop being refusals
  (`hosts/remove.rs`, `hosts/remedies.rs`). PR 7 then posts nothing for them.
- `containers-leave-nothing-behind.md`, `replaced-key-keeps-sandboxes.md`, `sandbox-setup-recovers.md`: other questions
  and offers in `hosts/remove.rs`, `hosts/offers.rs` and `hosts/lifecycle.rs`. The last also changes R-9BKQW; PR 6
  changes only the end of the first sentence of its detail.
- `hosts-reconnect-with-reasons.md`: the first paragraph of R-B6TC1's detail, and the Update button's hover in
  `hosts/update.rs`. PR 5 adds only the sentence at the end of the Exceptions paragraph.
- `host-settings-keep-edits.md`: opens the refusal dialog when a launch stops an uninstall that was just confirmed.
  Where that dialog can't open, its line in Hosts gets PR 7's notice too.
- `approval-cards-tell-everything.md`, `card-presses-hit-their-target.md`: other parts of `approvals/region.rs`. The
  first also changes what `Region::refused` holds.
- `bulk-actions-cover-what-you-see.md`, `launch-answers-tell-the-truth.md`, `files-arrive-whole.md`,
  `tab-closes-ask-and-report.md`, `keep-dictated-speech.md`, `config-transfer-is-safe.md`, `voice-stops-and-sends.md`:
  other notices in `notices.rs` and `main_view.rs`. `files-arrive-whole.md` and `tab-closes-ask-and-report.md` also
  widen R-V5WP6.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/host-setup-questions-hold`: after claiming the plan, find its directory with
`cargo xtask records path plan/host-setup-questions-hold`, then invoke the `agent-resumeable` skill with that file's
absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/host-setup-questions-hold/<nn>-<short-name>`. Never
mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking
a correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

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

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-host-setup-questions-hold-watchdog.json` in the parent directory of the executing checkout, never in the
record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory,
and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check`
before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-K8WN2, R-JM7S7, R-PCB77: a click on empty space keeps focus in the host and Settings dialogs; Enter on a focused
  dialog presses its main action.
- R-DJG9G, R-YNKQ8, R-4PAGG: risky questions start on Cancel.
- R-V4P1S, R-8E0C9, R-1AA63, R-GF2M4, R-35JH4, R-51X61: after the user moved on, a result opens nothing and takes no
  focus; it waits where it belongs or as a notice the user can click.
- R-0GZCQ, R-V1P6N, R-AJH9F: every refusal says something the user can act on; busy refusals stay allowed.
- R-SH3DN, R-KB711, R-9B0KF, R-GQ2XD, R-DK175, R-KR9GC, R-S0XCJ: how a menu or question closes and where focus goes.
- R-ZQ9X6, R-M37S7, R-VBSGD, R-6SPBZ: menus follow their row; the attention list closes the session menus below it.
- R-G9KB0, R-5NHH8, R-YT23K, R-NX2GG, R-DT3YT, R-TS3VJ, R-2TZ5M, R-CYFE7: a press acts on what was shown, or not at all.
- R-HXPNJ, R-MSEN9: consent covers only what was shown, and no confirmation is skipped that wasn't before.
- R-RKE1Q: Remove works while a check waits for a sign-in answer.
- R-XKQCM, R-DJJX6, R-V116B, R-3YG60, R-PF3M9, R-BMVF5, R-WSGMQ, R-6DGH0, R-PEB3G, R-EN4P4, R-P0GA9, R-P4Z9C, R-K4QZE,
  R-GAN9M, R-M5KBT: opening a host request is not approval, the open dialog and draft are kept, closing it denies, and
  the card stays usable above it.
- R-0762X, R-ETMN8, R-XTSRJ, R-V608W, R-818J3: host changes and launches exclude each other; Suspend and Resume wait
  only for a launch on their own host.
- R-KJ5VF, R-9ZQ3Y, R-1DB87, R-K0SBY: Update, Retry, **Sign in** and Remove on one host agree wherever they are drawn;
  **Sign in** keeps its words, opens a waiting question, and is the explicit retry after a failed sign-in.
- R-FN7TM, R-Q69SB, R-V4FJX, R-ZAXXN, R-9VCZC, R-97RYH: a failed save is reported, not retried, and not reported once a
  newer choice has overtaken it; no action is lost silently.
- R-WG0C4, R-KNYCP, R-X9NQB, R-J2DFA, R-67TBP: Update all stays per-host work and skips busy hosts.
- R-NFHE1, R-NJES0, R-01W00, R-9GM3R, R-RC5MA: the words of busy refusals, and how greyed controls and menu highlights
  behave for screen readers and keys.
- R-GYPW2, R-TRBNN, R-45V35, R-E05H7: Remove's question shows its own refusal; host dialogs keep their layout.
- R-TJPYT: a held key's repeats do nothing after a menu closes by itself.
- R-TSR6T, R-CCWQD, R-TH874, R-X1ZRS, R-4NQ49, R-YG39B: where Update is offered, what it checks, and that its click
  authorizes it.
- R-RZVT2, R-09A25, R-7G71N, R-9XYC5, R-8ZHNE, R-9953G, R-Y3802: Remove's answers, Delete always asking, settings saves
  during a launch, and where a permanent answer is undone stay as they are.
- R-NBDPZ, R-NYP2Z: what a host's row in Hosts shows; the "don't ask again" choices apply to every host.
- R-9JJ4R, R-7MKHY, R-AGKEP, R-B3258, R-3XSY1, R-MQH4Q, R-Y79SG, R-XZHA5, R-SQRNA: what Retry, Adopt, Suspend and Resume
  do, and late answers to them.
- R-HW2HV, R-7QNC4, R-2BNDN, R-945YG, R-R1GH5, R-RF83A, R-D625E, R-T95MM, R-YPTV5: billed setup, stale setups and
  take-over need the user's own answer.
- R-KD04V, R-2N7QS, R-B403W, R-XC6EG, R-J76YW: a reset starts over.
- R-8E8F5, R-C8FF5, R-790N1, R-SJSYW, R-X4H7J: when Uninstall refuses, what it ends with and what Hosts shows after it.
- R-SMCM7, R-F64VS, R-4DGJ9: a changed confirmed rule gets a history line, and its detail follows.
- R-TK8NV (its summary), R-JB20V, R-84SW3, R-Q4HRN, R-Q9DND, R-6V03Q, R-13RXQ, R-NCQ3X, R-JPHQX, R-8TFXG, R-QSNZS,
  R-PQK43, R-FVDZW: Hosts opens only by the user's press and stops nothing; warning marks, attention rows and showing a
  host's row stay as they are.
- R-48FS7, R-M97AP, R-PNXHJ, R-BN9KY, R-N9C6S, R-BHA03, R-07RYQ, R-4J7VJ, R-3YMM2, R-R6TZG, R-7KPFS, R-V21EK, R-53H0K,
  R-HNHN8: the notice center owns notices, in an existing style, with host names as host text that screen readers can
  read.
- R-C2J4H, R-H9ZJQ, R-48XTJ: provider decisions stay in the provider's own places.
- R-F8C4B, R-3G09N, R-2JEE1, R-4K6V3, R-1CA9Z, R-WRGZB, R-S87Y5: one owner for each concern, and the GUI's bans.

### Must change

**R-2805S**, `CONTRACT/keyboard-focus.md`, PR 2. Follows from the outcome ("widen the rule's exception to it"). The
current text is what `menus-act-on-what-you-chose.md` leaves.

- Current summary: "Nothing closes a dialog, menu, popup list or confirmation it did not open, except when the thing it
  is about is gone, a session's or group's sidebar menu would show different items, an anchored question's anchor goes,
  or the connection to the helm resets (Settings Save and configuration import exceptions in detail)."
- Proposed summary: "Nothing closes a dialog, menu, popup list or confirmation it did not open, except when the thing it
  is about is gone, a session's or group's sidebar menu or a host's menu would show different items, an anchored
  question's anchor goes, or the connection to the helm resets (Settings Save and configuration import exceptions in
  detail)."
- Current detail, the paragraph that changes: "The sidebar's menu for a session or group closes when one of its own
  items appears, goes, is renamed, changes places or changes the text under its name, and a press on the changed menu
  does nothing. An item that only becomes available or unavailable does not close it, unless that changes its text: a
  longer or shorter reason moves the items below. Known gap: the destinations in its Move to group submenu can still
  shift while it is open. Why: the user's click could otherwise land on Delete where Stop was."
- Proposed detail, the whole rule text as it reads afterwards. Only the second paragraph is this plan's change; the
  others keep the words then on `main`. "Each dialog, menu, popup list or confirmation goes away when the user closes
  it, when whatever opened it closes it, or when the thing it is about is gone (a deleted session's open menu, say). A
  bulk Stop that finishes, for example, leaves a Delete confirmation open on another row alone.

  The sidebar's menu for a session or group, and a host's menu in Hosts or the host rail, each close when one of their
  own items appears, goes, is renamed, changes places or changes the text under its name, and a press on the changed
  menu does nothing. An item that only becomes available or unavailable does not close it, unless that changes its text:
  a longer or shorter reason moves the items below. Known gap: the destinations in a session or group menu's Move to
  group submenu can still shift while it is open. A host's menu keeps the header it opened with, so the header moves
  nothing. Why: the user's click could otherwise land on Delete where Stop was, or on Remove where a host's Settings
  was.

  Two more things close a question the user has not answered. An anchored question closes when its anchor (the control
  it hangs from) goes, even while its subject is still there: a tab close question asked under the all-tabs button
  closes when that button hides. And a reset of the connection to the helm closes every dialog and question, a centered
  one waiting on its answer's request included, since everything open starts over on a reset (R-KD04V).

  The Settings exceptions: choosing **Save** for a Settings form (a custom agent's or a recipe's) in an unsaved-changes
  question (Settings' question on closing, or the recipe editor's on leaving) takes that form's own unanswered Delete
  confirmation, in its pinned footer, away when the save starts (**Keep editing** leaves it open), and a configuration
  import that may have replaced the configuration takes every such footer confirmation away with its form (R-5YFKT).

  Why: for the Settings exceptions, the newer answer wins."

- History entry, in `spec-lore/HISTORY.md` with the other keyboard focus decisions: "2026-12-24 (R-2805S): the
  maintainer took the council's opinion on the stray-input findings, which extends the exception for a sidebar menu
  whose items change to a host's menu; source: the triage outcome for `host-menu-items-move-under-click`."

**R-G4PW5**, `CONTRACT/agent-cli-launch.md`, PR 4. Follows from the outcome ("Do nothing when the open dialog already
belongs to this request, and when it belongs to another agent's request say to finish that one"). Opening the dialog is
still not approval, and what Allow and Deny mean does not change.

- Current summary: "A host-add request never opens the dialog by itself, opening it is not approval, and an existing
  draft or modal is kept; while another dialog is open or host work is in flight, the card's action is refused with a
  reason."
- Proposed summary: "A host-add request never opens the dialog by itself, opening it is not approval, and an existing
  draft or modal is kept; while another dialog is open or host work is in flight, the card's action is refused with a
  reason, but while the request's own dialog is open it does nothing."
- Current detail: "Beyond R-P4Z9C (only the card's action opens the dialog): opening it is not approval, an existing
  draft or another modal is kept, and listing refreshes preserve the user's edits in the dialog. While another dialog is
  open, or a host is being probed, set up or removed, the card's action is refused with a reason on the card rather than
  queued, keeping the open dialog, its draft and the request.

  Why: the user did not start it (the keyboard-focus part)."
- Proposed detail: "Beyond R-P4Z9C (only the card's action opens the dialog): opening it is not approval, an existing
  draft or another modal is kept, and listing refreshes preserve the user's edits in the dialog. While another dialog is
  open, or a host is being probed, set up or removed, the card's action is refused with a reason on the card rather than
  queued, keeping the open dialog, its draft and the request. While the request's own dialog is open, the card's action
  does nothing and says nothing. When the open dialog is another agent's waiting request, the reason says to finish that
  one, since closing it denies it (R-DJJX6).

  Why: the user did not start it (the keyboard-focus part)."

**R-X9EF2**, `CONTRACT/launcher-flow.md`, PR 5. Follows from the outcome ("Disable these menu items during a launch")
and from R-0762X, which the code already follows for every host.

- Current title: "Other hosts proceed". Proposed title: "What proceeds and what waits during a pending launch".
- Current summary: "Launches on other hosts and host changes elsewhere proceed during a pending launch; same-host
  launches follow availability and the lifecycle lock."
- Proposed summary: "Launches on other hosts, and Suspend and Resume elsewhere, proceed during a pending launch;
  host-registry changes (R-0762X), a host's Retry and Take over, and its reconnecting settings saves (R-9XYC5) wait for
  every launch; same-host launches follow availability and the lifecycle lock."
- Current detail: none.
- Proposed detail: "While a launch is pending, these host controls are disabled and say to wait for that launch: the
  host menu's Retry, Adopt, Take over, Re-run, Uninstall, Remove or Delete, and a remote host's Update; Update and
  Update all in Hosts and in the attention list, and its Always update; **Sign in** where it would retry the connection;
  Remove in a refusal dialog; and the confirming answer of an open uninstall question. Other host controls whose work
  waits for launches, such as Add in Add host, the answers of an open setup or removal question and the reconnecting
  settings saves, stay available and give the reason when pressed. The desktop app's check for its own update stays
  available (R-TSR6T). A control that is unavailable for another reason keeps that reason."
- History entry, under "Hosts and host entries": "2026-12-24 (R-X9EF2, R-B6TC1): the maintainer decided that host
  commands which have to wait for a launch are disabled while it runs and name it, as Suspend and Resume are; source:
  the triage outcome for `host-command-refusal-hidden-from-rail`."

**R-B6TC1**, `CONTRACT/hosts-ui.md`, PR 5, end of the detail's Exceptions paragraph. The summary stays. Follows from the
outcome ("Disable these menu items during a launch, with the launch as their explanation") and R-KJ5VF.

- Current paragraph: "Exceptions: local hosts, hosts whose update options are still loading, and hosts occupied by setup
  or another run keep the plain words with no button."
- Proposed paragraph: "Exceptions: local hosts, hosts whose update options are still loading, and hosts occupied by
  setup or another run keep the plain words with no button. While a session launch is pending the button stays but is
  disabled, and its hover says to wait for that launch (R-0762X)."

**New rule**, `CONTRACT/hosts-ui.md`, after R-TK8NV; the ID is made when the PR is built. No current rule. Follows from
the outcomes ("post a clickable notice [...] that opens Hosts with the line", "show the refusal as a notice").

- Title: "A refusal waiting in Hosts is announced".
- Proposed summary, PR 6: "While Hosts is closed, a new host's setup that didn't start posts a notice, if its message
  shows only in Hosts; the notice's button opens Hosts."
- Proposed summary, PR 7: "While Hosts is closed, a host setup or host command that was refused, didn't start or has to
  be chosen again posts a notice, if its message shows only in Hosts; the notice's button opens Hosts. A refusal that
  raises the setup or Update warning mark posts none."
- Proposed detail, PR 6: "The notice says that there is a message, without repeating it. It goes when Hosts opens, when
  its message is replaced or cleared (opening Add host from the rail or Hosts clears it), or on a reset. Why: Hosts
  never opens by itself (R-TK8NV), so a message drawn only there would go unseen."
- Proposed detail, PR 7: "The notice says that there is a message, without repeating it, and names the host when it is
  one that Hosts lists. Opening it brings that host's row into view. It goes when Hosts opens, when its message is
  replaced or cleared, when the user starts another command on that host, when the host is gone, or on a reset. A line
  at the top of Hosts is shared by all hosts, so work on another host, or opening Add host, can clear it. A warning mark
  left by an earlier result doesn't hold a notice back (R-6V03Q). Why: Hosts never opens by itself (R-TK8NV), so a
  message drawn only there would go unseen."

- History entry, PR 6, under "Hosts and host entries": "2026-12-24 (the new rule's ID): the maintainer decided that an
  action that fails, is refused or is dropped says so where the user is looking, or in a notice if they moved on; for a
  message that shows only in Hosts, a notice opens Hosts; source: the triage outcomes for
  `refused-host-setup-silent-from-rail` and `host-command-refusal-hidden-from-rail`."

**R-TK8NV**, `CONTRACT/hosts-ui.md`, PR 6, detail only. The summary stays "Hosts never opens by itself." Follows from
the new rule.

- Current detail: "Not on a failed setup or update either: the rail's warning mark (R-6V03Q) and the attention list
  (R-QSNZS) lead the user there."
- Proposed detail: "Not on a failed setup or update either: the rail's warning mark (R-6V03Q), the attention list
  (R-QSNZS) and the notice for a refusal waiting in Hosts (the new rule's ID) lead the user there."

**R-GP73S**, `CONTRACT/settings-and-preferences.md`, PR 6, one paragraph of the detail. The summary stays. Follows from
the decision that every refusal is reported.

- Current paragraph: "Exceptions: a trust hint's Don't show again save that fails after its session has left the screen
  is best effort and surfaces no error (R-CJ2QS)."
- Proposed detail, the whole text as it reads afterwards: "When the newest save fails, these settings put back the saved
  choice and show an adjacent error: quick-launch naming, terminal-frame colors, terminal link-click behavior,
  trust-hint visibility, the host setup and removal confirmation choices, idle auto-suspend, turning the
  session-confirmation opt-out on, the voice shortcut and the microphone choice.

  Changing the voice shortcut or choosing a microphone saves immediately. Settings shows the error under the control.
  The session's bottom bar and recording pill keep the previous input on failure and show the reason in a dismissible
  window notice. The picker closes on selection and the recording may have ended before the reply arrives. The preamble
  is a separate form (R-2743Q).

  Exceptions: a trust hint's Don't show again save that fails after its session has left the screen is best effort and
  surfaces no error (R-CJ2QS). A host dialog's permanent answer has no switch beside it to show the error, so its failed
  save shows in Hosts, or while Hosts is closed in a window notice that opens the setting (R-9BKQW) and goes once that
  choice is on.

  Why: for the host confirmation choices and opt-out-on there is no optimistic copy, so a failed save never took effect,
  and silence would hide why the switch snapped back."

**R-9BKQW**, `CONTRACT/settings-and-preferences.md`, PR 6, the end of the first sentence of the detail's list. The
summary stays. The decision requires the report, not the button. The button is the planner's choice, approved by the
maintainer on 2026-12-24: the new message matches the listed What's new opt-out.

- Current: "a changed host identity, where the SSH destination can be edited; and a failed What's new opt-out."
- Proposed: "a changed host identity, where the SSH destination can be edited; a failed What's new opt-out; and a failed
  "don't ask again" for host setup or removal, when it is reported in a window notice."

- History entry for R-GP73S and R-9BKQW, under "Settings and shared preferences": "2026-12-24 (R-GP73S, R-9BKQW): the
  maintainer decided that a failure is reported where the user is looking, or in a notice if they moved on, so a "don't
  ask again" for host setup or removal that could not be saved is reported in a notice while Hosts is closed. The
  maintainer also approved a button to the setting on that notice, which adds one message to the list settled on
  2026-12-23, because it has the same shape as the failed What's new opt-out; source: the triage outcome for
  `refused-host-setup-silent-from-rail` and the approval of R-9BKQW's wording for the `host-setup-questions-hold` plan."

**R-V5WP6**, `crates/gui/farhelm-gui/src/layers/CONTRACT.md`, PR 7. Follows from the new notice. Two queued plans widen
the same rule; keep their words when they land first.

- Current summary: "An interrupted upload's banner carries host names as `HostText` drawn in a `HostSentence`."
- Proposed summary: "The banners for an interrupted upload and for a refused host command carry host text as `HostText`,
  or as a `HostSentence` already built from it, and draw it in a `HostSentence`."
- Current detail: "Notices can carry data as well as fixed text. An interrupted upload carries the host-supplied names
  as `HostText`; a batch uses the first nonempty session title captured when its files were offered. The banner draws
  the names with the app's words in a `HostSentence`."
- Proposed detail: "Notices can carry data as well as fixed text. An interrupted upload carries the host-supplied names
  as `HostText`; a batch uses the first nonempty session title captured when its files were offered. A host command's
  notice carries the host's name as its row in Hosts shows it, which is a `HostSentence`, because a session-owned
  environment's label mixes the app's words with host text (R-3YMM2). The banner draws the names with the app's words in
  a `HostSentence`."

R-XKQCM, R-6V03Q and R-V4P1S stay true as written.

### Concerns

- R-3BX7G: no. Nothing changes between helm and supervisor.
- R-6D400: no. Terminal and agent hosts are not touched.
- R-RDJKN: no. Nothing is fetched from Farhelm's sites.
- R-ZM4W8: no. Notices and the open dialog's layer live in memory only.
- R-QMPWJ: no. No session or launch path changes.
- R-C5698: no. The installer, the updater and releases are not touched.
- Does it change what an older or newer component sees? No.
- Does it change what survives a restart? No.
- Does it change the installer's or updater's layout, the Mac bundle, or the release site? No.
- Does it change the CLI agents are taught, or what an agent sees? No. An agent's host request is answered as before.
- Does it add an outbound connection, a credential flow, a trust decision or a destructive action? No new one. PR 4
  changes only what a card says when its dialog can't open. PRs 1 to 3 make take-over, removal and a repeated deletion
  harder to trigger by accident.
- Does it add a per-harness or per-provider branch outside the named places? No. Retry's meaning comes from the host's
  state, and Delete's words from the provider module.

## Release note

No release note needed.
