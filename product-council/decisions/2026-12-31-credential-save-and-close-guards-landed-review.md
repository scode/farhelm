# Leftovers from credential save guards, named delivery warnings, and blocking overlapping Settings saves

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of credential-save-and-close-guards
- Commit: f92ccd8a264e355ddea86e6223422c88cef75862
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

After disabling blank credential replacements, preserving named delivery warnings in Settings → Credentials, and
blocking overlapping editor saves while Settings is saving, four questions remained:

- **Q1 (Retry guidance in Hosts and Host settings → Credentials):** Settings → Credentials now tells you to choose Retry
  from a host's menu in the main window's Hosts panel after a missed delivery. However, if you notice an amber
  "Credentials not delivered" host directly in Hosts or open Host settings → Credentials, neither place tells you that
  Retry resends credentials, Retry's menu label only says "Reconnect to this host now", and Save in Host settings stays
  disabled because your selection is already stored. Should Farhelm add retry guidance there, and how?
- **Q2 (Later custom-agent refusal hiding a credential warning during Close):** If you edit a credential (whose save
  succeeds with missed hosts) and start adding a custom agent (whose save fails) during one Settings close, Settings
  reports only the custom-agent error; fixing or discarding the agent and closing again closes Settings without
  mentioning the missed hosts. Should Farhelm fix this, or leave it queued?
- **Q3 (Immediate Save clicks in Credentials and Recipes):** Unlike other Settings buttons that refuse clicks until the
  latest change has appeared on screen, clicking Save in the Credentials or Recipes editor submits whatever you have
  entered right now — even if a keystroke arrived in the split second before it appeared on screen. Should Farhelm
  reject Save clicks until the latest keystroke appears on screen, or leave it as landed?
- **Q4 (Anything else):** Beyond Q1–Q3, does anything else from these Settings changes need attention?

## As the user

- **Q1:** A connected server turns amber in Hosts with "Credentials not delivered: disk full". After freeing disk space,
  I open that server's Credentials page in Host settings. My token looks saved, there is no warning, and Save is greyed
  out. Nothing in Hosts or Host settings tells me that choosing Retry from the host's menu on an already-connected
  server is how to resend credentials.
- **Q2:** During one Settings visit, I replace a token and leave a new custom agent's command invalid, then close
  Settings and click Save. Farhelm shows me only the custom agent's error. After I fix or discard the agent and close
  again, Settings closes without telling me one server missed the token.
- **Q3:** I paste a token or finish typing a port in a recipe and click Save right away. I want what I just typed or
  pasted to be saved — if Farhelm silently ignored my click because the last character had not appeared on screen yet,
  Save would feel broken.
- **Q4:** I replace a token with its own Save button and switch to Recipes while Farhelm takes up to 20 seconds to
  deliver it to hosts. The unsaved dot on Credentials disappears, making it look like delivery succeeded. I finish
  looking at Recipes and close Settings without hearing that one host missed the token — even though clicking Close a
  moment earlier while delivery was still running would have waited and shown me the warning.

## Decision

- **Q1 — Confident:** Plan a small follow-up under the user-experience tweaks effort covering both the main window's
  Hosts panel and Host settings → Credentials: show the standing warning in Host settings → Credentials, explain in both
  places (only while the host is connected, so it never collides with failed-deletion Retry on sandboxes or containers)
  to choose Retry from the host's menu to reconnect and retry delivery, and clarify Retry's menu wording when a
  credential warning stands. Do not add a separate resend button.
  - _Limits:_ Resending still requires leaving Host settings and reconnecting the host via Retry (which may ask to sign
    in again), and if the token itself arrived on the host but a later cleanup or setup step failed (which Farhelm
    currently still labels "Credentials not delivered", tracked separately), Retry may bring the same warning back. Both
    are avoidable (via a dedicated resend command or fixing that mislabeling) and small because live delivery failures
    are occasional and Retry works across all host kinds. Adding only a one-line Hosts hint was turned down because
    users naturally check Host settings → Credentials too.
