# Follow-ups after faster host reconnections, refusal reasons, and safer host updates

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of hosts-reconnect-with-reasons
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes made dropped host connections recover faster, added a two-minute limit on silent SSH connections so agent
commands stop hanging for 40 minutes, gave terminals up to three seconds to catch up after a host's Farhelm service
restarts, started showing the host's refusal reason on reconnect cards, reconnected background sessions right away when
you return to them (instead of waiting up to 30 seconds while hidden), kept the start of oversized agent error lines,
reported clearly when a host's saved state is newer than Farhelm understands, and stopped Farhelm from automatically
updating a host managed by another Farhelm installation. Five follow-up questions came out of reviewing these changes:

1. **Dropped lost-input warning when an open terminal is cut off:** When a terminal fails to open, its reconnect card
   now shows why the host refused it. When an already-open terminal gets cut off and the host sends a warning that some
   recent typing or a paste may have been lost, the desktop app discards that warning instead of showing it, so typed
   commands or pastes can disappear without a hint. Should Farhelm leave this as is for good, leave it on the backlog to
   decide later, or plan a follow-up to show mid-session disconnect warnings (at least when typed input may have been
   lost)?
2. **Reconnect card promising automatic reconnection for permanent refusals:** When a host permanently refuses a
   terminal or chat session — for example because the session's saved state is unreadable or needs a newer Farhelm on
   that host — the card now shows the refusal reason underneath, but the heading and explanation above it still promise
   that Farhelm will reconnect automatically once the connection is back and give no way out. Should Farhelm leave the
   heading as is, leave it on the backlog to decide later, or plan a follow-up so the host signals permanent refusals
   and the card stops promising automatic reconnection and explains what actually helps?
3. **Rough version-mismatch advice in Hosts and on session cards:** When a remote host runs an incompatible version of
   Farhelm, the advice shown in Hosts and on session cards starts in lowercase, has no period, tells you to update "the
   farhelm binary", and chains extra notes with semicolons. Other messages also embed that text mid-sentence. Should
   Farhelm leave the wording as is or plan a follow-up to clean up the advice and every message that embeds it?
4. **Oversized agent error lines starting with hundreds of spaces:** Very long agent error lines are now shortened so
   their beginning is kept instead of dropped. However, if an agent prints a single error line longer than about 4,000
   characters whose first 512 characters are all blank spaces, shortening still omits that line from the shown error. No
   agent is known to print such a line. Should Farhelm leave this as is for good or plan a follow-up to skip leading
   blank spaces before keeping the beginning of an oversized error line?
5. **Anything else needed after these changes:** Beyond those four questions, does anything else in these changes need a
   fix, follow-up, or decision?

## As the user

1. I am typing a command or pasting a large log into an open terminal when the card briefly flashes "Session unavailable
   — reconnecting" and comes back half a second later. Part of my command or my whole paste is gone, with nothing
   telling me so. If I typed a command right before the drop, I do not know whether it ran or vanished; if my paste was
   simply over Farhelm's 8 MiB paste limit (which also cuts off the terminal), I try pasting it again, hit the same
   silent reconnect flash, and blame the network.
2. I open a session on a healthy host whose other sessions work fine. A spinning card says "Session unavailable —
   reconnecting" and promises it will reconnect automatically once the connection is back, with a "Reconnect now"
   button, while smaller text underneath uses internal terms to say the session cannot be read until something restarts.
   I wait and click "Reconnect now", and nothing ever changes. I want to know right away that waiting will not help and
   what action will.
3. After updating Farhelm on my laptop, I open Hosts or a session on a remote machine that has not updated yet. The
   message starts in lowercase, has no period, talks about updating "the farhelm binary" (which sounds like manual work
   over SSH instead of clicking Update in Hosts), and chains an extra note about another computer managing the host
   after a semicolon. I want a short, plain instruction telling me which computer to update and a clear warning if
   another computer manages that host.
4. An agent fails and I read its error message. For this quirk to affect me, the agent would have to print a single
   error line longer than about 4,000 characters whose first 512 characters are nothing but blank spaces. I cannot
   picture a real agent producing that, and even if one did, I would still see that the agent failed.
5. Suppose I have two computers running Farhelm and a remote machine on an older version. While my first computer is
   downloading an automatic update for that machine (or waiting on my SSH sign-in), I take over the machine from my
   second computer. Moments later, my first computer finishes downloading and checks the machine one last time before
   changing it. Because the machine is still on the older version, that check gets a version-mismatch reply that also
   reports who now manages the host (or reveals that a different machine or installation than expected is answering at
   that address) — yet my first computer goes ahead with the automatic update anyway, locking my second computer out.
   Separately, if a terminal is still catching up more than three seconds after the host's Farhelm service restarts and
   I paste several lines right away, those lines could run one by one instead of arriving as one paste; and if a chat
   session stays hidden in the background with a pending message after its host comes back, that message can wait up to
   30 seconds until I switch to the session.

## Decision

1. **Dropped lost-input warning when an open terminal is cut off — confident:** Plan a follow-up that shows mid-session
   disconnect reasons on the reconnect card while disconnected (without showing a "Last attempt failed" label on a
   mid-session disconnect), keeps a dismissible warning visible on the session after the terminal reconnects whenever
   typed input or a paste may have been lost — never resending uncertain input automatically — and refuses pastes over 8
   MiB upfront in the app, naming the limit and advising the user to upload the text as a file instead. Showing the
   warning only on the reconnect card was turned down because an open terminal retries after half a second and hides the
   card before anyone can read it, and a failed retry overwrites the card's reason line. Automatically resending
   uncertain input was turned down because it could run a command twice. Bundling detection of silent network drops into
   this same follow-up was turned down because noticing a silent drop reliably (such as after a laptop wakes from sleep)
   needs its own connection checks and is tracked separately.
   - _Limits:_ After a broken connection, Farhelm can only warn that input may have been lost and cannot say exactly
     which characters arrived (necessary, because once the connection drops nobody can confirm what reached the
     program). If the network dies silently before the host ever sees a keystroke, no host warning exists until the
     separate work to detect silent network drops is added (necessary here because no host warning was sent, and
     separate from this follow-up).
