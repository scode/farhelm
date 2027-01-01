# Leftovers from checking the current Farhelm ID holder on duplicate-host refusals

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of duplicate-host-refusal-lookup
- Commit: f92ccd8a264e355ddea86e6223422c88cef75862
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

After updating Uninstall, failed session operations, clearing a managed checkout cache, and container readiness checks
to verify which host entry currently holds a colliding Farhelm ID and display that ID with any spaces shown as visible
markers (so hidden or trailing spaces are obvious), four questions remained:

- **Q1 (Checkout Trash duplicate-ID error):** Listing or deleting Checkout Trash on a host that hits a Farhelm ID
  conflict now says only "Farhelm ID conflict. Check the Hosts panel in the main window." without naming the colliding
  ID or current holder (previously it named an entry, though possibly a stale one). Should Checkout Trash show the ID
  and current holder inline, or leave it pointing to Hosts?
- **Q2 (Three other error messages that omit the ID and holder):** Refused terminal or chat connections, notices about a
  session action that failed after Farhelm stopped waiting for it, and failed background setup jobs for a container or
  sandbox (such as launching a new Tensorlake sandbox) also omit the colliding ID and holder name, and simply point to
  Hosts (they only carry plain error text, so quoting an ID whose spaces are already visibly marked would distort the
  markers when displayed again). Should any of them be updated to show the ID and current holder inline, or stay as
  landed?
- **Q3 (Changed Farhelm ID during Uninstall sign-in):** If a host reports a different Farhelm ID from its saved one
  (rather than colliding with another entry) while Uninstall waits for SSH sign-in, Uninstall stops safely but shows
  generic "isn't connected" / reconnect advice instead of explaining the changed identity and pointing you to check the
  address or adopt it in Hosts. Should Farhelm fix this directly now, plan it, or leave it as landed?
- **Q4 (Anything else):** Beyond Q1–Q3, does anything else from these duplicate-host refusal changes need attention?

## As the user

- **Q1:** While I am listing or deleting Checkout Trash on a connected host, that host drops into a Farhelm ID conflict.
  Its card says there is a Farhelm ID conflict and sends me to the Hosts panel in the main window. I already know which
  host card failed and I have to go to Hosts to resolve the conflict anyway.
- **Q2:** A terminal or chat fails to connect, a late session-action notice arrives, or a background setup job for a
  container or sandbox fails because of a Farhelm ID conflict. Telling me it is a Farhelm ID conflict and sending me to
  Hosts (while the unavailable-session card already shows full conflict details) gives me what I need to act.
- **Q3:** I confirm Uninstall and answer an SSH sign-in prompt. Meanwhile Farhelm discovers the address now reaches a
  different installation. Uninstall stops, which is right, but tells me the host is not connected and to reconnect it —
  contradicting Hosts right beside it, which says the host's identity changed and offers Adopt or an address fix.
- **Q4:** Uninstall, session operations, clearing checkout caches, and container readiness checks now verify the current
  holder, display spaces in the Farhelm ID clearly the same way Hosts does, drop internal host numbers, never advise
  uninstalling or deleting another entry, and point to Hosts.

## Decision

- **Q1 — Confident:** Leave Checkout Trash as landed, with no follow-up; explaining the conflict and directing users to
  the Hosts panel in the main window is enough.
  - _Limits:_ You must open Hosts to see the colliding ID and current holder (and if Hosts changed later, the original
    match might no longer show there). This is avoidable by carrying full conflict details through Trash's listings and
    saved notices, and small because Trash only talks to connected hosts (making this a narrow mid-request race) and
    resolving the conflict happens in Hosts anyway.
- **Q2 — Confident:** Leave all three error messages as landed, with no follow-up; keep them explaining the Farhelm ID
  conflict and pointing to Hosts without quoting the ID or holder name.
  - _Limits:_ None of the three shows the ID or holder inline (and if a failed brand-new sandbox was cleaned up
    automatically, Hosts would no longer list it). This is avoidable by passing separate conflict details through all
    three flows, and small because all three only occur in rare mid-request races or after a host was already accepted,
    the unavailable-session card already covers sessions once status catches up, and new sandboxes generate fresh IDs.