- **Q2 — Confident:** Plan one small follow-up combined with Q4 (below) so Settings tracks whether a new credential
  delivery report has been shown on the Credentials overview: keep the custom-agent error primary while marking
  Credentials (or showing a compact pointer during Settings Search), and show the Credentials overview once before
  closing Settings if the report has not been seen yet.
  - _Limits:_ While fixing the custom agent, you see only a compact pointer and switch to Credentials (or see it on
    Close) for the full list of missed hosts and reasons. This is avoidable (by stacking the full host list beside
    another form's error) and small because an arbitrarily long host list would crowd the form being edited.
- **Q3 — Confident:** Leave as landed, with no follow-up; keep Credential and Recipe footer Save buttons submitting what
  you just entered without rejecting clicks before the latest keystroke appears on screen (and revisit narrowing the
  written Settings specification during normal triage).
  - _Limits:_ A stray key pressed in the split second right before clicking Save is included in what gets saved. This is
    avoidable (by rejecting clicks until the latest edit appears on screen) and small because no background update
    alters your open editor fields, masked tokens offer no visual check in that split second anyway, and silently
    ignoring fast deliberate clicks is worse for everyday use.
- **Q4 — Confident:** Include ordinary credential Save in the same small follow-up plan as Q2: whenever a credential
  save finishes with missed hosts while another Settings page or Settings Search hides the Credentials overview, mark
  Credentials (and show a compact pointer during Settings Search) and show the overview once on Close before closing
  Settings, clearing only the unseen marker once displayed while keeping the report itself under the existing clearing
  rules. Leave everything else from these changes as landed.
  - _Limits:_ Settings still keeps only the latest delivery report, and a slow delivery that succeeds after the
    20-second wait will not auto-clear Settings' report until you reopen Settings or replace/delete that credential
    (Hosts shows live status). Both are avoidable (via per-credential reports and updating Settings live as hosts clear
    their warnings) and small given the existing main-window warnings.

## Why

- **Q1:** Users frequently encounter `HostView.credential_warning` without visiting Settings → Credentials (on
  reconnect, sandbox startup, or right inside `hosts/settings/credentials.rs`, where `can_save` turns false as soon as
  the choice commits). Because `Retry` in `hosts/menu.rs` retries failed _deletion_ on a sandbox or container in a
  failed-delete state, guidance must stay phase-aware and specific to reconnecting a connected host. A small plan
  cleanly covers `hosts/identity/phase.rs`, `hosts/settings/credentials.rs`, `hosts/menu.rs`, `R-JP9V3`, and `R-WTKZZ`
  without adding a new helm resend endpoint.
- **Q2 & Q4:** Both stem from the same gap in `settings/credentials.rs` and `settings/editing.rs`: `DeliveryReport`
  never records whether it was seen on the Credentials overview. On a single credential save, switching sections during
  the 20-second push lets `close_editor` clear the sidebar's edited dot and lets `ask_to_close` close silently, directly
  contradicting `PendingClose` if Close was clicked seconds earlier. Reusing Settings' existing unseen-warning pattern
  (`R-6EQWQ`, `unseen_delete_refusal`) solves both Q4 and Q2 with one state bit and no dual-error precedence complexity.
- **Q3:** Neither `credentials/editor.rs` nor `recipes/editor.rs` mutates editable draft fields from background
  refreshes, unique button IDs (`credential-save`, `recipe-save`) prevent cross-page held presses, and `R-5NHH8` allows
  sub-frame early input where no consent or destructive boundary is crossed. Narrowing `R-2JC9M` during triage is better
  than silently dropping fast clicks.

## Where the members differed

- **Q1:** In Round 1, A chose Option B (a direct one-line Hosts details hint) while B and C chose Option C (a small plan
  covering Hosts, Host settings → Credentials, and Retry menu wording). In Round 2, A moved to Option C, agreeing that
  leaving Host settings → Credentials silent strands users who look there first.
- **Q3:** In Round 1, A and C chose Option A (leave as landed) while B chose Option B (direct fix matching `R-2JC9M`).
  In Round 2, B moved to Option A, agreeing that ignoring fast deliberate clicks causes more harm than a single-frame
  guard prevents.
- **Q2 & Q4:** In Round 1, A and C chose leave as landed on Q2 and Q4, while B chose a follow-up for Q2 and raised the
  ordinary-Save section-switch gap in Q4 (`other`). In Round 2, C verified B's Q4 observation in the code and moved to
  join B on both Q2 and Q4 (`C` / `other`), while A held `A`. In Round 3, A also moved to join B and C (all three
  picking `C` on Q2 and the same unseen-report follow-up under `other` on Q4, manually verified as unanimous agreement),
  persuaded by the disappearing unsaved dot and the inconsistent Close behavior depending on which side of the reply
  Close is pressed. The best argument against Q2/Q4 is that the host still turns amber in the main window's Hosts panel.

## Members' answers

### Q1: A, first answer

#### As the user

I replaced my GitHub token yesterday. Today a server is amber, and Hosts says "Credentials not delivered: disk full". I
free some space, and the server stays amber. It's connected, so Retry, described as "Reconnect to this host now",
doesn't look like the answer. Its Credentials page looks normal and Save is grey. I'd care, because new sessions there
lack the token. I'd want the warning to say what to press.

#### Decision

Add one sentence under the warning in Hosts now: choose Retry from this host's menu to send the credentials again. Show
it only while the host is connected. Leave Host settings alone.

#### Why

- **The user is stuck at the moment they try to fix it.** The warning is easy to find, but the next step isn't.
- **The remedy already works.** Retry reconnects, and each connection attempts delivery. Only the words are missing.
- **Other host problems already do this.** Their details say "Choose Retry from this host's menu in Hosts to…".
- **It doesn't need a plan.** It's one line, plus its test, rule and wording check. A resend button in Host settings
  would duplicate Retry.

#### What the user would still run into

- Host settings → Credentials still doesn't mention the failure. Nothing fundamental requires that; showing the warning
  there would fix it. Most people arrive from the amber host, where the hint now is, so few would be bothered.
- Sometimes the credentials arrived and only an extra setup step failed. Retry may then bring the same warning back. A
  queued item covers that mislabeling.

#### Doubts

The hint is slightly wrong for those mislabeled warnings. Saying "to try again" would suit both cases.

Option: B Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

A server is amber: "Credentials not delivered: disk full". I free some space. The server is connected but stays amber.
The obvious next step is that server's Credentials page in Host settings. My token is selected, nothing looks wrong, and
Save is grey. I'm stuck, and new sessions there lack the token. I'd want either place to tell me what to press.

#### Decision

Plan a small follow-up. While a connected host has this warning, Hosts and that host's Credentials page both say to
choose Retry from the host's menu, which reconnects and tries again. Retry's own description should say so too. Add no
separate resend button.

#### Why

- **People will look in both places.** A warning about credentials naturally leads to the host's Credentials page, which
  currently looks as if all is well.
- **Saving there can fail too.** The message then gives the reason but no next step.
- **Only guidance is missing.** Retry already resends, so no new operation is needed.
- **The advice must follow the host's state.** Retry on a host whose deletion failed tries the deletion again. A host
  that isn't connected needs no such hint, because delivery is tried when it connects.

#### What the user would still run into

- Retry reconnects the host and may ask for an SSH sign-in. Avoiding that needs a separate way to resend. It's small,
  because it only happens after a failure.
- If only an extra setup step failed, Retry may bring the same warning back. A queued item covers that mislabeling.

#### Doubts

A one-line hint in Hosts would solve much of this sooner. The plan should stay small.

#### What changed

I moved from B to C. I had treated the silent Credentials page as a minor leftover, but B and C are right that it's
where many people would go next. B's deletion point doesn't count against my earlier proposal, which was limited to
connected hosts, but any wider wording must respect it.

Option: C Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I see an amber host, read that my GitHub token didn't arrive, and fix the disk problem. I open that host's Credentials
page. The right token is selected and there's no Save button. I wouldn't guess that reconnecting an already connected
host is how I get my token delivered.

#### Decision

Plan a small follow-up covering both Hosts and Host settings → Credentials. Show the current warning and explain that
choosing Retry from the host's menu reconnects it and retries delivery. Keep Save for changed choices.

#### Why

A user can encounter this without ever replacing a token in Settings. Delivery can fail when connecting or saving a
host's choices, and waiting on a healthy connection won't retry it.

Both places can use the existing host warning. The guidance should follow the host's current state. In particular, Retry
on a sandbox or container whose deletion failed retries **deletion**. An unconditional instruction to choose Retry would
be dangerous. The Settings overview's new advice should also specify the reconnect action.

I'd keep this to guidance. A separate resend command would introduce another operation to coordinate with host changes.

#### What the user would still run into

Retry briefly interrupts the connection and can require signing in again. Avoiding that would take a way to request
delivery independently. That's a small inconvenience given that it arises only after delivery fails and the user wants
an immediate retry. Running agents still need restarting to pick up changed environment variables.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I assign a GitHub token to a server in Host settings. Farhelm saves my choice but says it couldn't deliver the token. I
free up disk space and reopen the same page. The correct token is selected, the warning has disappeared from that page,
and there's no Save button. I'd want to know whether the server received the token and how to try again.

#### Decision

Plan a small follow-up covering Hosts, Host settings → Credentials and the Retry menu description. Show the current
warning and explain that Retry reconnects the host and retries delivery when that action is available.

#### Why

The details hint solves the problem for someone investigating an amber host. Someone who encountered the failure while
configuring the host has an equally natural starting point in Host settings.

Both places can use the existing host warning. Keep the advice specific to reconnecting. Retry can also mean finishing a
failed sandbox or container deletion, and some credential warnings concern unfinished setup or cleanup even though the
token arrived.

There's no need for another command or delivery mechanism.

#### What the user would still run into

Retry still requires leaving Host settings and reconnecting, which can interrupt the connection. A dedicated resend
operation would avoid that. Given that this requires a failed delivery and a desire to retry immediately, I'd accept the
inconvenience.

#### Doubts

None.

#### What changed

A's one-line fix is attractive, particularly with the connected-host restriction. But it assumes people will look at
Hosts details before returning to the page where they made the change. That assumption leaves a natural recovery path
unexplained.

Option: C Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

A connected host fails to receive a credential—maybe when I assign one in Host settings, when the host connects, or
after I close Settings to free up disk space on the machine. Back in the main window, the host turns amber and says
"Credentials not delivered" with the reason, and new sessions keep starting without the token. Once I fix the host, I
look for how to resend it. The host's details give no next step. Its menu offers **Retry**, described only as
reconnecting on a host that already looks connected. If it is an ordinary SSH host and I open Host settings →
Credentials, my choices look saved, there is no warning, and **Save** is unavailable.

#### Decision

Plan a small follow-up under `efforts/user-experience-tweaks.md` to add clear retry guidance in the main window's
**Hosts** panel and in Host settings → Credentials—showing the standing warning in Host settings → Credentials, pointing
both places to **Retry** in the host's menu, and clarifying **Retry**'s menu description when a credential warning
stands, without adding a new resend endpoint.

#### Why

Users commonly meet undelivered-credential warnings without ever visiting Settings → Credentials: on reconnect,
environment startup, or a Host settings save (whose failure footer vanishes once closed while `can_save` stays false).
Leaving an active attention-list warning with no visible way back right where the warning appears leaves users stuck. A
small plan is better than a one-line direct edit because `hosts/identity/phase.rs` needs phase-aware guidance (connected
versus already disconnected, stopped, or deleting), `hosts/settings/credentials.rs` never reads `credential_warning` and
gives no retry hint on failed save, `hosts/menu.rs` describes **Retry** only as reconnecting, and `R-JP9V3`, `R-WTKZZ`,
and numbered detail-line tests need updating. Reusing **Retry** avoids a new helm delivery path and covers SSH hosts,
sandboxes, and containers alike.

#### What the user would still run into

Resending still means leaving Host settings and choosing **Retry** from the host's menu in **Hosts** (which reconnects
the host) rather than clicking a one-click "Resend" button in place. Nothing fundamental requires that—a dedicated helm
resend route could avoid reconnecting—but live delivery failures are occasional and **Retry** works uniformly across
every host kind.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

