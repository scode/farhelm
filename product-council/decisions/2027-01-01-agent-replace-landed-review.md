# Leftovers from letting an agent replace another session

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of agent-replace
- Commit: fdc26c082375b773bfe37e77e270036b4990f5bb
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

After landing `farhelm agent replace --session ID` (starting a fresh session in the same folder and managed checkout,
checking whether the old session can be deleted up front, showing the new launch and deletion consequences together on
one approval card, and deleting the old session):

1. **Approval card 700 ms pause when a second unsent message arrives.** When an agent asks to replace a session that
   already has an unsent draft, the approval card warns that unsent text will be lost and disables **Allow** for 700 ms
   when that warning first appears. If a second unsent or newly failed message arrives in that session while the warning
   is already showing, the 700 ms pause does not restart and the warning text does not change, so a click already on its
   way can approve the replacement and delete the old session before you notice the second message. Should this stay as
   landed (to be decided together with a similar open report about the app's own Replace dialog) or get a separate
   follow-up now?
2. **Templates spelling the same folder differently.** When a launch template specifies `~/src/proj` (or a symlink path)
   while the session's folder is listed as `/home/user/src/proj`, `farhelm agent replace` refuses the template because
   paths are compared as written, and advises passing launch flags instead—which agents cannot do for custom permission
   flags. Should this stay as landed or be changed to resolve differently spelled template folders on the host?
3. **Anything else.** Now that this change has landed, does anything else in it need attention—in particular, the
   instructions shown after a lost reply telling agents to look in `farhelm agent sessions` for a second session "before
   trying again"?

## As the user

1. An agent asks to replace a chat where you have a half-written draft. The approval card warns that you will lose any
   unsent draft or copies of failed or unconfirmed messages. You read it, decide to go ahead, and move to click
   **Allow**. In that moment, a follow-up message you queued earlier fails and comes back unsent. Without new wording on
   the card saying another message became at risk, even a brief re-pause on the button would look like a flicker; you
   click **Allow** and lose the returned message too.
2. You saved a project template using `~/src/proj` and custom permission flags, and started a session from it. Later you
   ask an agent to replace that session with the same template. Because starting a session expands `~` to your full home
   path, Farhelm refuses the template as spelled differently and tells the agent to pass launch flags instead—which
   cannot carry custom permission flags, forcing you to hardcode one machine's absolute path into a shared template.
3. You ask an agent to replace several sessions on a host with automatic approvals. The connection drops during one
   replacement and the command reports an unknown outcome. The agent checks the session list, sees only the original
   session (because the listing can lag behind a replacement that is still starting), and follows Farhelm's "before
   trying again" advice—starting a second replacement in the same checkout. Or a failed launch left a broken second
   session behind, and the agent misreads it and deletes the working original.

## Decision

1. **Tentative — Leave as landed, no separate follow-up.** Keep the approval card's current single unsent-text pause and
   decide this together with the similar open report for the app's own Replace dialog (and the planned Replace redesign
   that keeps the session and its chat text instead of deleting the old session).
   - _Limits:_ A newly failed message arriving while the unsent-text warning is already shown does not restart the 700
     ms pause and can be lost on an already-moving click. This is avoidable (tracking each unsent or failed message
     individually, updating the warning text to say another message became at risk, and restarting the pause would
     remove it), and small because hitting a draft plus a queued message failing in the exact instant before clicking
     **Allow** on an already-warned deletion is unlikely. Adding separate card-only tracking now was turned down because
     the app's own Replace dialog shares the same pattern and the planned Replace redesign that keeps the session will
     eliminate most of the loss.
2. **Confident — Change (small follow-up).** Update `farhelm agent replace` so that when a template's folder is written
   differently from the session's folder, Farhelm asks the target host whether it points to the same folder (expanding
   `~` and symlinks) and accepts it if so, while continuing to refuse genuinely different folders. Also fix the refusal
   advice so it does not suggest passing custom permission flags as command-line flags. Ship the command fix on its own
   without waiting on the app's **Replace with…** and **Restart with…** dialogs (which stay unchanged in this
   follow-up).
   - _Limits:_ Because the app's **Replace with…** and **Restart with…** dialogs stay unchanged, applying a `~/...` or
     symlink template there still refuses it. This is avoidable (by teaching those dialogs each host's home directory or
     having them ask the host before applying a template), and small because users in the app can enter custom
     permission flags directly.
3. **Confident — Change (small direct wording fix).** Update the lost-reply error message and Farhelm's built-in agent
   instructions for `farhelm agent replace` now. Tell agents to check `farhelm agent sessions`: if the old session is
   gone and a replacement is listed in its folder, the replacement finished; otherwise stop replacing more sessions,
   tell the user what is listed, and never retry Replace or delete the old session automatically.
   - _Limits:_ After a genuinely ambiguous lost reply, the user must inspect the sessions and decide how to proceed.
     This is necessary until Farhelm can recognize a repeated Replace request (planned as part of the Replace redesign
     that keeps the session), and much safer than risking two agents editing the same checkout.

