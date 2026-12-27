# Follow-ups after Checkout Trash wording fixes and host and settings tests

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of tests-gui-hosts-and-settings
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent work fixed two issues in Checkout Trash's "Delete all" confirmation — its phrasing (removing a stray leading
"Also" on unchecked-only entries and ending with a question mark) and closing the all-hosts confirmation automatically
if another window empties everything it named — and repaired automated checks for Add host, host sign-in states, and
Settings. Three follow-up questions came out of reviewing these changes:

1. **"Delete permanently" hover help contradicting unchecked trash and using plural for one folder:** In Checkout
   Trash's "Delete all" confirmation dialog, hovering the "Delete permanently" button always shows "Permanently delete
   these folders. Uncommitted or unpushed work in them will be lost." When Trash holds unchecked entries (entries the
   host could not verify on disk as safe-to-remove trashed checkouts), Farhelm deletes only what it can verify at
   deletion time and leaves unverifiable folders on disk. The confirmation text beside the button explains this, so the
   hover help promises more than Farhelm actually does and contradicts the text next to it. It also says "these folders"
   and "in them" when confirming a single folder. Should Farhelm leave the hover help as is for good, or update it in a
   small follow-up so it accurately covers unchecked or mixed trash and singular versus plural counts?
2. **Singular and plural pronoun mismatch in the "Delete all" confirmation text:** In the same Checkout Trash "Delete
   all" confirmation, confirming a single trashed checkout or a single unchecked entry still uses plural pronouns in the
   explanation ("Work in them that was never committed or pushed is lost permanently." and "Farhelm will delete any of
   these it can verify… in them."). Should Farhelm leave that grammar slip as is, or fix both sentences to match
   singular versus plural counts alongside the hover help?
3. **Anything else needed after these changes:** Beyond those two wording fixes in Checkout Trash, does anything else in
   these changes need a fix, follow-up, or decision?

## As the user

1. I open Checkout Trash to clear old folders and reclaim disk space, and some or all of the entries are unchecked ones
   the host could not verify on disk. I click "Delete all" and rest the pointer on the red "Delete permanently" button —
   or hear its description through a screen reader, since focus starts on that button — to check what clicking it will
   do. The confirmation text says Farhelm will delete only what it can verify and may leave the rest on disk, while the
   button's own help promises to permanently delete these folders. At the moment I am confirming permanent deletion, two
   sentences right beside each other give contradictory answers, and if I trust the button's help I might assume disk
   space was freed or private files are gone when they are not. When only one folder is listed, "these folders" also
   makes me pause to check whether something else is about to be erased.
2. I have a single checkout (or a single unchecked entry) in Checkout Trash and click "Delete all". Right under "Delete
   1 trashed checkout…", the warning talks about work "in them" — or for one unchecked entry, "any of these" and "in
   them". I can figure out what it means, but seeing plural pronouns on a permanent-deletion warning makes me hesitate
   and double-check whether more than one folder is included.
3. If another window empties everything my open "Delete all" confirmation was asking about, the confirmation now closes
   on its own; if a host it names is disconnected or unreadable, it stays open so Farhelm does not assume those folders
   are gone. The remaining changes are automated checks for Add host, host sign-in states, and Settings, which have no
   direct visible effect on me.

## Decision

1. **"Delete permanently" hover help — confident:** Fix this in a small follow-up (bundled with the confirmation-text
   fix below) across both per-host and all-host confirmations so the hover help matches singular versus plural counts
   and clearly states when checked and unchecked entries are mixed or when only unchecked entries are present that
   Farhelm will delete only what it can verify, while keeping the button label "Delete permanently". Leaving it as is
   was turned down because permanent-deletion prompts are where contradictory wording does the most harm, focus lands on
   that button right away, and screen readers read its help text as the button's description.
   - _Limits:_ Farhelm still cannot promise ahead of time which unchecked folders it will be able to verify and delete
     on disk (necessary, because it must check each folder at deletion time and conditions can change before you
     confirm; the updated text makes that clear).
2. **Singular and plural pronouns in the "Delete all" confirmation text — confident:** Fix both explanation sentences
   alongside the hover help so one checked checkout or one unchecked entry uses singular wording (or count-neutral
   wording that reads naturally for one item), preserving separate counts when checked and unchecked entries appear
   together and keeping the explanation that unverifiable folders may remain on disk even if their Trash entries are
   removed. Leaving it alone was turned down because one trashed checkout is an everyday case, and fixing only the hover
   help to say "this folder" while leaving "in them" right beside it would create a fresh mismatch.
   - _Limits:_ None.
3. **Anything else — confident:** Nothing else needs to happen beyond those two Checkout Trash wording fixes. Nothing
   visible to users is missing in the Add host, host sign-in, or Settings checks, and the pre-existing partial-deletion
   error noted below is already tracked as its own separate issue.
   - _Limits:_ If another window deletes only some of the entries named in an open "Delete all" confirmation before you
     click confirm, confirming can still report an error about the entry that is already gone (avoidable by
     distinguishing an already-completed deletion from a real deletion failure, already tracked as its own separate
     issue; small here because it requires a concurrent partial deletion during an open confirmation and causes no extra
     data loss).

## Why

1. On a permanent-deletion dialog, users read button tooltips specifically to verify what the red button will do, and
   focus opens on that button so screen readers announce its tooltip text as the description. Promising to permanently
   delete folders that Farhelm may actually leave on disk contradicts the confirmation body right beside it and violates
   the maintainer's 2026-12-24 ruling (`2026-12-24-messages-tell-the-truth.md`) to fix misleading messages.
   `crates/gui/farhelm-gui/src/trash/dialog.rs` (`confirmation`, lines 1004–1035) already receives `batches` with exact
   checked and unchecked counts (as does `confirmation_text` in `trash/listing.rs`), so producing truthful hover copy
   for checked-only, unchecked-only, and mixed trash — in both singular and plural — takes roughly 10 lines with no new
   state or plumbing. Keeping the button label "Delete permanently" preserves the danger signal.
2. On its own, the plural-pronoun slip in `crates/gui/farhelm-gui/src/trash/listing.rs` (lines 283 and 300–301) is
   minor, though confirming a single trashed checkout is common and plural pronouns on a destructive prompt create
   unnecessary hesitation. Bundled with Q3 in the same ~15-line PR, fixing both sentences takes only a few lines plus
   unit-test updates and prevents a fresh mismatch between "this folder" in the tooltip and "in them" in the body.
   Checked and unchecked groups have separate counts (one checked checkout plus one unchecked entry needs singular
   wording in both sentences), and the unchecked sentence ("Farhelm will delete any of these it can verify…") needs
   fresh phrasing for singular rather than naive pronoun substitution.
3. The landed auto-close logic (`TrashDialog::render` and `Snapshot::all_gone`) properly checks `hosts_known`, treats
   removed hosts as gone, and keeps the confirmation open while any named host is pending, unreadable, or disconnected
   or while any named entry remains listed, matching both per-host and all-host behavior. All repaired tests were
   verified to fail when their guarded behavior is broken. The remaining leftovers do not warrant extra work here:
   `R-MYHGM` already lists four enforcing tests and the new test runs independently; keeping the settings save test
   scoped to the three previously untested switches matches the triage decision; the Trash fix's 108 changed lines
   (including tests) was already settled at landing; and pre-existing Trash concerns (single-row Delete without
   confirmation, and partial-deletion errors on an open "Delete all" confirmation) are already tracked in their own
   review-queue items.

## Where the members differed

- **Q3:** All three members agreed unanimously and confidently on Option B from round 1, and all three noted that the
  fix should cover mixed checked-and-unchecked trash as well as unchecked-only trash and singular versus plural counts.
- **Q4:** All three members agreed unanimously and confidently on Option B from round 1 (bundled with Q3).
- **Q5:** All three members agreed unanimously and confidently on Option A (nothing else needed beyond Q3 and Q4) from
  round 1.

## Members' answers

### Q3: A, first answer

#### As the user

I'm clearing out Trash, and all that's left is two entries Farhelm couldn't check. I press "Delete all" and rest the
pointer on "Delete permanently" to be sure what it does. It says these folders will be permanently deleted. The text
beside it says Farhelm deletes only what it can verify, and the rest stays on disk. At the moment I'm deciding about
permanent loss, I have two different answers. If I believe the hover text, I may think disk space was freed or private
files are gone when they aren't.

#### Decision

Fix it. The hover text should promise only what will happen, including when Trash mixes checked and unchecked entries,
and should say "this folder" when there is only one.

#### Why

The maintainer has already decided that untrue messages get fixed, each with the smallest correction. A question about
permanent deletion is where that matters most. Focus also starts on this button, and its hover text is what a screen
reader gets as the description, so some people meet the wrong sentence first.

The wording suggested in the plan still says "these folders" without a caveat for a mix of checked and unchecked
entries. That repeats the same overpromise for the unchecked ones, so the fix should cover it. The change is only words
chosen from counts the dialog already has.

#### What the user would still run into

None. Farhelm can't say beforehand which unchecked entries it will manage to delete, but the text will say so.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q3: B, first answer

#### As the user

I'm emptying Checkout Trash to reclaim disk space. Farhelm says it couldn't check some entries. I hover over Delete
permanently to understand whether pressing it will clear those folders anyway.

The button tells me it will delete them. The explanation above says some may stay on disk and even disappear from Trash.
I want to know both what work I could lose and whether I can count on the space being freed.

#### Decision

Correct the help for Delete permanently in both the per-host and all-host confirmations. Explain that only verified
folders can be deleted, and that deleting a folder permanently loses any uncommitted or unpushed work in it.

#### Why

The button is exactly where someone uncertain about a destructive action may look for clarification. Its help should
agree with the question, including when checked and unchecked entries appear together.

There is a meaningful difference between removing a record from Trash and deleting the folder it describes. Farhelm can
do the former without doing the latter.

The confirmation already has the information it needs. The help could even avoid grammatical variations altogether with
wording such as “Permanently delete only what Farhelm can verify. Any uncommitted or unpushed work in a deleted folder
will be lost.”

The prior decision to correct misleading messages applies directly.

#### What the user would still run into

Farhelm cannot promise in advance which unchecked folders it will successfully verify and remove. It must check them
before deleting them, and the result may change before confirmation.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

I open Checkout Trash and press "Delete all" to clean up folders that Farhelm could not check. The confirmation text
beside the button carefully warns that Farhelm will only delete what it can verify and leave the rest on disk. When I
hover over the red "Delete permanently" button to double-check before committing, the tooltip says "Permanently delete
these folders. Uncommitted or unpushed work in them will be lost." That contradicts the text right beside it—and when I
am deleting a single folder, saying "these folders" makes me pause and wonder if something else is also about to be
wiped.

#### Decision

Update the "Delete permanently" hover tooltip in a small follow-up (bundled with Q4) so it matches singular vs. plural
counts and accurately says Farhelm will try to delete verifiable entries when confirming unchecked-only or mixed trash,
while keeping the button label "Delete permanently".

#### Why

On a permanent deletion confirmation, every word matters: users read tooltips specifically to be sure what clicking the
red button will do, and contradicting text erodes trust. This follows the maintainer's prior ruling to fix misleading
messages with the smallest truthful correction. The change is trivial (~10 lines in `trash/dialog.rs` or beside
`confirmation_text` in `trash/listing.rs`), because `confirmation` already receives `batches` with exact checked and
unchecked counts, adding no state or plumbing. Keeping the button label itself "Delete permanently" preserves the danger
signal.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q4: A, first answer

#### As the user

I delete the one checkout left in Trash and read "Delete 1 trashed checkout… Work in them that was never committed or
pushed is lost permanently." I understand it. I might briefly wonder whether "them" means more than the one I expected,
which is an unwelcome doubt in a permanent-deletion question. Mostly it looks unpolished.

#### Decision

Fix both sentences, so that one checkout or one entry is called "it".

#### Why

On its own this would barely be worth a change. But Q3 already edits the same question and needs the same distinction
between one and several. If only the hover text were fixed, it would say "this folder" while the text beside it said
"them", which is a new mismatch.

One trashed checkout is an ordinary case, so people will see this. The cost is a few lines and the tests that quote the
sentences. The wording for one unchecked entry should be written fresh, for example "Farhelm will delete it only if it
can verify it", because "any of these" doesn't convert neatly.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q4: B, first answer

#### As the user

I have one checkout in Trash. I choose Delete all and read “Delete 1 trashed checkout,” followed by a warning about work
“in them.”

I'd probably understand it. But if that checkout is on a remote host, I might briefly wonder whether Delete all includes
something else I haven't noticed. I'd prefer the warning to be precise about the scope of the deletion.

#### Decision

Correct both explanations alongside the button help. Use wording that works for the number of checked and unchecked
entries actually named in each question.

#### Why

The ordinary grammar slip is minor. It is worth removing because this is a permanent deletion and the same dialog
already needs a wording correction.

The checked and unchecked groups have separate counts. One checked checkout and one unchecked entry need singular
wording in both explanations, even though the confirmation covers two entries altogether.

The existing confirmation builder already has those counts. Alternatively, wording such as “Deleting a checkout
permanently loses any uncommitted or unpushed work in it” avoids needing separate versions of that sentence.

Keep the explanation that an unverifiable folder can remain on disk even if its entry disappears from Trash. That is
considerably more important than the grammar.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q4: C, first answer

#### As the user

I open Checkout Trash with just one trashed checkout (or one unchecked entry) and press "Delete all". Right under
"Delete 1 trashed checkout…", the warning reads "Work in them that was never committed or pushed is lost permanently."
For a single unchecked entry, it reads "Farhelm will delete any of these it can verify… in them." Having a single folder
in Trash is ordinary, and seeing plural pronouns on a permanent-deletion prompt makes me stop and double-check whether
more than one folder is being deleted.

#### Decision

Fix both explanation sentences in the Checkout Trash "Delete all" confirmation so singular and plural counts use
matching pronouns, bundled with Q3 in one small PR.

#### Why

Confirming a single trashed checkout is a common everyday case, not a rare edge case, and broken plural agreement on a
destructive confirmation prompt creates unnecessary hesitation. The fix is ~6 lines in `confirmation_text`
(`trash/listing.rs`) plus updating its unit test, with zero added complexity, and naturally belongs in the exact same
tiny PR as Q3.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q5: A, first answer

#### As the user

I open Trash and ask to delete everything, and another window empties it first. The question now closes by itself, which
is what I'd expect. If a host it names is disconnected or can't be read, the question stays, which is also right,
because Farhelm doesn't know that those folders are gone. The remaining changes are tests, and I'd never notice them.

#### Decision

Nothing else needs to happen.

#### Why

I looked at the remaining leftovers:

- One rule about sessions on unreachable hosts doesn't list one more test that checks it. The rule already names four
  tests, and the missing one runs anyway.
- A settings switch added later won't automatically get a test of what it saves. The plan chose that deliberately, and
  existing switches are covered where they are used.
- The Trash fix was slightly over the size at which triage said to ask. That was settled during landing, and the extra
  lines include its tests.

A bigger concern in the same dialog is that a single row's Delete erases a checkout without asking. This plan didn't
cause it, and it already has its own item in the review queue, so it doesn't need a second one.

#### What the user would still run into

None from this decision.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q5: B, first answer

#### As the user

I close Add host while Farhelm is checking a machine. I expect it to respect that cancellation, particularly if I've
allowed it to create paid sandboxes without asking again.

In Settings, I expect each switch to save its own choice and a notification form to stay put while it's saving. In
Trash, I expect a question about folders that are all gone to disappear without deleting anything newly added.

#### Decision

Nothing else needs to happen as a follow-up to this plan.

#### Why

The repaired tests cover real mistakes worth preventing, including whether closing Add host could still authorize an
installation or paid creation. The settings tests now exercise the previously missed switches and reach the controls
whose disabled behavior they check.

The Trash change appropriately distinguishes a missing checkout from a host whose contents Farhelm cannot currently
read. The current implementation also applies that distinction to the per-host question.

The remaining suggested test reference would improve navigation through the written rules, but the rule already points
to tests of the visible cause and the new test runs independently. I wouldn't schedule work solely to add another
reference.

#### What the user would still run into

If only some of the entries in an open confirmation disappear elsewhere, confirming it can still produce a persistent
failure about an already absent checkout. Correcting that requires distinguishing an already completed deletion from a
genuine refusal. It is separately queued and needs another deletion to finish during the confirmation, so I would leave
it in ordinary triage.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

In Checkout Trash, "Delete all" no longer starts with a dangling "Also", ends cleanly with a question mark, and closes
on its own if another window already cleared everything it was asking about. The rest of the changes strengthen
automated tests for adding hosts, host sign-in states, and settings without changing app behavior.

#### Decision

Nothing else needs to happen beyond Q3 and Q4.

#### Why

The new auto-close logic for the global "Delete all" question (`TrashDialog::render` and `Snapshot::all_gone`)
accurately checks `hosts_known`, treats removed hosts as gone, and keeps the question open while any named host is
pending, unreadable, or disconnected, or while any named checkout or unchecked entry remains listed. All repaired tests
were verified to fail when their guarded behavior is broken. The two small leftovers noted in the report—one missing
`enforced_by` test citation on `R-MYHGM` (the test itself exists and runs) and keeping the settings save test scoped to
the three previously untested switches rather than looping over all eighteen—have no user-facing impact and match the
prior triage decisions.

#### What the user would still run into

None.

#### Doubts

None.

Option: A Confidence: confident Limits: none
