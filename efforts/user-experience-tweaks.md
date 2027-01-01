# User experience tweaks

Status: open

Make everyday tasks in Farhelm easier to discover and use. The [findings by area](user-experience-tweaks/INDEX.md) let
us pick up related annoyances together without having to schedule or decide the whole list up front.

These are unverified review findings. The initial sort used names and summaries. Nobody rechecked the implementation or
the spec as part of the move. Each link in the index leads to the original report, including whatever assumptions the
reviewer made about a fix.

## Scope

Include wording, guidance, keyboard navigation, focus, sorting and small conveniences such as searching history or
duplicating a recipe. Leave decisions about changing what happens to running work, permissions or user data for separate
review. If a seemingly minor annoyance turns out to be a correctness issue or needs a change to a contract, raise it
separately before proceeding.

## Where to start

The first seven plans covered wording and guidance. The next three tasks are independent. Plan them together, then
reassess before picking more. See the decision under “Review of agent-command-guidance” below.

After each pass, revisit what's still worth doing. Did the change address other reports in the same area? Does the same
problem recur elsewhere often enough to fix in a shared control? Keep the index and the individual reports in step as
items are resolved.

## Review of container-sandbox-guidance

[#7008](https://github.com/scode/farhelm/pull/7008/changes)

The recovery advice depends on whether the session can still resume. The setup and removal messages now explain that
distinction.

Approved 2026-12-28. The approval covers the landed plan. The effort stays open, with no new work requested.

## Review of launcher-labels

[#7006](https://github.com/scode/farhelm/pull/7006/changes)

The launcher and template editor now use the same names for controls in the interface, help and spoken labels.

Approved 2026-12-28. The effort stays open under the same decision.

## Review of chat-and-file-guidance

[#7003](https://github.com/scode/farhelm/pull/7003/changes),
[#7010](https://github.com/scode/farhelm/pull/7010/changes), [#7013](https://github.com/scode/farhelm/pull/7013/changes)

When a command’s result is uncertain, the chat can say so. File and credential errors can point to the failed action.

Approved 2026-12-28. The effort stays open under the same decision.

## Review of host-install-guidance

[#7012](https://github.com/scode/farhelm/pull/7012/changes)

Naming the local machine and the affected services makes it easier to tell what installation or removal will change.

Approved 2026-12-28. The effort stays open under the same decision.

## Review of session-action-wording

[#7011](https://github.com/scode/farhelm/pull/7011/changes)

The session menu can explain what replacement does to the folder at the point of choice. It also distinguishes approval
choices and phone alerts.

Approved 2026-12-28. The effort stays open under the same decision.

## Review of settings-terminal-guidance

[#7019](https://github.com/scode/farhelm/pull/7019/changes)

The Add button now explains the 32-tunnel limit. Take that into account when considering the older tunnel reports. The
settings and terminal messages also explain agent choices, file handling and stalls.

Approved 2026-12-28. The effort stays open under the same decision.

## Review of agent-command-guidance

[#7005](https://github.com/scode/farhelm/pull/7005/changes),
[#7015](https://github.com/scode/farhelm/pull/7015/changes), [#7017](https://github.com/scode/farhelm/pull/7017/changes)

Approved 2026-12-28. A helper can use a folder supplied directly or by a later template even when an earlier template
requested a new checkout. Keep that behavior, test both ways of supplying the folder and correct the manual and rule.
Explain in the guides that turning off conversation tracking setup leaves existing hooks installed. They can still
report conversation IDs. Neither choice changes permissions or removes files.

The maintainer chose all three of the council's proposed next steps on 2026-12-28. Keep the effort open and plan these
separately in Plan follow-ups. The tunnel work includes the two Host settings fixes from the narrower proposal.

- Reach the session list from the terminal and return by keyboard. Mark and unmark sessions without opening them. Add
  Settings to the Mac menu with Command-comma.
- In New, show progress, errors and folder contents beside Folder. Browse parent and child folders until Use confirms
  the choice. List hidden folders last and return focus to the form. Leave completion while typing for later.
- In Host settings and recipes, keep tunnel direction and field labels visible. Identify and reveal the row and field
  that failed validation. Focus new rows and explain the 32-tunnel limit beside Add in recipes. Leave routing alone.

## Review of helper-and-hook-guidance

[#7149](https://github.com/scode/farhelm/pull/7149/changes) An explicit folder can override the request for a separate
checkout. Approved.

## Review of explain-installed-hooks

[#7148](https://github.com/scode/farhelm/pull/7148/changes) Disabling setup leaves installed hooks alone. Approved.
Record both clarifications for the next docs refresh. No change to how hooks work.

## Review of session-list-keys

[#7160](https://github.com/scode/farhelm/pull/7160/changes) The session list can be reached and marked by keyboard.
Approved. In Plan follow-ups, check the host jump and Replace question in idle windows and fix only reproduced failures.
Explain how to reach the next name alongside M, including Option+Tab on Mac.

## Review of tunnel-field-labels

[#7165](https://github.com/scode/farhelm/pull/7165/changes) Tunnel direction and field errors are visible where you edit
them. Approved.

Keep this effort open. The maintainer will return to it. This review adds no new batch beyond the specific follow-ups
above.

## Review of browse-launch-folders

[#7164](https://github.com/scode/farhelm/pull/7164/changes) Approved. You can explore folders in New and Clone without
changing Folder until you choose Use. A failed read leaves the last readable level available.

Continue the session navigation work. Keep the effort open and leave completion while typing for later. The maintainer
accepted both confident recommendations for Plan follow-ups.

- Explain why Browse omitted folders whose names aren't valid UTF-8. Show a count, examples and rename advice without
  hiding usable folders. Stop for reassessment if this needs more than a compatible addition to the listing and a
  warning.
- Ignore a click if a different folder, host or home choice replaces the pressed row in the Folder dropdown. Test a
  refresh during the click. Home and Local home both put `~` in Folder, so a wrong pick could be hard to spot.

## Findings from session-jump-visibility

Replace could focus Cancel below the bottom of the session list. The row fit until the YOLO question appeared, and the
list needed another draw to scroll by the new height. With that draw requested after layout, all four answers appeared
without further input in the window test.

Clicking Details for a host below the fold could open Hosts without scrolling to the connection failure. On Linux, the
clicked button took focus and then disappeared, which caused another draw. With Mac click behavior, focus stayed on the
Hosts button and the jump stalled. Hosts now requests the draw needed to measure the row. The test covers both Details
and a click on the attention row with each click behavior and host details turned off.

No open question remains for these two jumps. A question or diagnostic taller than the available space still needs
manual scrolling.

## Review of session-jump-visibility

[#7179](https://github.com/scode/farhelm/pull/7179/changes)

When Replace focuses its YOLO question, the answers scroll into view even if you stop moving the mouse. Details brings
the failed host into view, and keyboard help explains how to reach the next session after marking one.

Approved 2026-12-30. No additional work requested.

## Review of folder-choice-feedback

[#7187](https://github.com/scode/farhelm/pull/7187/changes), [#7188](https://github.com/scode/farhelm/pull/7188/changes)

If a refresh replaces the row you pressed, release changes nothing. Browse counts folders skipped because their names
can’t be displayed and shows examples so you can rename them on the host.

Approved 2026-12-30. No additional work requested.

## Review of mac-second-display-restore

[#7294](https://github.com/scode/farhelm/pull/7294/changes), [#7304](https://github.com/scode/farhelm/pull/7304/changes)

Farhelm remembers the physical display even if you change which one is primary. If the old position no longer fits, it
centers the window and keeps its size when possible.

Approved 2026-12-30. Accept the remaining uncertainty about real display placement. No manual pass requested.

## Review of session-list-nav-switcher

[#7298](https://github.com/scode/farhelm/pull/7298/changes),
[#7302](https://github.com/scode/farhelm/pull/7302/changes), [#7307](https://github.com/scode/farhelm/pull/7307/changes)

Changing the sort or filter starts the list at the top. Opening a new session clears only filters that hide it. The
quick switcher still clears both host and status filters if either hides the pick.

Approved 2026-12-30. The suggestion to extend filter preservation to existing sessions in the quick switcher remains
unscheduled.

## Review of shared-control-feedback

[#7296](https://github.com/scode/farhelm/pull/7296/changes),
[#7301](https://github.com/scode/farhelm/pull/7301/changes), [#7310](https://github.com/scode/farhelm/pull/7310/changes)

After you confirm, a question waiting on the host shows Working…. Disabled controls keep their explanations, and copying
a command or changing text size on Linux leaves the keyboard in the terminal.

Approved 2026-12-30. No additional work requested.

## Review of chat-backend-diagnostics

[#7293](https://github.com/scode/farhelm/pull/7293/changes),
[#7300](https://github.com/scode/farhelm/pull/7300/changes), [#7311](https://github.com/scode/farhelm/pull/7311/changes)

Chat keeps failure details visible through long Git updates and can show the final output after a crash. Only the
numeric code from an Antigravity error goes into the diagnostic log.

Approved 2026-12-30. No additional work requested.

## Review of chat-transcript-ergonomics

[#7299](https://github.com/scode/farhelm/pull/7299/changes), [#7308](https://github.com/scode/farhelm/pull/7308/changes)

Running, failed and cancelled commands show the last 12 retained lines. Selecting text from a reply no longer copies the
age of the reply along with a command.

Approved 2026-12-30. No additional work requested.

## Review of launcher-recents-and-waits

[#7314](https://github.com/scode/farhelm/pull/7314/changes),
[#7317](https://github.com/scode/farhelm/pull/7317/changes), [#7324](https://github.com/scode/farhelm/pull/7324/changes)

Trying another recent setup keeps the alternatives visible until you change a launch choice. New explains empty recipe
lists and shows when a launch is already underway.

Approved 2026-12-30. No additional work requested.

## Review of host-ssh-error-clarity

[#7303](https://github.com/scode/farhelm/pull/7303/changes),
[#7309](https://github.com/scode/farhelm/pull/7309/changes),
[#7315](https://github.com/scode/farhelm/pull/7315/changes), [#7320](https://github.com/scode/farhelm/pull/7320/changes)

Hosts shows the reason above the command and exit status. Copy retains the details, and an offline refusal tells you
which host was unavailable and that nothing was queued.

Approved 2026-12-30. No additional work requested.

## Review of container-recipe-diagnostics

[#7318](https://github.com/scode/farhelm/pull/7318/changes),
[#7325](https://github.com/scode/farhelm/pull/7325/changes), [#7328](https://github.com/scode/farhelm/pull/7328/changes)

Build errors can point to Container login user. In Settings → Containers, check the host, recipe and creation time
before choosing Delete container. Cancel has focus first. Deletion permanently removes the container’s files.

Approved 2026-12-30. No additional work requested.

## Review of agent-cli-ergonomics

[#7321](https://github.com/scode/farhelm/pull/7321/changes),
[#7326](https://github.com/scode/farhelm/pull/7326/changes), [#7329](https://github.com/scode/farhelm/pull/7329/changes)

Create and clone accept absolute paths or ~ and its subfolders, refusing relative names before approval. Restart
explains when --stop-if-running is needed. A build can outlive the command, so check farhelm agent sessions before
retrying.

Approved 2026-12-30. No additional work requested.

## Review of supervisor-launch-errors

[#7322](https://github.com/scode/farhelm/pull/7322/changes),
[#7331](https://github.com/scode/farhelm/pull/7331/changes), [#7337](https://github.com/scode/farhelm/pull/7337/changes)

Farhelm names missing programs and explains checkout waits. If Git fails after moving checkout files, it warns that some
may have changed. Separately, Trash offers a folder path to copy. When neither the hidden Trash folder nor the original
folder can be checked the recorded path can be stale.

Approved 2026-12-30. Leave the Restart tip as is. After changing a custom agent it can point to a disabled option during
a temporary read failure.

## Review of settings-and-ntfy-ux

[#7330](https://github.com/scode/farhelm/pull/7330/changes),
[#7340](https://github.com/scode/farhelm/pull/7340/changes), [#7351](https://github.com/scode/farhelm/pull/7351/changes)

Save scrolls to the error without taking focus. If you’ve moved on, select the section marked ! to see it. Check for
updates now leaves its result under Version.

Approved 2026-12-30. Requested follow-up in Plan follow-ups. Two identity errors point to “Hosts”, which can mean
Settings → Hosts. Name the main window’s Hosts panel for Retry and Adopt. You still leave Settings to get there.

## Review of dictation-pill-feedback

[#7336](https://github.com/scode/farhelm/pull/7336/changes),
[#7343](https://github.com/scode/farhelm/pull/7343/changes), [#7352](https://github.com/scode/farhelm/pull/7352/changes)

The recording bar keeps microphone errors visible while you choose another device. After upload, check the terminal
before following a send hint. If the agent has since asked a question, Enter may answer it instead.

Approved 2026-12-30. No additional work requested.

## Review of approval-card-safety

[#7342](https://github.com/scode/farhelm/pull/7342/changes), [#7347](https://github.com/scode/farhelm/pull/7347/changes)

Launch, Restart and template requests use recognizable agent names and show a custom registration’s ID separately. You
can scroll long request text with the keyboard.

Approved 2026-12-30. No additional work requested.

## Review of installer-startup-guidance

[#7338](https://github.com/scode/farhelm/pull/7338/changes), [#7346](https://github.com/scode/farhelm/pull/7346/changes)

If the installer can’t reach the release site, it repeats the failed request once to get a connection error you can act
on. Startup advice distinguishes an unsupported shell from a problem in shell startup files.

Approved 2026-12-30. No additional work requested.

## Review of prompt-and-form-ergonomics

[#7350](https://github.com/scode/farhelm/pull/7350/changes),
[#7354](https://github.com/scode/farhelm/pull/7354/changes), [#7358](https://github.com/scode/farhelm/pull/7358/changes)

Only × removes an attachment. Forms reveal the selected answer, and Copy on a permission request copies original text
without granting access. Inspect the escaped text on screen before running a copied command because escaped characters
can become invisible.

Approved 2026-12-30. No additional work requested.

## Review of terminal-input-and-scroll

[#7297](https://github.com/scode/farhelm/pull/7297/changes),
[#7305](https://github.com/scode/farhelm/pull/7305/changes), [#7312](https://github.com/scode/farhelm/pull/7312/changes)

An upload finishing no longer pulls you to the bottom or clears your selection. Resizing, reconnecting and switching
sessions preserve the line you were reading, though resizing can still clear a selection.

Approved 2026-12-30. No additional work requested.

## Review of hosts-panel-provisioning

[#7363](https://github.com/scode/farhelm/pull/7363/changes),
[#7374](https://github.com/scode/farhelm/pull/7374/changes), [#7381](https://github.com/scode/farhelm/pull/7381/changes)

Details expands the host for this visit. Suspend and Delete preview up to five sessions. Confirming Delete sandbox or
Delete container destroys the environment, including unlisted sessions. Save any work you need elsewhere first.

Approved 2026-12-30. No additional work requested.

## Review of credentials-and-signin-clarity

[#7380](https://github.com/scode/farhelm/pull/7380/changes), [#7383](https://github.com/scode/farhelm/pull/7383/changes)

An offline SSH host receives saved choices when it connects. Endpoint errors can identify a bad port. A second SSH
prompt explains that sessions sign in separately from setup and updates.

Approved 2026-12-30. No additional work requested.

## Review of agent-cli-errors-and-help

[#7369](https://github.com/scode/farhelm/pull/7369/changes), [#7377](https://github.com/scode/farhelm/pull/7377/changes)

The CLI normalizes Windows and old Mac line endings in --prompt-file. A listing timeout now says it’s safe to retry,
while operations that might have taken effect retain a warning.

Approved 2026-12-30. Requested follow-up in Plan follow-ups. Document a local Unix exception in the general path and
prompt-file rules. The CLI stays the same. It opens the exact file even with a non-UTF-8 name and requires UTF-8 text.
Unusual names may display ambiguously in errors. Correct the written rule saying every pending request has an unknown
outcome. The app stays the same. Listings are safe to repeat. Retrying a link or notification can duplicate it. If a
launch reply is lost, check farhelm agent sessions for the new session before trying again. The list alone can’t prove
the agent read the prompt. Retrying blindly can start a second session.

## Review of template-dialog-polish

[#7364](https://github.com/scode/farhelm/pull/7364/changes),
[#7371](https://github.com/scode/farhelm/pull/7371/changes), [#7388](https://github.com/scode/farhelm/pull/7388/changes)

The template dialogs keep progress and failures in view. Adding a field moves the keyboard there, and the naming dialog
explains whether a quick launch has already started.

Approved 2026-12-30. No additional work requested.

## Review of settings-navigation-and-validation

[#7390](https://github.com/scode/farhelm/pull/7390/changes),
[#7393](https://github.com/scode/farhelm/pull/7393/changes), [#7396](https://github.com/scode/farhelm/pull/7396/changes)

Closing Settings brings unseen errors into view. Search can reveal Credentials without discarding edits. A successful
ntfy test confirms server acceptance only, so check the phone too.

Approved 2026-12-30. Requested follow-up in Plan follow-ups. Ordinary Save can focus Add and scroll a missed delivery
warning out of sight. Keep a compact warning above the list, make affected hosts and reasons reachable, and restore
focus to the edited row or previous control. Keep the save-on-close behavior. Long lists still need scrolling. Reconnect
unreachable hosts and restart agents to pick up changed values. Say “the saved topic” instead of “this topic” on
success. Send test still uses the saved settings. Save edits to test them. Acceptance still doesn’t prove the phone
received it. Remove doubled punctuation when restoring confirmations fails. Keep the failure reason followed by the
warning that confirmations may still be off.

## Review of voice-dictation-cap-and-mic

[#7398](https://github.com/scode/farhelm/pull/7398/changes), [#7399](https://github.com/scode/farhelm/pull/7399/changes)

System Default names the current microphone when known. The timer turns amber at nine minutes. At ten minutes Farhelm
stops recording and keeps the audio locally for Send or Discard.

Approved 2026-12-30. No additional work requested.

## Review of agent-hook-and-alias-guidance

[#7391](https://github.com/scode/farhelm/pull/7391/changes), [#7395](https://github.com/scode/farhelm/pull/7395/changes)

Grok Build and Antigravity setup explains that skipping conversation tracking can leave Restart unavailable. If a shell
alias fails, put the program on PATH or load the function in the command or wrapper.

Approved 2026-12-30. No additional work requested.

## Review of session-errors-and-retry

[#7375](https://github.com/scode/farhelm/pull/7375/changes),
[#7385](https://github.com/scode/farhelm/pull/7385/changes), [#7397](https://github.com/scode/farhelm/pull/7397/changes)

Try now on the session and Retry in Hosts show the same connection attempt. Dismiss clears a message without cancelling
the operation. A pending Replace still keeps editing locked.

Approved 2026-12-30. No additional work requested.

## Review of uninstall-and-updater-diagnostics

[#7401](https://github.com/scode/farhelm/pull/7401/changes),
[#7404](https://github.com/scode/farhelm/pull/7404/changes), [#7413](https://github.com/scode/farhelm/pull/7413/changes)

Uninstall explains where hidden spare checkouts can remain. After a failed Mac update, the installer says the old app
still opens only when it can verify that. Otherwise check the app before relying on it. If Finder moved it, the
requested destination can now contain something else.

Approved 2026-12-30. Requested follow-up in Plan follow-ups. Correct the installer rule and installation guide for
current Mac installations. The app stays the same. A recognized bundle at the usual location can update despite an old
command path, even if copied from another account. Keep the older layout checks.

## Review of sandbox-environment-errors

[#7409](https://github.com/scode/farhelm/pull/7409/changes), [#7416](https://github.com/scode/farhelm/pull/7416/changes)

When a new sandbox or container times out, the launch error includes the last available connection diagnosis. You can
still see why it failed after cleanup removes the host.

Approved 2026-12-30. No additional work requested.

## Review of chat-supervisor-notices-copy

[#7406](https://github.com/scode/farhelm/pull/7406/changes),
[#7407](https://github.com/scode/farhelm/pull/7407/changes), [#7410](https://github.com/scode/farhelm/pull/7410/changes)

If Farhelm can’t reconnect, it points to Restart when available. You can still read the chat. Confirming Replace deletes
the old Farhelm session, so copy what you need first. Even if the agent kept the conversation, you may have to find its
ID yourself.

Approved 2026-12-30. No additional work requested.

## Review of shared-menu-keyboard-nav

[#7411](https://github.com/scode/farhelm/pull/7411/changes), [#7415](https://github.com/scode/farhelm/pull/7415/changes)

Home and End reach the first and last available choices in more menus. Type 08 to highlight 08:00 in quiet hours, then
confirm with Enter or Space. A typed host match scrolled out of sight can’t be chosen accidentally.

Approved 2026-12-30. No additional work requested.

## Review of chat-transcript-layout-and-copy

[#7418](https://github.com/scode/farhelm/pull/7418/changes),
[#7422](https://github.com/scode/farhelm/pull/7422/changes), [#7432](https://github.com/scode/farhelm/pull/7432/changes)

Selecting text keeps new output from moving it underneath you. A scrollbar and Latest help you return to the end. Wide
tables have working arrows and Copy table confirms the copy.

Approved 2026-12-30. No additional work requested.

## Review of template-editor-and-shortcut-polish

[#7424](https://github.com/scode/farhelm/pull/7424/changes),
[#7425](https://github.com/scode/farhelm/pull/7425/changes), [#7433](https://github.com/scode/farhelm/pull/7433/changes)

A failed list can be retried without losing your edits. Empty menus explain what to do, and numbered shortcuts stay
reachable in a short window.

Approved 2026-12-30. Keep explicit type selection. Automatically repairing an incomplete template could change which
combinations launch with YOLO.

## Review of host-connection-and-ssh-diagnostics

[#7427](https://github.com/scode/farhelm/pull/7427/changes),
[#7431](https://github.com/scode/farhelm/pull/7431/changes), [#7435](https://github.com/scode/farhelm/pull/7435/changes)

Open Details after a disconnect to read or copy the cause. A reconnect that hasn’t listed sessions yet no longer erases
it. Adding a duplicate host names the existing entry.

Approved 2026-12-30. Requested follow-up in Plan follow-ups. Correct the written rule and test a failed first attempt
with a simulated clock. The app stays the same. Retry on a connected host can make up to six extra attempts over a
little more than a minute before returning to 45-second checks. That small extra load buys faster recovery. An already
unreachable host gets one immediate try before slow checks. Today Farhelm can call two entries the same machine and
recommend removing the working one. In Hosts, session cards, setup and Update, explain the matching Farhelm ID. Verify
who still holds it before naming an entry. If unconfirmed, suggest only Retry. For two SSH entries offer correcting the
address or removing whichever entry you don’t want. Keep local and disposable host protections.

## Review of environment-provider-diagnostics

[#7430](https://github.com/scode/farhelm/pull/7430/changes), [#7437](https://github.com/scode/farhelm/pull/7437/changes)

A missing init program now points to the container’s systemd requirement. Tensorlake startup can show a capacity wait
and retain a termination reason even if a later check fails.

Approved 2026-12-30. No additional work requested.

## Review of session-list-row-and-menu-polish

[#7428](https://github.com/scode/farhelm/pull/7428/changes),
[#7434](https://github.com/scode/farhelm/pull/7434/changes), [#7443](https://github.com/scode/farhelm/pull/7443/changes)

New group keeps your marks if you cancel or saving fails. Opening a session from the switcher brings its row or folded
group into view when it matches the filters.

Approved 2026-12-30. No additional work requested.

## Review of chat-prompt-and-form-polish

[#7438](https://github.com/scode/farhelm/pull/7438/changes),
[#7440](https://github.com/scode/farhelm/pull/7440/changes), [#7447](https://github.com/scode/farhelm/pull/7447/changes)

A refusal shows the approximate prompt size and limit. Queued messages can tell you when the main agent is waiting for
permission, and editing a form answer starts at the end.

Approved 2026-12-30. No additional work requested.

## Review of approval-waiting-headers

[#7450](https://github.com/scode/farhelm/pull/7450/changes),
[#7452](https://github.com/scode/farhelm/pull/7452/changes), [#7455](https://github.com/scode/farhelm/pull/7455/changes)

The heading identifies the requesting session and gives a short target when available. Selecting it opens the request
without answering. Session details also use familiar environment names.

Approved 2026-12-30. No additional work requested.

## Review of container-and-sandbox-settings-ux

[#7458](https://github.com/scode/farhelm/pull/7458/changes),
[#7459](https://github.com/scode/farhelm/pull/7459/changes), [#7461](https://github.com/scode/farhelm/pull/7461/changes)

The refusal identifies containers still using the recipe’s images. Settings shows cleanup progress, dates failures and
preserves the name of a missing recipe.

Approved 2026-12-30. No additional work requested.

## Review of supervisor-session-and-checkout-copy

[#7448](https://github.com/scode/farhelm/pull/7448/changes),
[#7457](https://github.com/scode/farhelm/pull/7457/changes), [#7462](https://github.com/scode/farhelm/pull/7462/changes)

Errors name the missing path. Delete distinguishes a failed move from an uncertain outcome, so you know when to check
Trash before restoring a folder.

Approved 2026-12-30. No additional work requested.

## Review of hosts-panel-status-and-actions

[#7460](https://github.com/scode/farhelm/pull/7460/changes),
[#7463](https://github.com/scode/farhelm/pull/7463/changes), [#7464](https://github.com/scode/farhelm/pull/7464/changes)

Hosts distinguishes machines sharing a short name. Tunnel retries count down, remote uploads show bytes transferred, and
Host settings explains why it’s still waiting to close.

Approved 2026-12-30. No additional work requested.

## Review of terminal-links-and-chrome-polish

[#7465](https://github.com/scode/farhelm/pull/7465/changes),
[#7471](https://github.com/scode/farhelm/pull/7471/changes),
[#7472](https://github.com/scode/farhelm/pull/7472/changes), [#7473](https://github.com/scode/farhelm/pull/7473/changes)

Links recognize paths such as src/main.rs:12-58 and app/[id]/page.tsx. At the text-size limit, another Enter stays on
the button instead of running a waiting command.

Approved 2026-12-30. No additional work requested.

## Review of switcher-shortcuts-and-pane-copy

[#7468](https://github.com/scode/farhelm/pull/7468/changes),
[#7474](https://github.com/scode/farhelm/pull/7474/changes), [#7475](https://github.com/scode/farhelm/pull/7475/changes)

Long folders keep their distinctive ends visible. Empty template results can point to Open Templates, and an unavailable
session offers Open Hosts. On Mac, double-clicking the title bar follows the system setting.

Approved 2026-12-30. No additional work requested.

## Review of rail-notices-and-checkout-trash

[#7467](https://github.com/scode/farhelm/pull/7467/changes),
[#7477](https://github.com/scode/farhelm/pull/7477/changes), [#7481](https://github.com/scode/farhelm/pull/7481/changes)

Both views show retry progress and explain unavailable actions. Cleanup warnings identify the session and host and let
you copy the folder path. Unknown sizes no longer look like measured totals.

Approved 2026-12-30. No additional work requested.

## Review of agent-prompt-path-and-retry

[#7495](https://github.com/scode/farhelm/pull/7495/changes)

Documented the local Unix exception for `--prompt-file` paths and separated lost-connection retry safety for listings,
mutations, links, and blocked notifications without changing CLI behavior.

Approved 2026-12-31. Leave Tailscale discovery with non-UTF-8 executable paths as is. Land a direct documentation-only
fix aligning the remaining contradictory lost-reply claims in internal rules and comments (`R-66SF7`, `R-MBTTZ`, and
relay comments).

## Review of settings-save-and-warning-feedback

[#7502](https://github.com/scode/farhelm/pull/7502/changes)

Ordinary credential Save keeps a compact delivery-warning banner pinned above Credentials and restores focus to your
previous control or edited row; Send test names "the saved topic"; and restoring session confirmations drops doubled
punctuation on errors.

Approved 2026-12-31. Leave the close-Settings wording on temp-copy cleanup warnings to the existing review-queue item.
Requested follow-up in Plan follow-ups: disable Save while a replacement credential token is empty or whitespace-only,
keep existing delivery warnings on Back and Cancel, identify which credential the warning report belongs to, and disable
Save buttons inside open Settings editors while Settings is saving pending changes before closing.

## Review of host-identity-and-retry-guidance

[#7501](https://github.com/scode/farhelm/pull/7501/changes), [#7504](https://github.com/scode/farhelm/pull/7504/changes)

Hosts, session cards, setup, and Update now check which entry currently holds a colliding Farhelm ID instead of calling
two entries "the same machine", container identity checks point to the main window's Hosts panel, and tests and rules
pin the connected Retry schedule.

Approved 2026-12-31. Leave mid-series Retry restarting the one-minute sequence and vanished-host setup errors as is.
Requested follow-up in Plan follow-ups: check who currently holds a colliding Farhelm ID on Uninstall and failed session
or checkout-cache refusals, drop internal host IDs, never advise uninstalling or deleting another entry, and reword the
remaining duplicate-ID container check in Settings to explain the matching ID and direct users to the main window's
Hosts panel.

## Review of launcher-validation-errors

[#7506](https://github.com/scode/farhelm/pull/7506/changes),
[#7509](https://github.com/scode/farhelm/pull/7509/changes), [#7511](https://github.com/scode/farhelm/pull/7511/changes)

Pasted model IDs now trim whitespace across standard and custom agents, model syntax and OpenCode provider prefixes
validate locally before launch, Restart with shows the command error that blocked a restart, and relative, empty, and
`~user` folders fail locally with clear wording.

Approved 2027-01-01. Leave the effort open as is with no new Launcher wave scheduled.

## Review of launcher-search-and-lists-polish

[#7515](https://github.com/scode/farhelm/pull/7515/changes),
[#7516](https://github.com/scode/farhelm/pull/7516/changes), [#7517](https://github.com/scode/farhelm/pull/7517/changes)

Clicking a focused Folder or Repository field (or pressing Up/Down in Repository) reopens the list, launcher search
survives app switches with clearer empty reasons and better recent-setup, agent, and host matching, sandbox recipe
hovers show CPU, memory, and timeout, the Host picker wraps narrow lines, and the managed-checkout guide describes
repository suggestions accurately.

Approved 2027-01-01. The effort stays open as is under the same decision.

## Review of launcher-form-and-confirm-copy

[#7518](https://github.com/scode/farhelm/pull/7518/changes),
[#7519](https://github.com/scode/farhelm/pull/7519/changes), [#7520](https://github.com/scode/farhelm/pull/7520/changes)

Restart with holds its controls steady while models settle, keeps custom model IDs editable, marks unsupported saved
choices, explains locked custom-command YOLO and dimmed radios, points to Replace when a conversation cannot restart,
disables template rows while Save as template is open, uses neutral setup-changed cancel copy, and matches YOLO
confirmation verbs to Start, Restart, or Replace.

Approved 2027-01-01. The effort stays open as is under the same decision.

## Review of credential-save-and-close-guards

[#7530](https://github.com/scode/farhelm/pull/7530/changes), [#7535](https://github.com/scode/farhelm/pull/7535/changes)

Save disables while a replacement credential token is empty or whitespace-only, Back and Cancel preserve delivery
warnings, warnings name the credential they belong to, and open Settings editors disable Save while Settings saves
pending changes before closing.

Approved 2027-01-01. Leave fast type-then-click Save in the Credential and Recipe editors as landed. Following the
council's confident recommendations, plan two small follow-ups in Plan follow-ups under this effort:

- Show the standing `Credentials not delivered` warning in Host settings → Credentials, tell users in both Hosts and
  Host settings → Credentials (only while connected) to choose Retry from the host's menu to reconnect and retry
  delivery, and clarify Retry's menu wording without adding a separate resend button.
- Track whether a new credential delivery report has been seen on the Credentials overview, mark Credentials (or show a
  compact pointer during Settings Search), and show the overview once before closing — covering both a later
  custom-agent refusal during Close and switching to another Settings section while a 20-second credential delivery
  runs.

The effort otherwise stays open as is with no new Launcher wave scheduled.

## Review of duplicate-host-refusal-lookup

[#7532](https://github.com/scode/farhelm/pull/7532/changes), [#7536](https://github.com/scode/farhelm/pull/7536/changes)

Uninstall, failed session operations, clearing managed checkout caches, and container readiness checks now verify who
currently holds a colliding Farhelm ID, display spaces in the ID visibly like Hosts, drop internal host IDs, never
advise removing another entry, and point to Hosts.

Approved 2027-01-01. Leave Checkout Trash, the three other plain-text conflict error messages, and the shared
present-tense refusal wording as landed. Following the council's confident recommendation, make a small direct fix
removing the duplicate-only filter after Uninstall SSH sign-in so changed-identity, incompatible-version, other-owner,
and unverified-identity states show their existing specific guidance (keeping the Retry-first message when Uninstall's
own check spots a mismatch while Hosts still shows connected). The effort stays open as is under the same decision.

## Review of host-credential-retry-guidance

[#7569](https://github.com/scode/farhelm/pull/7569/changes)

Host settings -> Credentials now displays standing `Credentials not delivered` warnings, connected hosts advise choosing
Retry from the host's menu in both Hosts and Host settings -> Credentials, and the Retry menu item explains that it
reconnects and retries credential delivery.

Approved 2027-01-01. The effort stays open with no new batch scheduled.

## Review of unseen-credential-delivery-report

[#7568](https://github.com/scode/farhelm/pull/7568/changes)

Settings now marks Credentials with an amber `!` (and shows a compact pointer during Search without interrupting typing)
whenever a credential delivery warning has not been seen yet, and reveals Credentials once before closing Settings.

Approved 2027-01-01. Following the council's confident recommendation, leave the split-second Close-then-Escape timing
edge case for triage alongside the existing failed-save report. The effort stays open with no new batch scheduled.