## Why

1. The card shows one static string (`DRAFT_LOSS_WARNING`) and `Arming` tracks a boolean, so merely restarting a 700 ms
   pause without new copy and scroll-reveal state would not explain what changed. Because
   `review_feedback_queue/replace-with-new-recovery.md` already tracks the parallel gap for the app's own Replace and
   `efforts/replace-agent-in-place.md` Milestone 6 keeps sessions (and drafts/recoverable messages across chat-to-chat
   replaces), deciding both together avoids duplicating partial machinery.
2. Session creation always expands `~` when recording `SessionInfo.cwd`, and `farhelm agent replace` canonicalizes
   symlinked folders, so literal text comparison in `check_replacement_destination` rejects every `~/...` template—even
   for a session created by that template. `resolve_replacement` in `crates/farhelm-helm/src/agent_requests.rs` is
   already async and already calls `client.canonical_launch_directory(&shown.cwd)`, so reusing that RPC for non-matching
   template folders needs no protocol bump and little code. By contrast, `crates/gui/farhelm-gui/src/templates/apply.rs`
   keeps GUI template application synchronous, so the command fix should not be held up for the app forms.
3. `farhelm agent sessions` reads the helm's latest cached refresh (`aggregate::session_list`), and an approved replace
   continues after the asking connection drops (R-S6GA7, R-HFCDH). Meanwhile, a failed launch can also leave a second
   session listed. Telling agents to look for a second session `"before trying again"` (`agent_instructions.rs:339-348`
   and `AGENT_REPLACE_UNKNOWN_REMEDY`) invites a duplicate Replace with no retry key or a premature Delete. Tightening
   the wording now is cheap and also avoids training resumed agents on advice Milestone 6 must retire anyway.

## Where the members differed

- **Q1:** In both rounds, Seats A and C chose Option A (leave as landed and decide together with
  `replace-with-new-recovery.md`, adding this card to that triage item) while Seat B chose Option B (plan a follow-up
  alongside the Replace recovery work that restarts the pause and updates wording). Stopped after Round 2 as a 2–1
  tentative majority.
- **Q2:** All three members agreed on Option B for `farhelm agent replace` (plus fixing custom-flags refusal wording) in
  both rounds. In Round 2 they aligned on shipping the command fix without waiting for the app: Seat C preferred leaving
  the synchronous app forms untouched, while Seats A and B noted planning could include a simple `~` check for the app
  forms only if it proves straightforward.
- **Q3:** In Round 1, Seats A and C chose Option A while Seat B raised the cached-listing / failed-launch trap in the
  lost-reply wording (Option B). In Round 2, Seats A and C verified the source and moved to Option B, reaching unanimous
  confident agreement.

## Members' answers

### Q1: A, first answer

#### As the user

I ask an agent to replace another chat. That chat has a half-written draft, so the card says "You'll lose any unsent
draft or copies of failed or unconfirmed messages." I read it, decide I don't need the draft, and go to click **Allow**.
At that moment, a message I queued there earlier is refused and comes back unsent. I approve, and it's gone too.

I'd be annoyed if that message was long. But the card had already told me that failed messages would be lost, and its
words wouldn't change when the second one arrived.

#### Decision

Leave it as landed. Decide it together with the matching gaps in the app's own Replace, and don't plan separate work for
this card.

#### Why

Restarting the pause would grey out the buttons for under a second while the same sentence stayed on screen. I'd
probably just click again. A useful fix would say that another message came back, which means tracking each message and
adding new wording.

It takes a draft already there, an earlier queued message, and a refusal in the instant before the click. The case
people will normally meet, a warning that first appears while they are answering, already restarts the pause.

The app's Replace has stricter written rules about this and several queued findings. One answer should cover all of
them. Keeping the session during Replace will later remove most of the loss.

#### What the user would still run into

- **A message that fails just before I click Allow can be lost under the earlier warning.** Nothing fundamental requires
  this. Removing it takes tracking individual messages and announcing new ones. A typical user is unlikely to hit it,
  because of the timing described above.

#### Doubts

The planned Replace change still drops unsent text when a chat becomes a terminal agent, so it won't close this
completely. The queued findings don't mention this card, so whoever takes them up should include it.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

An agent asks to replace a chat that has my half-written draft. The card says I'll lose any unsent draft or copies of
failed messages. I decide that's fine and go to click **Allow**. At that moment, a message I queued earlier comes back
unsent, and my click discards it too.

If that message was long, I'd be annoyed. If the buttons had only greyed out briefly under the same sentence, I'd have
clicked again.

#### Decision