- **Q3 — Confident:** Make a small direct fix now so that if a host changes identity (or hits an incompatible version,
  another owner, or an unverified identity) while Uninstall waits for SSH sign-in, Uninstall shows its existing specific
  guidance (including checking the address or choosing Adopt in Hosts) instead of generic "isn't connected" advice. Keep
  the separate message for a mismatch spotted by Uninstall's own check while Hosts still thinks the host is connected
  directing you to Retry in Hosts first (since Hosts does not offer Adopt yet).
  - _Limits:_ When Uninstall's own check spots a different ID while Hosts still shows the host connected, you still
    choose Retry in Hosts before seeing Adopt or another remedy. This is avoidable by having Uninstall trigger a
    connection refresh automatically, and small because this mid-check race is rare and Retry is one click away.
- **Q4 — Tentative:** Nothing else needs to happen beyond Q3; leave the shared refusal wording and everything else as
  landed.
  - _Limits:_ A retained failed Uninstall run left on screen after you fix the conflict in Hosts still uses present
    tense ("matches the ID of") rather than past tense ("matched ... when Farhelm checked"). This is avoidable by
    rewording the shared refusal text across the app and helm, and small because the message already says the host
    "reported" the ID, tells you to resolve it before choosing Uninstall again, never advises deleting another entry,
    and also serves live container readiness checks where present tense reads naturally.

## Why

- **Q1 & Q2:** All four surfaces are rare mid-request or post-admission paths where no conflict remedy exists on the
  surface itself. Plumbing `DuplicateIdentityRefusal` through Checkout Trash (`HostTrash`, `HostSnapshot`, `Notice`,
  `Outcome`), terminal/chat stream detach (`route_stream`), persisted late notices (`LateReport::problem`), and
  background environment jobs (`PodmanPlaces::ready`, `tensorlake_add.rs`) adds cross-cutting state and wire/storage
  changes for very little user benefit.
- **Q3:** In `crates/farhelm-helm/src/provisioning/service.rs`, `uninstall_after_sign_in` guards
  `check_uninstall_identity` behind `&& matches!(now.state, HostState::Duplicate { .. })`. Removing that one-line filter
  simplifies the code, adds zero new state, wording, or database reads for non-duplicates, and fixes four broken states
  (`IdentityMismatch`, `VersionSkew`, `OwnedElsewhere`, `IdentityUnverified`) from falling through to `not_connected()`.
  Keeping `uninstall_refusal::changed_identity()` pointing to Retry avoids promising Adopt before Hosts has seen the
  mismatch.
