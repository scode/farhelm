# Leftovers from keeping credential delivery warnings visible in Settings

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of settings-save-and-warning-feedback
- Commit: 6f9eeb97b4edaed58d427e797ed1a08e5be6ccb7
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-31

## The question

After pinning credential delivery warnings above the Credentials list on ordinary Save (and clarifying the ntfy test
message and the error shown when turning session confirmations back on fails), four questions remained:

- **Q1 (Close-Settings notice on cleanup warnings):** When saving a credential installs the token on a host but fails to
  remove old temporary copies, ordinary Save now shows a neutral "delivery warnings" banner. However, if you edit a
  token, close Settings, choose Save on the confirmation prompt, and click to another section while Save is running, the
  notice shown when Save finishes still says "See Credentials for hosts that missed it." Should that notice change now,
  or wait?
- **Q2 (Blank replacement Save clearing delivery warnings):** Editing an existing credential opens with a blank Token
  field and Save enabled. Clicking Save without pasting a new token keeps the stored token without pushing anything to
  hosts, yet clears the delivery-warning banner and list so it looks like a retry succeeded. Leaving through Back or
  Cancel also clears the report. What should happen?
- **Q3 (Manual credential Save while closing Settings is saving another form):** If you edit a Tensorlake API key (or
  another earlier form) and a credential together, close Settings, and choose Save, the Save button inside the open
  credential editor stays enabled while the earlier key check runs. Clicking Save there can finish the credential save
  with delivery warnings before the earlier form completes, causing Settings to close without showing the warning. What
  should happen?
- **Q4 (Anything else):** Does anything else from these Settings feedback changes need action?

## As the user

- **Q1:** I replace a token, close Settings, choose Save on the confirmation prompt, and click over to another section
  while Save runs. One host installs the token fine but fails temporary-file cleanup. The notice tells me to see
  Credentials "for hosts that missed it", which briefly makes me think the host lacks the token until I open Credentials
  and read that the token is in place.
- **Q2:** A connected host fails to install my replacement token. I fix the host, reopen the credential, see "Token
  saved", and press Save without re-pasting the token. The editor closes and the warning vanishes, leading me to believe
  delivery succeeded when nothing was sent.
- **Q3:** I edit my Tensorlake API key and a GitHub token together, close Settings, and choose Save. While Farhelm
  checks the Tensorlake key (up to 20 seconds), the credential editor's own Save button still looks clickable. I click
  it, the credential save finishes with a delivery warning, and once the key check finishes Settings closes without
  showing the warning.
- **Q4:** Ordinary credential Save now keeps the warning pinned while returning focus where I was, Send test refers to
  the saved topic, and the error when turning session confirmations back on fails reads cleanly without doubled
  punctuation.

## Decision

- **Q1 — Confident:** Leave the close-Settings notice as is for now, with no standalone follow-up; update it alongside
  the per-host warning wording when the broader misleading wording across Settings and Hosts is updated together.
  - _Limits:_ When closing Settings after moving to another section, a cleanup-only failure still says "hosts that
    missed it" (and Credentials still prefixes the host line with "couldn't deliver to"). This is avoidable and small
    because the combination is uncommon and the detail line explains the token is in place.
- **Q2 — Confident:** Plan a follow-up (grouped with Q3) to disable Save when a replacement token is empty or
  whitespace-only, keep existing delivery warnings when leaving the editor via Back or Cancel, and name which credential
  the warning report belongs to (also weighing in planning whether the retry guidance should mention Retry in a host's
  menu).
  - _Limits:_ Triggering an immediate retry from Settings without reconnecting the host still requires pasting the token
    again, and the warning in Settings stays until another save or closing Settings even if the host later receives the
    token. Both are avoidable and small because reconnecting retries automatically and staying cautious avoids false
    reassurance.
- **Q3 — Confident:** Plan a follow-up (grouped with Q2) to disable the Save buttons inside open Settings editors while
  Settings is saving all pending changes before closing (matching how Save buttons on other Settings pages behave),
  while keeping navigation and Search available.
  - _Limits:_ While Settings is saving pending changes before closing, the user cannot press an individual editor's Save
    button to jump ahead of an earlier check. This is avoidable (by coordinating overlapping saves) and small because
    the user already asked Settings to save everything.
- **Q4 — Confident:** Nothing else needs to happen beyond Q2 and Q3; leave everything else as is.
  - _Limits:_ On a long list you still scroll to the top for per-host details, and Send test still confirms server
    acceptance rather than phone receipt; both are necessary.

## Why

- **Q1:** Fixing only `CloseOutcome::Deliveries` in `settings/editing.rs` still leaves `settings/credentials.rs`, Host
  details, and the attention list mislabeling post-install warnings as undelivered credentials, which are already
  tracked together in `review_feedback_queue/extra-step-flagged-as-undelivered-credentials.md`.
