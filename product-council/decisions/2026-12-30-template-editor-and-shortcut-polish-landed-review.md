# Should a repeated template choice repair a missing type?

- Outcome: confident
- Reserved: yes, changing the agent type can enable YOLO
- Asked by: landed-plan review of template-editor-and-shortcut-polish
- Commit: 6fdfdddedc30cc4c378befce52fc265bc1a0d82c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-30

## The question

Should the editor supply a custom agent type automatically or on reselection? Should Backspace edit a template already
queued with Space?

## As the user

A template lists the same agent twice and labels one copy unregistered. Selecting it again does nothing. Separately, I
mistype a template name, press Space and can’t back up to the typo.

## Decision

Missing type (confident). Leave as landed — no follow-up. A template naming a custom agent without its type may show a
duplicate. It requires a previous custom type selection or refuses to apply. Choose another agent and switch back before
saving to include the type deliberately. Doing so can change which sequences launch with YOLO.

Queued names (confident). Leave as landed — no follow-up. Backspace edits only the unfinished word. After Space, press
Escape and retype to correct a typo. An unknown name stops the whole launch. A typo matching another valid name can
still select it.

## Why

No ordinary save path was found for an agent without its type. Automatically adding it can change a sequence into a YOLO
launch. Backspace would need consistent behavior for typed names, completions and shortcuts.

## Where the members differed

B withdrew the reselection proposal given the unusual input and the workaround. B also dropped editing queued words
because a short sequence is inexpensive to retype.

## Members' answers

### Q5: A, first answer

#### As the user

I open a template and see my custom agent listed twice, once as "not registered". I pick the proper one and nothing
changes. That would confuse me. But I can't describe how I'd get such a template by using Farhelm. The editor, Save as
template and the command line all save the agent and its type together.

#### Decision

Leave it. Don't build a repair for a template that ordinary use doesn't produce.

#### Why

- **I found no normal way to create it.** Each place that saves templates writes both values. The stored format accepts
  one without the other, so a hand-edited configuration file could contain it.
- **It fails safely.** Applied on its own, the template is refused with a message to select the custom agent type first.
  It doesn't quietly start something else.
- **There is already a way out.** Picking the same agent does nothing because the list treats both entries as the
  current choice. Choosing a different agent and then the right one saves both values. So does removing the field and
  adding it again.
- **The fix is small but has no beneficiary I can name.** The list could react to picking the current choice again.
  That's reasonable to do if someone reports this or the code is being changed anyway.

#### What the user would still run into

The duplicate entry, and a pick that does nothing, in a template written by hand or by some route I missed. Nothing
fundamental requires it. Removing it means letting a repeated pick save the type. A typical user wouldn't meet it.

#### Doubts

An early release might have saved such templates. I checked how they are saved today, not every past version.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I'd see my custom agent listed twice in a template, pick the registered one, and find that nothing changed. That's
confusing, but I still can't describe how I'd get such a template without editing an exported file by hand.

#### Decision

Leave it. Never fill in the missing type automatically.

#### Why

- **Ordinary use doesn't produce it.** All three of us looked and found no app or command-line action that saves an
  agent without its type.
- **Leaving the type out has a meaning.** In a sequence, such a template can pick the custom agent after an earlier
  template has chosen the custom type. A silent repair would change what the template does.
- **It fails safely.** Without a custom type already chosen, the template is refused with an explanation.
- **There is a way out.** Choosing another agent and then the right one saves both values. So does removing the field
  and adding it again.

If this code is being changed for another reason, letting an explicit pick of the registered agent set its type is the
right repair. It should have no effect until the user picks and saves.

#### What the user would still run into

The duplicate entry and the pick that does nothing, in a hand-made template. Nothing fundamental requires it. The repair
above would remove it. A typical user wouldn't meet it.

#### Doubts

An early release might have saved such templates. I checked only how they are saved today.

#### What changed

B's point about sequences strengthened my view that automatic repair would be wrong. Its fix is well designed, but B
also found no ordinary way to reach the problem, so I still wouldn't schedule it.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I open a template that names my custom agent. Its menu lists the agent twice and says one copy isn’t registered. I pick
the registered one, save, and expect the template to use it. I also expect changing just the template’s name to leave
its launch behavior alone.