- **Q4:** Commits `28be901a6` (#7532) and `494f4e6ee` (#7536) cover all remaining routes cleanly and resolve the Clippy
  size warnings and review queue item. Setup and Update needed `"when Farhelm checked"` because they give inline
  entry-removal advice where stale text could cause deletion of the wrong entry, whereas these refusals only point to
  Hosts and also power live container readiness checks.

## Where the members differed

- **Q1 and Q2:** All three members agreed unanimously and confidently from Round 1.
- **Q3:** In Round 1, A chose Option A (leave as landed because Hosts already shows the mismatch), while B (Option B)
  and C (Option `other`, keeping `changed_identity()` pointing to Retry) recommended removing the duplicate-only filter
  in `uninstall_after_sign_in`. In Round 2, A moved to join B and C (manually verified: A=B, B=B, and C=`other` all
  specify the exact same direct fix removing the duplicate-only filter while keeping `changed_identity()` intact),
  making Q3 unanimous and confident.
- **Q4:** Across both rounds, A and C chose Option A (leave as landed), while B chose `other` to change the shared
  refusal text to past tense ("matched ... when Farhelm checked") so retained Uninstall failures don't appear to
  contradict Hosts after a fix. Because nobody moved in Round 2, Q4 ended as tentative (2–1) to leave as landed.

## Members' answers

### Q1: A, first answer

#### As the user

I open Checkout Trash to free disk space. While it's reading a host or deleting from it, that host reconnects and turns
out to have the same Farhelm ID as another entry, perhaps because I added one machine twice or cloned it. Its card says
there's an ID conflict and to check Hosts. I know which host it is, since the message sits in its card. I have to go to
Hosts anyway, because nothing in Trash can fix this. I wouldn't miss the ID.

#### Decision

Leave it. Trash says what kind of problem it is and sends me to Hosts, which shows the ID and the other entry.

#### Why

The message is short, true and points to the right place. The old one could name the wrong entry.

It's also rarer than the brief suggests. Trash only reads and deletes on connected hosts, and a host already in conflict
isn't connected. Its card says it isn't reachable. This message needs the conflict to appear around the moment of a
request.

Trash keeps errors as plain text, both for listings and for its lasting deletion notices. Showing the ID would mean
carrying extra data through both for a detail that's one panel away. Option B isn't really a separate small fix, since
putting the escaped ID into that text would garble it.

#### What the user would still run into

They must open Hosts to see the ID and the other entry. Nothing fundamental requires that. Removing it means carrying
the structured conflict details through Trash's listing and notice errors. A typical user is unlikely to see this, and
has to visit Hosts to fix it anyway.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I’m clearing disk space across several hosts. One host’s trash can’t be checked or deleted because its Farhelm ID
conflicts with another entry. I want to know which host failed, whether its files were deleted, and where to fix the
problem. The other entry’s name would be useful, but I’d go to Hosts anyway.

#### Decision

Leave Checkout Trash as landed. Keep the conflict explanation and direction to the Hosts panel.

#### Why

Trash identifies the affected host and refuses the operation safely. Hosts has the information and controls needed to
resolve the conflict.

Trash ordinarily reads only connected hosts. Seeing this particular refusal requires the host to become a duplicate
between the app seeing it connected and Farhelm handling the request. An already disconnected host gets an unavailable
message instead.

The helm already supplies the structured information. Showing it would require changing how Trash keeps and renders
failed reads and deletion notices, including notices that survive a disconnect. That’s more work than the extra context
warrants here.

#### What the user would still run into

Someone who hits this timing window has to open Hosts to see the conflicting ID and holder. A later change could mean
the original match is no longer visible there. Preserving the structured refusal in Trash would avoid that
inconvenience. The narrow timing window and the need to visit Hosts to resolve the conflict make it small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I open Checkout Trash to clear old checkouts on a host I am using. While a Trash request is on the way, that host drops
and hits a Farhelm ID conflict with another host entry. For a listing check, the card quickly switches to saying the
host isn't reachable. If I had just confirmed a delete in that exact moment, the notice under that host's card says
"Farhelm ID conflict. Check the Hosts panel in the main window." I already know which host card failed, I cannot resolve
an ID conflict from inside Trash anyway, and I have to go to the Hosts panel to see my options and fix it. I wouldn't
mind looking up the ID and the other entry there.

#### Decision

Leave Checkout Trash as landed, without a follow-up. Telling the user there is a Farhelm ID conflict and sending them to
the Hosts panel in the main window is enough.

#### Why

Trash only sends list and delete requests for hosts that are currently connected (`trash.rs` skips disconnected hosts
and shows an unreachable message instead). A user can only see a duplicate-ID error in Trash if a host disconnects and
hits a conflict in the narrow race window while a Trash request is in flight—and for a list request, `TrashButton::sync`
drops the error as soon as the host-state update arrives. Even on a delete race, the notice appears under that host's
card and no longer names a stale entry. Showing the ID and holder inline would mean threading `DuplicateIdentityRefusal`
through `HostTrash`, `HostSnapshot`, `Notice`, `Outcome`, and `send_unordered`, adding state across Trash for a rare
race on a surface that cannot fix the conflict.

#### What the user would still run into

Checkout Trash omits the colliding Farhelm ID and current holder on a duplicate-ID delete race, so the user has to open
Hosts to see them. Nothing fundamental requires this—the UI channel already carries the structured refusal—so removing
it would take plumbing that field through Trash's listing and notice types. A typical user is very unlikely to hit this
race or be bothered by clicking over to Hosts, where the fix lives anyway.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I click a session and its terminal or chat won't connect because its host now conflicts with another entry. Or a notice
tells me that an earlier action failed for that reason. Or a launch into a new sandbox fails that way, which I can
hardly picture happening. In each case I want to know what's wrong and where to fix it. The long ID means nothing to me
until I'm comparing entries, and I do that in Hosts.

#### Decision

Leave all three as they are. They explain the conflict and send the user to Hosts.

#### Why

All three use a clear sentence: this host reported a Farhelm ID that matched another entry's ID, so resolve it in the
Hosts panel in the main window. That's enough to act on.

For a refused terminal or chat, the card shown for an unavailable session already gives advice based on the current
holder. The plain message mostly covers the short time before that card appears.

A late notice reports something that has already happened, so sending people to the current state in Hosts is safer than
naming an entry that may have changed since. A new sandbox sharing an ID should hardly ever happen, because Farhelm
clears that state from its own sandbox snapshots.

Showing the ID would mean adding structured data to three separate paths, for very little benefit.

#### What the user would still run into

They must look in Hosts for the ID and the other entry's name. Nothing fundamental requires that. Removing it means
giving each path a structured error. A typical user would rarely see these messages and needs Hosts for the fix
regardless.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I reopen a session and its terminal won’t connect. I want to know why and how to get back in. If a notification arrives
later about a failed action, I also need to know which action and session it concerns.

A failed sandbox launch is different. If Farhelm has already cleaned up the sandbox, I could follow its advice to Hosts
and find no conflict there.

#### Decision

Leave all three messages as landed. Keep the detailed comparison in Hosts and on the unavailable session card.

#### Why

The unavailable session card already follows changes to the host list and explains the current conflict. A second
explanation in the connection error adds little.

Late notices identify the action, host and intended session. They would need to arrive after the 20-second wait and
encounter a duplicate refusal, which normally happens locally before contacting a host.

The sandbox case has the weakest recovery advice, but prepared sandboxes generate fresh installation IDs. The ordinary
initial connection also has its own duplicate diagnosis. A duplicate arising during subsequent session creation would be
exceptional.

Carrying structured evidence through connection errors, saved notices and background job results would introduce three
separate changes for little ordinary benefit.

#### What the user would still run into

An old notice may describe a conflict that Hosts no longer shows. Successful cleanup can remove the failed sandbox
entirely. Keeping the ID and holder with each result would preserve the original evidence. These are small limits given
the circumstances required, though I’d reconsider if users report repeated sandbox collisions.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I only hit these three messages in unusual timing or background failures: trying to open a session's terminal or chat
right as its host drops into an ID conflict, getting a late notification after a slow session action timed out and then
failed on a conflict, or having a background container build or new sandbox launch fail after it already started. In
each case, Farhelm tells me there is a Farhelm ID conflict and sends me to the Hosts panel. For a terminal or chat, the
pane switches to the unavailable-session card (which already shows the ID, holder, and fixes) as soon as the host status
catches up. I cannot fix a host conflict from a terminal status line, a bell notice, or a background job log, so going
to Hosts is what I expect.

#### Decision

Leave all three plain-text surfaces as landed, pointing users to the Hosts panel in the main window without quoting the
colliding Farhelm ID or holder name.

#### Why

All three are rare race or post-admission paths, while every primary surface (Hosts, the unavailable-session card,
Setup, Update, Uninstall, immediate session/cache refusals, and container/recipe/launcher checks) already shows the
escaped ID and confirmed current holder. Carrying structured `DuplicateIdentityRefusal` fields here would require
changing the terminal/chat WebSocket detach protocol (`route_stream`), the persisted SQLite `notices` schema
(`LateReport::problem`), and free-form background provisioning/build step messages (`PodmanPlaces::ready`,
`tensorlake_add.rs`). That is real cross-cutting complexity for low-frequency edges where the user still must go to
Hosts to act.

#### What the user would still run into

None of these three messages shows the colliding Farhelm ID or current holder inline, and if a brand-new sandbox launch
failed on an ID conflict and cleaned up its temporary entry, Hosts wouldn't list that deleted sandbox anymore. Nothing
fundamental prevents adding structured refusal fields to those three channels, so removing the limit would take
extending those wire/storage formats and renderers. Typical users are unlikely to hit these races (and hitting an ID
collision on a brand-new sandbox is extraordinary), and in normal use Hosts has the full details.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I'm retiring a host. I choose Uninstall, confirm, and sign in over SSH. Meanwhile Farhelm discovers that the address now
leads to a different installation, perhaps because I rebuilt the machine. Uninstall stops and says the host isn't
connected, so I should reconnect and try again. That's a bit off. But the host's row in Hosts now says its ID changed,
shows both IDs, and tells me to choose Adopt or fix the address. I'd work it out from there.

#### Decision

Leave it. Uninstall removes nothing, and Hosts already explains the changed identity and what to do.

#### Why

The ordinary case already works. If Farhelm knows about the changed identity when I choose Uninstall, it explains it and
mentions both Adopt and correcting the address. Only a change discovered during the operation gets the generic advice.

That advice corrects itself. Reconnecting or choosing Retry reveals the mismatch in Hosts, and choosing Uninstall again
then gives the full explanation.

It needs two uncommon things at once, and the cost is one extra step. If someone is working here anyway, the check after
sign-in could reuse the existing explanation, which it now does only for duplicate IDs. It doesn't need new wording or a
plan.

#### What the user would still run into

One generic "reconnect" or "retry" message before they see the real reason. Nothing fundamental requires it. Removing it
means widening that check and adding a test. A typical user is unlikely to hit it, and the host's row explains the
problem.

#### Doubts

The fix for the sign-in case looks small enough that someone could reasonably just do it. I don't think the benefit
justifies separate work.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I confirm Uninstall and answer an SSH question. Meanwhile Farhelm finds that the address now leads to a different
installation. I'm told the host isn't connected and I should reconnect it. That sends me after a connection problem when
the real question is whether this is still my machine. Hosts tells me the truth, but the message I'm reading should too.

#### Decision

Make a small direct fix. If Farhelm learns during sign-in that it can't safely use the host, Uninstall gives the same
explanation it would have given at the start. For a changed identity, that means adopting the new one or correcting the
address. If Uninstall's own check finds the change first, keep sending the user to Retry and Hosts.

#### Why

The right explanation already exists. It's withheld only because the check after sign-in handles duplicate IDs and
nothing else. Removing that filter, plus a test, makes Uninstall answer the same way before and after sign-in. It adds
no state or new wording. It also covers an incompatible version, another Farhelm managing the host, and a host that
doesn't identify itself.

The other message should stay, because Hosts may not offer Adopt until it has checked again.

#### What the user would still run into

When Uninstall's own check finds the change first, they must choose Retry before Hosts explains the remedy. Nothing
fundamental requires that click. Removing it means having Uninstall refresh the connection, as Update does. Few users
would reach this, and Retry is easy.

#### Doubts

It's rare, so this is worth doing only as the small change described here, not as a plan.

#### What changed

I had already noted that the check could be widened, but treated the work as not worth doing. The others persuaded me
that this removes an arbitrary special case and corrects four misleading messages at once. That meets the "truly
trivial" bar for a rare problem.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I confirm Uninstall, answer an SSH question and get told to reconnect. If the address now reaches another machine,
that’s the first thing I want to know. I’d check the address before attempting another uninstall. If I deliberately
reinstalled the machine, I’d want to know how to recognize the replacement.

#### Decision

Make a small direct fix. Explain the changed identity, advise checking the SSH address, and suggest Adopt only if Hosts
offers it and the user recognizes the replacement. Keep Uninstall stopped.

#### Why

Farhelm already has this explanation when the mismatch is known before Uninstall starts. The advice shouldn’t depend on
whether the mismatch became known while I was answering a question.

The post-sign-in check currently singles out duplicates even though the existing refusal helper also handles changed
identities. Reusing that helper for the same host entry would preserve the specific guidance for both connected and
offline uninstall attempts.

There’s a separate fresh check that already explains the mismatch but can also encounter a missing identity. Keep Retry
there when Hosts still needs to establish what answered. Never promise that Adopt is available.

#### What the user would still run into

A user may need to choose Retry before Hosts can offer Adopt. Confirming the replacement is necessary. Requiring the
extra click is avoidable by requesting a connection refresh as Update does. I’d leave that small inconvenience alone for
this unusual case.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: B, final answer

#### As the user

I confirm Uninstall and answer an SSH question. Farhelm stops because the address now reaches a different installation.
Uninstall tells me to reconnect, while Hosts tells me the identity changed. Before trying again, I want to know whether
I’m about to uninstall from the wrong machine.

#### Decision

Make the small direct fix. When Hosts discovers a changed identity during sign-in, Uninstall should explain the change
and offer the same guidance as it would have before sign-in. Keep the existing Retry advice when Uninstall discovers the
mismatch first.

#### Why

The appropriate remedy depends on what Farhelm knows. If Hosts already offers Adopt, telling me to reconnect obscures
the decision I need to make.

Removing the duplicate-only filter in `uninstall_after_sign_in` lets the existing refusal helper explain changed
identities, incompatible versions, other owners and missing identities. It adds no state, wording or database reads for
those cases. Extend the existing sign-in regression test to cover the distinction.

The separate fresh probe can discover a mismatch before Hosts knows about it. Promising Adopt then would be premature.

#### What the user would still run into

When Uninstall discovers the mismatch first, I may need to choose Retry before Hosts offers a remedy. An automatic
connection refresh like Update’s could save that click. The uncommon timing and readily available Retry make this a
small inconvenience.

#### Doubts

None.

#### What changed

A makes a fair case that Hosts already gives the user a way forward. I still favor fixing this now because removing the
filter simplifies the existing check and makes four explanations consistent at once. The improvement costs less than
maintaining a special case for duplicates.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I confirm Uninstall on a host, and Farhelm asks me to sign in over SSH. While I am typing my passphrase or code, the
host reconnects and reports a different Farhelm ID than the one saved for it. Uninstall safely stops without touching
the host, which is what I want. What I would NOT want is a message saying "Farhelm can't uninstall from this host while
it isn't connected... Reconnect the host," when Hosts right beside it is telling me the host's identity changed and
needs Adopt or an address fix. Separately, if the host still looks connected in Hosts and Uninstall's own check is the
first thing to spot a different ID, telling me the answering install isn't the one on record and asking me to choose
Retry in Hosts and follow what the host list then says makes sense—Hosts doesn't offer Adopt until it checks again.

#### Decision

Make a direct small fix so that if a host enters a changed-identity (or other broken) state while Uninstall is waiting
for SSH sign-in, Uninstall shows its existing specific guidance (including checking the address or choosing Adopt in
Hosts) instead of saying the host isn't connected. Leave the separate message for a mismatch found while the host still
appears connected as-is, directing you to Retry in Hosts first.

#### Why

In `provisioning/service.rs`, `uninstall_after_sign_in` guards its call to `check_uninstall_identity` with
`matches!(now.state, HostState::Duplicate { .. })`. Because of that filter, `HostState::IdentityMismatch` (and
`VersionSkew`, `OwnedElsewhere`, `IdentityUnverified`) fall through to `not_connected()`, even though
`check_uninstall_identity` and `unusable_host` already produce the right refusal messages with zero DB reads for
non-duplicates. Deleting that one-line filter simplifies the code, adds no new state or wording, and fixes all four
states at once. By contrast, `uninstall_refusal::changed_identity()` runs when the sessions connection is still
connected, so Hosts has no Adopt button yet (and Retry may reveal a duplicate or unverified peer instead); rewriting
`changed_identity()` to suggest Adopt directly would mislead users.

#### What the user would still run into

If Uninstall's own check spots a different Farhelm ID while Hosts still believes the host is connected, Uninstall asks
you to choose Retry in Hosts before seeing Adopt or another remedy. Nothing fundamental requires that extra
click—Uninstall could refresh the host connection automatically as Update does—but this is a rare mid-probe race and
Retry is one click away.

#### Doubts

None.

Option: other Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I confirm Uninstall on a host, and Farhelm asks me to sign in over SSH. While I am typing my passphrase or code, the
host reconnects and reports a different Farhelm ID than the one saved for it. Uninstall safely stops without touching
the host, which is what I want. What I would NOT want is a message saying "Farhelm can't uninstall from this host while
it isn't connected... Reconnect the host," when Hosts right beside it is telling me the host's identity changed and
needs Adopt or an address fix. Separately, if the host still looks connected in Hosts and Uninstall's own check is the
first thing to spot a different ID, telling me the answering install isn't the one on record and asking me to choose
Retry in Hosts and follow what the host list then says makes sense—Hosts doesn't offer Adopt until it checks again.

#### Decision

Make a direct small fix so that if a host enters a changed-identity (or other broken) state while Uninstall is waiting
for SSH sign-in, Uninstall shows its existing specific guidance (including checking the address or choosing Adopt in
Hosts) instead of saying the host isn't connected. Leave the separate message for a mismatch found while the host still
appears connected as-is, directing you to Retry in Hosts first.

#### Why

In `provisioning/service.rs`, `uninstall_after_sign_in` gates `check_uninstall_identity` behind
`matches!(now.state, HostState::Duplicate { .. })`. Removing that one-line filter lets `IdentityMismatch`—as well as
`VersionSkew`, `OwnedElsewhere`, and `IdentityUnverified`—use the specific `unusable_host` messages Farhelm already has,
with zero new wording, zero new state, and zero database reads for non-duplicates. It makes the code shorter by deleting
a special case #7536 added only to stay scoped to duplicates. Meanwhile, `uninstall_refusal::changed_identity()` runs
while the host still appears connected in Hosts, so Adopt isn't available yet (and Retry may reveal a duplicate or
unverified peer); keeping Retry there avoids misleading users.

