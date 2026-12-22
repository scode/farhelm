## What this was about

With "Create Tensorlake sandboxes without asking" turned on, pressing Continue in Add host creates the sandbox right
away. A code review noticed that the sandbox can be larger, and cost more, than the size the form showed: if the recipe
is edited around the time you press Continue, Farhelm uses the edited size and doesn't ask.

You decided at triage that this is what the setting means. Turning it on gives up confirming each sandbox, so it covers
whatever size the recipe has saved when Farhelm prepares the sandbox. The rules didn't say so, so the same finding could
have come up again. They now do, with the reason. Nothing in the app changed.

## Things you should know

- The new text covers only Add host. You made the same decision for starting a session in a new sandbox from the
  launcher. Its rules are updated by a separate plan (`launcher-sandbox-skip-live-state-spec`), not by this one.
- The rules still don't mention one exception: if you turn the setting on while Add host is already open, that form
  still asks. The app already worked that way. I left it out of the rules because it wasn't part of your decision, and
  it only means Farhelm asks once more than the rule suggests.
- No automated test covers the case you decided on. The existing tests use the same size in the form and in the sandbox,
  so they would still pass if Farhelm started asking about a changed size. I added no test because this plan changes
  only the rules. For now, review is what protects this behavior.
- The rule text differs in three small ways from what the plan proposed, without changing what you decided:
  - It says that any confirmation you are shown stays tied to the size it shows. The plan said so only for the setting
    being off.
  - It says that setting up an existing sandbox again keeps the size recorded for it, if one was recorded. The plan's
    sentence didn't mention the size.
  - It uses the correct code name for the sandbox size. The triage record and the plan had it wrong. The archived triage
    record keeps the wrong name, because those records are not edited.

## Open questions and possible follow-ups

None.

## The PRs

- [#5979](https://github.com/scode/farhelm/pull/5979/changes): adds the decision and its reason to the product rule for
  this setting and to the Add host dialog's own rule, records it in the spec history, removes the finding behind this
  plan from the review queue, and archives its triage decision.

## Checks

Run now, on Linux, and passed: `python3 -B scripts/spec-for check`, `python3 -B scripts/todo-picker.py check`,
`python3 scripts/check-agents-md.py`, and `dprint check` on every edited file except the archive of triage decisions.

Failed, not because of this change: `dprint check` on that archive, which finds formatting differences in older entries.
This plan's entry is clean. I left the older ones alone because records in that file are not edited.

Reused: nothing.

Skipped: all builds and tests, because only spec text and review records changed.

## Review gate

- The code review (a fresh Opus reviewer at high effort) checked the text against the code. It found the wrong name and
  the imprecise sentence about an existing sandbox, and both were fixed. One optional remark was not taken: to state the
  exception for a form that is already open (see "Things you should know").
- The spec-compliance review: reviewed clean at the final text. Only the PR's number in the triage record changed
  afterwards.
- The user-facing text review was skipped, because no wording in the app changed.