A connected host fails to receive a credential—when I assign one in Host settings, when the host connects, or after I
close Settings to free up disk space on the machine. Back in the main window, the host turns amber and says "Credentials
not delivered" with the reason, and new sessions keep starting without the token. Once I fix the host, I look for how to
resend it. The host's details give no next step. Its menu offers **Retry**, described only as reconnecting on a host
that already looks connected. If it is an ordinary SSH host and I open Host settings → Credentials (or just got a
failed-delivery notice there), my choices look saved, there is no standing warning, and **Save** is unavailable.

#### Decision

Plan a small follow-up under `efforts/user-experience-tweaks.md` covering both **Hosts** and Host settings →
Credentials: surface the standing warning in Host settings → Credentials, add retry guidance in both places pointing to
**Retry** in the host's menu (only while connected, clearly describing it as reconnecting to try delivery again), and
clarify **Retry**'s menu wording when a credential warning stands—without adding a new resend endpoint.

#### Why

Users regularly hit undelivered-credential warnings without ever visiting Settings → Credentials: on reconnect,
environment startup, or right inside Host settings → Credentials (where a failed save immediately hides **Save** once
stored and gives no next step). Covering Hosts details alone leaves Host settings → Credentials silent both right after
a failed save and when reopened from an amber host. As Member B also noted, **Retry** on a sandbox or container whose
deletion failed retries _deletion_, so both Hosts details and Settings → Credentials wording must stay specific to
reconnecting a connected host. Reusing **Retry** avoids adding another delivery operation while covering SSH hosts,
sandboxes, and containers uniformly.