#### What the user would still run into

If Uninstall's own check spots a different Farhelm ID while Hosts still believes the host is connected, Uninstall asks
you to choose Retry in Hosts before seeing Adopt or another remedy. Nothing fundamental requires that extra
click—Uninstall could refresh the host connection automatically as Update does—but this is a rare mid-probe race and
Retry is one click away.

#### Doubts

None.

#### What changed

Nothing changed. Member A's best point—that this sign-in race is rare and Hosts already displays the mismatch right
beside the failed run—would normally argue for leaving it alone. I still hold my position because deleting the
`Duplicate`-only guard in `uninstall_after_sign_in` is truly trivial, removes a special case rather than adding
complexity, reuses already-reviewed wording, and fixes four broken states at once from giving a directly contradictory
"isn't connected" message. I keep `other` rather than B's `B` so the fix doesn't touch `changed_identity()`'s wording.

Option: other Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I have two entries reporting the same Farhelm ID. Uninstall, session actions, clearing checkout caches and container
checks now name the other entry only when Farhelm is sure, show the ID as Hosts does, and send me to Hosts. None of them
tells me to uninstall something from the wrong machine. That's what I wanted.

#### Decision

Nothing else needs to happen. Leave the rest as landed.

#### Why

The dangerous part is gone, which was advice that could point to the wrong machine, sandbox or container. I read the
shared wording, the holder lookup, the Uninstall checks and how the app shows these refusals, and they match the plan
and the updated rule. Uninstall still offers Remove, and a conflict found after confirmation still stops before anything
is removed.

