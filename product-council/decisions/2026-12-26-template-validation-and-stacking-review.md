# Follow-ups after launch template validation and YOLO stacking fixes

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of template-validation-and-stacking
- Commit: 398e2d8fad79cf03cc71de12d9cae3a0c767234f
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent updates unified launch-template save checks across the Templates editor, Save as template, and agent-driven
template creation and editing, gave agents explicit options to clear leftover settings, required a YOLO answer (whether
a command skips safety checks) on newly created resume-command templates, and fixed template stacking so layering a
second template preserves an existing YOLO warning when an earlier command stays in place and drops a stale "not YOLO"
assurance when an unanswered command is added. Two follow-up questions came up afterward:

1. **An agent edit can still add command settings to a template that sets only an agent type:** Farhelm's rule says an
   agent editing a launch template cannot switch it between an agent-launch template and a command-launch template; the
   agent must delete and recreate it instead. Newly created templates that set only an agent type enforce this rule and
   refuse an agent edit that adds a custom start command or resume command. However, when a template is not explicitly
   recorded as an agent template or a command template — which happens both for older templates saved before Farhelm
   recorded that separately and for templates built today by setting only a host or folder and later editing in an agent
   type — an agent edit can still add command settings, because the edit check currently blocks that only when the
   template also sets another agent-only choice such as a model or effort. An approval card still shows the full
   resulting template before anything is saved, and an agent type alone is also valid on a command template (to declare
   which agent the command runs) — but because a resume command belongs only to a custom-command launch, adding only a
   resume command and a YOLO answer without a start command leaves the template broken so the launcher's Agent tab
   refuses to apply it. Should Farhelm leave this as it is, set it aside for later review, or tighten the edit check in
   a small follow-up so an agent edit cannot add command settings to any template whose existing choices imply an agent
   launch, whatever its age?
2. **Anything else needed after unifying template save checks, adding agent clear options, and fixing YOLO stacking:**
   Beyond item 1, does anything else in these updates need a fix, follow-up, or decision?

## As the user

1. I have a launch template that picks only my usual agent (for example, Claude) — either saved in an older version of
   Farhelm or built today by starting with a host-or-folder template and later adding an agent type. In the editor and
   launcher it behaves as an Agent template. If an agent asks to edit it by adding a custom command or a resume command,
   I expect the same rule as any other Agent template regardless of when or in what order I created it. Above all, I do
   not want to approve an agent's edit that adds only a resume command and then find that the template no longer applies
   on the Agent tab.