Leave the card as landed. Decide it together with the queued findings about the app's own Replace, and add this card to
them so it isn't forgotten.

#### Why

B's version is the right shape for a fix: notice the new message, pause, and say that more would be lost. Pausing alone
would tell me nothing. But the same question is already queued for the app's Replace, and one answer should cover both.

On its own, this needs a draft already there, an earlier queued message, and a refusal in the instant before the click.
The warning I had just read also names failed messages. The more usual case, where the warning first appears while I'm
answering, already restarts the pause.

#### What the user would still run into

- **A message that fails just before I click Allow can be lost under the earlier warning.** Nothing fundamental requires
  this. Removing it takes tracking each message and announcing new ones. A typical user is unlikely to hit it, because
  of the timing above.

#### Doubts

The app's written rule for a similar moment says that a warning about one message never covers a new one. If the queued
findings are fixed that way, this card should follow.

#### What changed

My choice didn't change. B is right that the comparison already exists in the code, so a fix would cost less than I
implied. B is also right that the planned redesign won't protect a chat replaced by a terminal agent. Both are reasons
to include this card when the queued findings are decided, not to plan it separately.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I queued a detailed message while Codex was working, then started another draft. An agent asks to replace that session.
I’m willing to lose the draft. While I’m reading the approval, my queued message comes back undelivered. I’d want to
know that before agreeing to lose it too.

#### Decision

Restart the 700 ms pause when another message becomes at risk, bring the warning back into view and make clear that more
text could be lost. Apply the same rule to the app’s Replace confirmations.

#### Why

The second message could be the only copy of substantial work. The warning I read gave me no reason to think that
message had failed.

Farhelm already identifies individual recovery copies for another Replace check. Reuse that comparison, including when
accepting an answer. Counting messages would miss one appearing while another disappears. Ordinary edits to an existing
draft should leave the buttons alone.

The planned change to keep sessions helps, but switching from a chat to a terminal will still discard these messages.
The protection will remain useful.

#### What the user would still run into

Automatic approval bypasses the card, and text added after approval can still be lost. The maintainer explicitly
accepted both gaps. Eliminating them would require changing what automatic approval permits and protecting writing
during the replacement itself. The planned session changes address much of that.

#### Doubts

The timing is narrow, but the existing comparison makes the protection worth adding alongside the queued fixes.

Option: B Confidence: confident Limits: avoidable

### Q1: B, final answer

#### As the user

I queued a detailed follow-up in a busy chat and started another draft. An agent asks to replace that chat. I’m willing
to lose the draft. While I’m reading the approval, the queued message comes back undelivered. I’d want to know that
before agreeing to lose it too.

#### Decision

Plan a follow-up alongside the existing Replace recovery work. When another message becomes at risk, bring the warning
back into view, explain that another message could be lost and restart the 700 ms pause.

#### Why

The warning describes what kinds of writing I could lose. It doesn’t tell me that a message I thought was safely queued
has since failed.

Farhelm already identifies individual recovery copies for another Replace check. Reuse that comparison, including when
accepting an answer. A count alone would miss one message replacing another. Ordinary typing in an existing draft should
leave the buttons alone.

Keeping the session will resolve this for chat-to-chat replacements. Switching a chat to a terminal will still discard
the writing.

#### What the user would still run into

Automatic approval and writing added after approval remain outside this protection. Both are accepted gaps. Closing them
would require changing automatic approval or protecting writing during the replacement. The planned session changes
address much of that risk.

#### Doubts

The timing is narrow. I would combine this with the existing recovery work rather than commission a separate redesign.

#### What changed

A and C persuaded me that a renewed pause with identical wording would accomplish little. That strengthens the case for
visibly explaining the change. The refusal can also arrive at any point while I read a long card, well before I click.

Option: B Confidence: confident Limits: avoidable

### Q1: C, first answer

#### As the user

An agent asks to replace a chat session where I already have an unsent draft. The approval card opens and warns me that
I will lose any unsent draft or copies of failed or unconfirmed messages. I wait a moment, decide I am fine discarding
that session and its text, and move to click **Allow**. In that split second, a follow-up message I had queued earlier
comes back as failed. Even if the button paused for another 700 ms, the warning text on the card looks identical—it
never told me how many messages were at risk—so I would just assume the button flickered and click **Allow** right after
anyway.

#### Decision

Leave the approval card as landed, with no follow-up from this plan. Decide this together with the app's own Replace
recovery issue, or let the in-place Replace effort remove the loss altogether.

#### Why

Hitting this requires several unlikely things at once: an agent replacing a live chat session (with stop consent) that
already holds an unsent draft or failed message, after the initial 700 ms pause has passed, while a second queued
message is privately refused in the exact instant before the user clicks **Allow**—even though the user already agreed
to tear down that running session and discard its unsent text.

