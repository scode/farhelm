# What protection should deletion of saved work offer?

- Outcome: tentative
- Reserved: yes, possible loss of work or unintended access
- Asked by: triage of `trash-row-delete-asks-nothing.md`, `unsavable-template-deleted-unasked.md`,
  `clear-deletes-tensorlake-key-unasked.md`, `template-undo-offer-out-of-view.md`
- Commit: 0ec6dee808d0d9e7eda02aabd11fdcc698bd45f0
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-26

## The question

What protection should deletion of saved work offer? On Dec 24 you asked before deleting named credentials. The old
template label intentionally promises no Undo.

## As the user

Trash, older templates and a saved API key can be permanently deleted in one press. Even a reversible template deletion
can hide the short-lived Undo.

## Decision

Confirm permanent removal of a checkout, old template or saved key. Name the target, relabel Clear, and give each
ordinary template its own visible ten seconds of Undo across closing and reopening.

## Why

A short recovery window is useful only if reachable. An extra confirmation slows deliberate cleanup and the ten-second
deadline can still be missed.

## Where the members differed

One initially favored immediate Trash deletion. All ended up wanting a question. Two favored Cancel first and two found
Undo inside Templates sufficient. One wanted it outside too. The maintainer's options were expanded after debate to
include Keep every Undo.

## Members' answers

### A, first answer

#### As the user

- **Trash:** I open it to free space or to look for old work. I already deleted the session, and I press a red Delete on
  one row. Mostly I want it gone at once. If I hit the wrong row, unpushed work is gone for good.
- **Tensorlake key:** I paste something wrong and press Clear to empty the field. My saved key vanishes instead, which I
  never meant.
- **Old template:** one slip on "Delete permanently" loses a long prompt.
- **Ordinary template:** I was promised ten seconds of Undo, so I expect to see it.

#### Decision

- Ask before removing the saved Tensorlake key, and call the button "Remove saved key".
- Ask before permanently deleting an old template.
- Both questions name what goes and start on Cancel.
- Keep template Undo in view, and say that closing or deleting another template ends it.
- Leave a Trash row's Delete immediate.

#### Why

"Clear" beside a text field misleads, and Farhelm never shows the key again. The old template is the one template
without Undo. Both questions are rare and match the credential ruling.

The brief omits that the maintainer already decided the Trash case. On 2026-10-11 a question on each row was offered and
not chosen. The plan says not to add a confirmation or an undo. Nothing here is new enough to override that.

#### What the user would still run into

- A press on the wrong Trash row loses unpushed work. Nothing fundamental requires this. Asking, or a short Undo, would
  remove it. Rows show folder, repository and time, but not the session, and adding that would help.
- Undo still ends on closing. Keeping it longer is possible, but the user is told.

#### Doubts

The Trash choice predates the December rulings on hidden loss. The maintainer may now see it differently.

Option: other Confidence: unsure Limits: avoidable

### A, final answer

#### As the user

I open Trash to clear old folders, keeping two with work I haven't pushed. The rows look alike. If I press Delete on the
wrong one, that work is gone for good, and the hover help won't have saved me.

When I tidy templates, I might delete three before noticing that the first was a mistake. I was promised ten seconds, so
I expect that for each.

#### Decision

- **Trash:** one row's Delete asks, naming the folder, repository and time trashed. It starts on the confirming answer,
  so meaning it costs one more Enter.
- **Tensorlake key and old templates:** ask, name the target and start on Cancel. "Clear" becomes "Remove saved key".
- **Template Undo:** each deletion gets its own ten seconds, always in view in the Templates dialog. Closing the dialog
  doesn't end it, and reopening shows the time left. It needn't appear elsewhere in the app.

#### Why

The Trash question reverses the maintainer's choice of 2026-10-11, so it is theirs to make. The reason to reopen it is
that this is the last step before unpushed work is destroyed.

Starting on Cancel, as B and C propose, would also contradict the ruling of 2026-11-18 that Trash deletion starts on the
confirming answer.

#### What the user would still run into

- The question can't say which session a folder came from, or whether it holds unpushed work. Recording and checking
  that would remove this. The question still gives a second look.