#### Decision

Show the registered agent once and explain when the template leaves the agent type unset. Explicitly choosing that agent
should set its type in the draft, with the ordinary Save and Discard choices.

#### Why

Leaving out the type can be meaningful. A template can supply the registration for a custom agent selected earlier in a
sequence. Automatically filling in the type could make that template switch an otherwise incompatible launch to a custom
agent, which always uses YOLO permissions.

The editor currently compares the type and registration when building the menu, then identifies both entries by
registration alone. Its ordinary selection handler ignores a repeated choice. The shared selector already supports
reporting explicit reselection.

Give the incomplete saved choice an accurate explanation and use that existing selection behavior. Check that viewing,
renaming, discarding and editing unrelated fields preserve the omission, and that explicitly selecting and saving
changes only the intended fields. Keep genuinely missing registrations distinct.

#### What the user would still run into

An unchanged template that relies on an earlier custom-agent choice will still need that choice to work. That follows
from preserving what the template says. The editor should explain the dependency.

#### Doubts

I found no ordinary editor action that creates this combination today. The correction is worth making because it is
local and the existing selection control already supports it.

Option: B Confidence: confident Limits: none

### Q5: B, final answer

#### As the user

If my template listed the same custom agent twice and called one copy unregistered, I’d expect selecting the registered
one to fix it. But I can’t find an ordinary way to save a template like that through Farhelm.

#### Decision

Leave the editor as landed. Preserve templates that supply a custom agent’s registration while relying on an earlier
template to select the agent type.

#### Why

The app and command line normally save the type and registration together. The stored format permits a registration
alone, and the launcher gives that omission a coherent meaning. It requires the custom agent type to have been selected
already. Otherwise it refuses the template.

Automatically supplying the type could therefore change which sequences launch, including whether they switch to an
agent that always uses YOLO permissions.

An explicit reselection would be a reasonable way to request that change. The editor could distinguish the incomplete
choice from the registered option, whose existing handler sets both fields. But I found no ordinary writer producing
this combination, and choosing another agent before switching back already repairs it.

#### What the user would still run into

A template supplied through a hand-edited configuration or another source that omits the type can show the duplicate,
and selecting the apparent current choice does nothing. A distinct selection key and an accurate label would remove that
confusion. Ordinary app and CLI users have no identified route into it.

#### Doubts

An older writer might have produced such templates. I have no evidence of one.

#### What changed

A and C established the important distinction between accepting a stored combination and producing it through ordinary
use. Given that distinction and the maintainer’s precedent on older template edge cases, I no longer think the small
repair earns its cost.

Option: A Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I can't create this broken template through Farhelm's app or command line—saving from New, editing in Templates, and
creating or editing templates from the CLI all set or clear the agent type and custom agent together. I would only ever
encounter a saved custom agent without an agent type if I hand-edited an exported config file or sent raw JSON directly
to the API. Even then, picking another agent and switching back (or removing and re-adding Agent type) fixes it
immediately.

#### Decision

Leave the template editor as landed.

#### Why

Checked every writer of `TemplateFields.custom_agent` (`templates/save.rs`, `templates/fields.rs`,
`templates/editor/rows.rs`, `farhelm/src/main.rs`, and `TemplateFieldClear`): no normal GUI or CLI workflow can produce
`agent: None` with `custom_agent: Some(Some(id))`. It only arises from hand-crafted API JSON or edited config bundles
because `check_stored_template_fields` in `crates/farhelm-proto/src/launcher.rs` allows `agent: None` alongside a custom
agent ID.

In `templates/editor/rows.rs`, `agent_choice` maps both `(Custom, Some(id))` and `(BUILT_INS[0], Some(id))` to the same
`Select` key (`custom:<id>`), which appends a duplicate "(not registered)" row and causes `Select::choose` to treat
clicking the registered entry as a no-op. While giving the incomplete state its own key would be a small edit,
principles 8 and 10 both point to leaving landed leftovers alone when no normal user action can reach them and a simple
workaround exists.