#### What the user would still run into

Resending still requires leaving Host settings and choosing **Retry** in the host's menu (which reconnects the host and
may require signing in again) rather than clicking a one-click "Resend" button in place. Nothing fundamental requires
that—a dedicated helm resend route could avoid reconnecting—but live delivery failures are occasional and **Retry**
works across every host kind.

#### Doubts

None.

#### What changed

Held Option C. Member A's Option B (a direct one-line fix in Hosts details) is tempting for speed and its "try again"
phrasing handles mislabeled cleanup warnings well, but it leaves Host settings → Credentials silent right when a Host
settings save fails or when a user opens an amber SSH host's Credentials page, and leaves **Retry**'s menu description
unclear. Member B's safety check about failed-deletion **Retry** also confirms this warrants a small, careful follow-up
plan.

Option: C Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I paste a new token, half-fill a new custom agent, close Settings and choose Save. The token saves but misses a server.
The agent is refused, and that's all I'm told. I discard the agent and close Settings. Back in the main window, the
server is amber and listed as "Credentials not delivered". I'd find out a moment later than I should.

#### Decision

Leave it as landed and keep the queued item. The main window still reports the missed server, and the Q1 hint tells me
how to resend.

#### Why

- **It needs two unlikely things at once:** a missed delivery and a refused custom agent, both in one closing save.
- **The warning isn't lost.** The brief says Settings closes without telling you, which is true. But the host keeps its
  own warning, shown in the main window until a later delivery succeeds.
- **A fix adds subtle state.** Settings would have to remember an unseen report across a different failure, then decide
  which to show first.

One correction: moving to another section isn't required. If I wait, Settings takes me to the refused agent and still
doesn't mention the server.

#### What the user would still run into

Settings can close without mentioning the missed server. Nothing fundamental requires that. Removing it means holding
the next close until the report has been seen. A typical user is unlikely to hit this, and the main window tells them
anyway.

#### Doubts

Someone who leaves straight after closing Settings could overlook the amber host for a while.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I replace a token and leave a new agent's command invalid, then close Settings and choose Save. Farhelm shows me the
agent problem only. I fix it and close again, assuming everything else worked. Back in the main window a server is amber
because it missed the token. I do find out, but Settings had the answer and didn't say so.

#### Decision

Cover this in the same small follow-up as Q4, with one rule: Settings points to a new missed-host report and doesn't
close until I've been shown it once.

#### Why

- **It comes free with Q4.** I wouldn't schedule this combination alone. The main window limits the harm, and it takes
  two problems in one save.
- **One rule is simpler than another special case.** Settings already stops for missed hosts in some closing sequences.
  Remembering whether the report has been seen covers the rest.
- **Settings already works this way elsewhere.** Some failed saves mark their page until seen, and the next close shows
  them. I'd reuse that and keep any extra notice to one line.

#### What the user would still run into

While fixing the agent, I see only a pointer and must open Credentials for the servers and reasons. Showing the full
list there would avoid that, but it would crowd the form I'm correcting. Few people would mind.

#### Doubts

The gain is modest. If the follow-up grows beyond one "seen" state and a pointer, it stops being worth it.

#### What changed

I moved from A to C because of Q4. B now agrees that this case alone is a weak reason for work, which was my main
objection. Once the ordinary Save case is being fixed, leaving this one out would make no sense.

Option: C Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I'm setting up an agent and replacing a token during the same Settings visit. I leave the agent's command unfinished and
choose Save when closing. Farhelm tells me to fix the command. I do that and close again, assuming the token worked
everywhere. Later a session on one host can't authenticate.

#### Decision

Plan a follow-up that shows both results together. Keep the failed agent form available for correction and show a
separate, compact warning pointing to Credentials, including while I'm searching.

#### Why

The user doesn't need to switch pages during the save or discard the agent afterward. Starting the close on the agent
page and waiting can suffice. A missing command fails local validation, so this doesn't require two independent host
failures either.

The closing sequence remembers missed deliveries until it finishes normally. A later refusal takes a different exit and
loses that information. The actual report survives in Credentials, and the dialog already has room for a notice
alongside an editor's error.

I'd separate the delivery notice from the result that stopped closing. That also addresses the ordinary Save case in Q4
without changing save order, replaying requests or introducing another confirmation.

#### What the user would still run into

The user would have to visit Credentials for individual hosts and reasons. Putting an arbitrarily long report alongside
another form's error would make that form harder to use. The extra navigation is small given a clear, visible
explanation of what happened.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

I replace a token and leave a new custom agent's command unfinished. I close Settings and choose Save. Farhelm tells me
the command is invalid. I correct it and close again, assuming the token reached my servers. Back in the main window, an
amber host might alert me to the delivery problem, but I've missed the explanation that identifies which credential was
affected.

#### Decision

Plan one small follow-up with Q4. Show a compact delivery warning alongside the agent error, including during Search. If
I haven't seen the Credentials overview with that report, show it once before Settings closes.

#### Why

The host warning reduces the harm. I'd leave this particular combination alone if it needed its own recovery mechanism.

But the ordinary Save case in Q4 calls for the same behavior. The credential report already survives the later failure.
Remembering whether its overview has been shown lets Settings preserve both results without changing save order or
interrupting the user's correction.