- After closing Templates, I must reopen it to undo. A notice elsewhere would avoid that, but isn't worth it for ten
  seconds.
- Quitting ends Undo.

#### Doubts

The maintainer declined this Trash question once and may do so again.

#### What changed

My own Q16 answer changed my mind on Trash. I'd ask before deleting a finished session, whose folder is kept, so it
makes no sense to skip the question where the folder is destroyed.

Option: other Confidence: unsure Limits: small

### B, first answer

#### As the user

I open Trash to recover yesterday’s changes. Two folders have almost identical names. If I press Delete on the wrong
one, I expect the same chance to reconsider that Delete all gives me.

In Settings, I might press Clear to empty a field where I pasted the wrong key. I’d be alarmed to discover that I’d
removed my saved key.

When cleaning up templates, I expect to be able to undo a mistaken deletion even if I’ve already moved on to the next
template.

#### Decision

Ask before permanently deleting a checkout, an older template that cannot be restored, or a saved key. Name the target,
start on Cancel, and label the key action “Remove saved key”.

Give each ordinary template deletion its own ten seconds of visible, keyboard-accessible Undo, including across closing
and reopening the dialog.

#### Why

A permanent label explains the consequence but does little for a mistaken press. The December decision about saved
credentials applies particularly well here. Removing the Tensorlake key can also interrupt sandbox management while
charges continue.

The existing Undo holds one copy inside the dialog. Keeping recent deletions for ten seconds in the app instead is
worthwhile. It avoids making users remember two invisible ways to cut that time short.

#### What the user would still run into

Quitting Farhelm would end outstanding Undo offers. Say so. Preserving them across a restart would require retaining
deliberately deleted templates on disk. I’d avoid that for such a short window.

A reused template name should offer restoration under another name.

#### Doubts

The exact window size that hides Undo is unverified. Its position after the scrolling list is clear enough to warrant
moving it.

Option: other Confidence: confident Limits: small

### B, final answer

#### As the user

I’m clearing out old checkouts, keeping two that still contain useful work. I know Delete is permanent. I could still
pick the wrong folder, and reading the hover help wouldn’t prevent that mistake.

When I delete a template and close the dialog, I might realize my mistake almost immediately. I’d expect to be able to
undo it from where I am.

#### Decision

Require one inline confirmation for a single Trash checkout, naming the host and folder and warning about unpushed work.
Ask similarly before permanently deleting an older template or removing the saved Tensorlake key. Start on Cancel and
rename Clear to “Remove saved key”.

Give each ordinary template deletion ten seconds of visible, keyboard-accessible Undo, usable inside and outside the
dialog.

#### Why

The Trash question is the minimum protection I’d choose. It gives me a chance to recognize the wrong target before
losing work. Bulk cleanup already has its own controls.

Keeping separate pending template deletions in memory lets the app show their Undo actions wherever the user goes.
Reopening Templates shouldn’t consume the recovery window or be required to reach Undo.

#### What the user would still run into

Selective Trash cleanup costs one confirmation per folder. Multiple selection could reduce that cost.

Quitting Farhelm ends Undo. Say so. Persisting deleted templates across restarts has little value for a ten-second
window.

#### Doubts

The maintainer explicitly declined this Trash question in October. I recommend reconsidering that decision.

#### What changed

I’ve made access outside Templates explicit. A’s October precedent is persuasive about the desired speed, but the
December credential decision gives me reason to revisit the risk of a single mistaken press.

Option: other Confidence: unsure Limits: small

### C, first answer

#### As the user

I deleted a session only because Farhelm promised its folder went to Trash and no files were deleted. Later I open Trash
to recover unpushed work; every row looks similar, I hit Delete on the wrong one—expecting a prompt like "Delete all"
gives—and my unpushed commits vanish forever. In Templates, one slip on an older template deletes it for good with no
Undo, and deleting a normal template scrolls me to the top while its 10-second Undo sits off-screen at the bottom. In
Tensorlake settings, I press "Clear" beside "Test" expecting to empty the box, and lose my saved write-only API key on
the spot, leaving idle sandboxes unmanageable and billing.

#### Decision