In code, `Arming` only tracks a warning boolean and the card shows one generic line (`DRAFT_LOSS_WARNING`), so reusing
`drafts::replacement_baseline` and `has_unwarned_replacement_loss` to restart the pause without also redesigning the
card to surface what changed would pause the buttons with no visible explanation. Adding per-item tracking and UI state
now is poor value when `review_feedback_queue/replace-with-new-recovery.md` already covers the parallel app gap and
`efforts/replace-agent-in-place.md` Milestone 6 plans to keep the session—along with drafts and recoverable messages
across chat-to-chat replaces—removing the cause.

#### What the user would still run into

A newly failed message arriving while the unsent-text warning is already shown does not restart the 700 ms pause and can
be lost on an already-moving click. Nothing fundamental requires this—tracking individual recovery IDs and showing what
changed would avoid it—but a typical user is unlikely to hit this multi-coincidence race on top of an already-warned
deletion.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I ask an agent to replace a running chat session where I already have an unsent draft. The approval card warns me that
replacing the session will lose any unsent draft or copies of failed or unconfirmed messages. I wait out the pause,
decide I am willing to discard that running session and its text, and move to click **Allow**. In that split second, a
message I had queued earlier comes back undelivered. Even if the button paused again for 700 ms, the warning text on
screen would not change, so I would just think the button flickered and click again.

#### Decision

Leave the approval card as landed, with no separate follow-up from this plan. Decide this together with the matching
queued issue for the app's own Replace, or let in-place Replace remove most of the loss.

#### Why

Hitting this requires a narrow chain of coincidences: an agent replacing a live chat session that already triggered the
unsent-text warning, after the initial 700 ms pause elapsed, while a queued follow-up is privately refused in the exact
instant before the user clicks **Allow**—when the user was already choosing to destroy that running session (which would
have discarded a still-queued message anyway).

Reusing `drafts::replacement_baseline` alone is not enough, because the card shows one static string
(`DRAFT_LOSS_WARNING`); making a renewed pause meaningful also requires new wording and scroll-reveal state to explain
that more text arrived. Because `review_feedback_queue/replace-with-new-recovery.md` already tracks the same gap for the
app's Replace, and `efforts/replace-agent-in-place.md` Milestone 6 keeps unsent drafts and recoverable messages for
chat-to-chat replaces, handling the pattern once there is better than adding card-only machinery now.

#### What the user would still run into

A newly failed message arriving while the unsent-text warning is already up does not restart the 700 ms pause and can be
lost on an already-moving click. Nothing fundamental requires this—tracking individual recovery copies and showing a
changed warning would avoid it—but a typical user is unlikely to hit it.

#### Doubts

None.

#### What changed

Held Option A. Member B's strongest point is that a queued message can hold substantial work,
`drafts::replacement_baseline` already exists, and chat-to-terminal replaces will still drop text after Milestone 6.
That did not persuade me because clicking **Allow** on a live chat already destroys pending work, pausing without new
card wording gives the user no visible reason to stop, and the app's Replace already tracks this exact pattern so both
should be decided together.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I saved a template for my project with the folder `~/src/proj`, the style Farhelm itself suggests. I tell an agent,
"Replace the Codex sessions in this project with my Claude template." Farhelm refuses because the folder is spelled
differently. To me it's the same folder, and the template works everywhere else I start sessions.

Often the agent works around it by spelling out the settings. If my template has custom permission flags, it can't. I'd
want it to just work.

#### Decision

Plan a small follow-up. When a template's folder is written differently, Farhelm asks the session's host whether it's
the same place, and accepts the template if it is. A template for a different folder is still refused.

#### Why

`~/src/proj` is an ordinary way to write a folder, and a user couldn't guess why it fails. The refusal is honest, but
the limit comes only from comparing text.

The cost is low. This command already asks the host to resolve the session's folder before showing the card. It can ask
about the template's folder the same way, only when the texts differ. That adds no saved state or new timing problem. If
the host can't resolve the folder, keep today's refusal.

The brief says the user must edit the template. An agent can also edit its folder, with approval. But replacing `~` with
one machine's full path can break a template meant for several hosts. Better wording would still leave that detour.

#### What the user would still run into

- **In the app, Restart with… and Replace with… keep the folder fixed, and the written rule there also compares text.**
  Nothing fundamental requires this. Removing it means having the launcher ask the host before applying a template.
  Someone could run into it, but they see the refusal and can enter every setting by hand, custom flags included. The
  follow-up's planner should check whether the same fix is simple there.

#### Doubts

The approved plan chose text comparison, and nobody has reported this. If the fix turns out to need more than one extra
question to the host, leaving it would be reasonable.

Option: B Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

My project template says `~/src/proj`. I start a session from it, then ask an agent to replace that session using the
same template. Farhelm says the folder is spelled differently. That makes no sense to me, because the template created
the session.

