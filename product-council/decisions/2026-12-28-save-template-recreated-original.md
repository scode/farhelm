# Should saving template edits under a new name still delete a recreated template with the old name?

- Outcome: confident
- Reserved: yes, saving can permanently delete a newly created template with no Undo and move its shortcuts
- Asked by: triage of trailing-save-remove-newly-recreated-template.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

In Templates, you open an existing template (say `alpha`), edit it, and change its name to a free name (say `beta`).
While you are editing, `alpha` is deleted elsewhere (for example by an agent or another client) and disappears from the
template list. You click another template or Close, opening "Save these changes before leaving?". Before you answer, an
agent asks to create a brand-new template named `alpha`, and you click Allow on the approval card. You then click Save
on the waiting question (or click the editor's Save button just as `alpha` reappears).

Today, Farhelm checks whether `alpha` exists at the moment you click Save rather than remembering that it vanished while
you were editing. Seeing the brand-new `alpha`, Farhelm sends a rename from `alpha` to `beta` — permanently deleting the
newly approved `alpha` with no Undo and moving any quick-launch or number-key shortcuts assigned to it onto `beta`.

The choices were:

- detach the open draft from its original template as soon as that original disappears from the template list, so Save
  creates a new template under the draft's name and never touches a recreated template with the old name;
- keep the draft linked to the old name, but cancel Save with a note if the old name reappeared so the user has to press
  Save again;
- accept overwriting the recreated original in Farhelm's written rules;
- change nothing.

## As the user

I am editing template `alpha` and renaming it to `beta`. Meanwhile an agent deletes `alpha` so it disappears from the
list. I click away, pause at "Save these changes before leaving?" to approve a brand-new `alpha` for a different
purpose, and then click Save on my draft. I expect both `alpha` and `beta` to exist afterward — never for Save to
silently delete the template I just approved with no Undo and move its shortcuts onto `beta`.

## Decision

Once the template being edited disappears from the template list while the editor is open, detach the draft from that
original template and treat it as a new template. Saving then creates a new template under the draft's name and never
deletes or moves shortcuts from a template later created under the old name, and the editor's Delete and Duplicate
actions stop targeting any replacement with that old name too. Detachment happens only when an actual refresh of the
template list shows the original is gone, never on a temporary read failure or disconnect.

What remains:

- If the original template is deleted and recreated between two refreshes of the template list (so the app never sees it
  missing) or while a save is already underway, Save can still target the replacement. This is avoidable by giving every
  template a hidden permanent ID or checking whether the original changed before renaming, and it is small because it
  requires an external delete and recreate in a tiny window and Farhelm's existing rule that the last save wins already
  accepts concurrent edits.
- If the user kept the old name and a replacement now uses it, Save refuses and asks for another name, and anyone who
  wants to edit the replacement must open it separately. This is avoidable by allowing overwrites, and it is small
  because it protects the replacement and is clearly explained.
- Shortcuts that belonged to the deleted original were cleared when it was deleted, so the user must assign them again
  if wanted. This is avoidable only by retaining shortcuts for deleted templates, and it is small because few users
  would encounter this sequence.

Canceling Save with a note and making the user click Save again was turned down because it leaves a confusing dead end
where the second click would still delete the newly created template. Adding permanent template IDs or change checks on
rename to close even the unobserved delete-and-recreate window was not chosen because it requires larger changes across
how Farhelm stores and saves templates for a much narrower race.

## Why

A saved template can hold a long prompt and has no Undo when deleted. Once the original template vanishes, the open
draft is no longer editing any stored template; reconnecting it to a later template that happens to reuse the same name
destroys work the user just approved, contrary to earlier rulings against unwarned template deletion
(`product-council/decisions/2026-12-26-permanent-delete-guards.md`, `#6898`).

Detaching `previous` in `crates/gui/farhelm-gui/src/templates/editor.rs` as soon as a readable catalog update omits the
original name (~40–70 lines, leaving `dirty` untouched if unedited) fixes the root cause for both the leave prompt and
the editor's Save button, while also preventing an unrenamed draft or Delete/Duplicate from targeting the replacement.
Canceling Save with a note (Option B, ~50–80 lines) costs more while leaving worse behavior.

## Where the members differed

All three members chose Option A in the first round, so there was no debate. All three noted that detachment must happen
only on a readable catalog update (never on a failed read or disconnect) and that a delete-and-recreate coalesced into a
single update remains possible without persistent template IDs. A also noted the editor should show that it now holds a
new template, and B and C noted the same detachment protects Delete and Duplicate. The best argument against Option A is
that it cannot catch a delete-and-recreate that completes between catalog updates or while Save is already in flight.

## Members' answers

### A, first answer

#### As the user

I'm editing a template and giving it a new name. Meanwhile an agent deletes the original and makes a fresh one under the
old name, which I approve. I press Save, expecting my edited version under its new name. I don't expect the template I
approved a moment ago to vanish with no Undo. I'd care, because a template can hold a long prompt.

#### Decision

Once the original disappears while I'm editing, my draft becomes a new template. Saving creates it under the name I
typed and never touches a template that later appears under the old name. The editor should show that it now holds a new
template.

#### Why

My draft was based on something that no longer exists. A later template with the same name is a different one. Farhelm
already saves the draft as a new template if the original is still missing at that moment. The fault is that it checks
again at Save and forgets what happened in between.

This fixes the cause for both the leaving question and the ordinary Save button. B asks me to press Save again, and that
second press could still delete the new template. C gives up saved work to avoid a small change.

The draft should detach only when the current list shows the original is gone, never because the list is temporarily
unavailable.

#### What the user would still run into

- If I kept the original name and a new template now uses it, Save refuses and asks for another name. That protects the
  new one. It's avoidable, but rare and clearly explained.
- The original's shortcuts went when it was deleted, so I set them again. Few would meet this.

#### Doubts

If the deletion and recreation reach the app together, it may never notice the gap. The existing rule that the last save
wins would then apply.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I'm editing `foo` when somebody removes it. I decide to keep my work as `bar`. While the question about saving is open,
I approve a new `foo` for a different purpose.

I expect both templates to be there afterwards. I would have no reason to suspect that answering Save could undo the
creation I just approved and move its shortcuts.

#### Decision

Once Farhelm sees that the original template has disappeared, keep the draft as a new template. Save it under a free
name and leave any replacement and its shortcuts alone.

#### Why

The disappearance establishes that the draft has lost its original target. A later appearance of the same name gives no
reason to reconnect them. B postpones the dangerous operation by one click and makes the user work out what the next
Save will do.

Detach on a successful catalog update showing absence, never on a failed read or disconnect. Apply the same rule to
direct Save, the leave question and Delete. Keep the draft and its unsaved changes intact. Normal name-conflict handling
should protect a replacement even if the user changes the draft's name back to `foo`.

#### What the user would still run into

A deletion and recreation that both happen between catalog updates can still look like an ordinary edit. Distinguishing
those cases requires a persistent identity for each creation and a corresponding check when saving. The existing
last-write-wins policy already accepts concurrent field edits. Missing an entire deletion and recreation during another
edit is a narrower exposure.

Someone who actually wants to edit the replacement must open it separately.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

I am editing template `foo` and renaming it to `bar`. While I edit, `foo` is deleted elsewhere and vanishes from the
list. I click away and get "Save these changes before leaving?", then pause to click Allow on an agent asking to create
a brand-new template called `foo`. When I return and click Save on my draft, I expect Farhelm to save my draft as `bar`
and leave the brand-new `foo` I just approved alone. Silently deleting the new `foo` with no Undo and stealing its
shortcuts onto `bar` would destroy work I just explicitly approved.

#### Decision

Once the template being edited disappears from the template list while the editor is open, detach the draft from that
original template so saving creates a new template under the draft's name and never deletes or takes shortcuts from a
recreated template of the old name.

#### Why

From the moment `foo` disappears, the user's open draft is no longer editing any stored `foo`—it is an unsaved draft
that happens to come from a deleted template. Detaching `previous` in the Templates editor (`templates/editor.rs`) as
soon as a readable catalog update omits the original name (~40–70 lines) does the right thing automatically for both the
leave prompt and the editor's Save button, without leaving a confusing dead end. It also stops an unrenamed draft from
silently overwriting a newly recreated `foo` and keeps Delete/Duplicate from targeting the new `foo` (while leaving
`dirty` untouched if the user made no edits). Option B costs more (~50–80 lines) and worse UX: asking the user to click
Save again to rename—and thus delete—the brand-new `foo` traps someone who just wants to keep both `foo` and `bar`.

#### What the user would still run into

- **Delete-and-recreate without an observed disappearance, or while Save is in flight:** If `foo` is deleted and
  recreated elsewhere inside a single coalesced update or while a rename request is already on the wire, rename can
  still target the recreated `foo`. Avoidable by giving templates unique IDs or sending an unchanged-template
  precondition on rename (as agent writes do); small, because it requires an external delete and recreate in a tiny
  window.

#### Doubts

None.

Option: A Confidence: confident Limits: small