- **Q2:** A blank replacement changes nothing on the helm (`replaced == false`), already has Save disabled when creating
  a new credential, and currently invites a false retry directly beside the new retry guidance while `close_editor`
  wipes `self.undelivered` on both blank Save and Back/Cancel. Planning it rather than patching directly is right
  because existing `R-4G1V6` GUI tests expect blank saves and Back clearing the report, and naming the credential plus
  deciding whether to mention host Retry belong in a clean plan.
- **Q3:** `Edit::Key` (Tensorlake API key) precedes `Edit::Credential` in `SettingsDialog::loaded()`, and
  `TensorlakeKey::save()` performs a remote check outside the ordered write lane for up to 20 seconds
  (`tensorlake_key.rs:601`). Ordinary Settings page Save buttons already disable during `self.save_loop.is_some()`,
  whereas `credentials::Editor::footer` checks only `this.busy()`. Blocking editor Save during a closing save loop
  follows Principle 7, removes an unintended overlap, and fits cleanly alongside Q2 on the same Save button.
- **Q4:** All three planned improvements landed with regression tests and spec updates; neighboring issues are already
  tracked in the review feedback queue.

## Where the members differed

- **Q1:** In Round 1, A and C chose to leave the close notice for the existing queued item, while B wanted to plan it
  now alongside the per-host wording. In Round 2, B moved to A. Best argument against waiting: the notice can still make
  a false claim when only cleanup failed.
- **Q2:** In Round 1, all three agreed on disabling blank Save and keeping warnings on Back/Cancel, with A favoring a
  direct fix (Option C) and B and C favoring a follow-up plan (Option B). In Round 2, A moved to B after checking
  existing `R-4G1V6` and Back tests and agreeing to name the credential and treat whitespace as blank. Best argument for
  a direct fix: the core button guard is small.
- **Q3:** In Round 1, A and C chose to leave this as an unlikely race, while B pointed out the 20-second Tensorlake key
  check in `Edit::Key` running before `Edit::Credential`. After verifying that path in `editing.rs` and
  `tensorlake_key.rs`, A and C both moved to B in Round 2. Best argument against fixing: the host itself still keeps its
  warning in the main window.
- **Q4:** All three members agreed unanimously from Round 1.

## Members' answers

### Q1: A, first answer

#### As the user

I replace a GitHub token, close Settings, choose Save, and click to another section while it finishes. The notice says
to see Credentials for hosts that "missed it". Usually that's true. Occasionally the host has the new token and only an
old temporary copy couldn't be cleared. I'd follow the notice, read the host's line, and perhaps paste the token again
for nothing. I'd be mildly puzzled.

#### Decision

Leave it as landed. When the misleading per-host line is fixed, change this notice at the same time.

#### Why

- **It's rare and mild.** It takes a failed cleanup, a save made while closing, and moving to another section meanwhile.
  The notice still leads to the right page.
- **Fixing only the notice barely helps.** The page it opens would still say "couldn't deliver to" that host. That line
  is the real mistake, and everyone with a cleanup failure sees it.
- **In the common case the current words are better.** "Hosts that missed it" says more than "delivery warnings". A good
  fix would separate the two cases rather than blur both.
- **It's already covered.** The queued item asks that Settings report a warning without claiming delivery failed.
  Whoever takes it should include this notice.

#### What the user would still run into

The notice can say a host missed a token it has. Nothing fundamental requires that. Removing it means telling cleanup
failures apart from missed deliveries, which the queued item needs anyway. A typical user is unlikely to meet it, and
the host's line says the token is in place.

#### Doubts

Changing one string is cheap, so doing it now would also be reasonable.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I replace a token while closing Settings and move to another section. The notice says to see Credentials for hosts that
"missed it". Once in a while the host does have the new token, and only an old temporary copy couldn't be cleared. I'd
go and look, find a line saying the token is in place, and be briefly puzzled.

#### Decision

Leave it as landed, with no plan of its own. Change this notice together with the misleading host line when that queued
item is handled.

#### Why

- **It's rare and mild.** It takes a cleanup failure, a save made while closing, and moving away meanwhile. The notice
  still leads to the right page.
- **The notice isn't the main mistake.** The page it opens still says "couldn't deliver to" that host. The host's own
  details and the attention list make the same mistake.
- **The queued item already covers it.** It asks that Settings report a warning without claiming delivery failed.

#### What the user would still run into

The notice can say a host missed a token it has. Nothing fundamental requires that. The shared wording fix would remove
it. A typical user is unlikely to meet it, and the host's line corrects it.

#### Doubts

Whoever takes the queued item could overlook this notice, because the item doesn't name it.

#### What changed