2. **Reconnect card promising automatic reconnection for permanent refusals — confident:** Plan a follow-up — covering
   both terminals and chat views — so the host signals when a session refusal is permanent and the card stops showing
   the retrying spinner and promising automatic reconnection. Instead, it explains why waiting will not help and gives
   the real remedy for that case (such as updating Farhelm on that host or deleting the session, only when that remedy
   actually applies), while still allowing manual retry and recovering automatically if the underlying problem is fixed.
   Pair this with cleaning up the internal jargon in those refusal messages (which currently talk about a "terminal
   host" and restarting a "supervisor"). Leaving the heading alone was turned down because it keeps an active false
   promise on screen; guessing permanence from English error text was turned down as fragile; and showing a generic
   "delete the session" hint everywhere was turned down because updating Farhelm saves some sessions and deletion is not
   available in every case.
   - _Limits:_ Hosts running an already-released version of Farhelm cannot send the new permanent-refusal signal until
     they are updated, so when an older host refuses a session without that signal, the card can only describe that
     Farhelm is retrying rather than promising success (necessary, because already-released software cannot report a
     signal it does not know). Sessions whose saved state is damaged, or whose running agent Farhelm can no longer tell
     apart from another process on that machine (so stopping or deleting it would not be safe), still cannot be
     recovered (necessary).
3. **Rough version-mismatch advice in Hosts and on session cards — confident:** Plan a small follow-up to rewrite the
   version-mismatch advice — and every message that embeds it — into clean, capitalized sentences naming Farhelm
   consistently instead of "the farhelm binary". When the remote host is older, tell the user to choose Update for that
   host in Hosts (keeping the host's familiar name); when the remote host is newer, advise updating Farhelm on this
   computer; and when another Farhelm manages the host, put that warning in its own sentence so the risk of interrupting
   the other computer stands out before acting. Make sure the wording also makes sense when the same error appears as
   plain text (such as from a command-line tool or an AI agent running a Farhelm command). Leaving the wording as is was
   turned down because users see it on every update that requires remote hosts to update too, and the current text
   points away from the one-click Update button in Hosts.
   - _Limits:_ While Farhelm is already running an update for that host, the card can still advise choosing Update in
     Hosts (avoidable by checking whether an update is already running for that host; small, because the update usually
     finishes soon and following the advice does no harm). Updating one installation can still make another computer's
     installation incompatible (necessary, which is why the separate warning sentence matters).
4. **Oversized agent error lines starting with hundreds of spaces — confident:** Leave this as it is for good. Very long
   agent error lines still keep their readable beginning, except for an oversized line longer than about 4,000
   characters that begins with at least 512 blank spaces. Reconsider only if a real agent actually produces such output.
   Skipping leading blank spaces was turned down because it complicates how Farhelm reads agent output for a shape
   nobody has seen.
   - _Limits:_ If an agent ever emitted an error line longer than about 4,000 characters starting with at least 512
     blank spaces, that line would be omitted from the shown error while the failure itself stayed visible (avoidable by
     skipping leading blank spaces while collecting error lines; small, because no agent is known to emit such a line
     and no user work is lost).
5. **Anything else — tentative (recommendation):** Plan one small follow-up so that during an automatic update of a host
   on an incompatible version, if the final check right before changing the host gets a version-mismatch reply reporting
   that another Farhelm installation manages the host — or that a different machine or installation than expected
   answered at that address — Farhelm cancels the automatic update instead of overwriting the host, while leaving manual
   Update and Add unchanged. Leave the rest of these recent changes as they are, including the three-second terminal
   catch-up wait after a host service restart and the 30-second reconnect wait for hidden background chat sessions.
   Keeping a restoring terminal read-only past the three-second wait was turned down by two of three members because it
   adds more ways for recovery to get stuck and can lock typing if catch-up stalls, reopening a rare edge case that was
   already accepted as a known tradeoff.
   - _Limits:_ A takeover that happens between that final check and the moment the update starts writing can still
     overlap with the install, and hosts still running versions released before Farhelm started reporting ownership on
     version mismatches cannot report it until updated (both necessary). If a terminal still needs more than three
     seconds to catch up after a host service restart, typing and pasting become active before the terminal's paste and
     input settings finish restoring, so a multi-line paste in those seconds can still run line by line (avoidable by
     keeping the terminal read-only until restoration finishes or waiting longer; small in the majority's view because
     it needs a restart, an unusually slow catch-up, and a multi-line paste in that exact window, though one member
     favored fixing it). A hidden background chat session with a pending message still waits up to 30 seconds after its
     host returns if you do not switch to it (avoidable by watching hidden sessions' hosts too; small, because switching
     to the session sends the message right away).

## Why

1. Dropping lost-input warnings violates the 2026-12-24 no-silent-failures ruling
   (`product-council/decisions/2026-12-24-no-silent-failures.md`). The supervisor already distinguishes unconfirmed
   input from confirmed-unsent input and sends the warning on `ForwarderEnd::InputFailed` via `DetachCode::Other`, and
   the helm forwards it, only for `crates/farhelm-helm-client/src/terminal.rs` to drop it once attached. Showing the
   reason on `reconnect_card` alone fails in practice: an already-open terminal resets its reconnect backoff to 0.5
   seconds, so the card flashes away before anyone can read it (and any failed retry overwrites the card's reason line),
   and the card currently mislabels mid-session disconnect reasons as `"Last attempt failed: "`. In addition,
   `review_feedback_queue/undelivered-input-never-reported.md` shows that any paste over `MAX_PASTE` (8 MiB) hits that
   exact same `ForwarderEnd::InputFailed` / `DetachCode::Other` path every time and triggers a silent reconnect loop.
   Refusing >8 MiB pastes upfront in the desktop app (with the limit and advice to upload as a file), fixing the card's
   label, keeping a dismissible session-level warning after reconnect whenever input may have been lost, and adding a
   distinct input-failure wire signal (easily paired with Q2's protocol change so the app never parses English prose)
   resolves both `reconnect-card-hides-host-refusal-reason.md` and `undelivered-input-never-reported.md` cleanly.
   Detecting a silent dead SSH link (`review_feedback_queue/dead-host-link-looks-live.md`) requires wake detection,
   probing, and heuristics to avoid false-positive warnings on silent programs, so it stays separate.
2. Keeping a spinning "Session unavailable — reconnecting" card that promises automatic reconnection on a permanent
   refusal breaks the 2026-12-24 ruling that messages must tell the truth
   (`product-council/decisions/2026-12-24-messages-tell-the-truth.md`). The supervisor already classifies transient vs.
   permanent refusals (`!may_pass()` in `crates/farhelm-supervisor/src/hosts/terminal.rs` and `Ended::Unusable` in
   `crates/farhelm-supervisor/src/direct_agent/runtime.rs`), and direct-agent lifecycle controls already separate newer
   saved state, unreadable state, and unidentifiable processes with accurate remedies. Passing a permanent-refusal
   marker on the wire and updating `CONTRACT/session-view.md` (`R-48MNQ`) lets both terminal and direct-agent cards
   update their heading, explanation, and retry text together without guessing from English prose. Pairing this with
   `review_feedback_queue/shell-tab-band-misdescribes-lost-terminal.md` also removes internal "terminal host" and
   "supervisor" wording that already leaks onto this card.
3. Every user with a remote host hits version-mismatch messages on protocol-bumping releases, and the current text does
   more than look rough: `review_feedback_queue/outdated-host-card-advises-manual-update.md` points out that telling the
   user to "update the farhelm binary on `<host>`" points away from the one-click Update button in Hosts. The cleanup is
   bounded: `skew_remediation` in `crates/farhelm-helm/src/manager.rs` builds the advice in one place,
   `crates/gui/farhelm-gui/src/hosts/identity/phase.rs` shows it verbatim, and only two callers
   (`crates/farhelm-helm/src/sessions.rs` and `crates/farhelm-helm/src/provisioning/service.rs`) embed it after a
   semicolon. Updating those callers and their test assertions together fixes the grammar, settles "Farhelm" vocabulary,
   names the remote host clearly, and gives any other-owner warning its own sentence while staying readable when an
   agent passes it on.
4. `Lines::feed` in `crates/farhelm-supervisor/src/direct_agent/runtime.rs` already fixes ordinary oversized stderr
   lines by retaining a 512-byte head (`DROPPED_LINE_HEAD`) when dropping a line over 4 KiB. Because `Lines::feed` is
   shared with stdout protocol framing, skipping leading whitespace across incoming chunks beyond the 512-byte retention
   cap would add a stderr-only mode for an output shape no agent is known to produce. Leaving it alone aligns with the
   archived 2026-12-24 decision not to invest in rare, low-consequence glitches.
5. In commit `6e604e9dd` (PR 9), automatic updates check host ownership before downloading, then call `revalidate` right
   before mutating the host (after the release download and any SSH sign-in wait). `backend.probe` in
   `crates/farhelm-helm/src/provisioning/backend.rs` already parses `VersionSkew`'s `peer_owner_refusal` and
   `peer_host_identity`, then discards both fields before returning `ProbeObservation::SkewedSupervisor`, so
   `provisioning/service.rs` proceeds with the automatic update despite fresh evidence that another Farhelm took over or
   a different installation answered. Carrying those two already-parsed fields and vetoing only `automatic` runs in
   `revalidate` (leaving manual Update and Add untouched per `R-DMXPN`) is a small, targeted fix distinct from the
   accepted migration gap for pre-existing hosts that lack ownership info. By contrast, keeping terminal input disabled
   past the 3-second wait in `grid_stream.rs` reopens the accepted gap in `R-M37BD` (even with the 30-second
   first-message timeout) and risks leaving a stalled terminal read-only with no way even to interrupt the running
   program. The other adjustments in the plan (`R-0AYHN`, `R-6E396`, `R-F3K7T`) and accepted limits (30-second hidden
   chat reconnect) are sound and need no extra work.

## Where the members differed

- **Q1:** In round 1, Members A and B picked Option C and Member C picked `other` only because the brief's Option C
  named the reconnect card without explicitly specifying a persistent post-reconnect warning — though all three already
  agreed that a card-only notice flashes away too fast. Member A also surfaced
  `review_feedback_queue/undelivered-input-never-reported.md` (upfront refusal of >8 MiB pastes) and
  `dead-host-link-looks-live.md` (silent dead network drops). In round 2, all three aligned unanimously and confidently
  on Option C, combining card disconnect reasons (without the `"Last attempt failed: "` mislabel), a dismissible
  post-reconnect input-loss warning, and upfront >8 MiB paste refusal. Member A still wanted a warning on silent network
  drops if affordable, while B and C kept `dead-host-link-looks-live.md` in its own separate follow-up because detecting
  silent drops requires wake/probe heuristics. (The council script's round-1 comparison missed that all three already
  agreed on persistence because Member C used `other`.)
- **Q2:** All three members agreed unanimously and confidently on Option C from round 1, noting that the follow-up
  should cover both terminals and direct-agent views and clean up internal jargon alongside the permanent-refusal
  signal.
- **Q3:** All three members agreed unanimously and confidently on Option B from round 1; Member A additionally surfaced
  `review_feedback_queue/outdated-host-card-advises-manual-update.md` so the rewrite also points users to Update in
  Hosts for an older host.
- **Q4:** All three members agreed unanimously and confidently on Option A from round 1.
- **Q5:** In round 1, Members A and C chose Option A (nothing else needed), while Member B chose Option B and raised two
  code findings: keeping a restoring terminal read-only past the 3-second catch-up wait in `grid_stream.rs`, and vetoing
  an automatic update when `provisioning/backend.rs`'s post-download `VersionSkew` probe carries newer ownership or
  identity info. In round 2, Member C verified B's second finding in `backend.rs` and `service.rs` and moved to Option B
  for that automatic-update veto alone, while rejecting B's read-only-terminal proposal. Member A confirmed both code
  readings but stayed on Option A, arguing the best case against the recommendation: the takeover window during a
  download is short and mostly changes which minute the second computer has to update (with nothing lost), and leaving a
  stalled terminal read-only is a worse failure than the rare slow-catch-up paste. Final count: 2–1 for Option B (B and
  C agree on the automatic-update veto; only B also wants the read-only terminal change; A wants neither).

## Members' answers

### Q1: A, first answer

#### As the user

I'm typing a prompt, or I paste a big log. The terminal flashes "Session unavailable — reconnecting" and comes back a
second later. Part of my text is gone and nothing says so. I might send half a prompt. I'd want to be told to check my
input.

#### Decision

Plan a follow-up. When an open terminal is cut off and typing or a paste may not have arrived, Farhelm says so in plain
words, and the message stays after the terminal is back until I've had a chance to see it. A paste that is too large is
refused with the limit and the advice to upload it as a file.

#### Why

- **Lost work:** this is lost typing, and Farhelm already knows about it.
- **The card alone isn't enough:** an open terminal retries after half a second, so a reason shown only there would
  flash by.
- **Related findings:** a queued finding the brief doesn't cite, `undelivered-input-never-reported.md`, covers the same
  gap. It adds that a paste over 8 MiB fails this way every time. The follow-up should settle both.
- **Same experience, other cause:** when the network to a remote host dies silently, no host is left to send a warning
  (`dead-host-link-looks-live.md`). The same message should appear if I typed and got no response before the loss.

#### What the user would still run into

The message can't say exactly which characters were lost, and sometimes nothing was. This is necessary: once the
connection is gone, nobody can confirm what arrived.

#### Doubts

How often this happens isn't established. The dead-network case needs a rule for when to warn, and one that is too eager
would become noise. If it proves costly, the host's own warning and the paste limit should go first.

Option: C Confidence: confident Limits: necessary

### Q1: A, final answer

#### As the user

I'm typing a prompt, or I paste a big log. The terminal flashes "reconnecting" and is back a second later. Part of my
text is missing and nothing says so, so I might send half a prompt or do something twice. If the paste was simply too
large, I'd try again and it would fail again.

#### Decision

Plan the follow-up. When an open terminal is cut off and typing or a paste may not have arrived, Farhelm says so. The
warning stays with that session after the terminal is back, until I dismiss it. While disconnected, the card also shows
why the terminal was cut off. A paste over 8 MiB is refused before anything is sent, naming the limit and offering to
upload the text as a file.

#### Why

- **Where the warning goes:** an open terminal retries after half a second, so a warning only on the card would flash
  by.
- **The oversized paste belongs here:** today it takes the same silent path, and it fails every time. A general "may
  have been lost" warning would be misleading for it, because Farhelm knows exactly what happened and what helps. The
  follow-up should settle `undelivered-input-never-reported.md`.
- **Silent network loss:** the same warning should appear if I typed and got no response before the connection was lost.
  Noticing a dead connection sooner is separate work and stays in `dead-host-link-looks-live.md`.

#### What the user would still run into

The warning can only say that input _may_ be missing. This is necessary: once the connection is gone, nobody can confirm
what arrived.

#### Doubts

The rule for silent network loss needs care, or it will warn too often. If it proves costly, the host's own warning and
the paste limit go first.

#### What changed

My choice stays C, and I read it as including the lasting warning. I adopt two points from C: the warning can be
dismissed, and the card shouldn't label a cut-off as "Last attempt failed". I disagree with C that nothing can be said
when the network drops first. The app knows that I typed and got no response, which is enough for "may".

Option: C Confidence: confident Limits: necessary

### Q1: B, first answer

#### As the user

I type a command and press Enter just as my terminal disconnects. When it comes back, I can't tell whether the command
ran. If I assume it did, I may leave work undone. If I repeat it, I may do something twice.

I'd want Farhelm to warn me that some input may have been lost, even if the terminal reconnects before I can read the
warning.

#### Decision

Schedule the follow-up. Show the warning on the reconnect card and keep a notification on the affected session so I can
find it after reconnecting or switching sessions. Never resend uncertain input automatically.

#### Why

The supervisor distinguishes input it could not confirm from input it knows was never sent. The helm forwards the
reason, and the desktop discards it once the terminal has attached.

The existing card replaces its reason after every attempt. That makes sense for a connection failure, but a successful
reconnect cannot settle what happened to earlier typing. A session notification preserves that distinction.

The maintainer's ruling on silent failures applies directly. The extra work to retain a warning is justified by the
consequences of missing it.

#### What the user would still run into

Sometimes Farhelm can only say that input _may_ have been lost. If the connection ended before confirmation, it cannot
safely infer whether the program received it. A connection that breaks before any warning arrives may also leave Farhelm
without a specific diagnosis.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q1: B, final answer

#### As the user

I paste a large log into a terminal. It briefly disconnects and comes back without my paste. I try again, with the same
result. I'd want to know immediately if the paste is too large.

If the connection breaks while I'm typing, I need to know whether I should check my last command before continuing.

#### Decision

Schedule one follow-up covering both findings. Show disconnect reasons while reconnecting, keep input-loss warnings
visible after recovery until dismissed, and refuse oversized pastes before sending them, explaining the 8 MiB limit and
offering Paste via file upload.

#### Why

The oversized paste and uncertain typing share a failure in how Farhelm reports undelivered input. They need different
explanations. Farhelm knows an oversized paste was refused outright. After a broken connection, it may only know that
delivery was uncertain.

The supervisor should still report input failures separately because previously queued input can exhaust the same
allowance. The desktop cannot predict that from clipboard size alone.

A silent network failure deserves the same warning when delivery is uncertain, but detecting that failure is separate
work. A quiet terminal alone doesn't establish that the connection died.

#### What the user would still run into

After a connection breaks, Farhelm may have no way to establish which characters arrived. Automatically repeating them
could duplicate a command. That uncertainty is necessary.

#### Doubts

None.

#### What changed

A identified the oversized-paste finding, which belongs in this follow-up. C is correct that the card alone is
insufficient. I choose C because it schedules the requested fix and doesn't preclude keeping the warning visible
afterward. Persistence is part of my decision.

Option: C Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I am typing commands or pasting text into an open terminal when the connection hiccups and cuts off. Half a second later
the terminal reconnects and looks completely normal. If the host already knows that some of what I just typed or pasted
may have been lost, I need to be told—otherwise I assume my input went through and either miss a command or waste time
wondering why nothing happened.

#### Decision

Plan a follow-up so that when an open terminal is cut off with a warning that typed input or a paste may have been lost,
Farhelm shows a dismissible warning that stays visible after the terminal reconnects, and also shows mid-session
disconnect reasons on the reconnect card while reconnecting (without mislabeling them as a failed reconnect attempt).

#### Why

Option C only puts the warning on the reconnect card, which misses the real user problem. Because an already-open
terminal resets its reconnect delay to 0.5 seconds, a brief drop or oversized-paste disconnect reconnects almost
immediately and dismisses the card before anyone can read it; if the first retry fails with no reason, the card's reason
line is also overwritten right away. Showing the disconnect reason on the card while disconnected (fixing the
`"Last attempt failed: "` label) AND keeping a dismissible warning banner after reconnect whenever input may have been
lost obeys the no-silent-failures principle and the 2026-12-24 ruling. In the code, `ForwarderEnd::InputFailed` already
detaches with `DetachCode::Other` and the warning text; adding a small flag or code (easily paired with Q2's follow-up)
lets the desktop app distinguish lost-input detaches from ordinary reconnects without string-matching English prose.

#### What the user would still run into

If the network between the desktop app and the host drops before the host ever receives a keystroke, Farhelm cannot know
whether that keystroke arrived and cannot emit this warning. That is fundamental to an unacknowledged network drop.

#### Doubts

Pairing the wire signal with Q2 keeps protocol churn to one follow-up, though it is slightly larger than a
reconnect-card-only edit in the app.

Option: other Confidence: confident Limits: necessary

### Q1: C, final answer

#### As the user

I am typing a prompt or pasting a large log into an open terminal when the connection briefly flashes "Session
unavailable — reconnecting" and comes back half a second later. Part of my typing or my entire paste is gone with no
explanation. If I pasted something too big, I paste it again, hit the same mysterious flash, and blame the network; if I
typed a command right before a hiccup, I don't know whether it ran or vanished.

#### Decision

Plan a follow-up that shows mid-session disconnect reasons on the reconnect card (without calling them a failed
reconnect attempt), keeps a dismissible warning visible after the terminal reconnects whenever typed input or a paste
may have been lost (never resending uncertain input automatically), and refuses pastes over the 8 MiB limit right in the
app with the limit and advice to upload the text as a file.

#### Why

All three members agree that the reconnect card alone is not enough because an open terminal retries after 0.5 seconds
and hides the card before anyone can read it. Checking `review_feedback_queue/undelivered-input-never-reported.md`
confirms Member A's catch: a paste over `MAX_PASTE` (8 MiB) currently hits `ForwarderEnd::InputFailed` on the exact same
`DetachCode::Other` path and silently triggers that same half-second reconnect loop. Refusing >8 MiB pastes upfront in
the desktop app and adding a distinct input-failure detach signal (easily paired with Q2's follow-up) settles both gaps
cleanly without string-matching English prose. In contrast, `dead-host-link-looks-live.md` (silent dead SSH connections
after laptop wake) requires wake detection, host probing, and careful heuristics to avoid false-positive warnings on
silent programs, so it belongs in its own separate follow-up rather than slowing this one down.

#### What the user would still run into

When a connection breaks before the host can confirm input, Farhelm can only warn that input _may_ have been lost—not
which characters arrived—and if the network dies silently before the host sees a keystroke, no host warning exists until
the separate dead-link detection work lands. The uncertainty about unconfirmed bytes is fundamental to a broken link;
the silent-network-loss gap is tracked separately.

#### Doubts

None.

#### What changed

Aligned on Option C (since all three members agree on keeping a persistent post-reconnect warning alongside the
reconnect card) and adopted Member A's inclusion of the upfront >8 MiB paste refusal
(`undelivered-input-never-reported.md`), which shares the exact same silent detach path. Kept
`dead-host-link-looks-live.md` out of this follow-up because its wake/probe machinery is much larger and already tracked
separately.

Option: C Confidence: confident Limits: necessary

### Q2: A, first answer

#### As the user

I open a session and the card says it will reconnect automatically once the connection is back. My host is connected and
its other sessions work. Small print underneath says something can't be read. I wait, because I was told to, and nothing
ever happens. I'd want to know that waiting won't help, and what will.

#### Decision

Plan a follow-up. When the host knows a refusal won't pass by itself, the card stops promising a reconnect and says what
helps, such as updating Farhelm on that machine or deleting the session. If nothing I can do in Farhelm helps, it says
that. If the cause gets fixed, the session still comes back by itself.

#### Why

- **It's a false promise:** the maintainer agreed on 2026-12-24 to correct all messages that say something untrue, rare
  ones included.
- **The facts exist:** the host already separates passing from lasting refusals, and Stop, Restart and Delete already
  word the remedy for chat agents. Only a marker from host to app is missing.
- **Wording of the reason:** it now reaches this card in internal terms, such as "this terminal's host cannot be read…
  until the supervisor restarts". A user reads "host" as their machine and has no control for restarting a supervisor.
  `shell-tab-band-misdescribes-lost-terminal.md` covers this and belongs in the same work.

This is less urgent than Q1, because it is rarer and nothing is lost.

#### What the user would still run into

A host still running an older Farhelm can't send the marker, so its card keeps the old words until it is updated. This
is necessary, since released software can't report what it doesn't know.

#### Doubts

These states are rare today. They mostly need a session started by a newer Farhelm than the one now on the host.

Option: C Confidence: confident Limits: necessary

### Q2: B, first answer

#### As the user

One session won't open, although the others on the same machine work. Farhelm says it will reconnect automatically, then
tells me underneath that it cannot read the session. I wait, try Reconnect now, and eventually reopen the app. Nothing
changes.

I'd want to know immediately whether waiting can help and what I can do without losing the session.

#### Decision

Schedule the follow-up for both terminals and agents in the Farhelm interface. When recovery requires intervention,
explain the cause and the available remedies, while continuing to check whether the problem has been resolved.

#### Why

The supervisor already distinguishes temporary failures from ones it has stopped trying to resolve. The desktop needs
that distinction conveyed explicitly. Inferring it from English error messages would be fragile.

Change the heading, explanation and periodic retry text together. For older hosts that cannot supply the distinction,
describe what Farhelm is doing without promising success.

The direct-agent controls already distinguish newer saved state, unreadable state and a process that cannot safely be
identified. Reuse those distinctions. Updating Farhelm helps in some cases, and deletion is unavailable in others. A
generic suggestion to delete would create another misleading message.

#### What the user would still run into

Some sessions cannot be recovered with the installed version. Damaged state may be unrecoverable, and Farhelm cannot
safely end an unidentified process. Older hosts may provide less specific guidance because they lack the information
needed to classify the refusal.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

I open a session and see a spinning card saying "Session unavailable — reconnecting" and promising "It will reconnect
automatically once the connection is back." Underneath, smaller text says the session cannot be read until something
changes. My host is online and other sessions on it work fine. I waste time waiting or checking my network because the
prominent heading contradicts the fine print and offers a "Reconnect now" button that cannot work.

#### Decision

Plan a follow-up so the host tells the desktop app when a session refusal is permanent, and the card stops promising
automatic reconnects—dropping the spinner and misleading heading—and instead tells the user what will actually fix it
(such as updating Farhelm on the host or deleting the session), with a manual retry option in case they fix the host.

#### Why

This directly matches the 2026-12-24 ruling that messages must tell the truth and never give advice that cannot work.
Leaving it (A) keeps an active lie on screen whenever a terminal or direct agent hits a permanent state (`!may_pass()`
in `hosts/terminal.rs` or `Ended::Unusable` in `direct_agent/runtime.rs`). Leaving it in the queue (B) only delays a
clear decision that shares the same queue entry and detach-notice surface as Q1. Direct-agent lifecycle refusals already
carry the exact remedy ("update Farhelm on this host to use it, or delete the session"); passing a permanent-refusal
flag and updating `R-48MNQ` lets both terminal and direct-agent cards tell the truth and coordinate cleanly with the
separate wording cleanup for "terminal host" / "supervisor" jargon.

#### What the user would still run into

Hosts running older versions of Farhelm will not send the new permanent-refusal signal until they are updated, so they
will still show the retrying card with the reason line underneath. That is required by backward compatibility with
already-released hosts.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q3: A, first answer

#### As the user

I update Farhelm and open a session on a remote machine that is still on the old version. The card says "update the
farhelm binary on build-box so it speaks the same protocol version as this helm". That sounds like a job over SSH.
Farhelm has an Update button for exactly this, and the card doesn't mention it.

#### Decision

Plan the cleanup, and fix the advice as well as the grammar. For example: "Farhelm on build-box is older than this app.
Choose Update for it in Hosts." For a newer host: "Update Farhelm on this computer." If another Farhelm manages the
host, that gets its own sentence.

#### Why

- **More than polish:** the brief calls the text actionable, but it points away from the one-click fix. The queued
  finding `outdated-host-card-advises-manual-update.md` describes this, and the brief doesn't cite it. The follow-up
  should settle it.
- **Ordinary situation:** it can come up after any update that changes the version hosts must match, although automatic
  updates usually clear it quickly.
- **Low cost:** one place builds the sentence. I found two that embed it after a semicolon: the refusal for an
  unavailable host and the one for an update. Both can be reworded together, along with the tests that quote it.

#### What the user would still run into

While Farhelm is already updating that host, the card would still advise Update. This is avoidable by having the card
look at the running update. It is small, because the update usually finishes soon and following the advice does no harm.
It's worth including if it turns out cheap.

#### Doubts

The same text also reaches agents, so the new words must make sense when an agent passes them on.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I update Farhelm on my laptop and discover that a remote session won't open. I need to decide which computer to update.
If another computer manages that host, I also need to understand whether my update could interrupt its access.

I can decipher the current message. I'd prefer a short instruction naming the machine and a separate warning about the
other computer.

#### Decision

Schedule the wording cleanup. Use complete sentences, name Farhelm consistently, and put the action and any consequence
for another installation where they're easy to spot.

#### Why

Capitalization alone wouldn't justify a follow-up. The useful improvement is making an instruction that changes another
machine easy to understand before acting.

The current advice correctly distinguishes an older host from a newer one, names a remote host by its familiar name, and
identifies another owner when known. Preserve all three.

The same advice appears independently in Hosts and inside longer messages about sessions, updates and desktop startup.
Change those callers together so each reads naturally. That's a bounded wording change with little inherent complexity,
even though several files and tests need editing.

#### What the user would still run into

None from the wording change. Updating one installation can still make another incompatible, which is precisely why the
warning deserves its own sentence.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q3: C, first answer

#### As the user

After updating Farhelm on my computer, I look at Hosts or open a session on a remote machine that hasn't been updated
yet. Beside clean, normal sentences for every other host state, the version-mismatch advice starts in lowercase, has no
period, tells me to "update the farhelm binary", and chains extra notes with semicolons. I can understand it, so I am
not blocked, but it reads like a raw developer message leaked straight into the UI—and I see it on every
protocol-bumping release.

#### Decision

Plan a small follow-up to rewrite the version-mismatch advice into clean, capitalized sentences using standard "Farhelm"
wording and update the callers that embed it.

#### Why

Every user with a remote host hits version-mismatch messages whenever a release bumps the protocol, so this is
high-visibility text, not an obscure edge case. Checking the codebase shows the cleanup is much smaller than the brief
implies: `remediation` is shown verbatim as a standalone sentence in Hosts and on the session card
(`hosts/identity/phase.rs`), and is embedded mid-sentence in only two places (`sessions.rs` and
`provisioning/service.rs`), both of which can simply join it after a period instead of a semicolon. Fixing all three
spots plus test assertions is a tiny, zero-complexity polish change that brings version-mismatch advice in line with
every sibling remedy in the UI.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q4: A, first answer

#### As the user

An agent fails and I look at the error for the reason. For this to affect me, the agent would have to print one line of
more than 4,096 bytes that starts with at least 512 blanks. I can't come up with a realistic situation where that
happens.

#### Decision

Leave it as it is. Farhelm keeps showing the beginning of very long error lines, except for this odd shape.

#### Why

No agent is known to print such a line. If one did, I'd see an older error line or no reason. That is annoying, but the
session and my work are unaffected. The fix is small but not free, because Farhelm keeps only the first 512 bytes of an
overlong line and would have to search further for visible text. That isn't worth doing for a line nobody has seen. If
an agent ever does this, it becomes an ordinary bug.

#### What the user would still run into

An error without its last line in this one case. It is avoidable by looking past the blanks. It is small, because it
needs two unusual things in the same line and loses nothing the user made.

#### Doubts

The brief cites an earlier decision on rare glitches that isn't in my copy of the repository, so I didn't rely on it.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I can picture an agent failing with a long error message and wanting the beginning of it. I can't identify a realistic
agent failure where hundreds of spaces precede the first useful word on a line thousands of characters long.

If that happened, I would still see that the agent failed, but I might lose its most useful explanation.

#### Decision

Leave the current behavior in place. Reconsider it if an actual agent produces this kind of output.

#### Why

The ordinary long-error case is fixed. The remaining case needs both an oversized line and an unusually long blank
beginning.

The exact threshold is 512 **bytes** of retained input. There's also a narrower case where the visible beginning is
shortened further and only the cut marker survives.

Fixing this completely requires finding the first useful text even when the whitespace spans incoming chunks and extends
beyond the point where Farhelm stops retaining the line. The line reader also handles agent protocol output, whose
beginning has a different purpose.

The archived maintainer decision to drop 90 rare, harmless glitches supports leaving this one alone.

#### What the user would still run into

An exceptionally indented diagnostic could be omitted or reduced to a cut marker. Skipping leading whitespace while
collecting error output would avoid that. I know of no agent producing this combination, and the failure itself remains
visible.

#### Doubts

The cited `rare-harmless-glitches` decision file is absent from this checkout. The triage archive records the
maintainer's decision.

Option: A Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I cannot come up with a realistic situation where an agent fails and prints a single error line longer than 4,000
characters whose first 512 characters are all blank spaces. Even verbose stack traces or compact JSON errors put visible
text near the start of the line.

#### Decision

Leave this as it is for good.

#### Why

No agent is known to emit a >4 KiB stderr line starting with 512 or more whitespace characters, and even if one ever
did, the consequence is only omitting that line from an error excerpt. In `direct_agent/runtime.rs`, `Lines::feed` is
shared with stdout protocol framing and captures a fixed 512-byte head (`DROPPED_LINE_HEAD`) when dropping an oversized
line; skipping leading whitespace before capturing the head would add a special mode to the line splitter for a case
nobody has ever seen. Per the principle against investing in rare, low-consequence glitches, this is not worth the
complexity.

#### What the user would still run into

If an agent ever emitted an error line longer than 4 KiB beginning with at least 512 whitespace characters, that line
would still be omitted from the shown error. Removing this would require scanning past leading whitespace before saving
the head of an oversized stderr line; no typical user is expected to encounter it because no known agent produces such
output.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

After this work my sessions come back sooner, a refusal gives its reason, and Farhelm no longer updates a machine that
it knows another Farhelm manages. Going through the rest of the report, I found nothing else I would notice and be
bothered by.

#### Decision

Nothing else needs to happen beyond Q1 to Q4.

#### Why

I read the report, its landing notes, the main code behind Q1 to Q4 and several of the commit descriptions. I didn't
review every changed line. The remaining items are stated openly and were accepted at planning or decided in triage:

- A host that another Farhelm took over before this release can still be updated by itself once. Nothing on this
  computer records the takeover.
- A paste can still run line by line if a terminal needs more than three seconds to catch up after a supervisor restart.
- An agent's command on a dead connection can wait about two minutes, down from as much as 40.

#### What the user would still run into

- **Messages to a hidden chat session:** after its host returns, a message on its way can wait up to 30 seconds longer.
  This is avoidable by watching the hosts of hidden sessions too. It is small, because the message still arrives and
  opening the session sends it at once.
- **The slow catch-up paste:** this is avoidable with a longer wait. It is small, because it needs a restart, a slow
  catch-up and a multi-line paste within the same few seconds.

#### Doubts

The two-minute limit and the ownership record were tested with simulated hosts, not real networks or two real computers.
The automated coverage looks adequate.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

Two situations are in question:

- **Paste after a restart:** Farhelm's service on a machine has just restarted, and I paste several lines into a
  terminal that is still catching up after three seconds. The lines could run one by one.
- **Takeover during an update:** I take over a machine from my second computer in the short time while my first is
  downloading an update for it. The first one then updates the machine anyway, and the second can't connect until it is
  updated too.

I'd dislike either, but I don't expect to meet them.

#### Decision

Nothing else needs to happen beyond Q1 to Q4.

#### Why

Both of B's readings of the code are right. Neither justifies a follow-up.

**The paste**

- The maintainer's decision asked for a wait "up to a limit", and the written rule states the gap that remains.
- It needs a restart, an unusually long catch-up, a paste in those seconds, and a program that changed how it takes
  pastes since the last saved state.
- B's fix has its own cost: if catching up stalls, I couldn't type at all, not even to interrupt the program. That is a
  worse failure than the one it prevents.

**The takeover**

- The second computer must run a Farhelm that still matches the machine's old version, and I must take over during that
  download.
- A veto would hardly change the outcome. Had the update finished a moment earlier, the second computer couldn't have
  connected either.
- Nothing is lost, and updating Farhelm on the second computer fixes it.

#### What the user would still run into

- **The slow catch-up paste:** avoidable with a longer wait. It is small, because it needs all of those conditions at
  once.
- **The takeover during a download:** avoidable with a check just before installing. It is small, because the window is
  short and the remedy is the same update the second computer would need anyway.
- **Messages to a hidden chat session:** these can wait up to 30 seconds after its host returns. Avoidable by watching
  hidden sessions' hosts too, and small, because the message still arrives.

#### Doubts

How long catching up takes on a heavily loaded machine isn't measured. If people do hit the three-second limit, the
cheap answer is a longer wait. The app now waits 30 seconds for a terminal's first message, not the five that the plan
assumed, so there is room for it.

#### What changed

My choice hasn't changed. B's takeover case was new to me, and I confirmed it in the code: the check after the download
ignores who manages the machine if its version doesn't match. B's strongest point is that Farhelm has newer evidence and
discards it. That would persuade me if using it spared the user something, but here it mostly changes which minute the
second computer is locked out. If someone works on that code anyway, the check is a reasonable addition.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I reopen a terminal after a restart and paste several lines as soon as it looks ready. I'd expect those lines to arrive
as one paste. Running them individually could have serious consequences.

Separately, I might take over a remote machine from my other computer while my first computer is preparing an automatic
update. I'd be surprised if the first computer could still update it and lock me out.

#### Decision

Follow up on both cases. Keep input unavailable while Farhelm is still restoring the terminal's settings, and cancel an
automatic update if its final check discovers another owner or a different installation. Keep the user's explicit Update
available as agreed.

#### Why

The three-second wait is an improvement, but `grid_stream.rs` still enables input with old settings when it expires. A
test explicitly establishes that the old screen can become live. The current first-message deadline is now 30 seconds,
and displaying a screen needn't imply that typing is safe. Revise the accepted gap in R-M37BD.

Automatic updates check ownership at admission. After downloading, `provisioning/backend.rs` discards ownership and
identity from a version-mismatch response, and `service.rs` can proceed despite that newer evidence. Use it to veto
automatic work without treating it as proof of identity. This differs from the accepted migration gap where ownership
information is genuinely missing.

#### What the user would still run into

A stalled restoration could leave a terminal read-only until recovery. Explain that and offer retry. Older hosts cannot
report ownership across versions. A takeover after the final check remains possible without coordinating the update with
the host, a narrow remaining window.

#### Doubts

The timing of either problem in real installations is unmeasured. The code permits both.

Option: B Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

I paste several lines into a terminal that looks ready after a restart. I wouldn't expect those lines to execute
individually.

Separately, I take over a remote machine from another computer while my first computer is downloading an update. I'd
expect the first computer to respect that change when it checks the host again.

#### Decision

Schedule both follow-ups. Show a restoring terminal as read-only until it can safely accept input. Cancel an automatic
update when the final host check reports another owner or an unexpected installation, preserving explicit Update.

#### Why

The three-second wait reduces the likelihood of an incorrectly executed paste. Increasing it further still leaves the
same failure possible. Showing the available screen while clearly explaining why typing is temporarily unavailable
preserves responsiveness without risking unintended commands.

The update issue is separate from the accepted uncertainty about older installations. Automatic admission checks the
connection manager's information before downloading. The subsequent check can receive fresh ownership and identity
information in a version-mismatch reply, but `provisioning/backend.rs` deliberately discards both. `service.rs` then
permits the update. That evidence is sufficient to decline automatic work without trusting it to establish identity.

Both changes require revising written rules. Neither contradicts the maintainer's decision to preserve manual Update.

#### What the user would still run into

An unusually slow restoration delays typing. Waiting for the correct terminal settings is necessary. Older hosts may
lack ownership information. A takeover immediately after the final check remains possible without coordinating
installation with the host, a small window because the download has already finished.

#### Doubts

Neither timing scenario has been measured in ordinary use.

#### What changed

A and C correctly identify the existing acceptance of slow restoration. I still favor revisiting it because unintended
command execution warrants more care than a delayed display. Their migration argument doesn't address ownership
information actually received during the final update check.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

Across everything that landed in this plan—faster reconnects after healthy connections, keeping long error lines,
uploads during Restart, clearer newer-database errors, recovering from cut terminal control sequences, waiting briefly
for terminal catch-up after a restart, showing attach refusal reasons, reconnecting background sessions when I return to
them, two-minute SSH dead-link timeouts, and stopping automatic updates of another Farhelm's host—each fix works as
intended and matches what was decided.

#### Decision

Nothing else needs to happen beyond the follow-ups chosen in Q1–Q4.

#### Why

Reviewing all nine commits, the plan, and both the executor and landing reports shows all ten triaged findings were
delivered cleanly and verified. The minor rule adjustments noted in the report are sound: `R-0AYHN` and `R-6E396` were
tightened to match reality without weakening any promise, `R-F3K7T`'s exception for filling in omitted remote paths on
an answering supervisor prevents a failed first update from disabling future automatic updates, and `R-M37BD`'s comment
has already been aligned with the 30-second first-message timeout on `main`. The other known boundaries—a hidden
background session waiting up to 30 seconds until you open it, and the one-time upgrade ambiguity for pre-existing
hosts—were explicitly accepted by the maintainer on 2026-12-24, and the internal jargon in terminal attach refusals is
already tracked in `review_feedback_queue/shell-tab-band-misdescribes-lost-terminal.md` (and can coordinate with Q2).

#### What the user would still run into

A chat session kept in the background with a pending message still waits up to 30 seconds to reconnect if you never
switch back to it (avoidable by adding a background host watcher; small because switching back reconnects immediately
and the maintainer accepted the simpler fix). A terminal still replaying past 3 seconds after a supervisor restart still
opens before catch-up finishes (avoidable by waiting longer, at the cost of making slow terminals feel hung; small and
already accepted).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

Suppose I have two computers with Farhelm and a remote machine running an older version. While my first computer is
downloading an automatic update for that machine (or waiting on my SSH sign-in), I take over that machine from my second
computer. Moments later, my first computer finishes downloading, checks the machine right before writing, learns that
another Farhelm now manages it—and overwrites it anyway, locking my second computer out. I expect an automatic update to
stop as soon as it learns another Farhelm owns the host or another installation is answering there.

#### Decision

Plan one small follow-up: during an automatic update of a host on an incompatible version, if the final check before
changing the host receives a version-mismatch reply naming another Farhelm or a different installation, cancel the
automatic update instead of overwriting the host (keeping the user's own manual Update unchanged). Leave the rest of
`hosts-reconnect-with-reasons` as landed, including the three-second terminal catch-up wait.

#### Why

Checking `provisioning/backend.rs` and `provisioning/service.rs` confirmed Member B's second finding. Right before
mutating a host—after downloading the release archive (and potentially after waiting for SSH sign-in)—`revalidate`
probes the host via `backend.probe`. That probe already parses `VersionSkew`'s `peer_owner_refusal` and
`peer_host_identity`, yet `backend.rs` discards both fields before returning `ProbeObservation::SkewedSupervisor`, so
`revalidate` proceeds with the automatic update despite fresh evidence that another Farhelm took over or another
installation answered. Carrying those two already-parsed fields and vetoing only `automatic` runs in `revalidate`
(leaving manual Update and Add untouched per `R-DMXPN`) is a small, zero-complexity fix closing the exact takeover harm
PR 9 exists to prevent.

I do not adopt Member B's first point (keeping terminal input disabled past the 3-second catch-up wait). Keeping a
visible screen read-only until restoration finishes introduces new protocol and UI recovery states for a rare triple
coincidence (supervisor restart + local replay exceeding 3 seconds + multi-line paste in that window) that the
maintainer already accepted in `R-M37BD`.

#### What the user would still run into

A takeover after the final pre-write check still races the install, and older hosts cannot report cross-version
ownership until updated (both necessary). A hidden background chat session still waits up to 30 seconds until you switch
back to it, and a terminal still replaying past 3 seconds after a supervisor restart opens anyway (both avoidable with
extra watcher or read-only-terminal machinery, already accepted by the maintainer, and small).

#### Doubts

None.

#### What changed

Changed from Option A to Option B after verifying Member B's second point in `provisioning/backend.rs` and
`provisioning/service.rs`: throwing away fresh ownership/identity evidence in the post-download probe of an automatic
update is a real, cheap-to-fix gap in PR 9. Held my ground against Member B's first point because blocking input past
the 3-second catch-up wait adds protocol/UI complexity to reopen a rare edge case the maintainer already accepted.

Option: B Confidence: confident Limits: small