Keep the agent error primary. A fresh Close can reveal the credential report without another confirmation question.

#### What the user would still run into

Someone who has already understood the compact warning might need one extra Close. Allowing that warning alone to count
as seeing the report would avoid this, but could leave the affected hosts unidentified. Given that this happens only
after a delivery warning, I'd accept the extra press.

#### Doubts

None.

#### What changed

A persuaded me that the existing host warning makes this less harmful than my first answer suggested. I still support
the follow-up because it addresses Q4 through the same mechanism. I also favor C's explicit one-time close guard.

Option: C Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

In Settings, I paste a replacement token for a credential and also edit or start adding a custom agent without saving
either. I close Settings and choose **Save**. The credential saves first and misses a connected host, then the custom
agent save fails. Settings stays open on the custom agent's error and says nothing about the missed host. I decide to
deal with the custom agent later, discard it, and close Settings. Settings closes without telling me my credential
missed a host, though the host itself still turns amber in the main window's **Hosts** panel.

#### Decision

Leave as landed for now, keeping the queued review item unscheduled unless real users run into it.

#### Why

Switching to Search isn't even required here: `reveal_loop_failure` in `settings/editing.rs` drops `save_loop` (and
`has_delivery_warnings`) on the custom-agent refusal even when the user waits on the page. Still, reaching this requires
four coincidences in one visit: leaving both a replacement credential and a custom agent unsaved, batch-saving via
Close, hitting a credential delivery failure on a connected host, and hitting a custom-agent failure before discarding
and closing. Nothing is lost: the credential is saved on the helm and the missed host turns amber in the main window's
**Hosts** panel and attention list. Fixing it adds real state and interaction complexity to `editing.rs`—tracking an
unseen delivery warning separately from `unseen_refusals`, defining precedence with `CloseOutcome` during Search and
Discard, and distinguishing the Credentials overview from an open credential editor. That isn't worth paying for such a
rare overlap.

#### What the user would still run into

In that four-part overlap, Settings closes without showing its own missed-host notice, leaving the warning visible only
in the main window's **Hosts** panel and attention list. Nothing fundamental requires this—tracking an unseen delivery
report until the Credentials overview is shown or cleared would prevent it—but a typical user is very unlikely to hit it
and be bothered.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

During one Settings visit, I replace a credential token and also start adding a custom agent whose command I leave
invalid. I close Settings and choose **Save**. The token saves first and misses a connected host, then the custom agent
fails validation. Settings takes me to the custom agent's error and never mentions the missed host. Whether I discard
the custom agent or fix and save it, closing Settings afterward closes silently—leaving me assuming the token reached
every host until I happen to notice the amber host back in the main window.

#### Decision

Plan a small follow-up (combined with the ordinary-Save case in Q4) that remembers when a new credential delivery report
has not yet been shown on the **Credentials** overview, marks **Credentials** in the sidebar (or shows a compact notice
while searching), and keeps Settings from closing silently until the overview has been shown.

#### Why

By itself, Q2 is uncommon enough that I would leave it alone. What makes it worth fixing is that it shares the exact
same root cause as Member B's ordinary-Save case in Q4: `DeliveryReport` never tracks whether it has been seen on the
Credentials overview. Member A makes two good points—the main window's amber host warning is a real fallback (and tracks
live status), and reusing Settings' existing "don't close until shown once" pattern (`R-6EQWQ`, `unseen_delete_refusal`)
is simpler than inventing a second concurrent error banner beside another form. Adopting that simpler pattern avoids
precedence complexity with `CloseOutcome` while closing both Q2 and Q4 together, matching the maintainer's 2026-12-31
precedent of preventing Settings from closing over an unseen credential delivery warning.

#### What the user would still run into

While correcting the custom agent, you won't see the full list of missed hosts inline—you either click the marked
**Credentials** section or see it when you next try to close Settings. Putting a long host list beside another form's
error would crowd that form, so this is a small tradeoff.

#### Doubts

Member A's fallback argument is reasonable: with Q1's retry guidance in the main window, leaving Settings to close
silently here is a lower-stakes inconsistency than losing a warning altogether.

#### What changed

Held Option C, refined by Member A's design suggestion. Member A's main-window fallback reduces the harm, but doesn't
remove the surprise of Settings silently closing over an unseen delivery failure—especially when paired with the
ordinary single-edit case in Q4 and solved by reusing Settings' existing unseen-refusal pattern rather than adding a
dual-notice layout.

Option: C Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I paste a token and click Save almost at once. I want what I pasted to be saved. I can't think of a realistic case where
I'd want Farhelm to ignore that click because the last character hadn't appeared yet. If it did, I'd think Save was
broken.

#### Decision

Leave it as landed. Save sends what I've entered, including the last keystroke.

#### Why

- **The current behavior matches the intent.** The text is my own, in the form I'm looking at. This isn't a click
  landing on something I didn't aim at.
- **The proposed guard could be worse.** It would drop a fast, deliberate Save without saying anything.
- **The maintainer has accepted this kind of timing.** The product rules say an action taken just before the screen
  updates may be carried out as delivered.
- **The harm is small.** A mistyped token or recipe can be corrected and saved again. Token characters are masked, so
  seeing the last one drawn would tell me little.

The queued items do point to a real mismatch: an internal rule says every Settings footer waits for the drawn draft.
When they're triaged, I'd consider narrowing that rule instead of adding the guard.

#### What the user would still run into

A stray key pressed a fraction of a second before Save is included in what's saved. That is unavoidable unless Farhelm
ignores some deliberate presses, because it can't tell a stray key from an intended one.

#### Doubts

Other Settings pages do have this guard, so consistency is an argument for adding it. I don't think users would notice
the difference.

Option: A Confidence: confident Limits: necessary

### Q3: A, final answer

#### As the user