2. One safety gap turned up in the launcher when switching Resume off and back on: in New session, I apply a command
   template whose resume command skips safety checks (marked YOLO). While trying a different start command, I switch
   Resume off and apply a start-only template marked "not YOLO". Then I switch Resume back on. My original YOLO resume
   command comes back into the launch, but the launcher still says "not YOLO" and starts the session without warning me
   — and every later Restart (which reuses the session's saved resume command without reopening the launcher) will run
   that resume command. I expect Farhelm either to bring back the earlier YOLO warning or to make me answer the safety
   question again before launching.

## Decision

1. **Tighten the agent template-edit guard for agent-type-only templates — confident:** Plan a small follow-up
   tightening the edit check so an agent edit cannot add command settings (a custom start command or resume command) to
   any template whose existing choices imply an agent launch, regardless of when or in what order it was created. The
   agent is told to delete and recreate it instead, matching newly created agent-only templates and the general rule
   against switching launch kinds. Keep existing stored templates applying as they do today until someone edits them,
   keep host-or-folder-only templates free to become either kind, and keep older command templates that carry leftover
   agent-only settings (such as a model or effort) repairable by clearing those settings. Leaving this as is or setting
   it aside for later review was turned down because templates built today by setting a host or folder first and adding
   an agent type later hit the exact same gap as older templates, adding only a resume command leaves a broken template
   that the Agent tab refuses even after the user approves the card, and closing the gap simplifies both the rule and
   the check.
   - _Limits:_ Turning an agent-type-only template into a command template through an agent requires deleting and
     recreating it, which takes two approvals and drops any keyboard shortcuts assigned to the template (avoidable by
     supporting explicit conversion; small because it is rare, already matches the rule for every other template, leaves
     the original intact when refused, and shortcuts are quick to reassign).
2. **Close the Resume-toggle YOLO bypass in the launcher — confident:** Plan a small follow-up in the launcher so that
   when turning Resume back on restores a retained resume command that the current "not YOLO" answer did not cover (for
   example, after toggling Resume off, applying a start-only "not YOLO" template, and toggling Resume back on), Farhelm
   never silently reuses that stale "not YOLO" answer — either asking for a fresh YOLO answer covering both commands or
   restoring the earlier YOLO warning (leaving that narrow UX choice to the follow-up), while keeping the retained
   resume command text intact and avoiding asking twice when you already answered the YOLO question yourself with Resume
   turned on. Nothing else from this update needs a follow-up beyond item 1. Leaving this undone was turned down because
   ordinary launcher controls can silently drop a YOLO safety warning on a saved resume command that future Restarts
   will run.
   - _Limits:_ Farhelm still relies on the user's answer about whether an arbitrary command skips safety checks
     (necessary because arbitrary command text cannot be classified reliably). Existing templates saved before these
     checks with bad values remain listed and fail at launch until edited (necessary so users can still export, repair,
     or delete them with Undo). Until the next routine documentation update, the templates and shortcuts documentation
     pages still say a later template wins on every field without noting the YOLO stacking exception (avoidable by
     updating the documentation sooner; small because the app shows the warning directly and a draft release note
     already records this exception for that update).

## Why

1. **Tightening the edit guard for agent-type-only templates (Q7):** In `crates/farhelm-helm/src/agent_requests.rs`
   (lines 3604–3630), `write_template_for_agent` guards against switching an agent template into a command template with
   `old.sets_agent_only_fields() && old.kind.or(old.implied_kind()) == Some(LauncherKind::Agent)`. Verifying the code
   revealed two problems beyond legacy templates: first, creating a placement-only template (`kind: None`) and later
   editing it to add an agent type (`merge_template_fields` does not backfill `kind`) produces a `kind: None`
   agent-type-only template today; second, editing such a template to add only `--resume-command` plus a YOLO answer
   (without `--command`) leaves `kind: None` with a command-only field, which the launcher then refuses on the Agent tab
   even after the user approves the card. Removing the redundant `old.sets_agent_only_fields() &&` conjunct simplifies
   the check by one clause, brings both legacy and placement-then-agent templates into line with `R-4BFBR`
   (`CONTRACT/agent-cli-launch.md`) and the desktop editor's own inference (`implied_kind()`), keeps placement-only
   templates (`implied_kind() == None`) neutral, and preserves repairability of legacy mixed command templates
   (`implied_kind() == Some(Command)`) via `--clear-*`.
2. **Closing the Resume-toggle YOLO bypass in the launcher (Q8):** Commits `d7945b2f2` (#6801), `58ea88627` (#6807),
   `961869dcc` (#6810), and companion `899e908af` (#6809) cleanly unify `check_template_save_values`, add `--clear-*`
   flags (protocol 119 to 120), and preserve YOLO warnings in `apply_template` whenever `Resume` stays enabled (even
   when hidden because no agent is chosen). However, Member B traced a real gap across toggling `Resume` off and back
   on. In `crates/gui/farhelm-gui/src/templates/apply.rs` (line 137), the stacking snapshot sets
   `resume_command: command.resume_on.then(|| command.resume.clone())`. Turning `Resume` off retains `command.resume` in
   memory while omitting it from the snapshot, so applying a start-only template marked `yolo = Some(false)` overwrites
   the earlier YOLO warning with `"No"`. Then `LaunchDraft::choose_command_resume`
   (`crates/gui/farhelm-gui/src/launcher/draft.rs`, lines 1221–1223) sets `self.command.resume_on = on;` without
   revisiting or clearing `self.command.yolo`, silently attaching the retained YOLO resume command to a `"No"` launch
   that future plain Restarts will run. Fixing this in the launcher (for example, tracking whether `"No"` came from a
   template applied while `Resume` was off — or clearing a stale `"No"` to unanswered / restoring the earlier warning —
   while preserving the retained command text and adding a regression test for the full toggle-and-launch sequence) is
   small and local. The docs note about the YOLO exception to "later wins" is already recorded in
   `releasing/changelog.d/template-yolo-stacking.md` for the next docs refresh.

## Where the members differed

- On **Q7**, all three members chose Option B in round 1, but Member B was `unsure` because an older kindless template
  with only an agent type can apply to either tab, making neutral treatment defensible given the approval card. In round
  2, after the chair verified Member A's `--resume-command` breakage and Member B's observation that newly created
  placement-then-agent templates hit the same `kind: None` gap, Member B moved to `confident` (and Member C updated
  `Limits` from `none` to `small` to reflect Member A's delete-and-recreate shortcut cost), yielding a 3–0 confident
  decision. The best argument against changing it is that someone using an older agent-only template on the Command tab
  would have to create a separate command template instead of letting an agent convert it in place.
- On **Q8**, Members A and C picked Option A (confident) in round 1, while Member B picked Option B (confident) after
  tracing the `Resume` toggle-off / start-only `"No"` template / toggle-on sequence. In round 2, after the chair
  verified that sequence in `templates/apply.rs:137` and `launcher/draft.rs:1221–1223`, both Member A and Member C moved
  from Option A to Option B (confident), yielding a 3–0 confident decision. The minor design detail left to the
  follow-up is whether to track and clear only template-derived `"No"` answers (avoiding re-asking users who answered
  manually), clear any `"No"` to unanswered on re-enabling a nonblank retained resume command, or restore the earlier
  YOLO warning directly.

## Members' answers

### Q7: A, first answer

#### As the user

I have an old template that just says "Claude". I ask an agent to make it run a command, and a card shows me the full
result before I approve it. If that works, I'm happy.

I'd be annoyed if I approved an edit and the template then stopped working. That can happen here. If the agent adds only
a resume command, the template no longer applies when I open the launcher normally, on its Agent tab.

#### Decision

Close the gap. An agent can't turn an agent template into a command template by editing it, whatever the template's age.
It's told to delete and recreate it.

#### Why

The brief covers only `--command`, which gives a working command template. With `--resume-command` and a YOLO answer,
the saved template has no launch kind. The launcher then refuses it on the Agent tab, saying the setting belongs to a
command launch.

It also isn't only old templates. If an agent creates a template with just a host or folder and later adds an agent type
by edit, no launch kind is stored today either.

The fix is tiny and makes the code simpler. The check already works out what kind of template it is, then ignores the
answer unless a model or similar is set. Dropping that extra condition fixes both cases. It needs a test for each.

#### What the user would still run into

- **Delete and recreate takes two approvals and drops the template's shortcuts.** Nothing fundamental requires this.
  Supporting real conversion would remove it. It's small, because it's rare, already the rule for other templates, and
  you can reassign a shortcut quickly.

#### Doubts

I read this in the code and didn't run it. Few such templates probably exist.

Option: B Confidence: confident Limits: small

### Q7: A, final answer

#### As the user

I ask an agent to adjust a template that just picks my usual agent. I expect the same rules whether I made it last year
or today. Above all, I don't want to approve an edit and then find that the template no longer applies when I open the
launcher.

#### Decision

Refuse an agent's edit that adds command settings to a template whose existing choices amount to an agent launch,
whatever its age. The agent is told to delete and recreate it. Existing templates keep applying as they do now until
someone changes them.

#### Why

The verified facts settle it. The gap isn't limited to old templates, and adding only a resume command can leave one
that the Agent tab refuses. The fix removes a condition, so the code gets simpler.

Templates that set only a host or folder can still become either kind. Older command templates with stray agent settings
can still be repaired.

#### What the user would still run into

- **Turning such a template into a command template takes a delete and a new one, and its shortcuts must be set again.**
  Nothing fundamental requires it. Allowing real conversions would remove it, but would reopen a settled rule. It's
  small, because it's rare and quick to redo.

#### Doubts

B notes that an old template without a stored kind can serve both tabs, so someone may use one only to declare a
command's agent. They can still use it that way. Only an agent's edit that adds command settings is refused, and the
refusal says what to do.

#### What changed

Nothing in my decision. The chair's check confirms the resume-only case I raised. That's the strongest answer to B's
doubt, since treating these templates as neutral is what lets an approved edit break one.

Option: B Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

I have a shortcut that selects my usual agent. I ask an agent to adjust the template. I wouldn't expect whether it can
turn that shortcut into a command launch to depend on when I first saved it.

I'd also be surprised if an existing template I use on either launcher tab suddenly stopped working there after an
upgrade.

#### Decision

Refuse an agent edit that adds command settings to a template whose existing choices imply an agent launch. Preserve how
older templates apply until someone explicitly changes them.

#### Why

The brief slightly overstates the distinction between old and new templates. An older template without a stored launch
kind applies its agent type to whichever tab is active. The desktop editor nevertheless infers an agent launch when
opening that template. A current agent can also produce a template without a stored kind by adding an agent type to a
destination-only template.

For deciding what an agent may change, I'd use the same inference as the editor and new-template creation. Check the
original choices before merging or clearing fields. Keep genuinely neutral templates available for either purpose, and
keep allowing repairs to existing command templates.

The approval card reduces the risk of a surprise. It doesn't explain why apparently equivalent templates have different
editing rules.

#### What the user would still run into

Someone who used an old template specifically to declare an agent on the Command tab would need to create a separate
command template. Allowing an explicit conversion would remove that inconvenience, but it would reopen the broader
decision against agent-driven conversions.

#### Doubts

The old template really can serve both tabs. Treating it as neutral for editing is defensible, particularly given the
approval card.

Option: B Confidence: unsure Limits: small

### Q7: B, final answer

#### As the user

I ask an agent to add a resume command to a template that selects Claude. I approve the result. Later I apply the
template from the Agent tab, where I normally use it, and Farhelm refuses it.

I'd expect Farhelm to catch that before asking me to approve the edit. I wouldn't expect the result to depend on which
order I originally added the template's settings.

#### Decision

Refuse an agent edit that adds command settings to a template whose existing choices imply an agent launch. Keep
existing templates applying as they do today, and preserve the ability to repair mixed templates.

#### Why

The problem affects templates created today too. An agent can create a folder-only template and later add an agent type
without recording a launch kind.

Adding only a resume command and a YOLO answer then leaves the template without a launch kind. It becomes unusable on
the Agent tab. The approval card shows the resulting choices, but doesn't prevent that failure.

Removing the extra requirement for agent-only fields makes the edit guard simpler. Placement-only templates remain
neutral, and existing command templates with incompatible agent settings remain repairable.

#### What the user would still run into

An intentional conversion requires creating a replacement and arranging its shortcuts. A dedicated conversion operation
could avoid those steps. The inconvenience is small for an occasional change of launch type, and the refused edit leaves
the original intact.

#### Doubts

None.

#### What changed

A's resume-only example resolves my reservation. Older templates genuinely can serve both tabs, but an approved edit can
break their existing ordinary use. The same issue can arise from current creation and editing commands. That warrants a
consistent guard.

Option: B Confidence: confident Limits: small

### Q7: C, first answer

#### As the user

I have a launch template that sets only an agent type—say, Claude—and nothing else. When I apply it, Farhelm switches to
the Agent tab; when I open it in Templates, it shows as an Agent template. If an agent tries to turn it into a Command
template by editing it with `--command`, I expect the same rule to apply whether I created that template last month or
today, not different behavior based on invisible storage history.

#### Decision

Tighten the edit check in a small follow-up so an agent edit cannot add a command to an older template whose implied
launch kind is an agent launch, matching newly created agent-only templates and the general rule against switching
launch kinds.

#### Why

In `crates/farhelm-helm/src/agent_requests.rs:3605`, the guard checks
`old.sets_agent_only_fields() && old.kind.or(old.implied_kind()) == Some(LauncherKind::Agent)`. Removing the redundant
`old.sets_agent_only_fields() &&` conjunct actually simplifies the code by one clause while bringing legacy
agent-type-only templates in line with newly created ones and with `R-4BFBR`—without needing a legacy exception in the
spec.

Placement-only templates still have `implied_kind() == None` and can still gain a command; legacy mixed templates
(`command` plus stray agent fields) still have `implied_kind() == Some(Command)` and remain repairable with `--clear-*`;
and valid agent-launch edits on legacy agent-only templates are unaffected. Because a template with only an agent type
contains no hidden command text, deleting and recreating it to make a command template loses nothing.

#### What the user would still run into

None.

#### Doubts

Because this only affects older templates containing nothing but an agent type, and the approval card still displays the
full resulting command template before saving, Option A is also defensible if the maintainer prefers not to spend even a
tiny PR on a legacy-only edge case.

Option: B Confidence: confident Limits: none

### Q7: C, final answer

#### As the user

I have a template that sets only an agent type—whether I saved it in an older Farhelm or built it today by adding an
agent type to a host-or-folder template. It behaves as an Agent template in the editor and launcher. If an agent tries
to edit it with a custom command or resume command, I expect the same rule as any other Agent template—and I definitely
don't want an approved edit with only a resume command to leave me with a broken template that the Agent tab refuses.

#### Decision

Tighten the edit check in a small follow-up so an agent edit cannot add command fields to any template whose existing
choices imply an agent launch, matching newly created agent-only templates and the rule against switching launch kinds.

#### Why

This isn't just a legacy quirk. As verified in `agent_requests.rs`, creating a placement-only template (`kind: None`)
and later editing it to add an agent type produces a `kind: None` agent-type-only template today; adding
`--resume-command` plus a YOLO answer then leaves `kind: None` with command fields, which the launcher refuses on the
Agent tab.

Removing the redundant `old.sets_agent_only_fields() &&` conjunct in `agent_requests.rs:3605` actually simplifies the
code while fixing both legacy and placement-then-agent templates to obey `R-4BFBR` uniformly. Placement-only templates
still have `implied_kind() == None` and can still gain command fields; legacy mixed templates still have
`implied_kind() == Some(Command)` and remain repairable with `--clear-*`; and valid agent-launch edits are unaffected.

#### What the user would still run into

Converting an agent-type-only template into a command template via an agent requires deleting and recreating it, which
takes two approvals and drops any shortcut bindings. Nothing fundamental requires this—allowing explicit conversion
would remove it—but it is already the standard rule for every other template and shortcuts are quick to reassign.

#### Doubts

None.

#### What changed

Held Option B with `confident`, and updated `Limits` from `none` to `small` to reflect A's valid point that
delete-and-recreate costs two approvals and drops shortcuts. The verified facts that newly created placement-then-agent
templates hit the same gap and that `--resume-command` leaves an unusable template make Option B even more clear-cut.

Option: B Confidence: confident Limits: small

### Q8: A, first answer

#### As the user

I save a template with a mistyped folder and hear about it right away. I stack two templates and still see the YOLO
warning if either command skips safety checks. An agent's bad edit is sent back to it before I'm asked to approve
anything. All of that is what I'd expect.

An older agent session may have a template write refused once, because it now has to say whether a resume command is
YOLO. The message tells it what to add, so I'd hardly notice.

#### Decision

Nothing else needs to happen beyond Q7.

#### Why

The three changes fit together, and the landing review found no bugs. Old templates still open, export, repair and
delete. The new refusals name the exact option to use.

The docs still say that a later template wins on every field, and the YOLO answer is now an exception. The general
sentence is still a fair description. The release note and the product rules both carry the exception, and the next docs
refresh reads both. The app also shows the warning itself, so nobody depends on the docs for safety.

#### What the user would still run into

- **Templates saved earlier with a mistake still fail when used, until edited.** Nothing fundamental requires this.
  Marking them in the list would remove it. It's small, because the failure gives its reason and one edit repairs it.
  The maintainer accepted the same limit before.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q8: A, final answer

#### As the user

I have a resume command that skips safety checks, marked YOLO. I turn **Resume** off to try something else, and apply a
template with a safe start command marked "not YOLO". Later I turn **Resume** back on. My old command returns, but the
launcher now says "not YOLO".

I might not notice. Later I press **Restart**, and the agent runs without safety checks although I was told otherwise.
I'd want to be asked again.

#### Decision

When turning **Resume** back on restores a command that the current "not YOLO" answer never covered, ask again before
launching. An answer the user gives by hand still covers both commands and isn't asked for twice.

#### Why

This plan exists so that an answer about one command can't speak for another. Here it still can. The plan already counts
a resume command that is hidden because no agent is chosen, so leaving out one that is switched off is a gap in the same
rule.

The sequence is unusual, but the result is a wrong safety label on a saved session, and plain **Restart** later runs
that command without another check. The fix should be small: remember that the answer came from a template applied while
**Resume** was off, and clear it when the command returns. It needs a test for this sequence.

The docs wording still needs no separate task.

#### What the user would still run into

- **Farhelm relies on the user's answer about what a command does.** This is necessary, because it can't work that out
  from arbitrary command text.

#### Doubts

Clearing the answer every time **Resume** is turned on would be simpler, but would ask people who already answered by
hand. I'd avoid that.

#### What changed

I moved from A to B. I had checked how templates stack, but not what happens when **Resume** is turned off and on
between them. B found a real sequence, and the code I read agrees with it. A wrong safety label deserves attention even
when it's rare.

Option: B Confidence: confident Limits: necessary

### Q8: B, first answer

#### As the user

I apply a template with a resume command that bypasses safety checks. I turn Resume off while trying another start
command, apply a start-only template marked “No” for YOLO, then turn Resume back on.

My original resume command comes back. The launcher still says “No”. I'd expect its warning to come back too, or at
least to be asked again before launching.

#### Decision

Fix the case where turning Resume back on restores a command that the current safety answer didn't cover. Preserve its
earlier warning or require a fresh answer for both commands, and make that scope clear beside the launcher's YOLO
choice.

#### Why

The stacking rule works when Resume remains enabled, including when the command is hidden because no agent type is
selected. Turning Resume off is different.

The launcher retains the text, but `templates/apply.rs` leaves it out of the snapshot when `resume_on` is false. A
start-only replacement can therefore replace the earlier YOLO answer with No. `LaunchDraft::choose_command_resume` then
restores the command by changing only the switch. The outgoing launch uses that command and the current No.

This matters because a later plain Restart can run the saved resume command. I'd cover this sequence alongside the
existing stacking tests. The two website guides also need the stacking exception at their next refresh.

#### What the user would still run into

Farhelm must rely on the user's answer about what the commands do. It cannot generally determine that from arbitrary
command text. A fresh question when coverage is uncertain is appropriate.

#### Doubts

None about the sequence. Tracking the earlier warning precisely versus asking again is an implementation tradeoff.

Option: B Confidence: confident Limits: necessary

### Q8: B, final answer

#### As the user

I apply a template whose resume command bypasses safety checks. I turn Resume off while trying a different start
command, then apply a start-only template marked “No” for YOLO.

When I turn Resume back on, my original resume command returns. Farhelm still says “No”. I'd expect the warning to
return too, or to be asked again about both commands.

#### Decision

Fix the launcher so restoring a retained resume command cannot silently reuse a “No” that covered only the replacement
start command. Restore the earlier warning or require a fresh answer covering both commands.

#### Why

The shared stacking rule handles a retained resume command correctly while Resume remains enabled. Turning the switch
off removes the command from the snapshot used for stacking, although the launcher keeps its text.

A replacement start command can therefore establish a new No. Turning Resume back on restores the old command without
reconsidering that answer. The resulting launch saves both commands with No, and a later plain Restart can run the
resume command.

This deserves a regression test covering the complete sequence, including the resulting launch request. The fix should
preserve the user's retained command text.

The documentation exception to “later wins” can wait for the normal refresh.

#### What the user would still run into

Farhelm must rely on the user's declaration about whether an arbitrary command bypasses safety checks. When an earlier
answer doesn't cover both commands, asking again is appropriate.

#### Doubts

None about the need to fix it.

#### What changed

A and C describe the stacking behavior correctly for commands included in the comparison. The chair confirmed the
separate switch-off and switch-on sequence. That sequence defeats the safety improvement through ordinary launcher
controls, so I retain my recommendation.

Option: B Confidence: confident Limits: necessary

### Q8: C, first answer

#### As the user

When I save a launch template—in the Templates editor, through Save as template, or via an agent—Farhelm catches
impossible agent settings, wrong-agent models, spaces in model IDs, and relative folders right away with clear fixes,
while letting me keep, export, repair, or undo-delete older templates. Stacking templates keeps YOLO warnings intact and
asks again rather than silently reusing a "not YOLO" answer for a newly added command.

#### Decision

Nothing else needs to happen for this plan beyond Q7.

#### Why

Checking all three commits (`d7945b2f2`, `58ea88627`, `961869dcc`) and the companion atomic-rename commit (`899e908af`)
shows one shared save validator (`check_template_save_values`), clean separation from the permissive export/import and
Undo-delete shape checks, consistent YOLO stacking in `apply_template` with explicit CLI flag override applied after
custom-agent refusal, clear-flag protocol bump (119 to 120) with clap conflicts, and updated agent manual/help text. The
one docs leftover—qualifying "later wins" with the YOLO exception on the templates and shortcuts guides—is already
recorded in `releasing/changelog.d/template-yolo-stacking.md` for the next docs refresh.

#### What the user would still run into

Until the next docs refresh, the launch templates and keyboard shortcuts docs still state "later wins" without noting
the YOLO stacking exception (avoidable only when the docs refresh runs, minor). While the desktop app has not yet loaded
the model catalog, it saves a model or effort it cannot check against other agents yet, and applying the template
catches it later (necessary until the catalog loads). Existing templates stored before these checks remain listed and
fail at launch until repaired (necessary to keep them exportable, repairable, and deletable with Undo).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q8: C, final answer

#### As the user

I apply a template whose resume command bypasses safety checks. While trying a different start command, I switch
**Resume** off, apply a start-only template marked "not YOLO", and then switch **Resume** back on. My original YOLO
resume command comes back into the launch, but the launcher still says "not YOLO" and starts the session without warning
me—and every future plain Restart will run that resume command. I expect Farhelm to preserve the warning or make me
answer again whenever turning **Resume** back on restores a command the current "not YOLO" didn't cover.

#### Decision

Plan a small follow-up to close the resume-toggle YOLO bypass in the launcher so turning **Resume** back on with a
retained command never leaves a stale "not YOLO" answer in place; require a fresh YOLO answer (or keep the earlier
warning) whenever the restored resume command wasn't covered. Nothing else from this plan needs follow-up beyond Q7.

#### Why

B found a real safety-boundary hole in the exact YOLO stacking behavior this plan aimed to fix. In
`templates/apply.rs:137`, the launcher snapshot sets
`resume_command: command.resume_on.then(|| command.resume.clone())`. When the user toggles **Resume** off, the launcher
retains `command.resume` in memory, but `apply.rs` omits it from the snapshot, so a start-only template marked
`yolo = Some(false)` overwrites the earlier YOLO warning with `"No"`. Then `LaunchDraft::choose_command_resume`
(`draft.rs:1221`) flips `self.command.resume_on = true` without revisiting `self.command.yolo`, silently attaching the
old YOLO resume command to a `"No"` launch (and saving it for future plain Restarts).

Closing this—for instance, clearing a `"No"` answer to unanswered when re-enabling a nonblank retained resume command,
or accounting for retained resume text across the toggle—is small, local to the launcher, and eliminates a silent
safety-warning drop. The remaining docs note about the YOLO exception is already captured in
`releasing/changelog.d/template-yolo-stacking.md` for the next docs refresh.

#### What the user would still run into

Farhelm still relies on the user's YOLO answer rather than trying to infer whether arbitrary shell text bypasses safety
checks (necessary: arbitrary commands cannot be classified reliably). Until the next docs refresh, the templates and
shortcuts guides still state "later wins" without noting the YOLO exception, and templates saved with bad values before
these checks stay listed until edited (both avoidable and small).

#### Doubts

Whether to clear `"No"` to unanswered on re-enabling any nonblank retained resume command (which also catches manual
toggle-off / answer-"No" / toggle-on) or preserve the prior YOLO warning specifically is a minor design detail for the
follow-up.

#### What changed

Changed from Option A to Option B. Member B's verified trace through `templates/apply.rs:137` and
`launcher/draft.rs:1221` demonstrates a concrete YOLO-warning bypass via toggling **Resume** off, applying a start-only
`"No"` template, and toggling **Resume** back on—a direct gap in the safety guarantee this plan shipped that I missed in
round 1.

Option: B Confidence: confident Limits: small