I also looked for places in the app that drop the ID and show only the short fallback. Besides Trash, I found none that
an ordinary user would plausibly reach.

The nine remaining Clippy warnings are in code this plan didn't write, so they aren't a reason for a follow-up here.

#### What the user would still run into

None from this decision. Someone who cloned a machine and wants to keep both still has no way to give the copy its own
ID. That's older than this plan and already has its own item in the review queue.

#### Doubts

I read the code and the report but ran no tests, so I'm relying on the recorded results.

Option: A Confidence: confident Limits: none

### Q4: A, final answer

#### As the user

Uninstall fails because another entry has the same Farhelm ID. I go to Hosts and fix it. If the old failure is still
showing, it says the ID "matches" the other entry's. I'd read that as the reason the earlier attempt failed, then choose
Uninstall again. I don't think I'd doubt my fix.

#### Decision

Nothing else needs to happen beyond the Q3 fix. Leave the duplicate-ID wording as landed.

#### Why

The message is true when it appears. It says the host "reported" the ID and tells me to resolve the conflict "before
choosing Uninstall again", so it already reads as the explanation of one attempt.

Member B is right that Setup and Update say "when Farhelm checked", and that a failed Uninstall keeps its original
details. But the same shared sentence also appears in container checks, which describe the current situation, and in
immediate refusals. Present tense suits those. Changing it means updating both copies of the sentence, their tests and a
fixture, for a mismatch few people would notice and that misleads nobody into a harmful step.