Nothing. B's best point is that Farhelm sometimes knows the notice is false, and that a late delivery can still succeed.
Both are true, and both apply equally to the host line. B also wants the two fixed together, so we differ only on
whether that needs planning now.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I replace a GitHub token, save while closing Settings and move to Search. Farhelm tells me some hosts missed the update.
I go looking for a machine that still needs the new token, only to discover that it already has it. The problem is that
old temporary copies might remain.

I'd want that distinction before deciding whether to replace the token again or investigate cleanup.

#### Decision

Fix the closing notice alongside the already tracked host-warning wording. Say “Credential saved with delivery warnings.
See Credentials for details.”

#### Why

The existing notice makes a factual claim Farhelm sometimes knows is false. The same problem affects API endpoint
tokens, and a delivery that hasn't finished when Settings gets its answer can still succeed.

The ordinary Save banner already has suitable wording. The queued issue explicitly covers Settings and the other places
that describe these warnings incorrectly. Include the closing notice in that work so following its advice leads to an
accurate explanation.

The per-host wording is also explicitly prescribed by the current product spec, so that part needs a corresponding
correction. There's little benefit in a separate change for the closing notice.

#### What the user would still run into

Someone who moved to another section must return to Credentials for the host and reason. Putting every detail in the
closing notice would avoid that trip, but could overwhelm Search with a long report. The extra step is reasonable for an
occasional warning.

Farhelm sometimes cannot establish whether cleanup succeeded. It must say so.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I replace a GitHub token while closing Settings and move to another section. Farhelm tells me some hosts missed it. When
I check Credentials, the explanation says the token is already installed but old temporary copies might remain.

I'd be briefly confused about whether to resend the token or investigate cleanup.

#### Decision

Leave the closing notice as landed for now. Include it when the existing feedback about misleading credential warnings
is addressed.

#### Why

The closing notice makes a false claim in this case, but it directs me to the right page, where the explanation
establishes that installation succeeded.

The existing feedback explicitly covers Settings, host details and the attention list. Correcting those together would
let Farhelm distinguish actual delivery failures from cleanup and setup warnings wherever they appear. That distinction
is more useful than replacing every message with generic wording.

The closing notice alone requires an unusual combination of a cleanup failure, saving while closing and moving elsewhere
before completion. It doesn't justify accelerating the broader work.

#### What the user would still run into

Until that work happens, someone encountering this combination could unnecessarily resend an installed token. Nothing
fundamental requires the misleading wording. Changing the closing notice alone would remove one instance, but the
contradictory per-host line would remain. The detailed explanation limits the likely confusion.

#### Doubts

None.

#### What changed

A and C convinced me that the existing feedback already covers the appropriate scope. I still want the closing notice
corrected alongside the per-host wording, but see no reason to schedule that work separately now.

Option: A Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I replace a token in Settings, close Settings, choose **Save** on the prompt, and click over to Search or another
section while it finishes. On one host the new token installs fine, but Farhelm cannot confirm that old temporary copies
were removed. A banner tells me to check Credentials "for hosts that missed it." That briefly worries me that the host
still has the old token, though when I open Credentials the detail line explains that the new token is already in place
and only cleanup could not be confirmed.

#### Decision

Leave the landed wording alone for now. Align the close-time banner together with the per-host warning wording if and
when the broader mislabeling of post-install credential warnings is addressed.

#### Why

Hitting a temp-copy cleanup failure specifically during a closing save after navigating away is uncommon, and opening
Credentials already shows that the new token is in place. Fixing only the one close-time notice in `settings/editing.rs`
still leaves the main per-host line in `settings/credentials.rs` saying `"Saved, but couldn't deliver to <host>"`, as
well as the `"Credentials not delivered"` labels in Host details and the attention list. All of those share the same
root cause in `credential_delivery.rs` and are already tracked together in
`review_feedback_queue/extra-step-flagged-as-undelivered-credentials.md`, so fixing the pattern in one pass beats
patching one rare banner alone.

#### What the user would still run into

When only temporary-copy cleanup or Git helper setup fails during a closing save after moving to another page, the
banner still says "for hosts that missed it," and Credentials still prefixes the host line with "couldn't deliver to"
before explaining the token is in place. Nothing fundamental requires this—updating the string in `editing.rs` would fix
the banner—but the coincidence is uncommon and the detail text clarifies it right away.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I replace a token in Settings, close Settings, choose **Save** on the prompt, and click to another section while it
finishes. On one host the new token installs fine, but Farhelm cannot confirm that old temporary copies were removed. A
banner tells me to see Credentials "for hosts that missed it." I briefly worry the host lacks the new token, though
opening Credentials immediately explains the token is in place and only cleanup could not be confirmed.

#### Decision

Leave the closing notice as landed for now, and update it together with the per-host warning wording when the existing
queued issue about mislabeled post-install credential warnings is triaged.

#### Why

