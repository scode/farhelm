# What should Retry and duplicate host advice do?

- Outcome: confident
- Reserved: yes, removing a working host entry can lose settings
- Asked by: landed-plan review of host-connection-and-ssh-diagnostics
- Commit: 6fdfdddedc30cc4c378befce52fc265bc1a0d82c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Should Retry on a connected host get one attempt or a series of fast attempts? When two entries report the same Farhelm
ID, should Farhelm tell you to remove the working one?

## As the user

I press Retry after fixing SSH. If the first connection fails, quick retries can get me back sooner. If the address
points at a host I already use, following the removal advice can cost me its settings and session grouping, even if I’ve
since fixed the conflict.

## Decision

Connected Retry (confident). Follow-up — Correct the written rule and test a failed first attempt with a simulated
clock. The app stays the same. Retry on a connected host can make up to six extra attempts over a little more than a
minute before returning to 45-second checks. That small extra load buys faster recovery. An already unreachable host
gets one immediate try before slow checks.

Duplicate entries (confident). Change — Today Farhelm can call two entries the same machine and recommend removing the
working one. In Hosts, session cards, setup and Update, explain the matching Farhelm ID. Verify who still holds it
before naming an entry. If unconfirmed, suggest only Retry. For two SSH entries offer correcting the address or removing
whichever entry you don’t want. Keep local and disposable host protections.

Other recovery (confident). Leave as landed — no follow-up. Clearing a conflict still takes Retry. Connecting two cloned
hosts with one ID still needs separate recovery work already tracked. A session card may briefly suggest Update during
an update. These are avoidable but uncommon inconveniences.

## Why

A brief burst helps when the host is still starting up. The app already knows the recorded IDs. Checking them avoids
steering people to delete a working connection.

## Where the members differed

B proposed testing the failed first attempt and correcting duplicate advice. A and C joined both proposals. A initially
preferred to rely on Retry to detect stale conflicts, then agreed people might follow removal advice first.

## Members' answers

### Q7: A, first answer

#### As the user

A host is connected but acting up, so I press Retry. Farhelm drops the connection and dials again. If that dial fails
because the network hiccuped, I want it to keep trying quickly, since it was working a moment ago and my sessions are
there. I'd be annoyed to wait 45 seconds because I pressed the button that is supposed to help.

#### Decision

Keep today's quick retries when Retry is pressed on a connected host, and correct the written rule to say so. Retry on a
host that was already unreachable still makes one attempt and goes back to slower checks.

#### Why

- **The rule's reason doesn't fit this case.** It says that pressing Retry is no evidence that a down host is back. This
  host wasn't down. It had a live connection seconds earlier.
- **Following the rule would punish the user.** When a connection drops by itself, Farhelm retries quickly. Slower
  checks here would make pressing Retry worse than doing nothing.
- **The cost is tiny and limited.** It's at most seven attempts over about a minute, plus the time each takes to fail.
  After that, checks come every 45 seconds.
- **The change is a line or two of rule text.** The behavior stays, so there is nothing to plan. Leaving the rule alone
  invites an agent to "fix" the code later.

This is option A plus the rule correction.

#### What the user would still run into

None from the timing. If the host really is down, the extra attempts run in the background and then slow down.

#### Doubts

The maintainer may have wanted one rule for every Retry. Separately, Retry on a connected host doesn't warn that it
drops the working connection. That is already in the feedback queue and doesn't depend on this decision.

Option: other Confidence: confident Limits: none

### Q7: A, final answer

#### As the user

My connected host is acting up, so I press Retry. If the first attempt fails because something on the host is
restarting, I want Farhelm to try again within seconds. I don't want a 45-second wait because I pressed the button
before Farhelm noticed the problem.

#### Decision

Keep today's quick retries after Retry on a connected host, and correct the written rule to say so. Add one automated
test for it. Retry on an unreachable host still makes one attempt.