#### What the user would still run into

Anyone who hand-edits a config bundle or posts raw API JSON with a custom agent ID and no agent type will see that agent
listed twice in Templates (once as unregistered) and will have to choose a different agent first, or remove and re-add
Agent type, before picking it again. This is avoidable (give the incomplete state a distinct selector key in `rows.rs`),
but a typical user cannot create this state through Farhelm.

#### Doubts

If raw API users or future modifier templates intentionally store custom-agent-only templates without an agent type,
they could hit this; because the fix in `rows.rs` is small, someone favoring defensive widget hygiene could reasonably
choose Option B.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I can't create a template with a custom agent ID and no agent type through Farhelm's desktop app or command line—every
save, edit, and CLI command sets or clears both together. I would only ever see this duplicate entry and no-op pick if I
hand-edited a config bundle or posted raw JSON to the API. Even then, picking another agent and switching back (or
removing and re-adding Agent type) fixes it right away, and applying it on its own already refuses safely.

#### Decision

Leave the template editor as landed.

#### Why

Weighing all three factors favors leaving it alone:

- **Normal reachability:** Verified across `templates/save.rs`, `templates/fields.rs`, `templates/editor/rows.rs`,
  `crates/farhelm/src/main.rs`, and `TemplateFieldClear`—no GUI or CLI path can produce `agent: None` with
  `custom_agent: Some(Some(id))`. Only hand-authored JSON or edited exports reach it.
- **Meaning in a sequence:** `crates/farhelm-proto/src/launcher.rs` accepts `agent: None` with
  `custom_agent: Some(Some(id))` as a shape that switches the registration only when an earlier template already chose
  `Custom` (and refuses safely otherwise). That means opening the editor must never auto-fill `agent: Custom`, since
  doing so would silently turn a modifier into a YOLO custom-agent launch.
- **Explicit reselection:** While `components/select.rs` already supports `include_reselection` (or distinct keys in
  `rows.rs`), fixing this properly still requires a new UI label distinguishing unset-type choices from unregistered
  ones, wording review, and tests guarding rename/discard/unrelated edits—all for an unreachable state with a two-click
  workaround and safe refusal on apply. Per principles 8 and 10, wait unless a real workflow creates these templates.

#### What the user would still run into

Someone who hand-edits an exported config or sends raw API JSON with a custom agent ID and no agent type sees the agent
listed twice in Templates (once as unregistered) and must pick another agent first, or remove and re-add Agent type,
before selecting it. Avoidable (distinct key/label plus explicit reselection in `rows.rs`), but normal users cannot
reach it.

#### Doubts

Because `Select` already has `include_reselection`, the fix is localized enough that someone prioritizing defensive
widget hygiene—or anticipating future API/modifier templates—could reasonably choose Option B.

#### What changed

Held Option A. Member B's strongest points—that leaving the type unset has sequence-modifier meaning and `Select`
already supports `include_reselection`—actually reinforced my hesitation to auto-repair while still leaving zero normal
user path that creates the state. Without a real user workflow that can produce it, principles 8 and 10 point to leaving
this pre-existing leftover alone.

Option: A Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I edit a template, press Enter to save, and keep typing. If the model list fails to load, I retry without losing my
edits. In a short window I can scroll to every numbered shortcut. If I type a quick-launch sequence and misspell a name,
I'd like to fix it, but starting over takes a few seconds.

#### Decision

No other work.

#### Why

- **All eight reported problems are fixed.**
- **The suggested review of typing mistakes isn't needed.** If I type `buld`, press Space and later press Enter, Farhelm
  refuses the whole sequence because no template matches. Nothing launches. Backspace not reaching back past Space is a
  deliberate rule, and changing it adds behavior to a sequence that is only a few keys long.
- **The guide is up to date.** The report said that it still required clicking Save. It now mentions Enter.
- **The extra layout work for long lists has no reported slowness behind it.** Wait until someone notices it.

#### What the user would still run into

