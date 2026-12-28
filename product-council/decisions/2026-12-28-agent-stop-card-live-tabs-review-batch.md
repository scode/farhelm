# Can an agent retry Stop without closing a terminal tab you just opened?

- Outcome: tentative
- Reserved: yes, closing tabs risks losing work and changes the scope of unattended actions
- Asked by: landed-plan review of agent-stop-card-live-tabs
- Commit: 8f7cccd6c04df585b25d59d866ff18f6f9befc27
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Can an agent retry Stop without closing a terminal tab you just opened?

## As the user

You choose Always allow on a Stop card showing zero tabs. A new tab running a build makes Stop refuse. The permission
survives, so a retry can close that tab without asking.

## Decision

**Leave as landed — no follow-up (confident).** An unreadable launch folder can give the card a false zero or incomplete
count. A displayed zero still requires verification. A positive count can close known tabs and leave others running.
Accurate counts during this unusual fault would require new reporting from hosts.

**Change — replace “reload this window” (confident).** Today a refusal can tell the agent to reload a window it lacks.
Say nothing stopped and why. Update agent instructions to ask the user to check tabs before retrying. Agents can’t see
them in their listing or judge what’s safe to interrupt.

**Change — clarify Always allow (confident).** Today the zero-tab promise can sound permanent. Explain beside both
grants that it applies to this request only, permission survives refusal and a later Stop can close tabs without asking.
This wording alone cannot prevent a blind retry.

**Change — require explicit tab closure without a card (tentative).** Today an unattended Stop can close tabs silently.
Refuse immediately if tabs are open or uncertain unless the agent supplies --close-tabs. Leave card checks intact.
Existing scripts intending to close tabs need updating. Authorized agents can still use the option by mistake.
Preventing that would mean requiring human approval.

## Why

A retry can interrupt real work. Refusing promptly avoids leaving unattended scripts waiting for a card. Explicit intent
needs a command and protocol change.

## Where the members differed

B joined A and C in accepting the rare count error. All agreed on refusal guidance. Identical first votes on standing
permission hid three proposals, an explicit option, wording alone and delaying the grant. They converged on wording plus
the option. C dropped a fallback card for old clients. Breaking scripts remains the strongest objection.

## Members' answers

### Q1: A, first answer

#### As the user

An agent asks to stop a session on a host whose Farhelm folder can't be read just then. The card says zero open tabs,
but I may have one running a build. I'd want nothing closed on the strength of that zero. I'd prefer the card said
"unavailable", but the important part is that my build survives.

#### Decision

Leave it. If the card shows zero and Farhelm can't confirm it, nothing is stopped and the agent is told why.

#### Why

The card already says "Farhelm won't stop anything unless it can verify that no terminal tabs are open." I checked the
host code. It knows its tab list is unread and refuses before touching anything. The message says it couldn't read its
folder of past launches and to try again once it can. The host also keeps retrying the read, and the count corrects
itself afterwards.

Showing "unavailable" means adding "tabs unknown" to what hosts report, then handling it everywhere tabs are counted.
That's a protocol change for a brief fault with a safe outcome. If hosts gain that report for another reason, this card
should use it.

#### What the user would still run into

- The card can show zero when the real count is unknown, and approving then fails with a reason. Nothing fundamental
  requires this. Removing it takes the host reporting change above. It's small because the folder has to be unreadable,
  which is a fault on the host rather than normal use, and the refusal protects the tabs.
- With Always allow, a later Stop skips the check. I cover that in Q3.

#### Doubts

I found no data on how often a host can't read that folder.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

An agent asks to stop a session on a host that can't read its Farhelm folder just then. The card says zero tabs, I
approve, and nothing is stopped. My build is safe. A wrong zero is annoying, but the card already says Farhelm must
verify it first.

#### Decision

Leave it. Keep the zero, the check and the refusal as they are, and don't change host reporting for this.

#### Why

I checked when this happens. One unreadable tab record doesn't cause it, because that tab is still listed and counted.
The host has to fail to list its whole folder of past launches, and it keeps retrying. That's a broken host, not
ordinary use.