#### Why

- **A host that was just connected may well be back in seconds.** The rule's reason, that pressing Retry is no evidence
  that a down host is back, fits only a host that was already down.
- **It matches what happens when a connection drops by itself.** Pressing Retry shouldn't make recovery slower than
  doing nothing.
- **The test belongs with the rule change.** The current tests cover a connected host whose reconnect succeeds, and an
  unreachable host that gets one attempt. I found none for a connected host whose first reconnect fails, which is the
  behavior we'd be promising. It needs only simulated time and the existing test setup. It should check that the quick
  retries follow and then give way to the slower checks.
- **No app code changes.**

#### What the user would still run into

If the host has really gone, Hosts shows Connecting for a minute or more before Unreachable. Nothing fundamental
requires that, and option B would shorten it by giving up the quick recovery. An ordinary dropped connection already
looks the same, so it's unlikely to bother anyone.

#### Doubts

None.

#### What changed

I added the test, after B pointed out that the existing one covers only a successful reconnect. I also count the longer
Connecting period as a small limit, as C did.

Option: other Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

My remote session stops responding even though Hosts still says Connected. I press Retry just as the remote supervisor
is restarting. If the first connection fails and the machine is ready two seconds later, I want my session back
promptly. I don’t want to keep pressing Retry for a host that has been offline all night.

#### Decision

Keep the faster recovery after Retry replaces a live connection. Make that distinction explicit in the written rule. A
host already marked Unreachable should still get one immediate attempt followed by slower checks.

#### Why

A recently connected host provides evidence that a brief interruption is plausible. That evidence exists whether Farhelm
notices the problem first or I press Retry first. Making the second case wait 45 seconds after one failure would
penalize acting promptly.

The current schedule makes an immediate attempt, then waits 1, 2, 4, 8, 15 and 30 seconds between attempts before
settling into 45-second checks. A definite identity refusal or a sign-in that needs attention has separate handling.

R-AGKEP describes a single attempt too broadly. Align it with the distinction above and cover a failed reconnect after a
connected-host Retry. The existing connected-host test checks a successful reconnect.

#### What the user would still run into

If the host really has gone away, Farhelm can make six extra attempts before slowing down. Using the single-attempt
schedule would avoid that cost. It is bounded for an ordinary press and confined to the host the user just asked to
reconnect.

#### Doubts

None.

Option: other Confidence: confident Limits: small

### Q7: B, final answer

#### As the user

My remote session hangs while Hosts still says Connected. I press Retry while the remote supervisor is restarting. If
the first attempt misses it by two seconds, I want Farhelm to try again promptly. I’d be annoyed if pressing Retry made
recovery slower than waiting for Farhelm to notice the disconnect.

#### Decision

Keep the fast retries after reconnecting a previously connected host fails. Correct the written rule to distinguish that
case from Retry on an already unreachable host, which should make one immediate attempt and return to slower checks.

#### Why

The recent live connection is useful evidence. Pressing Retry on a host that has been down overnight supplies no
comparable evidence.

The current schedule waits 1, 2, 4, 8, 15 and 30 seconds between successive retries, then checks every 45 seconds. Keep
that schedule and correct R-AGKEP.

Include one focused automated test using the existing simulated clock and connection fixture. Start connected, press
Retry, fail the immediate dial, and verify that another attempt follows after the first short delay. Existing tests
cover successful forced reconnection, spontaneous connection loss and a single probe on an unreachable host. None
directly establishes this particular combination. There is no need to duplicate the full schedule test.

#### What the user would still run into

A host that really went offline can receive six extra attempts and display Connecting longer, especially when individual
attempts time out. One immediate probe would avoid that cost at the expense of prompt recovery. The extra attempts are
bounded.

#### Doubts

None.

#### What changed

A and C reinforce the distinction between a recently live host and an already unreachable one. I retain the focused test
because the precise behavior being settled is currently unprotected by the successful-reconnect test.