#### What the user would still run into

A failed Uninstall left on screen can say "matches" after the conflict is fixed. Nothing fundamental requires that
tense. Removing it means rewording the shared sentence in the app and the helm. A typical user is unlikely to be
bothered, since Hosts shows the current state and Uninstall can be tried again.

#### Doubts

If someone edits this sentence for another reason, "matched" would be a reasonable improvement.

#### What changed

My decision didn't change. Member B found a real inconsistency that I missed, so my limits are now `small` instead of
`none`. In Q3 the message gives the wrong reason at the moment it's shown. Here it gives the right reason and only ages
slightly, which isn't enough to justify a follow-up.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

An uninstall fails because another entry holds the same Farhelm ID. I remove that entry or correct its address and
return to the failed operation. Its explanation still says the ID matches the other entry, while Hosts may now show a
different holder or no holder at all. I’d wonder whether my correction worked.

#### Decision

Make a small direct wording fix to say which entry held the ID **when Farhelm checked**. Keep Hosts responsible for
showing the current situation. Everything else looks settled.

#### Why

The landed changes correctly check the holder when refusing an operation. They also deliberately preserve that answer in
failed Uninstall runs, their copied diagnostics and other refusal messages. The shared wording nevertheless says the ID
“matches the ID of” the named entry.