A correct label needs a new "tab list incomplete" fact in host reports, cached listings and the card. It also needs a
rule that "unavailable for this reason" keeps the check, while today's "unavailable" doesn't. That's a lot of subtle
state for a safe refusal.

If it's ever built, the check must stay on whenever the list is incomplete. Changing only the label would make things
worse.

#### What the user would still run into

- A wrong zero, then a refusal that goes to the agent rather than to me. Nothing fundamental requires it, and removing
  it takes the change above. It's small because it needs a host-wide folder fault and nothing closes.

#### Doubts

There's no data on how often this happens.

#### What changed

Nothing. B's strongest point is that a positive count can also be incomplete. That's true, but Stop then closes only the
tabs it knows about and reports that others may still be running. B is right that relabeling alone would drop the
protection, which adds to the cost.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I left a build running in a terminal tab on another host. An agent asks to stop that session. The card says zero tabs,
so I assume the build finished and approve. Farhelm refuses. I'm glad the build survived, but now I don't know whether I
can trust the next count I see.

#### Decision

Plan a small follow-up to show when Farhelm cannot establish the tab count. Preserve the protection against stopping
unseen tabs when the host cannot establish that there are none.

#### Why

Zero is information I might act on. Farhelm already knows when it couldn't finish finding tabs after a supervisor
restart. It should share that information.

The supervisor currently keeps that fact separately from the list it reports. The helm counts the entries. Even a
positive count can therefore be incomplete. Report completeness alongside the list, retain any known tabs, and update
the card when recovery finishes.

There's a trap in changing the label alone. An unavailable count currently permits closing every tab. Preserve the
existing check when an incomplete listing would previously have shown zero. That extends the maintainer's December 27
decision and needs to be explicit.

This is a moderate change across host reporting, cached listings, approval and compatibility checks. The existing
refusal makes a separate plan reasonable.

#### What the user would still run into

The count can remain unavailable until the host can read its records. Farhelm cannot know the missing information
sooner. A guarded Stop may still refuse in the meantime.

#### Doubts

There are no incidence figures. The failure requires trouble reading launch records during recovery, which reduces its
urgency.

Option: B Confidence: confident Limits: necessary

### Q1: B, final answer

#### As the user

The card says zero tabs, but I remember leaving a build running. I approve Stop and the agent reports that Farhelm
couldn't check the tabs. I'm relieved the build survived, though I'd have preferred an accurate count before deciding.

#### Decision

Leave the current behavior in place. Keep refusing Stop whenever Farhelm cannot verify a displayed zero.

#### Why

The host already knows its listing is incomplete and retries recovery. The misleading count requires a failure reading
launch records during supervisor recovery, followed by an approval before recovery finishes. The refusal protects the
session throughout.

Correcting the count requires reporting completeness across the host connection, handling older hosts, refreshing the
displayed facts and preserving the check independently of the displayed count. Simply showing Unavailable would weaken
protection.

That work would be worthwhile if other features needed the same information or this proved a recurring fault.

#### What the user would still run into

The card can temporarily show zero incorrectly. The agent receives the explanation when Stop refuses. This is avoidable
through the reporting change above, but the unusual prerequisites and protected outcome make it small. Q3 addresses
repeated attempts.

#### Doubts

There are no incidence figures.

#### What changed

A and C persuaded me that I gave too much weight to the inaccurate count relative to the specific recovery failure
required. With Q3's protection for retries, the remaining consequence is a misleading display and a refused operation.

Option: A Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

An agent asks to stop a session on a host whose folder of past launches couldn't be read after a restart. The approval
card says 0 open terminal tabs and promises Farhelm won't stop anything unless it can verify that. I click Allow, and
Stop is refused with a message explaining the host couldn't read that folder yet, so nothing was stopped and no tab was
closed. That's a minor surprise, not a real loss.

#### Decision

Leave the current behavior in place. Keep the safe refusal when the host can't verify open tabs instead of changing how
hosts report tab lists.

#### Why