If I then open **Replace with…** in the app and pick the template myself, I get refused there too. I'd expect both to
work.

#### Decision

Plan a follow-up that covers both, with the agent command first. The command asks the host whether the template's folder
is the session's folder, and accepts it if so. The app's **Replace with…** and **Restart with…** should at least accept
the `~` spelling. Different folders are still refused.

#### Why

The command already asks the host to resolve the session's folder, so one more question is cheap. It should ship without
waiting for the app.

The app is harder, because it decides immediately whether a template fits. It doesn't need the full check, though. It
could ask the host once for the home folder when the form opens, then compare text as it does now. That covers the
ordinary case without making each template wait. If planning shows that it needs more than that, drop the app part.

The command's refusal should also stop suggesting launch flags for custom permissions, since agents can't pass those as
flags.

#### What the user would still run into

- **In the app, a template that reaches the folder through a symlink is still refused.** Nothing fundamental requires
  this. Removing it means asking the host about each template. Few templates are written that way, and the user can
  enter the settings by hand.

#### Doubts

I haven't confirmed how simple the app part is. The command part stands without it.

#### What changed

B persuaded me to include the app. Picking the template by hand is at least as ordinary as asking an agent to use it,
and fixing only one would leave the same puzzle. C's point about the app deciding immediately is why I limit that part
to `~`.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I saved a template for my project using `~/src/proj`. I used it to start a session, then asked an agent to use that same
template to replace the session. Being told the folder is wrong would be baffling. Being told to reproduce settings the
agent cannot supply would leave me doing the work myself.

#### Decision

Accept a template when its folder resolves to the session’s existing folder on that host. Keep refusing genuine changes
of destination and explain how to retain custom permissions when a template cannot be used.

#### Why

The host already expands `~` when creating a session. That alone can make a template incompatible with a session it
created.

Replace already asks the host to resolve the session’s folder before approval. It can use the same operation for
differently spelled template folders. Check each named template, retain the existing host and environment restrictions,
and launch only in the verified session directory.

This costs an additional host lookup for a differently spelled folder. It avoids making users maintain duplicate
templates or reconstruct settings that may be unavailable as flags.

#### What the user would still run into

A missing or inaccessible folder must be refused when Farhelm cannot establish that it is the same destination. The
app’s Replace with and Restart with also compare folder spellings literally. I’d extend the same equality rule to those
forms so switching to the app doesn’t recreate the problem.

#### Doubts

The app’s forms need to handle a host lookup while applying a template. That’s a somewhat larger change than the command
alone.

Option: B Confidence: confident Limits: necessary

### Q2: B, final answer

#### As the user

I save a project template using `~/src/proj` and my preferred custom permissions. I start a session from it, then ask an
agent to replace that session using the same template. Farhelm refuses because the folder is spelled differently. The
suggested workaround cannot reproduce my permissions.

#### Decision

Plan the host-resolved folder comparison for `farhelm agent replace` and correct the refusal advice about custom
permissions. Include the app’s **Replace with…** and **Restart with…** forms only if planning finds a simple way to
share the correction.

#### Why

A template should work on a session it created. Replacing `~` with an absolute path can also make the template unusable
on another machine.

The command already asks the target host to resolve the session’s folder. It can do the same for differently spelled
template folders while retaining every existing restriction on changing destinations.

The app applies templates synchronously. Adding a remote check there means handling a wait and a possible failure before
applying any settings. That deserves a separate judgment about cost, particularly because users can enter custom
permissions directly in the app.

#### What the user would still run into

If the app remains unchanged, users can encounter the same confusing refusal there. Removing it requires a host lookup
during template application. The workaround is inconvenient, but all the settings remain available. A folder the host
cannot verify should still be refused.

#### Doubts

None.

#### What changed

C identified a meaningful difference in both implementation cost and available workarounds. I agree with A that the
planner should check whether including the app is simple, without making it a condition of fixing the command.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I save a launch template for my project with its folder written as `~/src/proj`—the natural way to write a home-relative
path, and the only way a single template works across machines with different home directories—plus my preferred model
and custom permission flags. I start a session from that template. Later I ask an agent to replace that session using
the exact same template. Farhelm refuses it, saying the folder is spelled differently, and tells the agent to omit the
template and pass launch flags instead. That is a dead end whenever the template has custom permission flags, and forces
me to rewrite a working template just to spell out my home directory.

#### Decision

Plan a follow-up so `farhelm agent replace` resolves a template's folder on the target host (expanding `~` and symlinks)
and accepts it when it points to the session's folder.

#### Why

Every session created from a `~/...` folder stores the expanded path in `SessionInfo.cwd`, and `farhelm agent replace`
also pins symlinked sessions to their canonical path. Under literal text comparison in `check_replacement_destination`,
no `~/...` template can ever match any session—not even a session created from that very template—and a symlink template
breaks after the first replace. That violates user expectation for a reason users cannot guess (principle 13) and blocks
the only path agents have for custom permission flags.