- **A misspelled name can't be corrected after Space.** I have to cancel and retype. Nothing fundamental requires it.
  Removing it means letting Backspace take back the last queued name. Typists will meet this now and then, but it costs
  seconds and launches nothing.
- **The incomplete template from Q5.** This is avoidable but very unlikely.

#### Doubts

Someone who queues several templates at once might find retyping more annoying than I assume. That would be a small
request of its own.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I start a quick-launch sequence, type `buld`, press Space, and notice the typo. Backspace does nothing. I press Escape
and type it again. It's a small annoyance that lasts a few seconds.

#### Decision

No other work. Backspace keeps editing only the word being typed.

#### Why

- **Nothing goes wrong.** A misspelled name that matches no template refuses the whole sequence and says why. Nothing
  launches.
- **Starting over is cheap.** These sequences are usually a template or two, typed in seconds.
- **The current rule is simple and deliberate.** Space commits a word. It's written down and tested.
- **Changing it raises more questions than it seems to.** A queued item can be a typed word, a completed name, a number
  or the ⚡ mark. Each needs an answer for whether Backspace reopens or removes it. Removing one could drop the template
  that sets the host or permissions, so it would need care in a feature people use without looking closely.

#### What the user would still run into

A typo can't be corrected after Space. Nothing fundamental requires that. Removing it means letting Backspace take back
the last queued item and settling those four cases. Fast typists will meet it sometimes, but it costs seconds and loses
nothing worth keeping.

#### Doubts

I don't know how often people stack several templates. If someone reports retyping long sequences, B's idea of bringing
the last typed word back for editing is a good starting point.

#### What changed

Nothing. B described the annoyance well, and I agree that it's an ordinary mistake. The cost is a few seconds, and B is
also unsure that longer sequences are common. C's remaining item, the guide, already mentions Enter.

Option: A Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I’m stacking templates with the keyboard. I type `buld`, press Space and notice the mistake. It looks like another
accepted template. Backspace does nothing. I have to cancel the sequence and type everything again, or press Enter and
find out which word failed.

#### Decision

Schedule a small follow-up for correcting queued template choices. Let Backspace with no unfinished word bring the last
typed word back for editing, and settle how it should handle completed names and shortcuts consistently.

#### Why

This is an ordinary typing mistake in a feature intended for speed. Today a queued word looks like a template name even
though Farhelm resolves it only on Enter. An unknown or ambiguous word safely refuses the entire sequence, but there is
no way to correct it in place.

The distinction between an editable word and a committed shortcut deserves consideration. Silently dropping a template
that supplied a host or permissions could change what launches. Returning a typed word to the editing position preserves
it until the user actually edits it.

This needs a deliberate change to the keyboard rules and their tests. It can stay separate from the landed editor work.
The website guide already documents Enter to save. I found no evidence that large catalogs warrant dedicated performance
work now.

#### What the user would still run into

A word that happens to match another valid template can still express the wrong intent. Farhelm cannot know what the
user meant. Showing the resolved name before launch would help, at the cost of changing how the sequence preview works.

#### Doubts

The current all-or-nothing refusal and Escape make short sequences inexpensive to repeat. I’m unsure how often people
build longer ones.

Option: C Confidence: unsure Limits: small

### Q6: B, final answer

#### As the user

I type `buld` instead of `build` in a template sequence and press Space. I notice the mistake and press Backspace.
Nothing happens. I’d prefer to correct the word, although cancelling and retyping a short sequence takes only a few
seconds.

#### Decision

Keep Backspace confined to the unfinished word. Don’t schedule another follow-up for this plan.

#### Why

Space commits a word to the sequence, just as a numbered shortcut queues a choice. The current boundary means I can
erase what I’m typing without accidentally disturbing an earlier choice. Enter refuses an unknown or ambiguous word
before applying any template.

Taking back the last typed word would be straightforward in isolation. The harder question is what happens when the
preceding choice came from Tab, a number or the quick-launch shortcut. Those choices look similar on screen but have
different meanings. Reopening an exact choice as editable text could change what it resolves to.

I’d keep that distinction out of the keyboard behavior unless users report that rebuilding sequences is a recurring
burden. The guide already documents Enter to save, and I found no demonstrated need for separate list-performance work.