No tab or session is lost: when the card shows zero, Farhelm refuses Stop unless the host can confirm no tabs are open.
Hitting this requires a host's own launch directory to remain unreadable after a supervisor reload during an agent Stop
request, which is rare.

Fixing it isn't free: `SessionInfo` has no `tabs_unknown` flag today, so showing "Unavailable" requires an additive wire
field across `farhelm-proto`, `farhelm-supervisor` (`status.rs`), and `farhelm-helm` (`approvals.rs`), plus tests and
older-host compatibility—while still leaving older hosts showing zero. Worse, showing "Unavailable" on a Stop card
currently drops the zero-tab guard (`answers.rs`), turning a fail-safe refusal into an unguarded Stop unless the
unavailable policy also changes. This fits Principle 8: rare problem, small fail-safe consequence.

#### What the user would still run into

- During that rare host-folder read failure, the Stop card displays `0` instead of `Unavailable` and only refuses after
  you approve. Adding an additive `tabs_unknown` flag to `SessionInfo` would fix this on updated hosts; it is avoidable
  and small because nothing is stopped or lost.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

An agent asks to stop a session on a host whose folder of past launches couldn't be read after a restart. The card shows
0 open terminal tabs and promises Farhelm won't stop anything unless it can verify that. I click Allow, and Stop refuses
with a clear explanation of the unreadable folder, leaving my session and any running build untouched. Seeing zero
before the refusal is a small annoyance, not a real harm.

#### Decision

Leave the current behavior in place. Keep the safe refusal when the host cannot verify open tabs rather than changing
how hosts report tab lists.

#### Why

Member B's strongest point is that an unread launch folder makes even a shown count inaccurate (zero—or even a positive
count if a new tab opened while older tabs remain unread). However, `adopt_tab_hosts` sets `unread_tabs` only when
reading the supervisor's own launch-records directory fails on startup or reload, and background readoption retries and
clears it. When zero is shown, `handlers.rs` refuses Stop before touching anything, so no tab is lost.

Fixing the display while preserving that guard adds disproportionate complexity: adding a wire flag to `SessionInfo`
across proto, supervisor, and helm, handling incomplete positive counts, and splitting "Unavailable" on the Stop card
into two states (unguarded for missing rows/older helms vs. guarded for unread host folders—or blocking Stop on every
unavailable card, which expands the Dec 27 decision). Older hosts still wouldn't report it. Under Principles 7 and 8,
this brief host fault with a fail-safe refusal doesn't justify that change on its own; if hosts gain tab-completeness
reporting for another reason later, the Stop card should adopt it then.

#### What the user would still run into

- While a host's launch folder stays unreadable after a restart, the Stop card shows `0` (or an incomplete count) and
  refuses on zero after approval. Avoidable via the host reporting change above; small because it requires a host
  filesystem fault and fails safe.

#### Doubts

None.

#### What changed

Held Option A. Member B rightly flagged incomplete positive counts and the guard-dropping trap of a bare "Unavailable"
label, which actually strengthens Principle 7's case against changing host reporting here: preserving the guard requires
splitting "Unavailable" into two different consent rules across four crates for a rare, already fail-safe fault.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I open a terminal while an agent's Stop request waits, then approve a card that still showed zero. Farhelm rightly stops
nothing. The agent then tells me to "reload this window", which neither of us can do. I'd want it to say that a terminal
is open, that nothing was stopped, and to ask me whether to close it.

#### Decision

Fix the message now. It should say that nothing was stopped because a terminal tab is open that wasn't shown when Stop
was chosen. Agents should also be told to check with the user before asking again.

#### Why

The advice is wrong for everyone, since the desktop app has no reload either. The review queue already has an item for
that, so widen it to cover agents and fix both together.

It's worse for agents than the landing note suggests. Their manual says to check the session before trying again, but
the session list agents get deliberately leaves out tabs. An agent can't check, so it must ask the user.

The cost is small: one shared sentence from the host, one extra sentence that the helm adds for agents, a correction to
the manual, and test updates. It needs no protocol change or separate plan.

