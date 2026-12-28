# What should Undo bring back after a permission warning?

- Outcome: deadlocked
- Reserved: yes, Undo can discard writing
- Asked by: landed-plan review of warn-on-command-tab-escalation
- Commit: 95537137245ec8a82a43cd918d4ca07fcdf79efc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Should Undo bring back an unanswered Restart setup question? What if I typed after switching agents?

## As the user

I switch from Grok to another agent, start writing, then click Undo on the permissions warning. My setup question is
gone and my new words can disappear too.

## Decision

**Restart setup (confident)** Restore only unanswered or pending Grok and Antigravity setup offers after search,
template or agent changes. Recheck the setting when the tab becomes visible. A brief wait avoids repeating a cancelled
or settled question.

**Writing after the switch (deadlocked)** A would keep new text in fields the switch left alone, losing later edits to
template replacements. B would confirm before losing writing, adding a step. C would keep immediate whole-form Undo,
which can erase new writing. That loss is avoidable and matters.

## Why

Undo should bring back a choice still owed. New text is harder because restoring a template’s predecessor can conflict
with keeping edits to the template.

## Where the members differed

A and C favored a direct setup fix and B initially wanted a plan. They converged on rechecking outstanding offers. A
moved from whole-form Undo to partial preservation. A and B chose the same letter but different behavior. C opposed
adding a question to a short-lived warning.

## Members' answers

### Q5: A, first answer

#### As the user

I pick Grok, and New asks whether to set up Restart for it. I switch to OpenCode, see the YOLO warning and press Undo.
Grok is back but the question is gone. I launch, and later learn that Restart can't resume this conversation. I'd expect
Undo to bring back everything I was looking at.

#### Decision

Fix it now. When Undo brings back an agent that offers this setup, Farhelm should check the setting again, as if you had
just picked that agent. If you were on Command, it should check when you return to Agent.

#### Why

- **Undo promises the earlier form:** it already does this after a search from Command. Users can't guess why a template
  or an agent button differs.
- **The harm is modest:** a running session can still show a setup hint, and the question returns next time. That alone
  wouldn't justify a large fix.
- **The fix is small:** reuse the check that runs when you pick an agent. It asks nothing if setup is on or you chose
  "Don't ask again". It could replace the special case added for search, so the launcher needn't remember which question
  was open.
- **Tests:** cover the agent button and a template applied from either tab.

#### What the user would still run into

If you closed the question without answering, Undo can ask again. Nothing fundamental requires this, but picking Grok
again does the same, so it wouldn't bother a typical user. Avoiding it means remembering closed questions.

#### Doubts

I confirmed this by reading the code, not by running it. The setup check must not take the keyboard from someone who has
already started typing.

Option: B Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I pick Grok, and New asks whether to set up Restart. Before answering I try OpenCode, see the YOLO warning and press
Undo. Grok returns without its question. I expect the question back, because I never dealt with it. If I had already
cancelled it, I wouldn't want it to return.

#### Decision

Fix it now. Undo should bring back a Restart setup question that was still open or still being checked, whichever way
you changed agents. It shouldn't bring back one you cancelled or turned off.

#### Why

- **Undo promises the earlier form:** an open question was part of it. Search from Command already restores it, so
  losing it after a template or an agent button is inconsistent.
- **Cancel should count:** switching tabs already brings back only an unanswered question, not a cancelled one. Undo
  should follow the same rule.
- **Safety:** Farhelm should check the setting again. It must not reuse an old reply, restart a waiting launch or turn
  setup on by itself.
- **Scheduling:** the behavior is settled and the fix is small. It should note the open question before the change
  clears it, replacing the special case for search. Tests should cover the agent button, templates from both tabs, and a
  cancelled question. It doesn't need its own plan.

#### What the user would still run into

The question can take a moment to return, or stay away if the setting changed meanwhile. Necessary, because Farhelm has
to check the current setting.

#### Doubts

The harm is modest, since the running session can still show a setup hint. I read the code and didn't run it.

#### What changed

I had proposed checking again whenever Undo restored such an agent. That would bring back a question the user had
cancelled, which tab switching deliberately avoids. Members B and C were right to limit it to unanswered questions. I
still prefer B because this is a small correction.

Option: B Confidence: confident Limits: necessary

### Q5: B, first answer

#### As the user

