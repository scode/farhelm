# Leftovers from checking duplicate host IDs and documenting the Retry schedule

- Outcome: confident
- Reserved: yes, Q1 risks losing user data or disrupting the wrong host if a user follows Uninstall advice pointing at a
  different machine, sandbox, or container
- Asked by: landed-plan review of host-identity-and-retry-guidance
- Commit: 6f9eeb97b4edaed58d427e797ed1a08e5be6ccb7
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

After updating Hosts, setup progress, unavailable session views, setup, and Update to verify who currently holds a
colliding Farhelm ID (and documenting and testing the connected-host Retry schedule), four questions remained:

- **Q1 (Uninstall and session-operation refusals):** Choosing Uninstall on a duplicate host entry still looks up the
  original colliding entry without rechecking who holds the ID and can tell the user to uninstall Farhelm on that other
  entry (or delete its sandbox or container), or show an internal host number and claim the other entry was removed even
  when a third entry now holds the ID. Failed session operations (and clearing a managed checkout cache) on that host
  similarly still name the old entry as "the same machine". Should Farhelm fix these too, or leave them as is?
- **Q2 (Retry during an active reconnect series):** Pressing Retry while a host is already part-way through its roughly
  one-minute active reconnect series restarts all six fast attempts from the beginning. Should that change, or stay as
  is?
- **Q3 (Host disappearing mid-run during setup or Update):** If a host entry vanishes from the list while setup or
  Update is running (normally blocked by a lock), the error reports it as a host-list read failure and still suggests
  Re-run for the missing host. Should that change, or stay as is?
- **Q4 (Anything else):** Does anything else from these host-identity and Retry changes need action?

## As the user

- **Q1:** I clone a development server (or retarget an older SSH entry) so two entries collide on a Farhelm ID. When I
  choose Uninstall on the blocked entry, Farhelm claims it reaches "the same machine" as the other entry and tells me to
  uninstall there—or delete that entry's sandbox or container. Following that advice uninstalls Farhelm from the wrong
  server or destroys a sandbox with live work. I want Uninstall and failed session or checkout-cache operations to
  verify who currently holds the ID, explain the matching ID honestly, drop internal host numbers, and never tell me to
  uninstall or delete another entry.
- **Q2:** My network drops and Farhelm is reconnecting. Once I think the network is back, I press Retry and want an
  immediate attempt followed by quick retries for a minute if it needs a few more seconds. Restarting the short active
  series matches what I expect.
- **Q3:** Ordinary host removal is blocked while setup or Update runs, so a normal user cannot remove the host mid-run
  and hit this wording.
- **Q4:** On a cloned server or after removing an older host entry, container checks in Settings still say Farhelm
  "already connects to this installation through another host. Use that host for new containers." Following that on a
  cloned server sends my new containers to the original server I was trying to leave alone, and if the other host was
  removed it sends me looking for a missing entry without pointing me to Hosts.

## Decision