#### What the user would still run into

- A host that hasn't been updated keeps sending the old sentence. That's unavoidable, because the text comes from the
  host. The helm's added sentence still gives the agent usable advice.
- An agent can ignore the advice. Farhelm can't control that. A new card would show the tab, unless Always allow is on
  (Q3).

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q2: B, first answer

#### As the user

I approve Stop, then open a terminal tab before the request finishes. My agent reports that nothing stopped and suggests
reloading a window. Neither of us can do that. Worse, the agent might interpret the message as encouragement to repeat
the command while I'm using the new tab.

#### Decision

Fix the refusal now alongside the existing feedback item. Tell the agent to report the refusal and have me check whether
it's safe to close the session's tabs before trying again.

#### Why

The agent's session listing, including its JSON output, doesn't report tabs. Telling the agent to list sessions again
would give it no way to establish that the tabs are safe to close.

A shared message can serve both callers. “Nothing was stopped. Farhelm couldn't verify that all terminal tabs were
closed. Check the session in Farhelm before trying again. A new Stop request can close open tabs.”

Keep the more specific explanation when the launch folder couldn't be read. Update the agent instructions to say who
needs to check and discourage automatic retries. Fix the adjacent outdated wording about a restarted agent as the queued
item suggests.

This is a small wording and test change. It needs neither a new agent command nor a way to identify the caller at the
host.

#### What the user would still run into

An agent needs my judgment about whether work in a tab can be interrupted. A count alone couldn't supply that. Older
hosts can keep the old wording until updated. Removing that temporary discrepancy would require translating old host
errors in the helm, which is poor value for an already protected refusal.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I approve an agent's Stop request while the card shows 0 open terminal tabs, and a terminal tab opens just before Stop
runs. Farhelm rightly refuses to stop anything, but tells the agent to "reload this window" and check a "display with no
tabs." The agent has no window—and neither do I have a reload command in the desktop app—so the agent passes along
confusing advice or loops trying to check tabs it isn't allowed to see.

#### Decision