I pick Grok and Farhelm asks whether to set up Restart. Before deciding, I try an OpenCode template, see the permission
warning and undo it. Grok comes back, but its question has disappeared.

I might assume Restart was already set up. I could do substantial work before discovering Farhelm hasn't learned which
conversation to resume.

#### Decision

Undo should restore the opportunity to answer an outstanding Restart setup question, whether I switched agents directly,
through search or with a template. Check the current setting again when the restored agent becomes visible.

#### Why

Undo shouldn't silently make a decision I left unanswered. Launching without setup is supported, but it's a choice
Farhelm explicitly offered me.

Current main preserves an unanswered offer for certain search changes from Command. A template can discard it before the
warning records it, and a switch on Agent can lose it even without changing tabs.

Use one rule for recording unanswered offers before any reversible change. Apply it to Grok Build and Antigravity's
terminal version, on both tabs, including a setting check still in progress. Restore only the need to check again. Never
revive an old reply, pending launch or permission to install hooks.

This is a modest follow-up. It needs careful coverage of tab changes, dismissal, changed settings and delayed replies.

#### What the user would still run into

The question may take a moment to return while Farhelm checks the setting. That check is necessary because the setting
may have changed. If setup is now enabled or I dismissed the offer, it should stay gone.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q5: B, final answer

#### As the user

I leave Grok's Restart setup question unanswered, try OpenCode, then undo the switch. I'd expect the question to return
with Grok. If I'd already closed the question deliberately, I'd be irritated to have Undo reopen it.

#### Decision

Fix Undo now for both Grok and Antigravity. Recheck only setup offers that were unanswered or still being checked before
the switch, when their restored tab becomes visible. Respect earlier dismissals and current settings.

#### Why

Undo should restore the decision I had left outstanding. Treating every restored agent as a fresh selection can
introduce a question that wasn't there before.

The launcher already distinguishes an outstanding offer from a closed one when switching tabs. It also remembers a
hidden offer for certain search changes. Extend that existing mechanism to capture outstanding offers on either tab
before direct agent changes and template application retire them. Restore their identities on Undo and make a fresh
check for the visible tab.

This is a small correction to the existing restoration behavior. It doesn't require another launch workflow or
preserving old replies. Cover both tabs, pending checks, previously closed questions and changed settings.

#### What the user would still run into

The question can take a moment to return because its setting needs checking again. An old reply cannot safely establish
the current choice or authorize a launch.

#### Doubts

None.

#### What changed

C persuaded me that the existing mechanism makes this sufficiently localized to fix now. A's simpler approach would
reopen some deliberately closed questions. The launcher already has enough information to avoid that.

Option: B Confidence: confident Limits: necessary

### Q5: C, first answer

#### As the user

I choose Grok (or Antigravity) on the Agent tab, and Farhelm asks "Set up Restart for Grok?" because I haven't enabled
or dismissed automatic hooks yet. Before I answer, I either switch to Command and apply a template that picks OpenCode,
or pick OpenCode right on the Agent tab. The red permission warning appears and I click Undo to return to what I had.
Grok comes back, but its unanswered Restart setup question is gone, so I can launch without seeing it again—even though
undoing a _search_ pick from Command does bring the question back.

#### Decision

Fix this now so Undo on a permission warning consistently restores any unanswered Restart setup question for Grok or
Antigravity, whether the undone change came from search, a template, or an agent switch on either tab.

#### Why

On impact alone, launching without hooks is the safer default (no agent config is edited) and the session-level reminder
band still appears later, so this wouldn't justify new machinery. What makes fixing it now right is that `#7105` already
added a one-path special case (`EscalationBanner::parked_agent`) that only snapshots `hook_offer_on_return[Agent]` for
Command-tab search. Templates clear `hook_offer_on_return` in `changed()` before `follow_escalation`, Agent-tab switches
drop the live `hook_question` without recording it, and `recheck_hook_on_return` skips rechecking when
`tab == previous`.

Replacing `parked_agent` with a two-tab snapshot of unanswered offers (combining `hook_offer_on_return` and any active
unanswered `hook_question`) taken before `changed()` in both hand edits and `apply_now`, then restoring both slots and
rechecking the active tab on Undo, is ~15–20 lines and cleaner than the special case. It needs no separate plan (C).

#### What the user would still run into

- If automatic hook setup was enabled or dismissed elsewhere before you click Undo, rechecking respects the updated
  setting and skips asking again; that is necessary.