- **Q1 — Confident:** Plan a follow-up so Uninstall and failed session (and checkout-cache) refusals check which entry
  currently holds the colliding Farhelm ID before naming it, explain the matching ID instead of calling them "the same
  machine", drop internal host numbers, and never tell the user to uninstall or delete a different or unconfirmed entry
  (keeping Uninstall's offer to remove the selected entry from Hosts).
  - _Limits:_ Farhelm still cannot distinguish two entries reaching one machine from a cloned disk that kept the same
    ID, and a static refusal message reflects the host list when the action ran (both necessary; giving a clone its own
    ID is already tracked separately).
- **Q2 — Confident:** Leave as is, with no follow-up. Pressing Retry during an active reconnect series keeps restarting
  the short one-minute retry sequence.
  - _Limits:_ Pressing Retry near the end of the one-minute window extends fast retries by up to another minute and
    interrupts an in-progress connection attempt. This is avoidable by tracking remaining steps or letting the current
    attempt finish, and small because it only happens on an explicit Retry click and helps recovery.
- **Q3 — Confident:** Leave as is, with no follow-up.
  - _Limits:_ If something bypassed the lock and deleted a host mid-run, setup or Update would report a host-list read
    failure and suggest Re-run for a missing host. This is avoidable by treating a missing host separately from a read
    failure, and small because normal removal is blocked during the run.
- **Q4 — Confident:** Make a direct wording fix now to the remaining duplicate-ID message in container checks so it
  explains that this host reported the same Farhelm ID as another entry and points to the main window's Hosts panel to
  resolve the conflict before starting containers, without telling the user to use the other host. Leave everything else
  as is.
  - _Limits:_ Users in Settings still leave Settings to inspect Hosts, and the static container message does not name
    the current holder inline or mention the host menu in the sidebar. Both are avoidable and small, matching the
    accepted tradeoff for other container identity errors.

## Why

- **Q1:** Users trust explicit recovery instructions; steering someone to uninstall another SSH host or delete a sandbox
  or container risks real disruption or data loss even without stale state (a cloned VM triggers it immediately).
  `provisioning/service.rs`, `uninstall_refusal.rs`, and `sessions.rs` still read the stale `twin` ID instead of reusing
  the current-holder lookup (`duplicate_claim` / `listed_twice`) added in #7504. A follow-up plan fits because Uninstall
  spans four host kinds plus unconfirmed states and needs spec, wording, and test updates.
- **Q2:** An explicit Retry while reconnecting earns an immediate try and a short minute of fast follow-ups; keeping
  partial backoff state in `manager.rs` adds complexity for worse responsiveness.
- **Q3:** Ordinary removal and import paths are blocked by the host's provisioning lock during accepted runs, so hitting
  the `HostNotFound` wrapper in `wait_for_attach` or `require_update_trusted` requires external database tampering or an
  unrelated lock bug.
- **Q4:** In `crates/farhelm-helm/src/environment/podman_probe.rs`, `ordinary_identity_refusal` updated
  `IdentityMismatch` and `IdentityUnverified` to point to the main window's Hosts panel, while leaving the
  `HostState::Duplicate` arm directly above them claiming Farhelm already connects through another host and advising
  using that host for new containers. On a cloned machine that sends new containers to the wrong server. Updating that
  single static string and its adjacent test requires no new state or lookup.

## Where the members differed

- **Q1, Q2, and Q3:** All three members agreed unanimously from Round 1.
- **Q4:** In Round 1, A and C chose to leave everything else as landed (C noticed the duplicate container message but
  treated it as a harmless detour), while B flagged that on a cloned machine it instructs the user to run containers on
  the wrong server. After verifying the exact wording in `podman_probe.rs`, A and C both moved to C in Round 2. Best
  argument against fixing now: it was outside the original two-message scope, though it is a one-string edit right
  beside them.

## Members' answers

### Q1: A, first answer

#### As the user

I copied a virtual machine that already had Farhelm on it and added the copy to Hosts. Farhelm won't connect it because
both machines report the same ID. I give up on the copy and choose Uninstall. The dialog says the copy "reaches the same
machine" as my original and tells me to uninstall there. If I trust it, I remove Farhelm from the machine I wanted to
keep. If the other entry is a sandbox, I'm told to delete it, along with any work that exists only there. I'd be
furious. I'd want Farhelm to tell me what it knows and never point me at a different machine.

#### Decision

Plan a small follow-up. Uninstall should say that the two entries report the same Farhelm ID, and name the other entry
only if it still holds that ID. It should never suggest uninstalling or deleting the other entry. It should send me to
Hosts and keep offering to remove this entry from the list. Failed session operations should use the same check before
naming a host.

#### Why

- **No stale state is needed.** An ordinary cloned disk already triggers the bad advice.
- **It contradicts a settled rule.** The maintainer asked for the holder to be verified before it is named. The written
  rule now also says never to suggest deleting the other sandbox or container.
- **Some protection exists.** Uninstall asks for confirmation, refuses while sessions run and keeps the data folder.
  Deleting a sandbox has no such fallback.
- **It's cheap.** The current-holder lookup already exists beside the Uninstall code, and most of the per-kind advice
  can be deleted.
- **The session message matters less.** It only names a host and points to Hosts. It belongs in the same change, but
  wouldn't justify one alone.

I prefer a plan to a direct fix because the wording guards against data loss and needs tests for each kind of host.

#### What the user would still run into

I still can't uninstall from the copy through Hosts while both entries share an ID. Nothing fundamental requires that.
Removing the limit means giving the copy its own ID, which is already queued. Few people clone a machine that has
already run Farhelm, and the refusal would no longer mislead them.

#### Doubts

None about the need. I read the code and didn't reproduce the dialog.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I copied a development machine to try something risky. Now I want to uninstall Farhelm from the copy. Farhelm tells me
to uninstall it from my original machine instead. I might follow that instruction precisely because I assume Farhelm
knows which machine it reached.

I'd want it to explain why it refused and leave my working machine alone.

#### Decision

Plan a high-priority follow-up covering Uninstall and failed session operations. Explain the matching Farhelm ID, name
only a verified current holder, and never direct the user to uninstall or delete a different host on that evidence.

#### Why

Even a perfectly current match cannot establish that two machines are the same. Checking the holder fixes stale names
but leaves the most dangerous advice intact unless the remedies change too.

The refusal itself performs no uninstall. The danger comes from persuading the user to authorize another operation. The
existing Uninstall tests explicitly require that advice, including the internal host number when the original entry
disappears.

Reuse the current-holder check where a name helps. A short session refusal can simply explain the collision, confirm
nothing was queued and direct the user to Hosts. Preserve Uninstall's separate offer to forget the selected SSH entry
without uninstalling anything.

This deserves a coherent follow-up covering the refusal rules and tests together.

#### What the user would still run into

Someone with two genuine machines sharing an ID must establish which machine they intend to manage. The shared ID cannot
answer that question. Giving the copy its own ID is already a separate issue.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

Suppose I have two SSH hosts, A and B, that collided on the same Farhelm ID—either because I cloned a VM disk or because
I once added the same machine twice and later pointed B at a different server. A is blocked as a duplicate. If I choose
Uninstall on A, Farhelm tells me A reaches the same machine as B and advises choosing Uninstall on B (or deleting B's
sandbox or container). Following that advice would uninstall Farhelm from the wrong server or destroy a sandbox or
container with live work. If B was removed and a third host C now holds the ID, Uninstall shows an internal host number
and tells me Retry will let me uninstall even though C still blocks it. Similarly, trying a session action or clearing a
checkout cache on A names stale B as the same machine, contradicting Hosts. I want Farhelm to verify who currently holds
the ID, never tell me to uninstall or delete a different or unconfirmed host, and hide internal numbers.

#### Decision

Plan a follow-up so Uninstall and failed session or checkout-cache refusals check which entry currently holds the
colliding Farhelm ID before naming it, explain the matching ID instead of calling them the same machine, drop internal
host numbers, and never advise uninstalling or deleting an unconfirmed or different host.

#### Why

Users trust explicit error remedies; steering someone to uninstall another SSH host or delete a sandbox or container
risks real data loss or disruption on the wrong machine. This is the exact pattern already fixed across Hosts, session
cards, setup, and Update, leaving Uninstall (`provisioning/service.rs`, `uninstall_refusal.rs`) and session/cache-clear
refusals (`sessions.rs`, shared with `checkout_config.rs`) reading the stale `twin` ID. Planning a follow-up beats a
direct edit because Uninstall spans four host kinds plus unconfirmed states, needs spec and wording review, and requires
tests across both modules (reusing `listed_twice` / `duplicate_claim` on the Uninstall side).

#### What the user would still run into

Even when another entry currently holds the same Farhelm ID, Farhelm still cannot distinguish two entries reaching one
machine from a cloned disk, because both report the same stored ID (necessary; giving a clone a fresh ID is tracked
separately). A refusal dialog or error banner also reflects the host list when the action ran and will not live-update
if another host changes while the message stays open (necessary for a static refusal; pointing to Hosts covers it).

#### Doubts

Whether Uninstall should mention uninstalling a confirmed SSH holder conditionally ("if Hosts confirms it is the same
machine") or only direct the user to check Hosts and offer Remove or retargeting—either is safe provided it never
directs destructive action on an unconfirmed or potentially cloned host.

Option: B Confidence: confident Limits: necessary

### Q2: A, first answer

#### As the user

My laptop wakes up, or a server reboots, and the host shows "Connecting". I press Retry because I think it's back. I
want Farhelm to try right now and keep trying quickly if that fails. It does both. I'd never notice that a series had
restarted.

#### Decision

Leave it. Pressing Retry while Farhelm is reconnecting tries immediately, then keeps trying at short intervals for about
another minute.

#### Why

- **It does what Retry suggests.** I get an immediate attempt and quick follow-ups.
- **The alternatives are worse or invisible.** Dropping to 45-second checks would punish me for pressing the button.
  Continuing the old series would save a few connection attempts and add state to track.
- **The cost is tiny.** The load is a handful of attempts per press.
- **It's already explained in the code.** The comment on Retry says it restarts the series and gives the reason: later
  attempts must not use an address I've since changed. The written rules don't mention this case, but that gap doesn't
  justify separate work.

#### What the user would still run into

Pressing Retry while an attempt is in progress abandons that attempt and starts a new one. On a very slow connection,
repeated presses could delay success. Nothing fundamental requires this. Avoiding it would mean letting the current
attempt finish, which would make Retry useless against a stuck one. A typical user would press once and not be bothered.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

My VPN dropped. Farhelm is reconnecting while I get it working again. I press Retry because I think the network is back.
It takes another few seconds for the route to work.

I'd be pleased if Farhelm caught that without making me press Retry again. I wouldn't expect it to remember how many
attempts it made before I fixed the network.

#### Decision

Keep restarting the quick attempts when I press Retry during reconnection. No separate follow-up is needed.

#### Why

A deliberate Retry is a reasonable point to start trying promptly again. Keeping the old schedule could put me straight
back into a long wait if my first attempt was a little early.

The code already explicitly describes this behavior in the connection manager's Retry documentation. The new test
establishes the separate distinction between losing a working connection and probing a host already marked unreachable.
The latter still gets one immediate attempt.

Preserving the remaining waits would introduce another scheduling distinction without an appreciable benefit for
ordinary use.

#### What the user would still run into

Repeated presses can interrupt a slow connection attempt and extend the period of frequent checks. The minute is the sum
of the waits, with connection time on top.

Farhelm could ignore repeat presses during a dial or retain the remaining waits. Someone repeatedly pressing Retry
faster than their connection can succeed might benefit, but that would also make the button less responsive when
something has genuinely changed.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

My remote host drops its connection, so Farhelm is actively trying to reconnect over the next minute. Partway through, I
finish fixing my VPN or the server finishes rebooting, and I press Retry because I want Farhelm to try right now. If the
server still needs a few extra seconds to finish coming up, having Farhelm retry quickly over the next minute instead of
giving up after one try and waiting 45 seconds feels helpful. I wouldn't notice or mind that my click reset the short
active retry series.

#### Decision

Leave as landed with no follow-up; keep pressing Retry during an active reconnect series restarting the short one-minute
retry sequence.

#### Why

Clicking Retry while a host is already reconnecting means the user is actively waiting for it. Canceling the current
wait or hung dial immediately and running up to six quick attempts over a minute buys faster recovery for tiny load—the
same tradeoff already accepted for Retry on a connected host. Tracking partial backoff progress or dropping straight to
45-second checks would add state to `manager.rs` (`connect_phase` / `Interrupted`) while making recovery feel slower
when a host is almost ready. `R-AGKEP` already says Retry alone gives an unreachable host no fresh window and defers
other states to `R-DG7E9`, so the rule is not misleading.

#### What the user would still run into

Pressing Retry near the end of the one-minute connecting window extends the "Connecting" state by up to another minute
before the host settles to Unreachable (and before Unreachable-only advice appears). Nothing fundamental requires
restarting the full ladder—carrying the remaining step index across interrupts would avoid it—so this is avoidable, but
small because it only happens on an explicit Retry click and faster follow-up attempts are usually what the user wants.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I can't come up with a realistic situation. While setup or Update runs, trying to remove that host tells me it's busy.
To see this message, the host would have to vanish from my list some other way during the run. Even then, the odd advice
would be about a host I can no longer see.

#### Decision

Leave it. Setup and Update need no special message for a host that disappears while they are running.

#### Why

- **Normal removal can't cause it.** Removal takes the same lock that a run holds, and refuses if it's busy. Removal
  requested by an agent uses the same checked removal path.
- **What remains is outside normal use.** It would take something like editing Farhelm's database by hand, or an
  unrelated bug that skips the lock. The principles say not to build for the first, and the second should be fixed at
  its source.
- **Nothing is lost.** The run fails and says the host is no longer in the list, which is true. Only the "couldn't read
  your list" prefix and the Re-run suggestion are wrong.

#### What the user would still run into

If it ever happened, a failed run would suggest Re-run for a host that's gone. Nothing fundamental requires that.
Removing it means passing the "host is gone" error through without the prefix and Re-run advice. A typical user won't
encounter it, because Farhelm refuses the removal that would cause it.

#### Doubts

I checked the main removal paths and didn't trace every way a host entry can be deleted.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

If I removed a host and Farhelm subsequently told me to use its menu, I'd be confused. But I can't find an ordinary way
to remove it during the part of setup or Update where this message could appear.

Removing a host while an earlier sign-in check is waiting is a realistic action. I'd expect that to cancel the check.

#### Decision

Leave this as landed. Revisit it if a supported way to remove the host during an accepted run emerges.

#### Why

The distinction between the preliminary check and the accepted run matters. Removal is available during the earlier
sign-in check. The accepted run holds the host's provisioning lock through the final connection check, and ordinary
removal must acquire that same lock.

I also checked the error handling. A genuinely unreadable host list now produces the unconfirmed-holder advice. The
misleading read failure requires a successful read that finds the refused entry missing. The attach failure can then add
Re-run advice. The Update preflight failure doesn't automatically append it.

There is no demonstrated ordinary path to that combination. If one appears, the first question should be why removal was
allowed during the run.

#### What the user would still run into

If something bypasses the protection and removes the host, the resulting explanation can be wrong. Carrying the
missing-host error separately and suppressing Re-run would address that. I found no supported sequence that exposes it
to a typical user.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I start setup or Update on a host. While that run is active, Farhelm blocks removing or forgetting the host and refuses
any configuration import that would remove a busy host. I cannot construct a realistic situation where an ordinary user
makes that host disappear mid-run and sees this error.

#### Decision

Leave as landed with no follow-up.

#### Why

Every normal removal path (`hosts::remove_host_for`, `environment::forget_host`, and configuration import in
`config_routes.rs`) is blocked while a setup or Update run holds the host's provisioning lock. Before that lock is taken
(during Update planning), a missing host already propagates cleanly as not found without the host-list read wrapper or
Re-run hint. Reaching the awkward wording in `require_update_trusted` or `wait_for_attach` requires deleting the row
directly from Farhelm's database behind its back or a separate lock-bypassing bug. Adding error-handling branches and
tests for self-sabotage or unreachable states is not worth the complexity.

#### What the user would still run into

If a host row were ever removed behind the provisioning lock (through manual database tampering or a future bug
bypassing the lock), setup or Update would report a host-list read failure and suggest Re-run for a missing host.
Nothing fundamental requires that wording—mapping not-found separately from storage read errors would avoid it—so it is
avoidable, but small because ordinary users cannot reach it and nothing is lost if it happens.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I have two entries with the same ID, or a host that dropped its connection. Hosts, the progress card and the session
card now tell me which entry currently conflicts and what I can safely do. If Farhelm can't confirm the conflict, it
tells me to retry. That's what I'd want, and I see no other gap here that would bother me.

#### Decision

Nothing else needs to happen beyond the Uninstall and session message follow-up in the first question.

#### Why

- **The requested work landed.** The report and the main change cover the container directions, the Retry rule and its
  test, and the duplicate advice in all the places the maintainer named.
- **The other leftovers have a home.** Giving a cloned machine its own ID, the Retry label on a connected host and the
  launch refusal wording are already queued. Planning them here would duplicate that.
- **A shared display control isn't worth building.** Hosts describes the current state, while setup and Update describe
  what they saw at the time. The report reaches the same conclusion, and I agree.

#### What the user would still run into

- Two cloned machines still can't both be connected. This is avoidable by giving the copy its own ID, and it's queued.
  Few people clone a machine that has already run Farhelm.
- Retry on a healthy host still drops its connection without warning. This is avoidable with a clearer label, and it's
  queued. The interruption is usually short and sessions keep running.

#### Doubts

I read the report and the main code changes. I didn't review every changed line or rerun the tests.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I cloned my development server and want to start a container on the copy. Farhelm refuses, says it "already connects to
this installation through another host", and tells me to use that host for new containers. If I follow that, my
container runs on the original server, which I was trying to leave alone. If I've already removed the original from
Hosts, the message sends me to a host that isn't there. I'd want to know that the two IDs matched and where to sort it
out.

#### Decision

Correct this one message directly. It should say that this host's Farhelm ID matched another entry's, and tell me to
open the Hosts panel in the main window to see how to resolve it. It shouldn't tell me to use the other host. Nothing
else needs to happen.

For example: "This host reported the same Farhelm ID as another entry. Open the Hosts panel in the main window to see
how to resolve it before starting containers here."

#### Why

- **The advice can be wrong.** A matching ID doesn't prove it's the same machine. The rest of this change was made for
  exactly that reason.
- **It can send work to the wrong machine.** The user may not notice, because the container starts normally there.
- **It's trivial.** One sentence and one test change. It needs no lookup, because Hosts already checks who holds the ID
  and gives the right advice. Which containers are allowed doesn't change.

If the Uninstall follow-up from the first question starts soon, this can go in with it. It doesn't need its own plan.

#### What the user would still run into

- I have to leave Settings to reach the Hosts panel. This is avoidable by adding Retry and the other host commands to
  Settings. It's a short detour, and the maintainer accepted it for the two neighboring messages.
- The message doesn't name the other entry. This is avoidable by looking it up, but Hosts names it one step later.
- Connecting two clones at once and the Retry label remain. Both are avoidable and already queued.

#### Doubts

I read the code and didn't reproduce the message. The maintainer's request covered only two container messages, so this
one was outside the plan rather than missed work.

#### What changed

I missed this message in my first answer, and B is right about it. I checked the code, and it still claims both entries
reach the same installation and tells the user to use the other one. C says it doesn't steer anyone toward unsafe
action. That holds when both entries really are one machine. On a clone, it sends new work to a different machine. C's
point that Hosts already shows the right advice supports the fix, because the message only has to send people there.

Option: C Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I want to start a container on a copy of my development server. Settings tells me Farhelm already connects to this
installation through another host and instructs me to use that host for new containers.

That could send my work to the original server. It could also send me looking for a host I've already removed.

#### Decision

Correct the remaining duplicate-ID message in container checks directly. Explain that the Farhelm ID matched another
entry and direct the user to the main window's Hosts panel to check the conflict before choosing where to run
containers.

#### Why

The landed change corrected the two neighboring messages for changed and unverified identities. The duplicate branch in
`podman_probe.rs` still makes a stronger claim than its evidence supports.

The launcher and Settings can display that message even when the other supervisor is unreachable. The existing tests
establish that a duplicate can coexist with an unreachable holder. A cloned installation presents the more consequential
case of directing work to a different machine.

This is a small wording correction with a corresponding test. It needs no new lookup, navigation or change to container
admission. Keep the independent machine-and-account checks and existing container access intact.

#### What the user would still run into

Users in Settings still have to leave it to inspect Hosts. Removing that detour would require navigation that handles
unsaved settings or bringing host recovery controls into Settings. The maintainer already accepted that tradeoff for the
neighboring messages.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q4: B, final answer

#### As the user

I copied my development server so I could experiment without disturbing the original. When I try to start a container on
the copy, Farhelm tells me to use the other host for new containers. That's exactly where I wanted to avoid running this
work.

I'd want Farhelm to explain the conflict and tell me where to investigate it.

#### Decision

Correct the duplicate-ID message in container checks directly. Say that the reported Farhelm ID matched another entry
and point to the main window's Hosts panel to check the conflict.

#### Why

The message recommends a destination for new work without establishing that it's the intended machine. Even a current ID
match cannot establish that when a disk has been copied.

The duplicate branch in `ordinary_identity_refusal` supplies this advice independently of the machine-and-account checks
for container storage. Changing its wording and extending the neighboring message test requires no new state, lookup or
change to which hosts accept containers.

#### What the user would still run into

Users in Settings still have to leave it to inspect Hosts. Removing that detour would require navigation that handles
unsaved settings or adding host recovery controls to Settings. The maintainer already accepted this tradeoff for the
neighboring messages.

#### Doubts

None.

#### What changed

I agree with A that the planned work is complete. C identifies the remaining message but understates its consequence. A
removed host creates a frustrating detour. A cloned host creates a plausible reason to follow explicit instructions to
run work on the wrong server. The same small wording correction addresses both, independently of the queued work to give
clones distinct IDs.

Option: C Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

Using Hosts, the progress card, unavailable session cards, setup, Update, and Settings → Containers after this change,
duplicate-host advice checks who currently holds the Farhelm ID, avoids calling cloned machines the same machine, and
points container identity errors to the main window's Hosts panel. Outside Uninstall and failed session operations (Q1)
and the issues already tracked separately (giving a cloned machine its own ID, Retry menu wording, and stale
launch-refusal notices), I wouldn't run into anything else that needs follow-up work.

#### Decision

Nothing else needs to happen; leave everything else from this plan as landed.

#### Why

The landed commits satisfy all three planned items, clear their TODOs and resolved feedback entries, narrow the
cloned-machine feedback item, and update the changelog fragment. Two minor leftovers aren't worth scheduling: the
duplicate-host message in container checks (`podman_probe.rs`) still says another host connects to this installation
without suggesting Retry if that other entry was removed, and the updated container identity messages name the main
window's Hosts panel without also mentioning the rail's host menu. Neither steers anyone toward unsafe action, and the
Hosts panel is a clear, valid route. Leaving live views and historical setup/Update messages without a shared UI control
is also right, since their contracts differ.

#### What the user would still run into

If a duplicate container host's former holder is removed and the user opens Settings → Containers before retrying in
Hosts, the container error still says another host connects to that installation instead of mentioning Retry. Container
identity errors also point only to the Hosts panel rather than also naming the rail menu. Both are avoidable with minor
wording edits, but small because they are narrow detours with no harm and Hosts already shows the current advice.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I clone a development server—or remove or retarget an older host entry—and then open Settings → Containers (or try to
launch a container) for the duplicate entry. Farhelm tells me it already connects to this installation through another
host and instructs me to use that host for new containers. On a cloned server, following that advice sends my new
containers onto the original machine instead of the copy. If the other entry was removed or changed, it sends me looking
for a host that no longer exists or doesn't reach this machine, without pointing me to the main window's Hosts panel
where I can see the current status or retry.

#### Decision

Make a direct fix to the remaining duplicate-ID container-check message so it explains that the host reported a Farhelm
ID matching another entry and directs the user to open the main window's Hosts panel to check the conflict before
choosing where to run new containers. Leave everything else from this plan as landed (beyond Q1 and the already-tracked
feedback items).

#### Why

In `crates/farhelm-helm/src/environment/podman_probe.rs:2245-2258`, PR #7504 updated the `IdentityMismatch` and
`IdentityUnverified` arms of `ordinary_identity_refusal` to point to the main window's Hosts panel, while leaving the
`HostState::Duplicate` arm directly above them claiming Farhelm "already connects to this installation through another
host" and advising "Use that host for new containers." That overstates what Farhelm knows—the holder may be a different
cloned machine, unreachable, retargeted, or removed—and can steer container work to the wrong server. Fixing it is a
single static string edit plus one assertion in `ordinary_identity_remedies_point_to_the_main_hosts_panel`, adding zero
state, lookups, or behavior changes while keeping Podman's separate machine-and-account check intact.

#### What the user would still run into

Users in Settings → Containers still have to leave Settings to open the main window's Hosts panel, and the static
container message won't name the current holder inline or mention the rail's host menu. Both are avoidable (by adding
Settings navigation/controls or a live holder lookup), but small: they match the accepted tradeoff for the two
neighboring identity messages, and Hosts shows the live holder and remedies immediately.

#### Doubts

None.

#### What changed

I switched from Option A to Option C. In Round 1 I spotted `podman_probe.rs:2248` but only weighed the removed-holder
detour and called it harmless. Member B rightly pointed out that on a cloned machine, instructing the user to "Use that
host for new containers" can steer work onto the original server—and because the fix is a single static string literal
and test right beside the two arms PR #7504 already updated, there is no complexity reason to leave that trap behind.

Option: C Confidence: confident Limits: small