Reword the refusal so it accurately explains that open terminal tabs prevented Stop without telling anyone to reload a
window, and tell agents in their instructions how to respond when Stop is refused for open tabs. Fix this now (or
alongside Q3's follow-up).

#### Why

Both desktop users and agents hit the same stale browser-era text in `farhelm-supervisor/src/service/handlers.rs` (the
open-tabs refusal and its sibling ended-agent refusal, already queued in `stop-refusal-advises-reloading-window.md`).
Telling a user or agent to run a nonexistent command directly contradicts the maintainer's Dec 24 "fix them all" ruling
on misleading messages.

In addition, `AgentSession` intentionally keeps terminal tabs private, so telling an agent to "Check the session before
trying again" gives it no way to verify tabs itself. Rewording the two supervisor refusals to caller-neutral text (e.g.,
open terminal tabs weren't shown when Stop was requested; nothing was stopped; check the session and try again) and
adding a sentence in `agent_instructions.rs` telling agents they cannot see tabs—so they should inform the user or
request Stop again for user review—is a tiny, low-risk wording change.

#### What the user would still run into

- Older hosts keep the old refusal text until updated. Translating supervisor errors in the helm would require fragile
  string matching or a protocol error code, so leaving older hosts as-is is small.
- Agents still cannot inspect open terminal tabs themselves; that privacy boundary is intentional.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I've chosen Always allow because I don't want to approve every small thing. Later I ask an agent to tidy up finished
sessions. It stops one where I left a build or dev server running in a terminal tab. Nobody mentioned the tab, because
the agent couldn't see it either. I'd be annoyed. I wouldn't want a card back, but I'd expect the agent to know before
closing it.

The refusal case is the sharpest version. Farhelm protects my new tab, the agent retries, and the tab closes.

#### Decision

Plan a small follow-up. When an agent's Stop needs no card and the session has open tabs, refuse once and say so. The
agent can then repeat the request with an explicit option to close them. No new question for the user, and Always allow
stays on.

#### Why

Delete already works this way. Even with Always allow, it refuses a session that may still be running unless the agent
passes an option permitting that. Stop has no equivalent, and agents aren't shown tabs, so they can close one
unknowingly.

Hosts already have the "refuse if tabs are open" check. The work is one command option carried with the request, the
refusal text, the manual and tests. It does change the agent command and its message format, so it needs a plan. Undoing
Always allow after a refusal would be worse, because the user did ask for it.

#### What the user would still run into

- An agent can pass the option without asking me. That's necessary, since acting without asking is what Always allow
  means.
- Agents on hosts that haven't been updated can't pass the option. The plan must choose between showing them a card and
  keeping today's behavior.

#### Doubts

The maintainer accepted session-wide Stop, and the original plan left permissions and command syntax alone. They may
consider this part of what Always allow permits. If so, Q2's wording is the minimum.

Option: B Confidence: unsure Limits: necessary

### Q3: A, final answer

#### As the user

I turned on Always allow months ago and I'm away from my desk. An agent tidying up tries to stop a session where my
build is running in a tab. I want the build left alone and the agent told straight away. I don't want a card, because
nobody is there to answer it, and I had asked not to be interrupted.

#### Decision

Refuse, don't raise a card. When a Stop needs no approval, any request without `--close-tabs` stops nothing if tabs are
open or the host can't verify that there are none. The card also explains that its tab check covers only this request,
and that later Stops can close tabs if the agent asks to.

#### Why

- **Compatibility:** An older client can't quietly send the old form. The command and the host, and the host and the
  helm, must each have exactly matching protocol versions. The new option changes what the receiver does, so the
  project's own rule requires a version increase. A mismatch then fails with an update message, so C's special handling
  for older clients would never be used. If a request somehow lacks the option, treat it as "don't close tabs".
- **Unattended scripts:** A card would wait, expire and fail anyway. A refusal fails at once with a reason. Stops with
  no open tabs still work unchanged. Scripts that mean to close tabs add the option once.
- **Blind retries:** Repeating the same command keeps being refused, however often it's tried.
- **Refusal text:** It says that nothing was stopped and that tabs are open or couldn't be checked. It tells the agent
  to ask the user unless they already agreed to close them, and names `--close-tabs`. The manual says the same, because
  agents can't see tabs.

Permissions still save immediately, and Stops approved on a card work as they do now.

Confidence in the wording: confident. Confidence in the behavior: unsure, only because it narrows what existing
permissions allow and the maintainer should agree to that.

#### What the user would still run into

- An agent can add `--close-tabs` without asking me and close real work. That's necessary, because acting without asking
  is what I granted. Only bringing the card back would prevent it.
- Scripts that close tabs need one edit. That's necessary for the check to mean anything.

#### Doubts

The maintainer may see closing tabs as already covered by Always allow. If so, ship the wording alone.

#### What changed

My position is the same, but firmer on refusing. C's fallback card aims to keep older commands from getting stuck, but
the version check already stops them with an update message. C's idea that older helms could ignore the new field is
unsafe, because they would close the tabs. The version increase prevents that. B marks the leftover risk avoidable. I
call it necessary, since removing it means taking back the permission the user gave.

Option: B Confidence: unsure Limits: necessary

### Q3: B, first answer

#### As the user

I choose Always allow because I trust an agent to manage my sessions. The card also promises that Farhelm won't stop
anything unless it verifies that no tabs are open. When Stop refuses, I could reasonably expect that protection to apply
to the agent's next attempt. Instead, the next attempt can close the tab without asking me.

#### Decision

Explain beside both Always allow choices that the zero-tab check covers this request only, permission survives a
refusal, and future Stops can close tabs without asking. Keep session-wide approval and the existing standing
permissions.

#### Why

I should understand the permission before granting it. The current card explains the reach of each host permission, but
the unconditional wording of the tab check leaves their interaction unclear.

The maintainer deliberately accepted stopping a replacement program and protecting a displayed zero. The card now
explains those consequences. A positive count also explicitly authorizes closing all tabs. I wouldn't introduce run
matching, exact tab matching or automatic permission rollback.

The helm saves permission before dispatching Stop. Making that setting conditional on a later result would complicate
concurrent requests, lost replies and subsequent settings changes. The immediate improvement is small. Add the
explanation, check both choices and cover the distinction in the approval guide at its next refresh.

#### What the user would still run into

An agent can still repeat a refused Stop and close work without another question. Preventing that would require changing
what standing permission authorizes, for example requiring separate explicit permission to close tabs on an unattended
Stop. Losing work this way would matter.

#### Doubts

I'm unsure whether explaining the risk is enough. A sensible alternative is to require that explicit permission for
unattended tab closure. That deserves a maintainer decision.

Option: B Confidence: unsure Limits: avoidable

### Q3: B, final answer

#### As the user

I granted Always allow so my cleanup script could run unattended. If it encounters a session with a running build in a
terminal tab, I'd prefer an immediate explanation to losing the build or having the script sit waiting for an approval
nobody will see.

#### Decision

Refuse a cardless Stop without `--close-tabs` whenever tabs are open or their absence cannot be verified. Never raise a
fallback card solely because the option is missing. Explain that Always allow survives refusal and that future Stops can
explicitly close tabs.

#### Why

Apply the check to existing and new standing permissions. Keep saving grants immediately. Leave card approvals
unchanged, including the displayed-zero check even when the command specifies `--close-tabs`.

The agent cannot inspect tabs through its session listing. The refusal should explain that nothing stopped and advise
obtaining permission to close tabs before using the option, unless already authorized.

Bump the protocol version. I verified that both the agent CLI and the helm negotiate protocol compatibility with the
supervisor. An incompatible older binary therefore fails before dispatch. An old script invoking an updated CLI gets the
ordinary guarded behavior.

The implementation cost is moderate. A fallback card adds another approval path and makes unattended failures less
predictable.

#### What the user would still run into

Existing scripts intending to close tabs need updating. An authorized agent can still misuse the option and lose work.
Requiring human confirmation could prevent that particular risk but would withdraw unattended control over tab closure.

#### Doubts

**Wording — confident. Behavior — unsure.** Changing existing automation deserves maintainer review.

#### What changed

A's protocol argument holds after checking the authenticated CLI handshake. C's fallback would help interactive callers,
but incompatible binaries cannot reach it, and unchanged scripts should fail promptly.

Option: B Confidence: unsure Limits: avoidable

### Q3: C, first answer

#### As the user

An agent asks to stop a session. The card shows 0 open terminal tabs and explicitly states Farhelm won't stop anything
unless it can verify no tabs are open. Seeing zero tabs, I click Always allow. A terminal tab opens in that moment, so
Farhelm refuses Stop to protect my tab. One second later, the agent retries Stop—and because Always allow stayed turned
on, the second request skips the approval card and the tab check completely, immediately stopping the session and
closing the exact tab that was just protected.

#### Decision

Plan a small follow-up so that when you answer a zero-tab Stop card with Always allow and Farhelm refuses Stop because a
tab is open or unverifiable, the standing permission is not turned on and Farhelm tells you so. Leave positive counts,
unavailable counts, and existing standing grants as landed.

#### Why

Letting Always allow survive a guarded refusal defeats the zero-tab promise at the exact moment it is needed, turning a
protected retry into silent tab loss. Today `answer_approval` in `farhelm-helm/src/approvals.rs` writes the host
permission before `do_stop_session` runs in `agent_requests.rs`. For a guarded zero-tab Stop (`stop_guard.is_some()`),
validating eligibility and host identity upfront on the answer POST, passing the pending grant in `Verdict::Allow`, and
persisting it only if `do_stop_session` succeeds (posting a GUI notice if Stop was refused without changing the setting)
is a small, bounded follow-up across helm and GUI notices. A retrying agent then raises a fresh card showing the open
tab.

Positive and unavailable counts need no change: the card explicitly warns it will close all open terminal tabs,
consistent with user Stop's settled rule. A short note can also track updating the approving-agent-requests guide at the
next docs refresh.

#### What the user would still run into

- A previously enabled standing Always-allow grant still lets an agent stop sessions and close open tabs without a card
  or tab check, by design.
- If a host's identity changes during Stop itself, Stop can succeed without enabling the setting, with a notice telling
  the user. Avoidable only by blocking Stop on a pre-write lock; small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I turned on Always allow so agents can manage my sessions without interrupting me—either months ago or on a Stop card
that showed zero tabs. Later, an agent tidying up finished sessions (or retrying a Stop that was just refused) calls
Stop on a session where my build is running in a terminal tab. The agent can't see terminal tabs in its session list. I
want Stop to refuse and warn the agent instead of silently killing my build, without bringing approval cards back every
time I've granted standing permission.

#### Decision

Plan a follow-up that keeps host permissions saved immediately, adds an explicit `--close-tabs` option to agent Stop,
refuses any cardless Stop without that option when tabs are open or unverifiable (never raising a card instead), and
clarifies beside Always allow on zero-tab Stop cards that the zero-tab check covers only this request while the grant
stays on.

#### Why

Refusing is better than raising a card on every axis:

- **Compatibility:** Checking `farhelm-proto` and `agent_client.rs` confirms Member A is right: adding a
  behavior-changing field (`close_tabs: bool` on `AgentVerb::Stop`) must bump `PROTOCOL_VERSION` (`R-7H7DZ`, no silent
  degradation). Both `CLI <-> supervisor` (`handshake_with_session_auth`) and `supervisor <-> helm` require exact
  version matches, and the GUI embeds the helm—so no older binary can send a mismatched Stop. My Round 2 `Option<bool>`
  card fallback was unnecessary complexity that cuts against `R-7H7DZ`.
- **Unattended scripts and Always allow:** Scripts using the old `farhelm agent stop` syntax still succeed silently when
  no tabs are open. When tabs are open or unverifiable, refusing fast avoids hanging an unattended script up to 9
  minutes on an unexpected card (or failing headless) and matches `delete --stop-if-running` and
  `restart --stop-if-running`.
- **Blind retries:** Repeating plain `farhelm agent stop` after a zero-tab card refusal hits the same refusal
  immediately instead of killing the protected tab, while telling the agent tabs may be open and to ask the user before
  using `--close-tabs` unless closing tabs was already intended. Also update `agent_instructions.rs` so it stops telling
  agents to check tabs they cannot see.
- **Card-answered Stop and concurrent permissions:** Card-answered Stop still follows what the card showed (a displayed
  zero still enforces `refuse_if_tabs_open: true` even with `--close-tabs`), and keeping permission writes synchronous
  under `host_write_lock` avoids delayed-write races.

#### What the user would still run into

- Under Always allow, an agent can still pass `--close-tabs` without asking. That is necessary because acting without
  asking is what Always allow grants; forcing a card would undo unattended operation.
- Existing unattended scripts that rely on plain Stop closing open tabs must add `--close-tabs` once, which is necessary
  for the safe default to mean anything.

#### Doubts

Confidence differs by part: **confident** on the card and manual wording (explaining that the zero-tab guard covers only
the current request, that Always allow survives a refusal, and that agents cannot see tabs), **unsure** on the
`--close-tabs` behavior change. Adding a flag, bumping the protocol, and narrowing what existing Always-allow grants do
silently for scripts with open tabs is a real product tradeoff that the maintainer could reasonably decline in favor of
wording alone.

#### What changed

Dropped my Round 2 older-CLI `Option<bool>` card-fallback path and converged with Members A and B on refusing cardless
Stop without `--close-tabs` plus bumping `PROTOCOL_VERSION`. Verifying `farhelm-proto/src/lib.rs` (`R-7H7DZ`) and
`agent_client.rs` confirmed Member A's point that exact version matching prevents older binaries from connecting, and
raising a card for old-syntax calls would hang unattended scripts and contradict Always allow.

Option: B Confidence: unsure Limits: necessary