#### What the user would still run into

After Space, correcting a typo requires cancelling and retyping. Allowing Backspace to reopen queued text would
eliminate that inconvenience. It is noticeable but modest for a sequence of shortcuts and short names.

#### Doubts

People who regularly compose long sequences might value correction more highly.

#### What changed

A’s point about the low recovery cost persuaded me. I originally gave too much weight to the ease of restoring one typed
word and too little to the consistency of the other queued choices.

Option: A Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

In the template editor, empty menus and missing model suggestions now tell me what to do, failed catalog reads can be
retried without losing edits, unavailable hosts appear with clear reasons, Enter saves one-line fields without losing my
caret on empty clicks, the number-key menu scrolls in short windows, and unassigned shortcuts name the exact key.

#### Decision

No other work is needed after landing.

#### Why

All eight findings landed across #7424, #7425, and #7433 with targeted tests, updated goldens, and independent spec and
wording reviews; the landing pass also preserved number-menu keyboard search and added Page Up/Down scrolling past
disabled hosts. The report's remaining notes are outside this plan: updating the Launch templates guide belongs to the
scheduled docs refresh (`website/AGENTS.md`), launcher list measurement is a broader pre-existing performance topic,
sequence Backspace matches existing specified behavior, and the hand-crafted custom-agent JSON edge case is handled in
Q5. Per principle 8, no follow-up is needed.

#### What the user would still run into

The Launch templates help guide still mentions clicking Save rather than pressing Enter until the next documentation
refresh. Nothing fundamental requires that lag, and typical users are unlikely to be bothered since Enter already works
as expected.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

In the template editor, empty menus and missing suggestions explain what to do, failed catalog reads can be retried
without losing edits, unavailable hosts list accurate reasons, Enter saves one-line fields without losing my caret on
empty clicks, the number-key menu scrolls in short windows, and unassigned shortcuts name the exact key. If I mistype a
template name in a quick-launch sequence and press Space, Backspace won't pull the queued word back, so I press Escape
and retype it in a couple of seconds; if I press Enter by mistake, nothing launches.

#### Decision

No other work is needed after landing.

#### Why

All eight findings landed cleanly across #7424, #7425, and #7433, and checking
`website/src/content/docs/docs/using/launch-templates.mdx` confirms the guide already documents Enter to save.

On Backspace after Space: `crates/gui/farhelm-gui/src/templates/sequence.rs` and `CONTRACT/templates-quick-launch.md`
deliberately scope Backspace to the unfinished word (`backspace_edits_only_the_unfinished_word_by_scalar`). Extending
Backspace across Space is not a one-line tweak: a sequence mixes typed words (`Entry::Word`), Tab-completed names
(`Entry::Completed`), number keys (`Entry::Number`), and `⚡` (`Entry::Mark`), so reaching backward requires deciding
how Backspace treats committed shortcuts without silently dropping a template that supplied a host or permissions.
Meanwhile, sequences are short, Escape + retype takes seconds, and Enter resolves all-or-nothing so an unknown typo
launches nothing. Per principle 8, leave the specified shortcut behavior alone unless real users report friction.

#### What the user would still run into

A misspelled template word queued with Space cannot be pulled back with Backspace; the user must press Escape and retype
the sequence. Avoidable (define and implement queued-chip editing in `sequence.rs` and
`CONTRACT/templates-quick-launch.md`), but short sequences and safe refusal on Enter keep the annoyance minor.

#### Doubts

Heavy users stacking longer multi-template sequences by name might find Escape + retype annoying enough to justify a
small dedicated request later.

#### What changed

Held Option A, corrected my factual error from round 1 (Members A and B rightly caught that `launch-templates.mdx`
already documents Enter to save, so I removed that limit), and directly addressed the Backspace question. Member B's
case for a Backspace follow-up didn't persuade me because the current rule is deliberate and tested, mixed-chip
semantics add subtlety, and even Member B was unsure how often people build long sequences.

Option: A Confidence: confident Limits: small

## Maintainer review

Agreed without giving a reason.
