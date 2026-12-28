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
