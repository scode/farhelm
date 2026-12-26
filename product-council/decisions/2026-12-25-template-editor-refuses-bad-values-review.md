# Follow-ups after refusing invalid values in the template editor

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of template-editor-refuses-bad-values
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

The template editor and Save as template now refuse settings an agent type does not support (such as setting a model for
Grok Build) and invalid GitHub repositories, new template names reject slashes while older templates with slashes can be
edited and deleted with Undo, held Cmd+X repeats in launcher text fields no longer trigger a quick-launch shortcut
sequence, and screen readers now hear template hints and Settings loading status messages. Three follow-up questions
came out of reviewing what landed:

1. **Agent template create and edit commands accepting unsupported settings:** When an agent running inside Farhelm uses
   Farhelm's template create or edit command, Farhelm still accepts settings the template's agent type does not offer
   (such as a model for Grok Build, or leftover model, effort, approval, or initial-prompt settings after switching the
   template's agent type), producing a template whose every launch is refused until fixed by hand. Should Farhelm leave
   agent template commands as they are, plan a follow-up so they apply the same per-agent checks as the desktop editor,
   or fix it directly in a small patch?
2. **Verifying the held Cmd+X fix on a real Mac:** On macOS, pressing Cmd+X with nothing selected starts a quick-launch
   shortcut sequence. Holding Cmd+X on selected text in a New session text field used to cut the selection and then
   start that sequence once the selection became empty. Farhelm now ignores repeated Cut shortcuts while a key is held,
   but the change has never been tried on a real Mac, and the automated test on Linux does not press a real Cmd+X
   shortcut—it only checks that Cut ignores a held-key state set separately. Should Farhelm leave it as is, ask for a
   quick manual check on a real Mac and only plan a code follow-up if it fails, or plan a follow-up to verify macOS
   repeat handling and tighten the automated test?
3. **Anything else needed now that this has landed:** Does anything else in what landed—or closely related template-save
   checks—need a fix or follow-up?

## As the user

1. I ask an agent running in Farhelm to change a template I use every morning from Claude to Codex, or to Grok Build.
   Farhelm shows an approval card with no warning, I allow it, and the agent says the edit succeeded. Days later, I
   trigger the template and every launch is refused because the old model or approval setting does not fit the new
   agent. I want Farhelm to tell the agent right away—before asking me to approve a broken edit—so the agent can fix or
   clear the incompatible fields on the spot.
2. On my Mac, I select text in a New session field, hold Cmd+X a fraction of a second too long, and start typing its
   replacement. Before this fix, a quick-launch shortcut sequence started as soon as the selection vanished and
   swallowed my next words until I noticed and hit Escape. It is recoverable rather than silent harm, so I want a quick
   sanity check that the Mac-only fix really works on macOS without spending engineering work unless it fails.
3. I edit a Codex template in the desktop editor, switch its agent to Claude, and fix the approvals setting the editor
   flags. Because the editor caught that mistake, I expect it to catch other impossible settings too—yet it still saves
   the old Codex model, a model ID containing spaces like `Opus 5`, or a relative folder like `projects/app`, all of
   which fail every time I try to launch the template.

## Decision

1. **Agent template create and edit commands — confident:** Plan a follow-up so agent template create and edit commands
   refuse any setting the template's agent type does not offer (model, effort, approvals, and initial prompt) before
   showing an approval card to the user, naming the incompatible fields and giving the agent a way to clear leftover
   fields deliberately when editing rather than silently dropping user choices. Partial templates that deliberately
   leave the agent type unset stay allowed. A quick narrow patch was turned down because agent edits currently cannot
   clear some fields (such as a saved initial prompt), so adding a bare refusal without clearing options could leave an
   agent stuck.
   - _Limits:_ A partial template without an agent type can still fail when combined with another partial template, and
     a model can be withdrawn later (necessary, because Farhelm cannot know future combinations or provider changes at
     save time). Templates already saved with incompatible choices still fail at launch until edited (avoidable by
     flagging broken templates in the template list; small because launch refusal names the problem field and the editor
     lets the user repair it).
2. **Manual Mac check on held Cmd+X — tentative (recommended):** Do a quick manual check on a real Mac—select text in a
   New session text field, hold Cmd+X slightly too long, confirm the text cuts once and further typing stays in the
   field, and confirm a fresh Cmd+X with nothing selected still starts a quick-launch sequence—and plan a code follow-up
   only if it fails. Planning automated test work now was turned down because Linux test runs cannot exercise native
   macOS shortcut delivery anyway, and reading the macOS handling already confirms the expected order.
   - _Limits:_ Immediately after releasing a held key (with no other click or key press in between), clicking Edit → Cut
     in the Mac menu bar with nothing selected can do nothing instead of starting a quick-launch sequence, because
     Farhelm still treats the last key press as held until the next key or click inside the window (avoidable by telling
     menu clicks apart from keyboard repeats; small because there is nothing to cut and a fresh Cmd+X shortcut still
     works). The automated test on Linux still checks held-key handling without pressing a real Cut shortcut (avoidable
     in a small test change; small and invisible to users).
3. **Anything else — confident:** Bundle the three remaining known template-save gaps with the follow-up from item 1,
   applying one standard across both the desktop editor (including Save as template) and agent template commands: refuse
   a built-in model known to belong exclusively to another agent, refuse a model ID containing spaces (trimming outer
   whitespace), and refuse a folder path that is neither an absolute path nor under `~`, explaining how to fix each.
   Unknown well-formed model IDs, partial templates without an agent type, and repair or deletion with Undo of
   already-stored templates stay allowed. Nothing else in what landed needs action beyond items 1 and 2.
   - _Limits:_ A plausible but misspelled custom model ID or a valid-looking folder that does not exist on the host
     still fails at launch (necessary, because Farhelm cannot reliably check remote folders or future custom models at
     save time). Already-saved templates holding these bad values still fail at launch until edited (avoidable by
     marking them in the template list; small because launching explains what failed and the template remains editable).
     The templates documentation page omits the slash restriction until the next documentation refresh (avoidable by
     editing the docs page now; small because the update is already noted for that refresh and the app states the rule
     when triggered).

## Why

1. Refusing unoffered choices at agent write time enforces the same guarantee as the desktop editor: settings that can
   never launch are not saved. Because `write_template_for_agent` and `merge_template_fields` in
   `crates/farhelm-helm/src/agent_requests.rs` run `check_template_shape` without per-harness offer checks and preserve
   unmentioned fields across `--agent` changes, switching an agent type silently leaves stale model, effort, permission,
   or initial-prompt fields behind. Planning a follow-up from
   `review_feedback_queue/agent-template-saved-with-unoffered-choices.md` lets the design add explicit clearing options
   (an agent currently has no way to clear a saved initial prompt) without silently discarding user choices.
2. Checking `vendor/gpui_platform_macos/src/window.rs` and `vendor/gpui/src/window.rs` confirms both
   `performKeyEquivalent:` and `keyDown:` populate `is_held` from `NSEvent::isARepeat` and run `actions::intercept`
   (`focus::note_press`) before dispatching key-bound actions like `Cut`, and `actions_tests.rs`
   (`a_binding_action_reads_whether_its_own_key_down_was_held`) already tests a real held bound shortcut. What source
   reading and Linux tests cannot prove is AppKit's runtime delivery of held `Cmd+X` repeats. A ten-second manual check
   on a Mac resolves that one unknown at almost no cost, whereas tightening
   `by_the_mac_rule_a_held_cut_never_runs_the_handler` (`crates/gui/farhelm-gui/src/components/tests/text_input.rs`) on
   Linux would not exercise AppKit.
3. All four landed commits (`ddd5e9470`, `11a25e1c8`, `b6c896ea1`, `929592b8e`) match their goals cleanly (including
   percent-encoded query routes for stored names with `/` or `\` and the queued docs note in
   `website/docs-notes.d/template-name-slash.md`), and the systemd probe flake from landing is tracked separately.
   However, three open, unplanned findings in `review_feedback_queue/`—`template-keeps-other-agents-model.md`,
   `template-saves-model-with-space.md`, and `template-saves-relative-folder.md`—break the same save-time promise and
   require no host connection to check. Bundling them with Q1 establishes one shared save standard across the editor,
   Save as template, and agent commands while keeping these checks out of `check_stored_template_fields` so export,
   import, repair, and Delete with Undo keep working for older templates.

## Where the members differed

- **Q1:** All three members agreed unanimously and confidently on Option B from round 1.
- **Q2:** In round 1, members split three ways: A chose Option A (leave it alone), B chose Option C (unsure; manual Mac
  check plus a tighter bound-shortcut test), and C chose Option B (confident; quick manual Mac check only). In round 2,
  B moved to Option B (confident), leaving a 2–1 split with B and C on Option B and A holding Option A (confident). The
  best argument against recommending the Mac check (A's position) is that source inspection plus
  `a_binding_action_reads_whether_its_own_key_down_was_held` already cover the Rust dispatch order, other Mac held-key
  protections rely on the same repeat flag, and if AppKit surprised us the failure is visible and recoverable rather
  than silent harm.
- **Q3:** In round 1, A and B chose Option B (confident), with A naming all three queued template-save findings and B
  naming two (missing model IDs with spaces), while C chose Option A (confident), evaluating only the four landed
  commits against their own plan. In round 2, after verifying the three open queue findings, B added the
  whitespace/malformed-model check and C moved to Option B (confident), making the bundle with Q1 unanimous. The best
  argument against bundling (C's initial view, also noted as a doubt by A) is that those gaps predate this plan and
  could be left for separate triage, though splitting them risks four inconsistent fixes.

## Members' answers

### Q1: A, first answer

#### As the user

I ask an agent to switch my saved template from Claude to Codex. I allow the card and it says done. Next week the
template's shortcut is refused because the old Claude model is still in it. I'd be annoyed: I approved this, Farhelm
confirmed it, and it could never have worked. I'd want the agent told at once, so it can fix it while I'm there.

#### Decision

Refuse an agent's template create or edit when the result could never launch, before I see a card. Name the leftover
choices and how to clear them. Templates that are merely incomplete still save.

#### Why

The maintainer already decided that something that can never work isn't saved, and called these basic UX issues.

Changing the agent type is an ordinary edit, and the edit command keeps every field it isn't given. So a model from the
old agent survives by default.

The check should match what launching refuses: model, effort, approvals and first message. That includes a model that
belongs only to another agent, which the desktop editor also still accepts (Q3).

This deserves a small plan, not a quick patch. An agent can't clear a first message today, so a bare refusal could leave
it stuck.

#### What the user would still run into

- A model can be withdrawn after saving. Necessary, because nobody knows that in advance.
- Templates already saved this way fail until edited. Marking them in the list would remove this. Small, because the
  refusal names the field.

#### Doubts

An agent may need a second try. That's fine if the refusal names the exact options.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I ask my agent to change a template I use every morning to Grok Build. It asks for approval, I agree, and it tells me
the change succeeded. Tomorrow my shortcut fails because the template still specifies a model. I would want the agent to
find that out while it was making the change, when it could still correct it.

#### Decision

Follow up on the queued finding. Refuse incompatible choices before asking for approval, explain which fields need
changing, and give the agent a way to remove them deliberately in the same edit.

#### Why

An edit can break a working template while faithfully preserving fields the agent never mentioned. The check must
therefore examine the proposed result, including inherited choices. A refusal should leave the original template and its
shortcuts intact.

The desktop and agent commands should share the relevant checks for models, effort, approvals and initial prompts.
Templates that deliberately leave the agent type open must remain possible.

This deserves a planned follow-up because the current command contract explicitly prohibits removing fields. Resetting a
choice to Default and removing it have different meanings when templates are combined. Silently dropping incompatible
fields would also discard user choices.

#### What the user would still run into

A partial template can still fail when combined with another template. Farhelm cannot know at save time which
combination the user will eventually choose. Existing incompatible templates would need correction, since Farhelm cannot
know which choice the user wants to keep.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I ask an agent running in Farhelm to create a template for Grok Build with a model, or to switch an existing Claude
template over to Codex. Farhelm asks me to approve the change with no warning, I allow it, and the agent tells me the
template is saved. Days later, I trigger that template—maybe from a quick-launch shortcut—and every launch is refused
because the agent type does not offer that model, effort, permission, or first message. I have to open the Templates
dialog and fix it by hand. I expect Farhelm to reject impossible combinations when the template is saved, not only when
I use the desktop editor.

#### Decision

Plan a follow-up from the already-queued finding so agent template create and edit commands refuse any choice that the
template's agent type does not offer, before asking the user to approve the change.

#### Why

Refusing at write time matches the maintainer's rule that settings that can never work are not saved, and gives the
agent immediate feedback to fix its own command instead of showing a misleading approval card and stranding the user
later.

Option B is better than a quick narrow patch (Option C) because the queued finding
(`agent-template-saved-with-unoffered-choices.md`) shows this is broader than Grok Build's model:
`write_template_for_agent` and `merge_template_fields` also accept unoffered effort, permissions, and initial prompts.
Switching `--agent` on edit keeps old fields and currently has no CLI way to clear a saved prompt, so fixing the whole
pattern cleanly needs a deliberate design choice (refuse with clearing flags vs. drop incompatible fields) while keeping
agent-less stacking templates allowed.

#### What the user would still run into

- Already-saved broken templates still fail at launch with the reason until edited. Avoidable by flagging them in the
  list, but small.
- Partial templates without an agent type, or free-text model IDs that do not exist, can still fail at launch. Necessary
  for stacking and custom models.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I select text in New session on my Mac and hold Cmd+X slightly too long. I want the text cut and nothing else. If the
fix failed, a bar would appear and take my next few words. That's irritating, but I'd see it.

#### Decision

Leave it. No special Mac check and no test work.

#### Why

I followed the key's path in the Mac code. macOS marks each repeat as a repeat. Farhelm records that before it runs any
shortcut, and the field reads the record when Cut arrives. The window also gets Cmd+X before the Edit menu does. The
order the brief worries about is therefore settled in the source, though not observed.

If I'm wrong, the old small annoyance is back, and any Mac user could notice and report it. That doesn't justify a task
for the maintainer or new test machinery. Anyone already using a Mac build can try it in ten seconds.

#### What the user would still run into

- Right after a held key is released, Cut in the Edit menu with nothing selected may do nothing. Removing this means
  telling a menu click from a key press. Small, because there was nothing to cut.

A single Cmd+X with nothing selected still starts the sequence and takes what I type next. That's a separate, more
ordinary problem and doesn't depend on this decision. It is already queued as
`cut-without-selection-starts-sequence.md`, and I'd give it more attention than this check.

#### Doubts

I read the code and ran nothing on a Mac.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I select text in New session on my Mac and hold Cmd+X slightly too long. I want it cut and nothing else. If the fix
failed, a bar would appear and take my next few words. That's irritating, but I'd see it.

#### Decision

Leave it. Schedule neither a Mac check nor test work.

#### Why

What's left to prove is small. The chair confirms that both Mac key routes read the system's repeat flag and record it
before any shortcut runs.

The test gap is also narrower than the brief says. A test in `actions_tests.rs`,
`a_binding_action_reads_whether_its_own_key_down_was_held`, already presses and holds a real bound shortcut. It shows
that the action sees "held" on each repeat. The Cut test then shows that Cut obeys that mark. Together they cover most
of what a new test would.

A manual check would mostly test whether macOS marks repeats correctly. Farhelm's other held-key protections on a Mac,
such as held Enter, rely on the same mark.

If all this is wrong, the old annoyance returns, visibly and recoverably. That isn't worth a scheduled task.

#### What the user would still run into

- Right after a held key is released, Cut in the Edit menu with nothing selected may do nothing. Removing this means
  telling a menu click from a key press. Small, because there was nothing to cut.

#### Doubts

Nobody has watched it work on a Mac. Someone already using a Mac build could try it in seconds, and I wouldn't object.

#### What changed

My answer didn't, but my evidence is stronger. B says nothing shows that a real shortcut takes this route; the existing
test shows it for another shortcut. C's best point is that code can't prove what macOS does at runtime. That's true, but
the consequence is too small to ask for the maintainer's time.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I select part of my first message, hold Cmd+X a little too long, and start typing its replacement. My words disappear
into a template shortcut instead of going into the message. Even if I notice immediately, I have to recover my place and
type them again.

#### Decision

Verify this on a real Mac and add a regression test that sends Cmd+X through the normal shortcut handling. Check that
the selection is cut once, subsequent typing stays in the field, and a fresh Cmd+X with nothing selected still starts a
sequence.

#### Why

The source supports the fix. The Mac event handler reads the native repeat flag, and the window runs Farhelm's keystroke
interceptor before dispatching bindings. The interceptor records that flag before Cut consults it.

The existing test establishes that Cut respects the recorded flag. Sending F13 and dispatching Cut separately cannot
establish that the actual shortcut follows that route. The test harness already has a way to send repeated key-down
events. A Mac-specific test using the real binding would protect against future changes to that ordering.

A manual check also covers the native event delivery that a simulated key cannot establish.

#### What the user would still run into

Immediately after releasing a held key, Edit → Cut with nothing selected may do nothing. Separating menu actions from
keyboard repeats would remove this ambiguity. Its consequence is small because there is nothing to cut, and a fresh
shortcut still works.

#### Doubts

A manual check alone might be sufficient given the ordering visible in the source. I could not verify native Mac
behavior here.

Option: C Confidence: unsure Limits: small

### Q2: B, final answer

#### As the user

I select part of my first message in New session, hold Cmd+X slightly too long, and start typing its replacement. If the
shortcut takes my next few words, I have to notice what happened, cancel it and type them again.

#### Decision

Give the fix a quick manual check on a real Mac. Confirm that holding Cmd+X cuts the selection once, subsequent typing
stays in the field, and a fresh Cmd+X with nothing selected still starts a sequence. Follow up on the code only if the
check fails.

#### Why

The source establishes the ordering that originally concerned me. Both Mac keyboard routes obtain the native repeat
flag, and Farhelm records it before the shortcut runs.

The existing test establishes that Cut respects that flag. Exercising the binding in a Linux test would cover more of
the shared dispatch machinery, but it would still leave the question of native Mac behavior unanswered.

A quick check on a Mac directly addresses that remaining uncertainty at little cost.

#### What the user would still run into

Right after releasing a held key, Edit → Cut with nothing selected may do nothing. Distinguishing menu actions from
keyboard repeats could remove this. The consequence is small because nothing was selected to cut, and a fresh keyboard
shortcut still works.

#### Doubts

The source evidence is strong enough that skipping a dedicated manual check would also be reasonable.

#### What changed

C persuaded me that the extra automated test would cover a different uncertainty from the one that remains. A makes a
good case for trusting the source, but the manual check is cheap enough to justify.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

On my Mac, I select text in a New session field and hold Cmd+X a fraction of a second too long. The text cuts, and then
a quick-launch sequence starts and swallows what I type next until I notice and hit Escape. Farhelm now has a fix for
this, and I want to be sure it actually works on a real Mac rather than assuming it does.

#### Decision

Do a quick manual check on a real Mac—select text in a New session field and hold Cmd+X—and plan a code follow-up only
if it fails.

#### Why

Reading `vendor/gpui_platform_macos/src/window.rs` and `vendor/gpui/src/window.rs` confirms the Rust dispatch order is
sound: both `performKeyEquivalent:` and `keyDown:` populate `is_held` from `NSEvent::isARepeat` and run
`actions::intercept` (which calls `focus::note_press`) before dispatching key-bound actions like `Cut`. What reading
code and running Linux tests cannot prove is AppKit's runtime behavior for held `Cmd+X` repeats (and whether opening the
Edit menu clears the held-key flag).

A ten-second manual test on a Mac directly settles that unknown. Planning a code follow-up now (Option C) cannot verify
macOS behavior on Linux executors, and tightening the Linux test (`by_the_mac_rule_a_held_cut_never_runs_the_handler`)
to bind and press a real `Cut` chord instead of `f13` plus direct `cut(cx)` would only re-verify GPUI's shared
interceptor order, not AppKit. If the Mac check fails, we will know what actually happens before changing code.

#### What the user would still run into

- Clicking Edit → Cut in the Mac menu bar with nothing selected right after releasing a held key (with no intervening
  click or key inside the window) can do nothing instead of starting a sequence. Avoidable by tracking key-up or menu
  clicks, but small.
- The Linux unit test still sets held state indirectly rather than through a bound `Cut` keystroke. Avoidable in a few
  lines, but small and invisible to users.

#### Doubts

A sensible person could choose Option A if the GPUI source check feels sufficient for a recoverable annoyance, or Option
C to make the Linux test exercise real binding dispatch.

Option: B Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

On my Mac, I select text in a New session field and hold Cmd+X slightly too long. The text cuts, and if the fix does not
work on macOS, a quick-launch sequence starts and swallows the next words I type until I notice and press Escape. It is
recoverable, not silent harm, but I want to know the Mac-only fix actually works on a Mac.

#### Decision

Do a quick manual check on a real Mac—select text in a New session field and hold Cmd+X—and plan a code follow-up only
if it fails.

#### Why

Reading `vendor/gpui_platform_macos/src/window.rs` and `vendor/gpui/src/window.rs` confirms the Rust dispatch order:
`performKeyEquivalent:` and `keyDown:` both populate `is_held` from `NSEvent::isARepeat` and run `actions::intercept`
(`focus::note_press`) before dispatching key-bound actions. What reading source cannot verify is AppKit's runtime
delivery of held `Cmd+X` repeats.

Asking the maintainer for a ten-second check on a Mac directly tests that one real unknown at near-zero cost, which
beats leaving it completely unverified (Option A). Planning a code follow-up now (Option C) is disproportionate: Linux
executors cannot run AppKit, and tightening `by_the_mac_rule_a_held_cut_never_runs_the_handler` to dispatch a bound
`Cut` chord instead of `f13` plus `cut(cx)` only re-tests GPUI's shared interceptor-before-binding order. If the Mac
check fails, we will plan the fix with real evidence.

#### What the user would still run into

- Clicking Edit → Cut in the Mac menu bar with nothing selected right after releasing a held key can do nothing instead
  of starting a sequence. Avoidable by distinguishing menu actions from key repeats, but small.
- The Linux unit test still sets held state indirectly rather than through a bound `Cut` keystroke. Avoidable in a few
  lines, but small and invisible to users.

#### Doubts

Option A is reasonable if the source check feels sufficient for a visible, recoverable annoyance.

#### What changed

Nothing—I hold Option B. Member A's source trace is accurate, but a ten-second Mac check costs almost nothing to confirm
real AppKit repeat delivery. Member B's test tightening still cannot exercise macOS AppKit and is not worth a separate
plan unless the manual check fails.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I switch a template from Codex to Claude in the editor and save. It now stops me over an approval mode Claude lacks, so
I trust it to catch mistakes. It says nothing about the Codex model still there, and every launch is refused. The same
happens if I type "Opus 5" as the model, or `projects/app` as the folder.

#### Decision

Finish the job. The editor should also refuse a model that belongs only to another agent, a model ID with spaces, and a
folder that isn't a full path or under `~`. Do this together with Q1.

#### Why

What landed is sound, and I found no fault in it. But its promise is that the editor refuses values that can't work, and
three certain failures still get through. They are at least as ordinary as a model on Grok Build, and the maintainer's
reasoning covers them.

All three are in the review queue: `template-keeps-other-agents-model.md`, `template-saves-model-with-space.md` and
`template-saves-relative-folder.md`. I found no plan that includes them. Handling them with Q1 sets one standard for the
app and for agents, instead of four separate fixes.

A model Farhelm doesn't recognize must still save, because it may be new.

#### What the user would still run into

- A mistyped but plausible model or repository still fails at launch. Necessary, because Farhelm can't know every valid
  name.
- Templates already saved with these mistakes fail until edited. Marking them in the list would remove this. Small,
  because launching gives a reason.

#### Doubts

These gaps predate the plan, so ordinary triage could also handle them. My concern is only that they'd be split up.

Option: B Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I switch a template from Codex to Claude in the editor. It stops me over an approval mode Claude lacks, so I trust it to
catch mistakes. It says nothing about the old Codex model, and every launch is refused. The same happens if I type "Opus
5" as the model, or `projects/app` as the folder.

#### Decision

Finish the job together with Q1. The editor should also refuse a model known to belong only to other agents, a model ID
with spaces, and a folder that is neither a full path nor under `~`. Each refusal says how to fix it.

#### Why

What landed is sound. But the maintainer decided that something that can never work isn't saved, and these three never
work. They are at least as ordinary as a model on Grok Build.

All three are open findings that no plan includes. Handling them with Q1 gives the app and agents one standard. Agents'
template commands should get the folder and spacing checks too.

None of the checks needs to contact a host. A model Farhelm doesn't recognize must still save, because it may be new. So
must a template with no agent type.

#### What the user would still run into

- A plausible but wrong model, repository or folder still fails at launch. Necessary, because Farhelm can't know at save
  time what will exist later.
- Templates already saved with these mistakes fail until edited. Marking them in the list would remove this. Small,
  because launching gives a reason.

#### Doubts

These gaps predate the plan, so ordinary triage could handle them. The risk is that they get fixed separately and
differently.

#### What changed

Nothing in the decision. B reached the same view independently and named two of the three; I'd keep the model ID with
spaces, since a trailing space is invisible to the user. C is right that the landed changes have no fault, but doesn't
address these findings, which show the editor still accepting values that can't work.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I change a Codex template to Claude and correct the approvals setting Farhelm flags. It accepts the remaining settings,
including the old Codex model. When I use the template later, Farhelm refuses it.

I could also enter `projects/app` as the folder, assuming it means the project under my home directory. Save accepts
that too.

#### Decision

Follow up on both remaining save problems. Refuse a model Farhelm knows belongs exclusively to another agent, and refuse
an ordinary folder path that cannot work. Explain how to correct each one.

#### Why

Both are already in the review queue, and both follow the maintainer's decision to catch impossible settings at Save.

The editor checks whether an agent offers any model choice. Application additionally rejects a current catalog model
offered only by another agent. The editor should use that same distinction while continuing to allow unknown custom
model IDs, older compatible spellings and templates without an agent type. This requires revisiting the editor's
unrestricted-model-text rule.

For folders, the accepted forms are absolute paths, `~` and `~/…`. Checking that grammar requires no connection to the
destination. Apply it to agent writes too.

Keep the existing repair, deletion and Undo behavior for old templates. The outstanding documentation correction about
slashes already has a note for the next refresh.

#### What the user would still run into

A valid folder can disappear, and an agent may reject a custom model Farhelm does not know. Neither can reliably be
settled when saving a reusable template.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: B, final answer

#### As the user

I change a template from Codex to Claude. Farhelm catches an incompatible approvals setting, so I correct it and save.
It says nothing about the old Codex model. Every subsequent launch fails.

I could make equally ordinary mistakes by typing a model's display name with spaces or entering `projects/app` when I
meant `~/projects/app`.

#### Decision

Handle all three remaining save problems together with Q1. Refuse a model known to belong exclusively to another agent,
a malformed model ID, and a folder path Farhelm cannot use. Explain how to correct each one.

#### Why

The landed fixes meet their individual goals. The broader problem the maintainer wanted fixed remains.

These three findings are already queued and share the same underlying issue. Farhelm knows at save time that it will
refuse the supplied value later. Apply the same checks in the editor, Save as template and agent commands.

Keep accepting unfamiliar but well-formed model IDs, compatible older model names and templates that leave the agent
type open. Preserve the ability to repair and delete older templates.

#### What the user would still run into

A plausible model ID can still be wrong, and a valid folder can disappear. Farhelm cannot reliably establish either fact
for future launches.

Older broken templates remain discoverable through a failed launch or an edit. Marking them in the list would make this
easier, but the existing refusal explains the problem and leaves the template repairable.

#### Doubts

None.

#### What changed

A identified the malformed-model finding I missed. C is correct that the four landed changes meet their goals, but that
does not justify leaving three closely related, predictable failures for separate consideration.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

With this plan landed, the template editor and Save as template refuse invalid GitHub repositories and models for Grok
Build right away, new template names reject slashes with a clear message while older templates with slashes can finally
be edited, renamed, and deleted with Undo, held Cmd+X repeats in launcher fields stop starting sequences, and screen
readers now hear the template hint and Settings loading lines. Nothing else in these changes looks broken or
half-finished.

#### Decision

Take no further action on `template-editor-refuses-bad-values` beyond what Q1 and Q2 decide.

#### Why

All four commits (`ddd5e9470`, `11a25e1c8`, `b6c896ea1`, `929592b8e`) match their goals and rules cleanly. The
query-parameter route for stored names containing `/` or `\` properly percent-encodes values (including `+`, `&`, and
`?`) through `ApiPath::with_query`, keeps path-segment separator protection intact, and covers save, rename, delete, and
Undo. The documentation note for template names refusing slashes is already filed in
`website/docs-notes.d/template-name-slash.md` for the next docs refresh. The unrelated systemd probe flake mentioned in
the landing report is outside this plan and already tracked separately.

#### What the user would still run into

- An older Grok Build template whose model is set to "Default" now requires removing that row once before saving
  unrelated edits, even though it still launches. Avoidable by special-casing Default, but small.
- The templates docs page will omit `/` and `\` until the next docs refresh picks up the queued note. Avoidable by
  editing docs now, but small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I edit a Codex template, switch its agent to Claude, fix the approvals mode the editor flags, and save. Because the
editor caught that mistake, I expect it to catch other impossible settings too—yet it silently saves the old Codex
model, a model ID with a space like `Opus 5`, or a relative folder like `projects/app`. Every later launch from that
template fails with an error that does not point back to the template.

#### Decision

Follow up together with Q1 so template saving also refuses a catalog model offered only by another agent, a model ID
containing whitespace (trimming outer spaces), and a relative folder path that does not start with `/` or `~`, in both
the desktop editor and agent template commands.

#### Why

All three gaps are confirmed open findings in `review_feedback_queue/` (`template-keeps-other-agents-model.md`,
`template-saves-model-with-space.md`, and `template-saves-relative-folder.md`) and are not in any plan. They are
deterministic launch failures at least as ordinary as a Grok Build model, and the maintainer's ruling to refuse what can
never work applies directly to them.

Bundling them with Q1 sets one consistent save standard across the editor and agent commands instead of four piecemeal
fixes. Unknown model IDs without spaces must still save for agents that offer models (for custom or new models), and
keeping these checks out of `check_stored_template_fields` preserves export, import, and Delete with Undo for
already-stored templates.

#### What the user would still run into

- A plausible but nonexistent custom model ID or a missing folder still fails at launch. Necessary, because Farhelm
  cannot know remote paths or future models at save time.
- Already-saved templates holding these mistakes still fail at launch until edited. Avoidable by marking them in the
  list, but small.

#### Doubts

None.

#### What changed

Changed from Option A to Option B. In Round 1 I checked only whether the four landed commits matched their own plan and
treated the other queue items as separate work. Members A and B rightly pointed out that these three open, unplanned
findings break the same save-time promise and belong in one follow-up with Q1.

Option: B Confidence: confident Limits: small