- Any reply from the earlier setup check before Undo stays retired so it cannot start a launch on its own; that is also
  necessary.

#### Doubts

Because launching without hooks is harmless and the session hint still offers setup afterward, leaving this alone (A) is
reasonable if you want zero extra work; the fix is small enough and cleans up an existing half-fix, so B is better.

Option: B Confidence: confident Limits: necessary

### Q5: C, final answer

#### As the user

I pick Grok (or Antigravity) on the Agent tab, and Farhelm asks "Set up Restart for Grok?" because automatic hooks
aren't enabled or dismissed yet. Before answering, I apply an OpenCode template from Command or click OpenCode on Agent,
see the red YOLO warning, and click Undo. Grok comes back without its unanswered question, even though undoing a search
pick from Command restores it. Conversely, if I had already closed that question with Cancel before switching away, I
wouldn't want Undo to pop it back up.

#### Decision

Fix this now so Undo on a permission warning restores only an unanswered or in-progress Restart setup question for Grok
or Antigravity—across search, templates, and direct agent switches on either tab—and rechecks the current setting once
that tab is visible. If you already answered, dismissed ("Don't ask again"), or cancelled the question before switching
away, Undo leaves it closed.

#### Why

**Product choice:** Recheck only an unanswered or pending offer, not every restored Grok/Antigravity selection. Checking
every restored selection would reopen a question the user explicitly closed with Cancel (`starts_on_cancel()` leaves the
setting untouched) or introduce one where a recent setup or template never asked. Rechecking the live setting only for
an unanswered or pending offer ensures "Don't ask again" or an external Settings change stays respected while never
reviving an old reply or pending launch.

**Scheduling:** Fix now (B) rather than a separate plan (C). The behavior is settled and `#7105` already introduced the
one-path `EscalationBanner::parked_agent` hack, `hook_offer_on_return`, and test scaffolding in `escalation_tests.rs`.
Replacing `parked_agent` with a two-tab snapshot captured before `changed()` in both `follow_edit_escalation` and
`apply_now`, then restoring both slots and rechecking the active tab on Undo, is ~15–20 lines and cleaner than what
landed.

#### What the user would still run into

- Rechecking the setting after Undo takes a brief read and stays quiet if hooks were enabled or dismissed elsewhere
  meanwhile; any old in-flight reply stays retired. Both are necessary.

#### Doubts

None.

#### What changed

Held Option B (`confident`, `necessary`) and sharpened both distinctions. Against Member A's "always recheck", tracking
only unanswered/pending offers avoids re-nagging someone who explicitly pressed Cancel (or restored a non-prompted
prefill). Against Member B's Option C, generalizing `#7105`'s existing `parked_agent` field in place is too small and
well-bounded to justify a separate plan.

Option: B Confidence: confident Limits: necessary

### Q6: A, first answer

#### As the user

I'm on Command, search for OpenCode and pick it. A red warning says permissions went from Guarded to YOLO. Undo takes me
back to my command with everything intact. If I ignore the warning, it goes away, but the form still shows YOLO.

#### Decision

Nothing more is needed beyond the Undo fix in Q5.

#### Why

- **All search picks are covered:** agents, listed models and models from past launches use the same comparison and
  warning.
- **No needless warnings:** picking a model for the same agent, or choosing a permission yourself, stays quiet.
- **Nearby changes were checked:** the landing compared this with two other launcher changes and found no conflict. The
  full desktop interface tests passed on the combined code.
- **The leftover style warnings** are older, and no user would see them.

#### What the user would still run into

The Undo offer lasts about eight seconds, though it pauses while you point at it or focus it. Nothing fundamental sets
that length. It wouldn't bother a typical user, because the mode stays visible and can be changed by hand. Keeping the
offer longer would mean a lasting banner or a separate undo history.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I pick OpenCode from search, paste a first message, notice the YOLO warning and press Undo. I want the switch reversed
and my message kept. If a template replaced a message I had already written, I want the opposite: Undo should bring my
original message back.

#### Decision

Plan a follow-up. Undo should reverse what the switch changed and leave alone a first message, title or command line
that the switch didn't touch. If a template replaced one of those texts, Undo should restore the earlier text, as it
does now.

#### Why

- **One rule covers the hard cases:** if the switch left a text alone, Undo leaves it alone too. If the switch replaced
  it, Undo puts the old one back.