Hitting a cleanup failure during a closing save after moving to another section is uncommon, and the notice still leads
to Credentials, where the detail line says the token is in place. Fixing only the close-time notice in
`settings/editing.rs` leaves `settings/credentials.rs`, Host details, and the attention list still labeling cleanup and
Git-helper failures as undelivered credentials. In the common case—a connected host that actually failed to install the
token—"hosts that missed it" is clearer until all of those surfaces separate post-install warnings from missed
deliveries together under `review_feedback_queue/extra-step-flagged-as-undelivered-credentials.md`.

#### What the user would still run into

If only cleanup fails (or a slow delivery hasn't answered within the 20-second bound) during a closing save after moving
away, the notice says "for hosts that missed it," and Credentials still prefixes the host line with "couldn't deliver
to." Nothing fundamental requires this—rewording the notice or splitting warning kinds would avoid it—but the
coincidence is uncommon and the detail text clarifies it.

#### Doubts

None.

#### What changed

Held Option A. Member B's strongest point is that the closing notice can state something Farhelm knows is inaccurate
(including on a 20-second timeout), yet B also agrees a standalone change for this notice isn't worth it. Spawning a
follow-up plan now from this review isn't justified when `extra-step-flagged-as-undelivered-credentials.md` already
tracks the whole pattern for normal triage.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I replace a token and one server couldn't take it. I fix the server, and Settings tells me to edit the credential, enter
the token again and save. The field says "Token saved", and GitHub showed me that token only once, so I leave it empty
and press Save. The editor closes and the warning is gone. I believe it worked. Later an agent on that server fails to
sign in.

#### Decision

Fix it now. Save is unavailable until I paste a replacement. Leaving the editor without saving keeps the warning. The
retry advice also mentions Retry in the host's menu, which sends the saved token without pasting.

#### Why

- **It looks like success when nothing was sent.** The new advice leads people straight to this editor.
- **A blank Save has no use.** It changes nothing stored. Adding a credential already disables Save while the token is
  blank.
- **Back and Cancel also erase the report.** Fixing only Save would leave that hole.
- **The fix is small.** It needs one button condition, keeping the list on Cancel, one sentence, and updates to tests
  that expect the old behavior. It adds no new state. Making Save resend the stored token would need new behavior, and
  Retry already does that by reconnecting.

One correction to the brief: hosts that are offline when you save aren't listed. They get the token when they reconnect.
The listed hosts were connected but failed or were too slow.

#### What the user would still run into

The warning can remain in Settings after a host has since received the token, until another save or Settings closes.
Nothing fundamental requires that. Removing it means following each host's live status. That already happens today, and
it errs on the safe side.

#### Doubts

I confirmed from source, not by running it, that Retry is offered on connected hosts. That it resends the token comes
from a queued finding and the spec.

Option: C Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

One of my connected servers couldn't take a new token. I fix it, reopen the credential and see "Token saved", so I press
Save with the field empty. The editor closes and the warning is gone. I believe it worked, until an agent there fails to
sign in.

#### Decision

Plan a small follow-up now:

- Save is unavailable until I paste a replacement. Spaces alone don't count.
- Back and Cancel keep the warning.
- The warning names the credential, and only a later save or delete of that credential clears it.
- The retry advice also mentions Retry in the host's menu, which sends the saved token without pasting.

#### Why

- **It looks like success when nothing was sent.** The new retry advice leads people straight into it.
- **A blank Save has no use.** It changes nothing stored, and adding a credential already disables Save while the token
  is blank.
- **Naming the credential matters more once warnings survive Cancel.** I could open and leave a different credential
  with the old warning still showing. With the name recorded, saving one credential no longer has to erase another's
  warning.
- **It needs no new way to deliver tokens.** Retry on the host already covers people who no longer have the token, so a
  new button isn't needed.

#### What the user would still run into

The warning can stay in Settings after the host has since received the token. Nothing fundamental requires that.
Removing it means following each host's live status. That happens today too, it errs on the safe side, and the host's
details show the current state.

#### Doubts

That Retry resends the token comes from a queued finding and the spec. I didn't run it.

#### What changed

I moved from a direct fix to a small plan. C is right that existing tests deliberately cover blank saves, and I found
that they also cover Back clearing the report. The host line's wording is in the spec too. B persuaded me to name the
credential and to treat spaces as blank.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I replace a token and one of my connected hosts fails to install it. I fix the problem, reopen the credential and press
Save. Farhelm says it already has my token. When the editor closes and the warning disappears, I take that as
confirmation the retry worked.

I'd be annoyed to discover the host still has the old token when my next agent fails to authenticate.

#### Decision

Disable Save when a replacement token is empty or contains only whitespace. Keep the previous delivery report when I
leave the editor through Back or Cancel, and identify the credential the report concerns.

#### Why

The brief's offline example needs correcting. Already disconnected hosts aren't included in the save report. A connected
host that fails installation provides a real example.

The credential's name and kind are fixed. With no replacement token, there's nothing to save. The helm already treats
blank replacements as unchanged and attempts no delivery. The editor should reflect that, including when deciding which
drafts need saving on close.

Back and Cancel currently erase the report too. Leaving that behavior would make the obvious way out of the empty editor
hide the same information.

This is worth addressing now. It requires no new delivery mechanism or exposure of the stored secret.

#### What the user would still run into

An immediate retry still requires pasting the token again. A dedicated Retry action using the stored value could remove
that inconvenience. It matters mainly when delivery fails and the user no longer has the original token handy.
Reconnection also retries delivery.

The report describes the last save. Host details can show a subsequent recovery.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

A connected host fails to install my replacement token. I fix the host and reopen the credential. The field says my
token is saved, and Save is available. I press it, the warning disappears, and I assume delivery succeeded.

I might no longer have the original token to paste again. I'd want a clear way to retry using the saved value.

#### Decision

Plan a follow-up to disable Save for empty or whitespace-only replacements, preserve the existing report on Back and
Cancel, and name the affected credential. Explain how to reconnect a connected host using Retry in its menu in the main
window's Hosts panel.

#### Why

A blank replacement changes nothing and sends nothing. The editor should treat it consistently as unchanged, including
when checking for unsaved drafts on close.

I verified that Retry reconnects a connected host and that reconnection attempts delivery using the stored choices. This
provides a recovery path without exposing the secret or adding another delivery mechanism.

Retaining the report also makes identifying the credential more important. Otherwise opening a different credential and
backing out can leave the user guessing which token the warning concerns. That requires keeping the report's identity
independently of the latest editor.

#### What the user would still run into

Retry requires leaving Settings and reconnecting the host. A dedicated delivery action could avoid both, but this is an
occasional recovery operation. The save report can also outlast a subsequent recovery. Keeping it current would require
tracking live delivery outcomes.

#### Doubts

None.

#### What changed

A identified a useful existing recovery action that I had overlooked. I would include that advice. I still favor a
planned change because retaining and identifying reports, handling whitespace consistently and revising the existing
blank-save expectations go beyond a button condition.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I replace a token and one host misses delivery. Settings pins a warning and lists the host. After I fix the host, I open
that credential to retry. Its name is read-only, the **Token** box is empty with placeholder
`"Token saved; paste a new one to replace it"`, and the primary **Save** button is active. Because the token is already
saved, I press **Save** without pasting it again. The editor closes and every delivery warning in Settings disappears,
so it looks like delivery succeeded—even though Farhelm sent nothing and the host still lacks the new token.

#### Decision

Plan a follow-up to disable **Save** in the credential editor while the replacement token box is empty, and stop
**Back** and **Cancel** from clearing an existing delivery warning.

#### Why

An active **Save** button on an editor whose only editable field is blank invites a false retry and silently wipes the
Settings warning without touching any host. That contradicts what the user just saw and sits directly beside the retry
guidance this plan added. In `settings/credentials/editor.rs`, creating a new credential already disables **Save** when
the token is blank; doing the same for replacements removes a pointless no-op `PUT` path, and keeping `undelivered` on
`Back`/`Cancel` stops a user who opens Edit and backs out from losing the warning. Planning it rather than patching
directly is right because `R-4G1V6` and existing tests explicitly cover blank replacements, and planning can also weigh
whether an explicit Retry action is worth adding.

#### What the user would still run into

Triggering an immediate retry from Settings without waiting for a host reconnect still requires pasting the token again,
which is inconvenient for one-time tokens no longer on the clipboard, and the warning line still does not name which
credential failed. Nothing fundamental requires either—the helm already stores the secret and can push by credential
name—but reconnecting the host retries automatically and the overview note explains both paths.

#### Doubts

A sensible alternative inside the follow-up plan is adding an explicit **Retry delivery** button on the overview instead
of requiring re-paste, though disabling blank **Save** is still needed either way.

Option: B Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I replace a token and one connected host fails to install it. Settings pins a warning and lists the host. After I fix
the host, I open that credential to retry. Its name is read-only, the **Token** box is empty with placeholder
`"Token saved; paste a new one to replace it"`, and the primary **Save** button is active. Because the token is already
saved—and a provider like GitHub shows a new token only once—I press **Save** without pasting it again. The editor
closes and all delivery warnings in Settings vanish, making it look like the retry worked when Farhelm sent nothing.

#### Decision

Plan a follow-up to disable **Save** while the replacement token box is empty or whitespace-only, keep existing delivery
warnings when leaving via **Back** or **Cancel**, and identify which credential the report belongs to.

#### Why

An active **Save** button on a single-field editor with nothing typed invites a false retry and silently clears Settings
warnings without touching any host. In `settings/credentials/editor.rs`, adding a credential already disables **Save**
when blank; doing the same for replacements removes a pointless no-op `PUT`, and preserving `self.undelivered` on
`Back`/`Cancel` stops peeking at Edit from wiping the report. Planning a follow-up beats a direct patch because it
changes tested `R-4G1V6` GUI expectations and needs deliberate choices on naming the credential, whitespace handling,
and whether retry advice should mention **Retry** in a connected host's menu (which reconnects an active host) or keep
the current guidance.

#### What the user would still run into

Retrying immediately from Settings without reconnecting the host still requires pasting the token again, and the report
does not auto-clear once a host later receives the token. Nothing fundamental requires either—the helm holds the stored
token and live host state—but both are small since reconnection retries automatically and staying cautious avoids false
reassurance.

#### Doubts

None.

#### What changed

Held Option B and corrected my scenario to a connected host that failed install (offline hosts aren't listed in
`delivery_failures`). Member A's Option C is tempting because disabling blank **Save** is small, but changing
`R-4G1V6`'s GUI behavior, naming the credential (Member B), handling whitespace, and checking whether advising **Retry**
on a connected host is safe warrant a planned follow-up rather than an unreviewed direct edit.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I have unsaved edits in several Settings forms, close Settings, and choose Save. In the moment that takes, I also press
Save in the credential editor and then go to Search. I can hardly picture doing this, because I just asked Farhelm to
save everything. If it happened, Settings would close and I wouldn't be told there that a host missed the token. The
host itself would still show a warning in the main window.

#### Decision

Leave it as landed, and let the queued item go through normal triage.

#### Why

- **It's rarer than the brief says.** Settings saves are answered in order. With one earlier form, that form finishes
  first, and closing then picks up the credential save and its warning. From the code, it takes at least two other
  unsaved forms ahead of the credential, plus the extra Save at the right moment, the move to Search and a failed
  delivery.
- **Little is lost.** The token is stored, the host turns amber with the reason, and reconnecting retries.
- **If it's ever fixed, block the overlap.** Making the editor's Save unavailable while closing saves everything follows
  the rule for short operations. That's better than more tracking of which save finished first. It doesn't justify a
  plan now.

#### What the user would still run into

In that sequence, Settings closes without showing its report. Nothing fundamental requires that. Removing it takes
blocking the editor's Save during a closing save, or comparing the delivery reports from before and after the whole
close. A typical user won't meet it.

#### Doubts

I traced the order of replies in the source and didn't run it. If credential saves later stop waiting their turn, which
`TODO.md` names as a candidate, this gets easier to hit and should be fixed as part of that change.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I paste a new Tensorlake key and a new GitHub token, close Settings, and choose Save. Farhelm checks the key first,
which can take many seconds. The token editor is still there with a working Save button, so I press it. A host misses
the token. When the key finishes, Settings closes, and I assume everything worked.

#### Decision

While Settings is saving everything before closing, the Save button in an open editor is unavailable. Do this in the
same follow-up as Q2.

#### Why

- **It's more reachable than I said.** The key check runs outside the ordered queue and can take 20 seconds. The
  credential save can finish during it, and closing then never sees the warning.
- **The button shouldn't be live.** I've already asked for that save. The Save buttons on ordinary Settings pages are
  unavailable at this point, and the editor's is an oversight.
- **The fix is tiny.** The code that draws the button already belongs to the dialog that knows a closing save is
  running. It needs one condition and a test, on the same button Q2 changes. It adds no new state, and it removes the
  overlap instead of tracking which save finished first.

It remains uncommon, and the host keeps its own warning. I wouldn't plan it if the fix were larger.

#### What the user would still run into

I can't push the token save ahead while the key is being checked. Allowing that would mean coordinating competing
results. It would bother few people, since that save is already queued.

#### Doubts

I traced this in the source and didn't run it. The block should apply only to a closing save. A page's own Save
shouldn't hold up an unrelated editor.

#### What changed

B's Tensorlake example did. I had said it took two other unsaved forms ahead of the credential, because Settings saves
are answered in order. The key check isn't ordered, so one is enough, and the window is seconds long. C's "fraction of a
second" doesn't hold in that case either. C is still right that the harm is modest, but the fix is trivial enough to be
worth making.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I update my Tensorlake key and a GitHub token together. I agree to save both before closing. While Farhelm checks the
key, the token editor still offers Save, so I press it and start searching for another setting.

Settings eventually closes. I'd assume both changes worked. I'd care if a host still had the old token and Farhelm had
received a warning about it.

#### Decision

While Settings is saving changes before closing, prevent individual editors from starting competing saves, by keyboard
or mouse. Keep Search and navigation available, and keep Settings open for delivery warnings without disturbing newer
input.

#### Why

The brief overstates the straightforward two-form case. Ordinary writes answer in order, and the closing sequence can
join a credential save that's still outstanding.

There's a stronger example. A Tensorlake key check can take 20 seconds and runs independently before the key write. A
credential save can finish during that check, remove its editor and leave the closing sequence unaware of its warning.
The problem also arises when another approved write intervenes before the credential's turn.

Ordinary page Save buttons already respect the ongoing save sequence. Apply that rule to editors too. This removes the
need to join editor saves started during closing or add bookkeeping for their completion order. Preserve the separate
case where Close waits for an earlier Save.

#### What the user would still run into

I can't accelerate one approved save while another is pending. Allowing that would require coordinating competing
results. The inconvenience is small because I already requested both saves and can still navigate.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: B, final answer

#### As the user

I replace my Tensorlake key and a GitHub token together. I choose Save before closing. While Farhelm checks the key, the
credential editor still offers Save. I press it and move to Search.

Settings eventually closes. I'd assume both changes worked, even though one host failed to receive the token.

#### Decision

Plan a focused follow-up to prevent independent editor saves while Settings is saving the changes I approved on close.
Keep navigation and Search available, and preserve the existing warning behavior when delivery fails.

#### Why

The strongest example needs only two drafts. Both can be entered on Credentials itself.

A changed Tensorlake key can trigger remote checks of recorded sandboxes and snapshots lasting up to 20 seconds. That
check runs independently of ordered writes. A manually submitted credential replacement can finish before the key check
succeeds and its subsequent write completes. The closing sequence then skips the vanished editor and misses its report.

Ordinary page Save buttons already respect the closing sequence. Extending that restriction to editor saves removes an
unnecessary interaction and the corresponding need to join competing saves. A Close pressed after an independently
started save must still wait for it.

#### What the user would still run into

Someone cannot independently accelerate a queued save while a preceding check runs. Supporting that would require
coordinating overlapping saves. This is a small inconvenience because the user has already requested both writes and can
continue navigating.

#### Doubts

None.

#### What changed

I agree with A and C that the ordinary Notifications example overstates the likelihood. Their argument overlooks the
independently running Tensorlake check, which creates a realistic opportunity without requiring three drafts or an
exceptionally fast remote failure. The host warning reduces the harm, but the existing pattern for preventing competing
saves makes the correction worthwhile.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I have unsaved edits in Notifications and an open credential editor, close Settings, and click **Save** on
`"Save changes before closing?"`. To hit this bug, while Notifications is still saving—normally a fraction of a second—I
would have to manually click the credential editor's own **Save** button and then switch to Search, and the credential's
push to remote hosts would have to fail and answer _before_ Notifications' local save finished. Only then would Settings
close without showing the missed-delivery warning, while the host itself still keeps its warning in the main window.

#### Decision

Leave as landed and let the queued review item go through normal triage (or stay untouched unless it comes up in
practice).

#### Why

This is a synthetic code-review interleaving that requires multiple unlikely steps at once: two unsaved forms including
a credential, a manual duplicate **Save** during a sub-second earlier save, and a remote credential push returning a
delivery failure before the earlier local database write completes. Even if it occurred, the credential is saved on the
helm and the host's own details and attention list still report the missed delivery. This plan did not touch
`settings/editing.rs`, and spending a follow-up or new concurrency test on a timing overlap no ordinary user will hit
isn't justified. If `SaveLoop` is later touched, replacing `has_delivery_warnings` with a starting `delivery_generation`
check (as `PendingClose` already uses) would close it simply without making all of Settings modal across 20-second
credential pushes.

#### What the user would still run into

In that narrow overlap, Settings closes without showing the missed-delivery banner or keeping Credentials open, leaving
the warning visible only on the host in the main window. Nothing fundamental requires this—tracking
`delivery_generation` across `SaveLoop` or busying editor **Save** buttons during a closing save would prevent it—but a
typical user won't hit this sequence.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I edit my Tensorlake API key and a GitHub token in Settings → Credentials, close Settings, and choose **Save** on
`"Save changes before closing?"`. While Farhelm verifies the Tensorlake key over the network, the credential editor
stays on screen with its primary **Save** button still looking idle and clickable. Thinking it hasn't been saved yet, I
click **Save** there. The credential save finishes first with a delivery warning, closes the editor, and then the
Tensorlake key finishes—at which point Settings closes right over the warning (whether I stayed on Credentials or moved
to Search).

#### Decision

Plan a follow-up to block individual Settings editors from starting competing saves while Settings is running a closing
save loop, matching how ordinary Settings pages already behave.

#### Why

I underestimated how reachable this is. In `settings/editing.rs`, `Edit::Key` precedes `Edit::Credential` in
`SettingsDialog::loaded()`, and `TensorlakeKey::save()` checks the key outside the ordered lane for up to 20 seconds
(`tensorlake_key.rs:601`). Meanwhile `page_answers` already marks page **Save** buttons busy during
`self.save_loop.is_some()`, whereas `credentials::Editor::footer` (and the recipe and custom-agent editors) checks only
`this.busy()`. Showing an idle primary **Save** button invites a duplicate click, letting the credential finish
mid-check and drop its warning when `advance_loop` skips the closed editor. Blocking editor saves while `save_loop` runs
follows Principle 7, makes all Settings footers consistent, and lets us remove the mid-loop `already_saving` join path
in `dispatch_edit` while preserving `PendingClose` for earlier saves.

#### What the user would still run into

While a closing save loop runs, I cannot manually press an individual editor's **Save** button to race ahead of the
queue. Nothing fundamental requires this—allowing overlap and tracking `delivery_generation` across `SaveLoop` would
permit it—but I just asked Farhelm to save everything and can still navigate or search, so the limit is small.

#### Doubts

None.

#### What changed

Changed from Option A to Option B. Member B's Tensorlake key-check example—confirmed in `tensorlake_key.rs:601`
(20-second check outside the ordered lane) and `editing.rs:861-885`—invalidated both my earlier sub-second local-write
assumption and Member A's ordered-channel argument. Blocking editor **Save** buttons during `save_loop` matches ordinary
Settings pages and simplifies `dispatch_edit`.

Option: B Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I save a token, land back where I was, and see a warning that stays put while I scroll. A test alert tells me to check
the saved topic. A failed attempt to restore confirmations reads as a normal sentence. That's what I'd expect from this
work.

#### Decision

Nothing else needs to happen beyond the blank-token fix in Q2.

#### Why

- **The three requested changes are in the commit.** The warning is pinned above the list, focus goes back to where it
  was, and both messages are corrected.
- **The report raises nothing else to act on.** Its open questions are Q2 and Q3, and its landing note is Q1. It
  recommends no new shared control, and I agree, since the existing heading and focus behavior were enough.
- **Neighboring problems are already queued.** They include unclear reasons in delivery warnings, hosts that never say
  how to send credentials again, and a slow token save holding up other Settings changes. None was caused by this plan.

#### What the user would still run into

- With many failed hosts, I scroll up to read the details. The pinned line tells me where they are, and pinning the
  whole report would crowd out the list.
- The per-host lines don't name the credential. Nothing fundamental requires that, and adding the name would be simple.
  I've usually just saved that credential, so it would rarely bother me. The queued item behind Q2 already asks for it.

#### Doubts

I read the change and the recorded test results but ran nothing.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I edit a credential near the bottom of a long list. I want to return to that row and immediately know whether anything
went wrong. If I test notifications while editing the topic, I want to know which subscription to check. If restoring
confirmations fails, I want to know whether Farhelm will still skip them.

The landed changes address those needs.

#### Decision

Leave everything else as landed. No additional shared warning control or follow-up is needed.

#### Why

The pinned summary lets focus return to the previous control or edited credential without concealing the warning. The
existing report provides the host details, retry instructions and reminder about restarting agents.

The ntfy message accurately describes server acceptance and points to the saved topic. The confirmation error retains
both the reason and the warning about confirmations.

The landed regression tests cover the small window, long report, keyboard scrolling, catalog refresh, focus after moving
on, notification wording and punctuation. The report records successful validation after the landing corrections. I
found no further issue in the change that warrants work.

#### What the user would still run into

A long delivery report takes scrolling. A shortcut to its first entry could save a little navigation, but Home already
gets there and the warning explains where to look.

Server acceptance cannot establish that the phone received the notification. Running agents retain their existing
environment until restarted. Both limitations are explained where relevant.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

After saving a credential far down a long list when a host misses delivery, focus returns to where I was instead of
jumping to the top, while a compact warning stays pinned above the list and lets me scroll up to see which hosts failed
and how to retry. In Notifications, **Send test** clearly refers to "the saved topic" so unsaved edits in the form
aren't mistaken for what was tested. When restoring session confirmations fails, the error message no longer shows
doubled punctuation.

#### Decision

Do nothing else for this plan; leave the rest of the landed changes as they are.

#### Why

The landed commit (`b0920e185`) satisfies all three goals cleanly with focused changes, removes the covered `TODO.md`
entries, updates `CONTRACT/environments-credentials.md` (`R-JTP60`), and adds a changelog fragment. The other
`"this topic"` strings in `settings/ntfy.rs` sit directly on the Topic field's own help and URL-mismatch warning, where
"this topic" is accurate. The existing heading band, outcome line, and focus coordinator handled the warning and focus
return without needing a new shared control, and the only open issues in the report are already covered by Q1–Q3.

#### What the user would still run into

On a long credential or failure list, the pinned banner only alerts you to warnings, so you still scroll to the top to
read each affected host; finite screen space requires this. **Send test** still confirms only that the ntfy server
accepted the alert, not that your phone received it; the ntfy protocol does not report subscriber receipt, so this is
also fundamental.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

## Maintainer review

Agreed without giving a reason.