I type the last digit of a port, or paste a token, and click Save at once. I want exactly that saved. If Farhelm ignored
the click because the screen was a frame behind, I'd think Save was broken.

#### Decision

Leave it as landed. Save sends what I've entered, including the last keystroke.

#### Why

- **The guard wouldn't prevent the mistake.** It covers only the moment before the next screen update. If a stray digit
  appeared just before my click, I still couldn't react in time, and the guard would let the save through.
- **It helps even less with tokens.** They're masked, so a wrong character looks like any other.
- **The click does what I aimed at.** It saves my own text in the form I'm looking at. Nothing in the background changes
  that text.
- **The cost falls on fast, deliberate users,** whose click would do nothing.

The mismatch with the internal Settings rule is real. When the queued items are triaged, I'd narrow that rule to match
this behavior.

#### What the user would still run into

A stray key pressed just before Save is included in what's saved. Nothing fundamental requires that in the brief moment
before the screen updates; the guard would cover it. A typical user wouldn't be bothered, because a stray key pressed
slightly earlier is saved either way.

#### Doubts

Custom agent pages already have this guard, so the editors will differ slightly.

#### What changed

My position didn't change. B's best point is that a wrong token can reach several hosts at once and the old one can't be
copied back. That's true of any mistyped token, and this guard would stop almost none of them. I changed my limit from
necessary to small, because the guard could technically remove it.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I finish typing a tunnel port and immediately click Save. Usually I want that last digit included. But if I accidentally
hit another key just as I click, I could save a different valid port without ever seeing it. With a masked token, I have
even less chance of spotting the mistake.

#### Decision

Make a small direct fix to both Settings editors. If the draft has changed since the version shown when I pressed Save,
keep my edits and wait for a fresh press.

#### Why

The timing window is narrow, and accepting the last keystroke is usually what the user intended. I'd leave this alone if
it required substantial new machinery.

But Farhelm already has a shared way to establish what was presented before a press. Closing Settings already identifies
a credential draft by its editor, name and secret revision without copying the secret, and compares the complete recipe
draft. The custom-agent footer demonstrates how to combine those checks with the busy state.

Using the same rule also honors the specific Settings footer promise in R-2JC9M. The general allowance for early input
explicitly preserves named guards. A wrong replacement token can reach several hosts immediately, and the old value
isn't available to copy back from the editor.

#### What the user would still run into

A particularly fast click could require a second press. Eliminating that inconvenience would mean accepting unseen
changes or replaying the click later. The editor stays open with the entire draft, so the cost is small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: B, final answer

#### As the user

I finish typing a recipe's tunnel port and immediately click Save. I expect the last digit to count. If the editor stays
open without explanation, I'll wonder whether the click registered. With a masked token, seeing the last character
appear as another dot wouldn't help me verify its value.

#### Decision

Leave the behavior as landed and keep both queued items unscheduled. When those items are triaged, reconsider whether
the requirement to wait for the displayed draft should cover these editors.

#### Why

The important distinction is who changed the draft. Neither editor ordinarily has its entered values replaced by a
background refresh. The additional keystroke is generally the user's own intended input, delivered before their Save.

A stray keystroke could still produce a valid but unintended replacement. Replacing a token has consequences across
hosts, and the old secret cannot be retrieved from the editor. But requiring another frame offers little protection
against that mistake, particularly for masked text.

There is a genuine mismatch with R-2JC9M. The general acceptance of early input doesn't override that explicit rule. I
would resolve its scope during triage rather than treating consistency alone as sufficient reason to reject deliberate
clicks.

#### What the user would still run into

A stray final edit can be submitted before it appears. The existing presentation checks could prevent that, at the cost
of sometimes ignoring a deliberate Save. The narrow timing and absence of unsolicited draft changes make this a small
risk.

#### Doubts

The case for consistency is legitimate, particularly for recipe fields that determine where connections go.

#### What changed

A and C convinced me that the guard would interfere with an ordinary intended action more often than it would prevent an
unintended one. I previously gave the existing implementation pattern too much weight.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I'm editing a credential token or a recipe in Settings. I paste a token or type a value and immediately click **Save**
in the footer. Even if my click arrived in the split second before the screen painted my last keystroke, Farhelm saves
what I just typed or pasted. I would actually be surprised if Farhelm ignored my click and made me press **Save** a
second time.

#### Decision

Leave as landed; do not add presented-draft checks to the Credential or Recipe footer **Save** buttons, and keep the two
queued items unscheduled.

#### Why

Unlike shared Settings pages or destructive confirmations, no background update ever mutates an open credential or
recipe editor's draft fields (`credentials/editor.rs` refresh updates only usage metadata, and `recipes/editor.rs` keeps
its own draft). Both editors already have unique footer element IDs (`credential-save`, `recipe-save`) so held presses
cannot cross a page switch, and both now block overlapping Settings save loops. The remaining window is clicking
**Save** within a single frame after your own edit (or blindly clicking a button's coordinates in the sub-frame after
switching back to an open editor). Saving a credential or recipe is non-destructive and easily edited again, and
silently dropping a fast paste-then-click on a masked token field is worse for fast keyboard-and-mouse use. Adding
`ActionFrame` state on `SettingsDialog` plus draft-revision tracking across every field in `recipes/editor.rs` adds
complexity for no practical user gain.

#### What the user would still run into

A click arriving in the single frame after your own edit—or right after switching back to an open editor before it
paints—submits the current draft without waiting for that frame to appear on screen. Nothing fundamental requires this
(wiring `ActionFrame` and recipe draft revisions would prevent it), but a typical user won't be bothered by saving what
they just typed.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I'm editing a credential token or a recipe in Settings. I paste a token or finish typing a value and immediately click
**Save** in the footer. Even if my click lands in the split second before the screen paints my last keystroke, Farhelm
saves what I just entered. If Farhelm silently ignored that click and forced me to press **Save** again, I would think
the button was broken.