Option: other Confidence: confident Limits: small

### Q7: C, first answer

#### As the user

My remote host was just connected—maybe its background process is restarting or the SSH tunnel briefly hung—so I open
its menu and click Retry to force a fresh connection. If that first reconnect hits a two-second restart window, I want
Farhelm to try again over the next few seconds just like it does when a live connection drops on its own, rather than
declaring the host unreachable and making me wait 45 seconds or keep clicking Retry. Once a host is already unreachable,
clicking Retry should still just make one quick check instead of hammering a dead machine.

#### Decision

Keep the current retry behavior—pressing Retry on a connected host uses the short burst of fast retries if reconnecting
fails, while Retry on an already-unreachable host makes one attempt and returns to slower checks—and update Farhelm's
written rule to match.

#### Why

None of the three listed options both preserves good UX and resolves the spec-versus-code mismatch. Option B worsens
recovery on a recently live host solely to match a broad sentence in `R-AGKEP`
(`crates/farhelm-helm/src/manager/CONTRACT.md`) whose own rationale ("a user clicking retry is not evidence that a down
host is back") only applies to an unreachable host, and would also add state/race plumbing between `serve()` and `run()`
in `crates/farhelm-helm/src/manager.rs`.

Keeping the current code already prevents hammering dead hosts: once the single 60-second `CONNECT_BACKOFF` burst after
leaving `Connected` finishes, the host is `Unreachable` and every further Retry makes a single probe
(`retry_now_on_an_unreachable_host_is_a_single_probe`). Updating `R-AGKEP` (about two lines of spec text) removes the
contradiction per `2026-12-24-wrong-written-rules.md` with zero code complexity, instead of leaving the mismatch behind
(Option A).

#### What the user would still run into

If a connected host silently goes completely offline and the user clicks Retry, Farhelm spends about a minute of active
retries showing "Connecting…" before settling to "Unreachable", rather than failing on the first attempt. This is
avoidable (Option B would fail after one attempt), but it matches what already happens when a live connection drops on
its own and is unlikely to bother a typical user compared to waiting 45 seconds on a brief blip.

#### Doubts

If the host's network blackholes packets, each attempt can hit the 20-second connect timeout, stretching the active
ladder to a couple of minutes before settling—though the same already happens on any unexpected disconnect. A maintainer
who wants Retry to always mean "one probe" even from `Connected` would prefer Option B.

Option: other Confidence: confident Limits: small

### Q7: C, final answer

#### As the user

My remote host was just connected, so I press Retry to reconnect it—maybe because its background process is restarting
or the SSH tunnel briefly hung. If that first reconnect hits a two-second restart window, I want Farhelm to keep trying
quickly over the next few seconds just as it does when a live connection drops on its own, rather than marking the host
unreachable and waiting 45 seconds. Once a host is already unreachable, pressing Retry should still make just one quick
attempt and return to slower checks.

#### Decision

Keep today's retry schedule—pressing Retry on a connected host uses the short burst of fast retries if reconnecting
fails, while Retry on an already-unreachable host makes one attempt and returns to slower checks—update Farhelm's
written rule to match, and add one automated test covering a failed reconnect after Retry on a connected host.

#### Why

All three of us agree on keeping the behavior and updating `R-AGKEP` in `crates/farhelm-helm/src/manager/CONTRACT.md`:
the rule's own rationale ("a user clicking retry is not evidence that a down host is back") fits an unreachable host,
not one that had a live connection seconds earlier, and forcing single-probe behavior from `Connected` would punish
pressing Retry while adding state plumbing between `serve()` and `run()`.

Adding one automated test belongs in this same small change. Checking `crates/farhelm-helm/src/manager.rs` confirms
`retry_now_on_a_connected_host_reconnects_rather_than_refreshing` only exercises a _successful_ reconnect, while
`retry_now_on_an_unreachable_host_is_a_single_probe` covers an already-unreachable host—nothing currently pins what
happens when Retry on a connected host fails to reconnect. One virtual-clock test
(`#[farhelm_testtrace::test(start_paused = true)]`) beside those two costs ~25 lines, runs instantly with no flakiness,
and pins the updated `R-AGKEP` boundary against future refactors.

#### What the user would still run into

If a connected host has silently gone completely offline and the user presses Retry, Farhelm makes up to six extra
attempts over about a minute (showing "Connecting…") before settling to "Unreachable", rather than failing on the first
try. Avoidable (single-attempt schedule), but bounded, identical to an automatic disconnect, and unlikely to bother a
typical user compared to a 45-second stall on a brief blip.

#### Doubts

None.

#### What changed

Kept `Option: other` and explicitly added Member B's recommendation to include one virtual-clock automated test
alongside the `R-AGKEP` rule update, after verifying the existing connected-host Retry test only covers a successful
reconnect.

Option: other Confidence: confident Limits: small

### Q8: A, first answer

#### As the user

My host drops while I'm away. I open Hosts, read why, and copy the reason even if Farhelm is already reconnecting. If I
add a machine twice, I'm told which entry it matches. If a host needs an update, I'm pointed to the right computer. That
covers what I'd come here for.

#### Decision

No other work, apart from the rule correction in Q7.

#### Why

- **The reported problems are fixed.** The landing work also covered the awkward case of a quick reconnect that hasn't
  listed sessions yet.
- **The remaining items are separate or minor.** Retry timing is settled in Q7. Giving a cloned machine its own identity
  could put its data at risk, so it needs its own decision and shouldn't be tacked on here.
- **More Hosts work was already planned.** Several of those changes have landed since, so another follow-up now would
  mostly overlap.

#### What the user would still run into

- **A session card can suggest Update while an automatic update is already running.** Nothing fundamental requires it.
  Removing it means having the card follow the update's progress. The window is short and the update still finishes, so
  few people would be bothered.
- **A copied virtual machine is treated as the same host as its original.** Removing it needs a safe way to give the
  copy a new identity. Few people do this, and Farhelm refuses the duplicate and names the existing entry.
- **After removing a duplicate, I have to press Retry on the entry I keep.** This is avoidable, but it's one press and
  the message says so.

#### Doubts

I took the session card behavior from the report and didn't confirm that it survived the later Hosts changes.

Option: A Confidence: confident Limits: small

### Q8: A, final answer

#### As the user

I change a host's address and Farhelm refuses to connect it. It says that the address points to the same machine as my
existing host, and suggests removing that host first. That one works, and removing it loses its settings and how I
organized its sessions. It could also be out of date. If I reinstalled the other host and accepted its new identity, the
two no longer conflict, yet I'm still told to remove one.

#### Decision

Correct the wording and the advice now. Say that the two entries report the same Farhelm ID. Suggest changing this
host's address or removing whichever entry the user doesn't want. If the named entry no longer has that ID, say so and
suggest only Retry. Leave recovery for copied machines as separate work.

#### Why

- **The present advice can cost the user something they made.** It names the working host as the one to remove. If the
  conflict is already gone, that loss would be for nothing.
- **Checking is cheap.** The app already receives each host's recorded ID, so it only has to compare the named entry's
  ID with the one in the refusal. Farhelm already suggests Retry alone when the other entry has been removed, and this
  case can be handled the same way.
- **There's no need to search for another holder.** If a third entry has the ID now, Retry finds it and names it.
- **The change is small.** It covers the shared wording for Hosts and the session card, the matching setup and Update
  refusals, the written rule and tests. The special advice for this computer, sandboxes and containers stays.

#### What the user would still run into

- **Two copies of one machine still can't both connect.** Removing that needs a safe way to give a copy a new ID, which
  is in the feedback queue. Few people copy a machine that has already run Farhelm.
- **I have to press Retry after the conflict clears.** This is avoidable by reconnecting automatically, but it's one
  press and the message says so.
- **A session card can suggest Update while an update is running.** This is avoidable by having the card follow the
  update. It's brief and harmless.

#### Doubts

None.

#### What changed

I now include the check of the other entry's ID, which I had left out as unlikely and already handled by Retry. The
advice doesn't mention Retry on its own in that case, so someone could remove a good host before trying it. The app also
already has the information, so the check costs much less than I assumed.

Option: B Confidence: confident Limits: small

### Q8: B, first answer

#### As the user

I move a server or copy a virtual machine and get a duplicate-host warning. Farhelm says the address reaches the same
machine and suggests removing my working entry. I need to know what actually matched and which entry I can safely keep.
My working entry already has the settings and session organization I want.

#### Decision

Correct duplicate-host advice now. Say that the reported Farhelm IDs match, identify the existing entry, and offer
removing the unwanted entry or correcting the address without steering me toward discarding the working one. If the
conflict has cleared, offer Retry.

#### Why

Add now accurately identifies the matching ID. The existing host’s explanation still claims the machines are identical.
A copied machine can carry the same ID. Also, a previously conflicting entry can have adopted a different identity since
the refusal.

Removing an ordinary SSH entry can lose settings, pins and grouping even when the sessions survive. That makes
misleading removal advice worth correcting. Check the current identity before naming an entry as the holder, and share
the remedy across Hosts, session cards and setup refusals. Preserve the special handling for local and disposable hosts.
This is a modest change to diagnosis and coverage, with no automatic removal or identity reset.

#### What the user would still run into

Two genuine copies still cannot connect together under one ID. A safe way to assign a fresh identity while preserving
the copy’s data needs separate design. This affects people cloning an already configured machine.

A session card can still suggest Update during an update. Open Hosts now leads directly to progress. Reusing that
progress on the card would remove the extra trip.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q8: B, final answer

#### As the user

I’m sorting out two SSH entries that reported the same Farhelm ID. I correct one entry to reach its intended machine,
then return to the other. If Farhelm still tells me to remove the entry I just fixed, I might throw away its settings
and session organization for no reason.

#### Decision

Verify which entry currently holds the matching Farhelm ID before naming it or recommending removal. If the conflict has
cleared, suggest Retry alone. For two ordinary SSH entries that still conflict, offer removing whichever entry is
unwanted or correcting the address.

#### Why

The duplicate diagnosis persists until someone acts. During that time, the previously identified entry can adopt a
different identity. Its continued presence in Hosts establishes neither that the conflict remains nor that it still
holds the conflicting ID.

The recorded conflicting identity and current registry provide the information needed to check. Use that information
consistently in Hosts, session cards and setup or Update refusals. Preserve the special handling for local and
disposable hosts. If current ownership cannot be established, avoid recommending removal on stale evidence.

This is a modest extension to the wording correction, including automated coverage for a changed holder and a cleared
conflict. It requires no automatic identity change or new recovery mechanism.

#### What the user would still run into

A cleared conflict still requires pressing Retry. Automatically reconnecting would require changing when Farhelm
revisits blocked hosts. One explained press is reasonable.

Two genuine machine copies still need a safe way to acquire distinct identities. That separate design remains worthwhile
for users cloning configured machines.

#### Doubts

None.

#### What changed

A argues that Retry already resolves stale conflicts. It does, but someone following the displayed removal advice may
discard a useful entry before trying it. Since the correction already touches the advice and the necessary identity
information exists, I’d verify the current holder as part of the same work. C’s distinction between diagnosis and clone
recovery reinforces that scope.

Option: B Confidence: confident Limits: small

### Q8: C, first answer

#### As the user

Host setup and identity refusals now name real hosts instead of internal numbers or planning jargon, version mismatches
point me to the right computer to update, a stopped local background process leads with quitting and reopening Farhelm,
SSH and offline Tailscale failures give plain causes, and a dropped connection keeps its reason visible in Details and
Copy until the host successfully lists sessions again.

#### Decision

No other work is needed after landing.

#### Why

All ten findings landed across #7427, #7431, and #7435 with targeted helm and GUI test coverage, spec alignment, and
independent wording and spec reviews. The landing pass also tightened dropped-connection identity tracking
(`loss_incarnation`) so Details and Copy survive an intermediate reconnect before the first session list succeeds, and
scoped the Tailscale offline hint to interactive SSH sign-in. The `R-AGKEP` wording mismatch is addressed in Q7, and the
two broader product items noted in the report (reflecting an in-progress automatic update on the session card and
recovery steps for cloned disk images) are already narrowed in `review_feedback_queue/` for separate triage.

#### What the user would still run into

None from this change.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q8: C, final answer

#### As the user

I change a server's address or connect a cloned machine, and Farhelm marks the host as a duplicate. I want it to tell me
accurately that the two entries report the same Farhelm ID, name whichever entry currently holds that ID, and let me
keep my working host while removing the duplicate or fixing its address. If I already fixed the other entry so it now
points to a different machine, I want Farhelm to tell me the conflict is gone and suggest Retry—not tell me to remove a
host that no longer shares the ID.

#### Decision

Correct the duplicate-host explanation, removal advice, and holder lookup now (alongside Q7's rule update and test): say
that the address reports the same host ID rather than claiming it is the same machine, check which current host actually
holds that ID—offering Retry alone if no other entry holds it—and for two ordinary SSH hosts suggest fixing the address
or removing whichever entry you don't want instead of steering you to remove the working one. Keep safe recovery for
cloned machines as separate work.

#### Why

Checking `crates/gui/farhelm-gui/src/hosts/identity/phase.rs` and its three call sites (`hosts.rs`,
`hosts/progress/card.rs`, `session_pane/unavailable.rs`) confirms that verifying the current holder is cheap and worth
doing alongside the wording fix:

- **Why the extra check matters:** A duplicate host stays frozen until Retry (`R-Y54PP`). If the recorded twin is edited
  and adopts a different identity, looking up `twin(id)` by `HostId` still points at that host and advises removing it
  even though it now represents a different machine and never tells the user that Retry alone will connect this host.
- **Why it is cheap:** All three GUI call sites already hold the full `HostView` collection in memory, and each
  `HostView` already carries its recorded `identity` (`hosts_identity_claim` guarantees uniqueness). Matching by
  `other.id != host.id && other.identity.as_deref() == Some(identity)` is a few lines with zero helm, protocol, or store
  changes. When no other host currently holds that ID, say it is no longer held (distinguishing a changed entry from a
  removed one) and offer Retry alone.
- **Keep clone recovery separate:** Giving a cloned VM a fresh supervisor ID safely without risking its sessions remains
  a distinct design tracked in `review_feedback_queue/cloned-machine-called-same-machine.md`.

#### What the user would still run into

- Two genuinely cloned machines still cannot connect together until a safe way to assign the copy a new ID exists.
  Avoidable, requires separate design around supervisor state/data safety, and affects few users (`small`).
- A session card can still suggest Update while an automatic update is already running (tracked separately in
  `review_feedback_queue/outdated-host-card-advises-manual-update.md`; short window, `small`).

#### Doubts

None.

#### What changed

Held Option B and specifically confirmed we should include the current-holder identity check rather than dropping it as
Member A suggested. Member A's point that Retry resolves a cleared conflict didn't persuade me because a frozen
duplicate never suggests Retry while it still blames a stale `HostId`—instead it tells the user to remove a host that
now points elsewhere—and verifying current ownership against the already-present `HostView` list costs only a few lines
while we are already editing `phase.rs` and `R-JWFRY`.

Option: B Confidence: confident Limits: small