- **When you return to Command:** the first message stays with the Agent tab, where you'll find it when you go back.
  Farhelm already keeps a message that way when you change tabs.
- **Better than asking:** a confirmation offers my old agent or my new message, when I want both. It also adds a
  question to a warning that is timing out.
- **Better than leaving it:** Undo says it reverts "your settings", then silently erases a message. The warning lasts
  about eight seconds, which is enough to paste one. Member C is right that a paste is usually recoverable, but typed
  corrections aren't.
- **Cost:** modest. Farhelm must note which texts the switch replaced. The written rule and the test that expects a
  later title to disappear would change. Agent, permission, folder and flag settings still go back together.

#### What the user would still run into

- If a template supplied the message and you edited it, Undo discards those edits with the template's text. Nothing
  fundamental requires this. It should be uncommon, but it is still something you wrote. Avoiding it means asking first
  or keeping both versions.
- After Undo returns you to Command, the kept message isn't visible until you open Agent. Nothing fundamental requires
  that, and it wouldn't bother a typical user. A short note could say so.

#### Doubts

Restoring the whole form is deliberate and tested, and the window is short. A sensible person could keep it as it is.

#### What changed

The chair's template case exposed a flaw in my last answer. Keeping the newest text there could have lost a longer
message written before the template. I now restore that earlier message. Member C's objection about returning to Command
doesn't rule this out, because the message can stay with Agent.

Option: C Confidence: unsure Limits: avoidable

### Q6: B, first answer

#### As the user

From Command I search for an OpenCode model. The launcher switches to Agent and warns me about YOLO. I paste a detailed
initial prompt, then decide I want my earlier setup after all and click Undo.

I expect my previous command and agent choices back. I wouldn't expect the permission warning's Undo button to silently
erase the prompt I just wrote.

#### Decision

Keep the new search warning and whole-form restoration. If Undo would discard writing entered since the switch, tell me
what would be lost and let me cancel before restoring the earlier form.

#### Why

The reported search correction is sound. Current main compares against the retained Agent permissions for agent, catalog
model and past model picks. Dismiss keeps the new choice. Undo restores the earlier command and resume text.

There is a separate consequence to restoring the entire form. The banner remains available through subsequent edits, and
Undo replaces those edits, including a changed initial prompt. Restoring the field also clears its ordinary editing
history. Existing tests deliberately establish this behavior for later edits.

A targeted check for intervening writing would preserve immediate Undo in the usual case. It costs more than changing
the tooltip, but avoids losing work without requiring persistent draft storage or merging incompatible agent settings.
Apply it to the shared permission warning, including template changes.

The reported unrelated style warnings need no product follow-up.

#### What the user would still run into

Undo after editing would occasionally require confirmation. Removing that interruption safely would require retaining a
recoverable copy of the displaced writing. I prefer the simpler confirmation for this short-lived warning.

#### Doubts

The whole-form rollback is intentional. Whether its current wording adequately communicates the loss of subsequent edits
is a judgment call.

Option: C Confidence: unsure Limits: small

### Q6: B, final answer

#### As the user

I apply a template that replaces my original prompt, then edit the replacement before noticing the YOLO warning. I want
to go back. I might want my original prompt, or I might want the revised one. I'd be unhappy if Farhelm silently chose
which one to throw away.

#### Decision

Keep whole-form Undo. When it would discard subsequent writing, explain which fields would be restored and let me cancel
or proceed. Keep immediate Undo when there's no intervening writing to lose.

#### Why

An automatic merge has no generally correct answer. If the old tab was Command, preserving an Agent prompt could leave
unexpected instructions waiting behind it. If a template replaced a prompt, preserving its edited replacement could
prevent Undo from recovering the original.

The existing tests deliberately establish whole-form restoration. Preserve that contract, including restoration of
hidden fields and their editing restrictions.

A focused follow-up should detect intervening text edits that restoration would discard, including commands, prompts and
other editable fields. Pause the banner's expiry while the user decides. Cancel keeps the current form and the
opportunity to copy the writing. Confirm restores the earlier form exactly.

This costs more than a tooltip change but considerably less than merging incompatible drafts or maintaining a second
history.

#### What the user would still run into

Someone wanting the original setup and newer writing together may need to cancel, copy the text and undo afterward.
Preserving both automatically would require retaining competing versions and deciding where each belongs.

#### Doubts

The short warning lifetime makes the frequency uncertain. The potential loss of original writing still warrants
protection.