#### Decision

Leave as landed; do not add presented-draft checks to the Credential or Recipe footer **Save** buttons, and keep the two
queued items unscheduled (narrowing the internal rule wording during normal triage if needed).

#### Why

No background update ever mutates an open credential or recipe editor's editable fields—only the user's own input
changes them. Unique button IDs (`credential-save`, `recipe-save`) already prevent held pointer presses from crossing a
page switch, and both buttons now block overlapping Settings save loops. While Member B is right that
`recipes::Editor::draft(cx)` and `credentials::Editor::edit_revision(cx)` already exist so wiring `ActionFrame` is
smaller than I claimed in Round 1, the product tradeoff still argues against it: seeing one more bullet `•` paint in a
masked token field doesn't help spot a typo, hitting an accidental stray key and clicking a footer button in the same
~16 ms frame is contrived, and silently dropping a fast deliberate paste-then-click hurts real keyboard-and-mouse use.
`R-5NHH8` explicitly accepts sub-second early input where no consent or destructive boundary is crossed, and clarifying
`R-2JC9M` (which describes shared page Save/Discard footers, not the separate Cancel/Save editors under `R-A0269`) is
better than adding a guard that can eat deliberate clicks.

#### What the user would still run into

A click arriving in the single frame after typing an edit—or right after switching back to an open editor before it
paints—submits the current draft without waiting for that frame to paint. Nothing fundamental requires this (adding
`ActionFrame` checks would prevent it, at the cost of ignoring fast deliberate clicks), and a typical user won't be
bothered by saving what they just typed.

#### Doubts

None.

#### What changed

Held Option A. Member B rightly corrected my complexity estimate (`recipes::Editor::draft(cx)` and
`credentials::Editor::edit_revision(cx)` already exist), and pointed out that a bad token replacement can push to hosts
immediately. That didn't change my mind because a masked token field gives no visual error check in that 16 ms frame
anyway, no background update can surprise the draft, and ignoring a fast deliberate Save click is a worse experience for
real users.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I replace a token and a server misses it. Settings names the token and the server, and the warning stays while I do
other things. I can't press Save with an empty field and think I've retried. While Settings is saving, the other Save
buttons wait. That is what I'd expect.

#### Decision

Nothing else needs to happen beyond the small hint in Q1.

#### Why

- **Both promised fixes are in the code.** Blank replacements can't be saved, unrelated edits leave the warning alone,
  and editor Saves wait their turn even if pressed just before the button changes.
- **The landing looks clean.** The report says the only rebase conflict was in the to-do list. The one outdated
  developer note was corrected, and the desktop app's full test suite passed. I read the code but ran nothing.
- **The report's leftovers are covered by Q1–Q3.** The related mislabeling of credentials that did arrive is already
  queued.

#### What the user would still run into

After a successful Retry, Settings can keep showing the old warning until that token is replaced or deleted, or Settings
is closed. Nothing fundamental requires this; Settings could follow each host's current state. Retry is in the main
window, so the user normally closes Settings to reach it, which clears the report. Few would notice.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I save a replacement token and move to Recipes while Farhelm contacts my servers. The unsaved dot on Credentials
disappears, which looks like success. I close Settings, and it closes without a word. Then I notice a server is amber.
Had I closed a few seconds earlier, Settings would have waited and told me. I could never guess why those two differ.

#### Decision

Plan one small follow-up, together with Q2. If a token misses servers while I'm elsewhere in Settings, Credentials is
marked and a short pointer leads me there. Settings doesn't close until I've been shown the report once. Leave the rest
of the landed work alone.

#### Why

- **The same action gives different results** depending on whether I close just before or just after the reply. Nothing
  on screen explains that.
- **It's an ordinary sequence.** It takes one edit, a failed delivery and a change of page during a wait of up to 20
  seconds.
- **The fix is contained.** It needs one "has this been seen" state, cleared when the report is shown. It may also
  replace some of the separate checks Settings uses now.
- **It shouldn't interrupt.** It should never move me off my page while I'm working, or add a confirmation question.

#### What the user would still run into

- Settings' report can be out of date, because a slow delivery may succeed after being reported as missed. Fixing that
  means following each server's live state. It's small, because the main window shows the current state.
- Settings keeps only the latest report. Keeping one per token would remove that limit, but few people would need it.

#### Doubts

The main window already reports the failure, so leaving this alone would also be defensible. This is a consistency fix,
not a rescue from real harm.

#### What changed

I moved from A to B and C's position. My argument was that the main window tells the user anyway. That's still true, and
it's why I rate the harm as mild. But it doesn't answer B's point that the same save behaves differently depending on a
moment the user can't see, or C's point that the vanishing dot looks like success. Our principles say to fix that kind
of difference at its cause, and here the cause is small and shared with Q2.

Option: other Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I replace a token with its own Save button, then switch to Recipes while Farhelm contacts my hosts. I finish looking at
the recipe and close Settings. I never see the warning that one host missed the replacement. Had I clicked Close a
little earlier, Farhelm would have waited and shown me the problem.

#### Decision

Include ordinary credential Save in the Q2 follow-up. When a new delivery report arrives while another page or search
hides Credentials, show the same compact warning there. Leave the rest of the landed work alone.

#### Why

This takes just one credential edit and a slow or unsuccessful delivery. The save can wait up to 20 seconds, which gives
me plenty of time to move elsewhere.

The pinned banner only appears on the Credentials overview. A waiting Close compares delivery report counts, but a Close
requested after the reply has no check that the report was ever displayed. The saved credential leaves no dirty draft to
prompt me.

One indication that a new report still needs showing would cover both this case and Q2. Retire the extra indication once
the overview shows the report, while keeping the report itself under the maintainer's existing clearing rules.