Setup and Update already handle this distinction well by saying the IDs matched when Farhelm checked. Use the same
past-tense wording in the shared desktop and plain-text explanations. That preserves useful evidence without adding
another lookup or changing old failures whenever someone edits Hosts.

I’d also let the Q3 fix reuse the existing post-sign-in refusal explanations generally. That covers an unidentified
installation, incompatible version or different owner without another special case or separate plan.

#### What the user would still run into

A historical explanation can name a different entry from the one currently shown in Hosts. That’s necessary to explain
both what stopped the original operation and what needs attention now. Making the timing explicit resolves the apparent
contradiction.

#### Doubts

None.

Option: other Confidence: confident Limits: necessary

### Q4: B, final answer

#### As the user

Uninstall fails because another entry holds the same Farhelm ID. I correct the address or remove the unwanted entry,
then return to the failed operation. It still says the ID matches that entry. Hosts now tells me something different.
I’d wonder whether my correction worked.

#### Decision

Make a small direct wording change so a refusal says which entry held the ID when Farhelm checked. Leave the rest as
landed.

#### Why

The holder lookup is correct at the time of refusal. The failed Uninstall run deliberately retains that answer,
including for Copy. Other operation failures can also stay visible after the host list changes.

The shared explanation says the reported ID “matches the ID of” the named entry. Changing that to “matched the ID of”
the entry “when Farhelm checked” makes the timing clear. Setup and Update already use that distinction.