The GUI's `Replace with…` compares paths as written (`R-JCMPE`) because applying a template in the form is synchronous
and cannot ask a remote host. `resolve_replacement` in `crates/farhelm-helm/src/agent_requests.rs` has no such
constraint: it is already async, holds the target `SupervisorClient`, and already calls
`client.canonical_launch_directory(&shown.cwd)` thirty lines later. Reusing that existing RPC (which already expands `~`
and canonicalizes symlinks via `BrowseDirectory`) for non-matching template folders after the cheap host/recipe/repo
checks needs no protocol bump and little new code. While updating it, also ensure the refusal for a genuinely different
folder does not claim custom permission flags can be passed as CLI flags.

#### What the user would still run into

Applying that same `~/src/proj` or symlink template inside the app's **Replace with…** or **Restart with…** dialog still
refuses it, because the app compares paths as written without asking the host. That is avoidable (by teaching the app
each host's home directory or making template application asynchronous), though in the app the user can still edit
custom flags directly and is not stuck the way an agent is.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I save a launch template for my project with its folder written as `~/src/proj` and custom permission flags, and start a
session from it. Later I ask an agent to replace that session with that same template. Farhelm refuses because the
session's folder is listed with my home path expanded, and tells the agent to pass launch flags instead—which agents
cannot do for custom permission flags. I should not have to rewrite a working template to spell out one machine's full
path just so an agent can reuse it.

#### Decision

Plan a small follow-up scoped to `farhelm agent replace` only: when a template's folder is written differently from the
session's folder, ask the target host whether it points to the same folder (expanding `~` and symlinks) and accept it if
so. Leave the app's **Replace with…** and **Restart with…** forms unchanged.

#### Why

Session creation always expands `~` when saving `SessionInfo.cwd`, and `farhelm agent replace` pins symlinked sessions
to their canonical path. Literal comparison in `check_replacement_destination` therefore rejects every `~/...`
template—even for a session created from that very template—and breaks symlink templates after one replace.

`resolve_replacement` in `crates/farhelm-helm/src/agent_requests.rs` is already async, holds the target
`SupervisorClient`, and already calls `client.canonical_launch_directory(&shown.cwd)`. Reusing that RPC for non-matching
template folders after the cheap host, recipe, and repo checks needs no protocol bump and little code. The refusal for a
genuinely different folder should also avoid claiming custom permission flags can be given as CLI flags.

Do not extend this to the app's **Replace with…** and **Restart with…** forms.
`crates/gui/farhelm-gui/src/templates/apply.rs` deliberately keeps template application and keyboard shortcuts
synchronous after removing the old async machinery; adding a remote host round-trip there reintroduces async wait/modal
complexity and latency for forms where the user can already edit custom flags directly.

#### What the user would still run into

Applying a `~/src/proj` or symlink template in the app's **Replace with…** or **Restart with…** dialog still refuses it
because the app compares folder text without asking the host. This is avoidable (by making template application async
against the host or giving the app each host's home directory), but in the app the user can edit every field directly
and is not stuck.

#### Doubts

None.

#### What changed

Held Option B and kept the scope to `farhelm agent replace` only (plus fixing the custom-flags refusal wording). Member
B's consistency argument for also changing the app's Replace with and Restart with forms—and Member A's suggestion to
have a planner check—did not change my mind because `templates/apply.rs` shows GUI template application is deliberately
synchronous, so adding remote host lookups there adds real UI complexity where users are not blocked.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I ask an agent to switch several sessions from Codex to Claude. I get one card for each, showing what starts and what I
lose. The new sessions keep their folder, checkout, group, pin and mute. If an old session can't be removed, the bell
tells me.

One thing might surprise me. If I'm looking at a session while an agent replaces it, the app moves me to a session I
visited earlier, not to the replacement.

#### Decision

Nothing else needs to happen. Leave the rest as landed.

#### Why

The result matches what the maintainer asked for: one approval per session, permissions the agent can state, and the
same checkout. Farhelm checks whether the old session can be removed before it starts the new one, and checks again when
removing it.

I looked at the other leftovers:

- **Moving to another session** was settled with the maintainer during planning. The work that keeps the session during
  Replace should remove the cause, and that brief already lists it.
- **Two sessions left after a failed launch** is reported to the agent and in the bell. The same later work removes it.
- **Agents that remember today's advice after Replace changes** could repeat a Replace or delete the wrong session. That
  brief already requires a decision on this before the change.
- **Missing docs** belong to the next docs refresh.

#### What the user would still run into

- **The app shows a different session after an agent replaces the open one.** Nothing fundamental requires this.
  Removing it now means telling the app which session replaced which. Someone could run into it, but the replacement is
  in the list under the same title unless a new one was given, and no work is lost.
- **A failed launch can leave an extra session to clean up.** This is avoidable by keeping the session, as planned. It
  takes a failed launch, and the user is told.

#### Doubts

If keeping the session is delayed for long, moving to another session deserves another look. Someone who keeps typing
could send text to the wrong agent. I read the code and specs but ran nothing.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I ask an agent to switch several sessions to Claude, on a host where I let agents act without asking. The connection
drops during one replacement. The agent checks the list, sees only the old session, and tries again. Now two new agents
are working in the same checkout, perhaps on the same first message. I may not notice until their edits collide.

I'd much rather it stopped and told me it wasn't sure.

#### Decision

Change the advice now, in both the error message and the agents' manual. After a lost reply, the agent checks the
session list. If the old session is gone and the new one is there, the replacement finished. Otherwise it stops the
batch, tells the user what it sees, and doesn't run Replace again or delete anything on its own.

#### Why

Today's advice is to look for a second session "before trying again". An agent will reasonably read an empty result as
permission to retry. But the list can be behind, and the first request can still be running after the connection drops.
I found nothing that recognizes a repeated Replace as the same request.

The manual does warn that seeing the old session doesn't mean nothing started. It never says that not finding a new one
proves nothing either.

This is a small wording change with matching rule text, and needs no new machinery. Waiting has a cost too. The planned
redesign already worries about agents that remember today's advice in resumed conversations. The sooner it changes, the
fewer there will be.

#### What the user would still run into

- **After a lost reply, the user may have to look at the sessions and decide.** Nothing fundamental requires this.
  Removing it means letting Farhelm recognize a repeated request, which should wait for the redesign. Lost replies are
  uncommon, and stopping loses nothing.

#### Doubts

I don't know how often agents retry here. On hosts that ask first, a second card gives the user a chance to catch it.

#### What changed

B changed my mind. I had treated this advice as a problem only for the later redesign. Checking the code showed that the
list comes from Farhelm's stored copy and that a repeat isn't recognized, so the advice can already lead to two agents
in one checkout. C is right that checking after a lost reply is unavoidable. The problem is what the agent is told to do
when the check settles nothing.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I ask an agent to replace several workers. A connection drops during one replacement. The agent checks the list, sees
only the original session and tries again. Now I have two new agents working in the same checkout, possibly acting on
the same first message.

#### Decision

Fix the lost-reply instructions now. Tell agents to stop the batch, inspect the sessions and report uncertainty if they
cannot establish what happened. An inconclusive listing should never be presented as sufficient reason to repeat Replace
or delete the original.

#### Why

The landed advice says to look for a second session before trying again. That’s useful, but the session list comes from
the helm’s latest refresh. Even a connected host can have an older listing. The first request can also continue after
its asking connection disappears.

There’s a further ambiguity. A failed launch can leave a second session listed, so finding one doesn’t establish that it
works. The command handles that distinction carefully when it gets a reply. The recovery advice should preserve it when
the reply is lost.

Changing the shared error wording and agent manual is inexpensive. I wouldn’t build a separate retry mechanism ahead of
the planned replacement redesign.

#### What the user would still run into

After a genuinely ambiguous failure, the user may have to inspect the sessions and decide how to proceed. Avoiding that
interruption would require recording enough information to identify and recover the original operation. A lost reply
during replacement is an uncommon interruption, and stopping safely is preferable to repeating work.

#### Doubts

I verified the possible ordering from the source. I don’t know how often agents currently retry after an inconclusive
listing.

Option: B Confidence: confident Limits: small

### Q3: B, final answer

#### As the user

I ask an agent to replace several workers. A connection drops during one replacement. The agent checks the session list,
sees only the original and tries again. I could end up with two new agents working in the same checkout, both acting on
my first message.

#### Decision

Correct the lost-reply instructions now. Tell agents to stop the batch, inspect the sessions and report uncertainty if
they cannot establish what happened. An inconclusive listing should never justify repeating Replace or deleting the
original.

#### Why

The manual already says to stop when both sessions might remain. Its more specific lost-reply advice then says to look
for a second session before trying again.

The list reflects the helm’s latest refresh. Even a connected host can have an older listing, and the operation can
continue after the asking connection disappears. Seeing only the original therefore cannot establish that another launch
is safe. Finding a second session alone cannot establish that its launch succeeded either.

The shared error message and manual can explain those limits without adding a retry mechanism. The planned change to
keep session IDs will require revisiting the advice anyway.

#### What the user would still run into

An ambiguous failure can interrupt a batch and require the user to investigate. Eliminating that interruption would
require recording enough information to identify and recover the original operation. That is disproportionate for an
occasional lost reply ahead of the planned redesign.

#### Doubts

I don’t know how often agents interpret the current advice as permission to retry.

#### What changed

The chair’s quotation confirms that the manual already gives useful precautions. A and C are right about the handling of
confirmed partial failures. My concern remains the unanswered launch, where the agent lacks that evidence and the
proposed wording correction is inexpensive.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I ask an agent to replace several sessions on a host with another agent, keeping their folders, checkouts, groups, pins,
and mutes. Each replacement either shows one clear approval card covering both the deletion and the new launch or runs
under my existing host permission. Busy sessions and conflicting changes are caught before a second session starts, YOLO
rules still hold, and if something fails after the new session starts or a reply is lost, both the agent and the notices
bell give accurate instructions so I do not end up with duplicate agents.

#### Decision

Nothing else needs attention beyond Q2, the tracked app Replace issues, and the separate docs refresh—leave the rest as
landed.

#### Why

Reviewing the plan, report, Landing notes, and all three commits (`1d8675a`, `444ddd9`, `225ab31`) shows the
implementation matches the settled scope and acceptance criteria cleanly:

- Pre-create source checks (`AgentReplace` under protocol 135) validate the delete guard, copied launch, in-flight agent
  commands, and unsettled launches without mutating the source, and recheck on removal (`DeleteReplacedSession`).
- The approval card (`444ddd9`) covers deletion consequences, resumable conversation loss, checkout retention, unsent
  text, and the full new launch, including initial-prompt headings and wrapper approvals.
- Partial outcomes (`ReplacementExists`, `RetainedReplacement`, `CreateUnanswered`) put both full session IDs ahead of
  long host reasons, keep Podman warnings, avoid retry-inviting error classes, and record bell notices even on timely
  replies.
- The Landing pass already caught and fixed the remaining issues (symlink paths in lost-reply advice, missing-source
  prefix, protocol 135 note, Settings screenshots, and spec wording).

#### What the user would still run into

A lost reply still requires checking the session list before trying again, which is fundamental to any remote action
whose answer never arrived. Under an automatic host permission, an agent's Replace skips the unsent-text warning, and
text typed after clicking **Allow** can still be lost; both are avoidable (the latter by locking the editor), were
explicitly accepted for this plan, and are largely eliminated when `efforts/replace-agent-in-place.md` keeps the
session.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I ask an agent to replace several sessions one by one. During one replacement, the connection drops and the command
reports an unknown outcome. The agent checks the session list, sees only the original session—because the replacement is
still starting or the list has not refreshed yet—and follows Farhelm's advice to try again, starting a second agent in
the same checkout. Or a failed launch left a second broken session behind, and the agent misreads it as a finished
replacement and deletes the working original.

#### Decision

Update the lost-reply instructions for `farhelm agent replace` now so agents stop and report uncertainty to the user
whenever the session list is inconclusive, instead of telling them to check for a second session before retrying or
deleting the original.

#### Why

Member B's source check exposed two real traps in the landed wording (`AGENT_REPLACE_UNKNOWN_REMEDY` and
`crates/farhelm/src/agent_instructions.rs:339-348`):

- `farhelm agent sessions` reads the helm's latest cached refresh (`aggregate::session_list`), not a live host drain,
  and an approved replace continues running after the asking connection drops (R-S6GA7, R-HFCDH). Seeing only the old
  session does not prove nothing started, yet "look ... for a second session ... before trying again" invites an
  immediate retry with no retry key, risking two agents in one checkout and a duplicate initial prompt.
- A failed launch can also leave a second session listed, so finding two sessions does not prove the new one works or
  make deleting the original safe.

Only seeing the old ID gone with a replacement in its folder confirms completion; otherwise the agent should stop the
batch, inspect the listing, and report what it sees to the user without retrying Replace or deleting the original. This
is a tiny wording-only change (error constant, manual, spec sentence, and tests) with no protocol or state cost, and it
aligns with the safer direction `efforts/replace-agent-in-place.md` Milestone 6 already requires.

#### What the user would still run into

After a lost reply whose outcome the session list cannot confirm, the user has to check the sessions and decide whether
to retry or clean up. That pause is necessary once a network reply is lost without a retry mechanism, and is far safer
than duplicate agents in one checkout. Separately, automatic host permissions still skip the unsent-text warning and
text typed after clicking **Allow** can still be lost until in-place Replace keeps the session (avoidable, small, and
explicitly accepted).

#### Doubts

None.

#### What changed

Moved from Option A to Option B. Member B's verified points—that `farhelm agent sessions` reads a cached helm listing
that can lag an in-flight replace, and that a failed launch can also produce a second listed session—showed that the
current "before trying again" phrasing actively risks duplicate replacements or deleting the only working session, while
the fix is an inexpensive wording update that also prepares agents for Milestone 6.

Option: B Confidence: confident Limits: small