#### What changed

A convinced me that preserving later writing deserves serious consideration. C's template example shows why
automatically retaining it can defeat Undo itself. Together they strengthen the case for an explicit choice.

Option: C Confidence: unsure Limits: avoidable

### Q6: C, first answer

#### As the user

When I'm on the Command tab with a Guarded agent saved on the Agent tab and I use search to pick a YOLO agent or one of
its models, Farhelm shows the red permission warning naming both modes. Dismiss keeps the new agent; Undo returns me to
the Command tab with my command, resume text, and earlier agent choices intact. Picking a model for the same agent or
choosing a permission directly raises no false warning.

#### Decision

Leave the Command-tab search escalation work as landed, apart from the Undo setup-question fix in Q5.

#### Why

Cross-agent and model picks from Command, same-agent model picks, direct permission picks, full Undo restoration, and
interactions with template sequences (`#7113`) and folder checks (`#7102`) are all covered by automated tests and
independent landing reviews. The only other items noted in the report are three pre-existing, unrelated Rust style
warnings (`large_enum_variant`, `err_expect`, and `cloned_ref_to_slice_refs`) and skipping live-host, Mac, and
end-to-end runs where simulated-host unit tests already cover this GUI logic. None of those affects users or warrants a
follow-up here.

#### What the user would still run into

None.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q6: C, final answer

#### As the user

From Command, I search for OpenCode and get the red YOLO warning banner. If I ignore it and start writing a long first
message, the banner disappears on its own after about eight seconds. If I do press Undo within those eight seconds to
get back my earlier setup—or to undo a template that changed both my agent and my message—I expect Undo to cleanly put
the form back to how it was before, and if I instead want to switch agents while keeping my message, picking another
agent already keeps it.

#### Decision

Keep whole-draft Undo as landed, apart from the Restart setup fix in Q5. Do not preserve later text edits across Undo or
add a confirmation dialog onto the eight-second warning banner.

#### Why

**Preserving later edits (Member A)** breaks down in both edge cases:

- **Old tab was Command:** Command shows no initial-prompt field (`R-RCSSY`), so preserving a prompt typed on Agent
  silently hides it off-screen on the dormant Agent tab rather than sending or showing it.
- **Template replaced an earlier prompt:** If the user had a prompt before applying an escalating template, tweaked the
  template's replacement, and pressed Undo, preserving the later edit silently destroys their original pre-template
  prompt and conflicts with `R-VBMRS` hidden-character lock restoration
  (`permission_undo_restores_the_prompt_and_wrapper_locks`).

**Confirming Undo on later edits (Member B)** keeps whole-draft restoration intact, but adds a confirmation state
machine and timer-pause interaction onto an eight-second auto-expiring safety Undo button, and must change `R-2456G` and
existing tests. Because the eight-second timer (`SHOWS_FOR`) runs down as soon as focus enters a text field (unless the
pointer stays parked on the banner), long newly typed prompts outlive the banner and pasted text stays on the
clipboard—leaving only short bursts typed inside eight seconds, a narrow window echoing the maintainer's Dec 26
`recover-unsent-writing` caution against heavy machinery for rare coincidences.

#### What the user would still run into

- Text freshly typed (or edited after pasting) inside the banner's eight-second window—or while hovering the banner and
  tabbing to a field—is discarded without warning and without text-field undo recovery when clicking Undo, whose tooltip
  only says "Revert to your settings from before this change". Avoiding this requires Member B's targeted confirmation
  before discarding post-switch text edits. Because it can discard user-written text, this is flagged as avoidable for a
  human decision.
- The Undo banner expires after about eight seconds unless hovered or focused (small; permissions remain visible and
  editable).

#### Doubts

A sensible person who prioritizes "never silently discard typed text" even inside an eight-second window could
reasonably choose Member B's targeted confirmation (Option C) over leaving whole-draft Undo as landed.

#### What changed

Held Option A and `Limits: avoidable`, but lowered `Confidence` from `confident` to `unsure`. Member A's
partial-preservation proposal fails cleanly when returning to Command or undoing a template-replaced prompt, so the real
choice is between Option A (whole-draft Undo as landed) and Member B's targeted confirmation (Option C). Given the
maintainer's prior emphasis on not silently losing typed text alongside their caution against over-engineering rare
cases, this is a genuine judgment call best settled by a person.

Option: A Confidence: unsure Limits: avoidable