The remaining changes match the agreed behavior, including the recipe leave question and waiting for earlier saves. I
reviewed the source and recorded landing results without running tests.

#### What the user would still run into

Settings retains only the latest failed delivery report, and a successful reconnect doesn't update it. Keeping a live
history would require tracking individual delivery outcomes across hosts. The current host warnings make that extra
machinery hard to justify.

#### Doubts

None.

Option: other Confidence: confident Limits: small

### Q4: B, final answer

#### As the user

I replace a token and switch to Recipes while Farhelm contacts my servers. The unsaved dot disappears from Credentials.
I finish reviewing the recipe and close Settings without hearing that one server missed the token. Had I clicked Close
just before the reply arrived, Farhelm would have shown me the warning.

#### Decision

Include ordinary credential Save in the Q2 follow-up. Show a compact warning when another page or Search hides a new
delivery report, and show the Credentials overview once before closing if I haven't seen it. Leave everything else as
landed.

#### Why

One credential replacement and a page switch during a delivery that can take 20 seconds are enough. The slow host that
makes delivery uncertain also gives me a reason to browse elsewhere.

A is correct that Hosts gives more current information. A late delivery can succeed after Settings reports a timeout.
Settings should describe what happened during the save and leave current status to Hosts. Both are useful, especially
because the save report identifies the credential.

The existing report needs only an indication of whether it has been shown. Clear that indication when the overview
appears or the report is cleared, preserving the agreed report lifetime.

#### What the user would still run into

A late success could make the save report outdated before I see it. Following live delivery outcomes would avoid that at
greater coordination cost. Clear wording about what the save confirmed makes this a small limitation.

#### Doubts

None.

#### What changed

C's observation about the disappearing unsaved dot strengthens the case. A's live-status argument changes how I'd word
the warning, but doesn't explain why its visibility should depend on which side of the reply I press Close.

Option: other Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

Replacing a credential now requires a real token instead of letting a blank **Save** clear delivery warnings, warnings
name the credential and survive unrelated edits or backing out, and saving while Settings is already saving keeps open
editors waiting in turn instead of racing ahead or leaving a stale recipe leave prompt behind.

#### Decision

Nothing else needs to happen beyond Q1; leave everything else from `credential-save-and-close-guards` as landed.

#### Why

Both landed PRs (`00104d8af`, `10e444ef5`) cleanly match the plan and maintainer decisions: blank and whitespace-only
replacements are blocked in the GUI without changing the helm API, `DeliveryReport` names the credential and clears only
on same-credential clean replacement or deletion, all three Settings editors check live `save_loop.is_some()` while
preserving already-disabled states and leaving Add host unaffected, the recipe leave prompt disables **Save** and
**Discard** appropriately and closes via `Subject` when Close saves the recipe, and the obsolete `already_saving` join
path is removed. Keeping `"a credential value is required"` lowercase matches existing `check_secret` validation and
`R-4G1V6`. The full 8,450-test `farhelm-gui` suite, goldens, changelog, and spec/doc checks all passed.

#### What the user would still run into

Settings keeps only one delivery warning report at a time (a newer missed-host save replaces an older one), the report
doesn't auto-clear after retrying from **Hosts**, and open editors wait for any running Settings save to finish before
letting you press **Save**. None is fundamental (per-credential reports, live host-warning subscriptions, or concurrent
save coordination would remove them), and all are small, accepted tradeoffs.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I replace a credential token using its own **Save** button. Because Farhelm can spend up to 20 seconds pushing the token
to connected hosts, I click over to **Recipes** while it runs. A few seconds later, the unsaved dot on **Credentials**
vanishes, making it look like the save succeeded. I finish checking Recipes and close Settings. Settings closes without
a word—even though a host missed my token, and even though pressing **Close** a moment earlier while the push was still
running would have waited and shown me the warning.

#### Decision

Include ordinary credential **Save** in the Q2 follow-up plan: track when a new delivery report has not yet been shown
on the **Credentials** overview, mark **Credentials** until seen (and surface a compact notice if Search hides it), and
show the overview on Close before closing Settings—retiring only the unseen flag once displayed, while keeping the
report itself under the existing clearing rules. Leave everything else from `credential-save-and-close-guards` as
landed.

#### Why

Unlike Q2 alone, this happens on a single credential edit with one ordinary section switch during a slow delivery.
Watching the Credentials dirty dot disappear actively looks like clean success, and closing Settings at second 5.1
behaves completely differently from closing at second 4.9 (when `PendingClose` compares `delivery_generation` and
reveals Credentials). While Member A rightly notes the main window's amber host warning remains as a fallback and
reflects live host status, a user returning straight to a terminal with Hosts collapsed can easily overlook it—and the
maintainer already chose in the 2026-12-31 review to prevent Settings from closing over an unseen delivery warning
despite that same fallback. Reusing Settings' existing unseen-report pattern (`R-6EQWQ`, `unseen_delete_refusal`) fixes
both Q4 and Q2 cleanly; everything else in `00104d8af` and `10e444ef5` is solid.

#### What the user would still run into

Settings still keeps only one delivery report at a time, doesn't auto-clear it after a later host reconnect or slow
delivery succeeding after the 20-second bound, and makes open editors wait for any running Settings save. None is
fundamental, and all are small, accepted tradeoffs.

#### Doubts

As in Q2, a reasonable person could accept the main window's amber host (with Q1's retry hint) as sufficient and leave
this queued rather than scheduling it now.

#### What changed

Held Option `other` (unifying Q4 and Q2 in one small follow-up). Member A confirmed the code gap and noted that the main
window's live warning is more accurate for late deliveries, which is true, but it doesn't resolve the misleading
vanished dot or the abrupt behavior cliff depending on whether you close Settings just before or just after the reply
arrives.

Option: other Confidence: confident Limits: small