Ask before permanently deleting a Trash row, an older non-restorable template, or the saved Tensorlake API key, naming
what is affected and starting on Cancel. Relabel "Clear" to "Remove saved key" (noting any sandboxes that depend on it),
and pin normal template Undo visibly while noting that closing or another delete ends it early.

#### Why

All four lose saved work or an unrecoverable credential on a single ordinary click. Trash is explicitly a safety net for
unpushed work and already has per-host and global "Delete all" for bulk cleanup, plus an inline confirmation helper
(`trash/dialog.rs`) ready to reuse. Older templates with retired fields or hidden characters still launch, so losing one
on one click beside Duplicate is a trap; asking matches saved credentials and avoids weakening save validation for Undo.
Renaming neutral "Clear" beside "Test" fixes a misleading label while asking reuses `tensorlake_key.rs`'s inline prompt.
Pinning `templates-undo-notice` outside the scrolling body fixes a broken Undo promise cheaply.

#### What the user would still run into

- Closing the Templates dialog or deleting a second template still ends Undo immediately. Nothing fundamental requires
  this—holding a multi-item undo buffer outside the dialog would remove it—but once Undo is visibly pinned and says so,
  a typical user won't be surprised.
- Deleting several Trash rows individually takes a confirmation each. Multi-select or Trash undo would avoid this,
  though "Delete all" already handles bulk cleanup.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### C, final answer

#### As the user

I open Trash to check discarded folders for unpushed work. Rows look similar, and pressing Delete on the wrong one
destroys unpushed commits forever, even though "Delete all" in the same dialog asks first. In Templates, one slip on an
older template deletes it for good; deleting a normal template hides its Undo off-screen, and deleting a second template
or closing the dialog cuts the promised ten seconds short. In Tensorlake settings, "Clear" beside "Test" sounds like
emptying the box, but deletes my saved write-only API key on the spot.

#### Decision

Ask before permanently deleting a single Trash checkout, an older non-restorable template, or the saved Tensorlake API
key, naming the target and starting on Cancel. Relabel "Clear" to "Remove saved key" and note dependent sandboxes. Give
each normal template deletion its own visibly pinned ten-second Undo inside the Templates dialog that survives deleting
another template and closing and reopening the dialog.

#### Why

A 700 ms shift pause and hover text do not prevent clicking the wrong stationary Trash row; the minimum real protection
for irreplaceable unpushed commits is an inline confirmation naming the checkout and size, reusing `trash/dialog.rs`'s
existing prompt ("Delete all" already handles bulk cleanup). Because the maintainer explicitly declined this on
2026-10-11, this asks to reopen that choice in light of December's hidden-loss rulings.

For template Undo, storing a 10-second list per UI session outside `TemplatesDialog` keeps each deletion's promise
across multiple deletes and accidental close/reopen without popping a noisy Undo banner over the main terminal outside
the dialog.

#### What the user would still run into

- Closing Templates requires reopening it within ten seconds to click Undo (a global toast over the terminal would avoid
  reopening, at the cost of intruding on active work; small).
- Quitting Farhelm ends active ten-second Undos (say so; persisting deleted templates on disk for ten seconds isn't
  worth it; small).
- Selective Trash cleanup takes one confirmation per row ("Delete all" covers bulk cleanup; small).

#### Doubts

The maintainer explicitly chose immediate per-row Trash deletion on 2026-10-11 and may still prefer keeping it
immediate.

#### What changed

All three members now agree on the key, old-template, and per-deletion 10-second Undo surviving close/reopen. Answered
the chair directly: Trash's minimum protection should be an inline confirmation (not just hover/pause), and template
Undo should survive close/reopen inside the dialog rather than adding an external terminal overlay. Held `unsure`
because reversing the 2026-10-11 Trash ruling is the maintainer's call.

Option: other Confidence: unsure Limits: small

## Maintainer review

The maintainer agreed with the advice and gave no reason. In triage they chose “Ask before permanent loss”. Confirm
deletion of a checkout, an older template without Undo or the saved key, with Cancel selected. Keep the current Undo
visible and explain when it ends early. This leaves out a separate ten seconds per deletion across closing and reopening
Templates and a separate rename of Clear.