This requires adjusting the shared desktop and plain-text wording and their expectations. It needs no additional lookup,
refresh or stored information.

#### What the user would still run into

An earlier refusal can name a different holder from the one currently shown in Hosts. That difference is necessary to
preserve an accurate account of the failure while showing the current situation. The wording should make both answers
understandable together.

#### Doubts

None.

#### What changed

A and C establish that the landed lookup and refusal handling fulfill the plan. I agree. Their assessments don’t address
what happens after the user follows the advice and changes the host list. That’s an ordinary next step for someone
encountering this error, and the existing Setup and Update wording gives us a simple solution.

Option: other Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

Across Hosts, Uninstall, session actions, clearing checkout caches, Settings → Containers, Settings → Recipes, and the
New container launcher, duplicate Farhelm ID conflicts now name only a confirmed current holder, display the colliding
ID with spaces and control characters clearly visible and consistent with Hosts, and send me to the Hosts panel in the
main window to resolve them (while Uninstall keeps its Remove option). Nothing I tried around those flows leaves a
confusing gap or broken guarantee beyond the items already covered in Q1–Q3.

#### Decision

Nothing else needs to happen—leave the rest of `duplicate-host-refusal-lookup` as landed.

#### Why

Checking both landed commits (`28be901a6` and `494f4e6ee`), the plan, and the report shows every remaining route using
`host_client` or `route_active_session` is accounted for: folder browsing, checkout previews, cache clearing, tunnel
opening, bulk stops, tab-close notices, and container/recipe/launcher checks all propagate structured
`DuplicateIdentityRefusal`, while tunnel closing does not route through `sessions`, `launch-history` does not display
refusal prose, and plain-HTTP file transfers are covered by `R-JWFRY`. The `TODO.md` entry, the stale review-queue item,
the changelog fragment, `spec-lore/HISTORY.md`, and the four Clippy size warnings were all cleaned up at landing, and
the effort log update belongs to plan review rather than a code follow-up.

#### What the user would still run into

None.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q4: C, final answer

#### As the user

Across Hosts, Uninstall, session actions, clearing checkout caches, Settings → Containers, Settings → Recipes, and the
New container launcher, duplicate Farhelm ID conflicts now name only a confirmed current holder, display the colliding
ID with spaces and control characters clearly visible and consistent with Hosts, and send me to the Hosts panel in the
main window to resolve them (while Uninstall keeps its Remove option). Even if I look back at an older failed Uninstall
or session action after fixing the conflict in Hosts, I understand it explains why that past attempt failed, and the
only instruction it gives is to resolve the conflict in Hosts—not to delete anything blindly.

#### Decision

Nothing else needs to happen—leave the rest of `duplicate-host-refusal-lookup` as landed.

#### Why

Both landed commits (`28be901a6` and `494f4e6ee`) cover all remaining `host_client` and `route_active_session` routes
with structured `DuplicateIdentityRefusal` where appropriate, clean up `TODO.md`, the review queue,
`spec-lore/HISTORY.md`, the changelog fragment, and the four Clippy size warnings, and leave the effort update to plan
review. Setup and Update (`shared_identity`) needed past-tense `"matched ... when Farhelm checked"` because they give
inline removal advice (`"remove whichever entry you don't want"`), where acting on a stale run could delete the wrong
entry. The shared refusal in `duplicate_refusal_text` / `duplicate_identity_sentence` never advises deleting another
entry—it always points to Hosts—and it also serves live readiness checks in Settings → Containers, Settings → Recipes,
and New container, where present-tense `"matches"` reads naturally. Changing the tense across both formatters and tests
(plus a user-facing text review) is unnecessary churn for a minor phrasing preference on freshly landed text.

#### What the user would still run into

None.

#### Doubts

None.

#### What changed

Nothing changed. Member B makes a fair observation that an old failed Uninstall run stays visible in Hosts with
present-tense `"matches the ID of"` after the user resolves the conflict. That didn't change my mind because unlike
Setup and Update—which advise removing an entry and therefore need
`"when Farhelm checked. If Hosts shows the same conflict"` for safety—these refusals only point to Hosts, every other
failed-operation error in Farhelm similarly describes the state at failure without `"when Farhelm checked"`, and the
shared sentence also renders live container checks in Settings where present tense fits better.

Option: A Confidence: confident Limits: none
