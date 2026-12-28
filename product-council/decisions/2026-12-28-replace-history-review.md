# What does replacing an ended session lose?

- Outcome: confident
- Reserved: yes, losing access to a conversation
- Asked by: landed-plan review of replace-history
- Commit: 95537137245ec8a82a43cd918d4ca07fcdf79efc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-28

## The question

Should Replace warn when only Restart with different settings might recover a conversation? What if I enter the same ID?
Are other changes needed?

## As the user

I’m trying to continue a conversation. I want to know whether replacing the session also destroys the chat.

## Decision

**Antigravity recovery (confident)** Warn when ordinary Restart can recover the chat. Keep the rare exception where only
Restart with different settings could recover it. Replace can then drop Farhelm’s saved route back without warning,
though the external chat survives. An extra warning could prevent that surprise.

**Same conversation ID (confident)** Explain that replacing deletes this session, so it can’t be restarted to return to
the conversation. Keep the warning even for a matching ID. Only the new agent can confirm it opened that chat.

**Other changes (confident)** Leave other warnings alone, including those about stopping live work.

## Why

A replacement can still start the same conversation. Comparing IDs doesn’t prove it will. The failed restart normally
shows the ID already, limiting the benefit of exposing more recovery information.

## Where the members differed

B initially wanted a broader warning and a visible ID, then narrowed the risk to a retained failed run. A and C accepted
B’s session-specific wording. All agreed on the rest.

## Members' answers

### Q1: A, first answer

#### As the user

My Antigravity chat has ended and Restart is greyed out. The help says Farhelm has no conversation it can resume, and
points me to **Restart with…** and a conversation ID. If I choose **Replace with…** anyway, I've normally decided to
start over. I might be mildly annoyed to learn later that Farhelm still held the old chat's ID. This takes an unusual
chain of events, so I doubt I'd ever see it.

#### Decision

Leave it. The warning keeps covering conversations that Restart can resume, and the greyed-out Restart keeps pointing to
Restart with.

#### Why

The gap needs all of these at once:

- An earlier run saved a conversation.
- The latest run's agent can't continue any conversation.
- The agent has ended and no tabs are open.
- I pick Replace with, despite help that offers Restart with first.

Replacing deletes Farhelm's link. It doesn't delete Antigravity's own record of the chat.

The app isn't told that a saved conversation exists in this state, so an exact warning needs a new fact from the host.
Warning on every ended chat without Restart would be simpler. But it would mostly appear after failed first launches,
where there is nothing to lose, and teach people to ignore it.

#### What the user would still run into

Replace with can drop Farhelm's link to that chat without saying so. Nothing fundamental requires this. Removing it
takes an extra field in the session listing and a second warning. A typical user wouldn't meet it, for the reasons
above.

#### Doubts

I judged the rarity from the code and written rules, not from real use. In a related case the app already shows the last
conversation ID it saw. A warning there would be a very small change if someone is editing this text anyway.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I press Restart on my Antigravity chat, and it fails. The error names the conversation it couldn't continue. Restart is
now greyed out, and its help says to use **Restart with…** and an ID, and that a failed restart's error includes that
ID. If I still want the chat, I have what I need. If I choose **Replace with…**, I've most likely given up on it.

#### Decision

Leave it. The existing error and help already give the ID and the way back, so the session information needn't change
for this.

#### Why

A session gets here when Restart tries to continue a saved chat and the agent can't continue any. By the written rules,
that failure names the conversation, and the session list keeps showing the error after the agent ends. Asking for a
plain Restart again also gives a refusal that names it.

So the narrower proposal mostly repeats an ID the user has already been shown, in a state few will ever reach. Replace
doesn't delete Antigravity's own record either.

#### What the user would still run into

- The help says Farhelm "doesn't have a conversation to resume" when it does hold one it can't use. The same help points
  to the error with the ID, so few would be misled.
- Replace with drops the link without saying so. Showing the saved ID in the help and the warning would fix both. A
  typical user wouldn't meet this, for the reasons above.

#### Doubts

If the failed Restart named a different conversation, the error shows that one instead. That is rarer still.

#### What changed

The decision stands, but one of my reasons was wrong. I said this needed a new field. The listing already has an
optional field for a conversation ID that wasn't saved, and it could be extended, so the cost is lower than I claimed.
What decides it now is that the user has normally just been shown the ID. B's case assumes they haven't.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

My Antigravity session failed to restart. I can change the launch settings and try again, or use Replace with to start
over. If Farhelm still knows which conversation I was working on, I want to know that before I delete the session. A
disabled Restart button makes it particularly easy to assume there's nothing left to recover.

#### Decision

Warn whenever replacing would remove Farhelm's way back to a conversation, including one recoverable through Restart
with. Point me to Restart with when changing settings could help.

#### Why

The maintainer chose to explain conversation loss. The distinction between the two ways of restarting makes little sense
as a boundary for that protection.

The supervisor deliberately retains a conversation when the current Antigravity launch cannot resume anything. The
desktop receives the same Restart status as for a session that never acquired a conversation. Simply checking whether
Restart with is available would warn about both.

Expose the retained conversation as a distinct recovery possibility. Use that information in the launcher, the recovery
instructions and the decision about whether a marked session can safely be replaced automatically. Leave sessions
needing different settings for an individual decision.

This is a moderate change spanning the supervisor, session listing and desktop. It avoids guessing from error messages
or treating every unavailable Restart as recoverable.

#### What the user would still run into

A different launch might also fail. Farhelm can know which conversation was saved without knowing whether a different
agent installation will reopen it. That uncertainty is necessary.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q1: B, final answer

#### As the user

My Antigravity session previously worked, but now it can't resume conversations. Restart suggests trying Restart with
and entering a conversation ID. I'd appreciate seeing the ID there if Farhelm still knows it. Otherwise I might start
over without realizing I had another option.

#### Decision

Leave this case alone for now. If Farhelm revises the conversation recovery information it sends to the desktop for
another reason, include the retained ID and use it in the recovery instructions and replacement warning.

#### Why

Showing the ID would make the advice actionable. The question is whether that benefit warrants a dedicated change.

The missing distinction requires an earlier saved conversation and a subsequent launch incapable of continuing any
conversation. The problem also depends on Farhelm still observing that launch's limitations. Once the old agent host is
gone after a reboot, those limitations no longer suppress the ordinary Restart offer.

That substantially narrows the practical benefit. Exposing the ID requires coordinated changes to the supervisor,
protocol and desktop. I wouldn't introduce that machinery solely for this experimental-agent failure.

#### What the user would still run into

Replace with can remove Farhelm's saved route back without explaining it. Exposing the retained ID would prevent that
surprise. The combination of changed agent capabilities, a retained failed run and choosing replacement makes it
uncommon. Replacement itself doesn't erase the agent's external conversation records.

#### Doubts

Someone without another way to find the ID could find the loss consequential.

#### What changed

C's distinction between a retained failed run and a host reboot changes my assessment. I had given the bulk recovery
scenario too much weight. The narrower benefit no longer justifies a dedicated protocol change.

Option: A Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I am using an experimental Antigravity (Farhelm) session that already saved a conversation earlier, then ended up on an
Antigravity version that cannot resume conversations. Plain Restart is greyed out and tells me to use Restart with… and
a working setup instead. If I open Replace with… after the session ends with no open tabs, Farhelm does not warn me that
replacing drops its saved link to that older conversation. I would care if I hit this, because replacing loses the easy
path back—though reaching this state requires switching an experimental agent onto a build that lost resume support.

#### Decision

Leave the warning as it stands: Replace with warns when Restart can resume the conversation, and does not add a separate
warning for this narrow Restart-with-only edge case.

#### Why

To hit this, a user must run experimental Antigravity (Farhelm), capture a conversation, then run the same session on an
`agy` build that stops advertising resume/load, let it end with no tabs, and choose Replace with… even though Restart's
help already points to Restart with…. The agent's own conversation on disk is not deleted, only Farhelm's link. On the
wire, the supervisor reports `RestartOffer::NotCaptured` whenever the current run cannot continue conversations
(`service/status.rs`), so covering this requires adding a new protocol field plus a second warning variant. That cost is
not justified for a double-rare experimental corner case.

#### What the user would still run into

In that specific downgrade scenario, Replace with… drops Farhelm's link to the earlier conversation without warning.
Nothing fundamental prevents exposing a "kept conversation" flag from supervisor to desktop, so it is avoidable, but a
typical user will not hit it and the Restart menu already directs them to Restart with….

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

My experimental Antigravity (Farhelm) session saved a conversation earlier, then ran on an Antigravity build that cannot
resume conversations. Restart is greyed out and points me to Restart with…. Because a Restart that could not continue
the conversation fails with an error that already displays that saved conversation ID on the session, I usually already
have the ID on screen. Only in an even narrower slice—such as a named Restart with… for a different ID on a broken
build—would Farhelm hide the earlier saved ID.

#### Decision

Leave the session listing and Replace with warning unchanged; do not add a new wire field for this ended-Antigravity
state.

#### Why

Checking `direct_agent/acp.rs` (`cannot_continue`) and `session_list/restart.rs` undercuts the main argument for Member
B's narrower proposal: when an Antigravity (Farhelm) session with a saved conversation hits a run that cannot continue
conversations, that failed Restart already embeds the saved conversation ID in the session's displayed error. Exposing
the saved ID separately on `SessionInfo` therefore helps only in a sliver of an already rare experimental downgrade (and
never after a host reboot, where the dead run's host is gone and Restart is offered again). Adding a new protocol field
across `farhelm-proto`, supervisor, and GUI—and surfacing a second warning path—is still disproportionate to the rare
loss of Farhelm's link (Antigravity's own record stays on disk).

#### What the user would still run into

In that narrow experimental downgrade state, Replace with… drops Farhelm's link without warning, and if the session
error named a different ID, the earlier saved ID is not shown in the UI. Adding a listing field would remove this, but a
typical user will not hit it.

#### Doubts

None.

#### What changed

Held Option A after verifying `acp.rs` against Member B's narrower proposal: the failed Restart's error already supplies
the saved conversation ID, so changing `SessionInfo` buys very little for its protocol cost.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I open Replace with on an ended session and paste that same conversation's ID, because I want to continue it under
different settings. The form says that if I replace this session, I can't use Restart to resume this conversation. I
might pause for a moment. But I typed the ID on purpose, so I'd go ahead, and it would work.

#### Decision

Leave the warning as it is.

#### Why

It errs on the safe side: nothing is lost, and nothing is blocked. The sentence is about the session being removed, and
it's right for nearly everyone who sees it. The wording review found that a more exact version was harder to understand,
which would cost every reader to help a few.

Hiding the warning when the IDs match would need the app to know the saved conversation's ID. The session listing
doesn't normally include it. Hiding it for any typed ID would be wrong, because a different ID does lose the old
conversation.

Someone who wants the same conversation with new settings also has a more direct route in Restart with.

#### What the user would still run into

An unnecessary caution when they deliberately enter the same conversation's ID. Nothing fundamental requires it.
Removing it means sending the saved ID to the app and comparing it as the user types. Few people would run into it, and
those who do lose nothing.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I open Replace with and paste the same conversation's ID, because I want to continue it under different settings. The
form tells me I can't use Restart to resume this conversation. I wonder whether my ID will be ignored. It won't be, so
the sentence is simply wrong for me.

#### Decision

Reword the warning so it is about this session: "If you replace this session, you can't restart it to return to this
conversation." Show it whether or not I enter an ID.

#### Why

The old session always goes away, so this sentence is always true. Whether the conversation continues depends on what I
launch next, and the warning no longer makes a claim about that.

It's as short as the current wording and needs no exception clause. It also avoids the word "link", which the wording
review found unclear. The cost is one sentence, its tests and a wording check.

Comparing IDs is not worth it. The app usually doesn't have the saved ID, and a matching ID doesn't prove that the new
agent will open that chat.

I'd leave the warnings for running sessions alone. They describe stopping live work, which is a different message.

#### What the user would still run into

The caution still appears when I deliberately continue the same chat. It is true, and it blocks nothing. Removing it
would take the ID comparison above. Few people would be bothered.

#### Doubts

None.

#### What changed

B persuaded me. I had treated accuracy and readability as a trade-off, and B showed that a plain sentence about the
session avoids it. I kept my wording to one sentence and left out B's extension to running sessions.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I'm changing how I launch an agent and deliberately entering the conversation ID I already have. Farhelm tells me I
won't be able to resume that conversation. I'd wonder whether the ID I just entered will be ignored, or whether I'm
about to destroy something I wanted to keep.

#### Decision

Say “Replacing deletes this session. You won’t be able to restart it to return to this conversation.” Keep the warning
even when I enter a conversation ID.

#### Why

The old session goes away in every successful replacement. What happens to the conversation depends on what the new
agent opens.

The current warning makes a broader claim about what Restart can do anywhere in Farhelm. A small wording change can
explain the loss accurately without making everyone read about an exception.

Comparing conversation IDs would be more complicated and less reliable. The entered ID is a request for the new launch.
Farhelm still needs the agent to report what it opened before it can offer Restart again. A matching string alone
doesn't establish that.

Apply the same distinction to warnings about running sessions wherever the launcher currently says the conversation
itself is discarded. Keep the existing confirmation and update the wording checks.

#### What the user would still run into

Farhelm cannot promise in advance that a new launch will successfully reopen the requested conversation or support
restarting it later. The agent has to supply that evidence.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q2: B, final answer

#### As the user

I paste the conversation ID into Replace with because I want to continue my work. The warning says I won't be able to
resume that conversation. I'd wonder whether Farhelm is ignoring the ID I just supplied.

#### Decision

Use wording such as “Replacing deletes this session. You won’t be able to restart it to return to this conversation.”
Keep the warning regardless of what ID I enter.

#### Why

The old session is what I lose. The new session might independently open the same conversation.

That distinction takes two short sentences. It doesn't require an exception, an explanation of conversation tracking or
any comparison of IDs.

The existing warning can discourage a valid action. Even someone who understands the conversation field might reasonably
trust a warning immediately beside the launch button over their understanding of what that field does.

The correction is a wording change and corresponding updates to the wording checks. It needs no new information from the
host.

#### What the user would still run into

Farhelm cannot guarantee that the new agent will successfully open the requested conversation or make it resumable
later. That depends on the agent's response.

#### Doubts

None.

#### What changed

A and C make a good case against suppressing the warning or adding an exception for a matching ID. Neither is necessary.
Their arguments don't address the simpler correction of making the old session the subject of the warning. That
preserves readability and removes the inaccurate claim.

Option: B Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

I have an ended session whose conversation Restart can still resume, and I open Replace with…. If I deliberately copy
that session's conversation ID from elsewhere and paste it into the conversation field, Farhelm still warns that
replacing this session means I cannot use Restart to resume this conversation in Farhelm—even though the replacement
session will continue that same conversation. I would barely care: I already know I typed that ID by hand, the warning
does not block me, and Restart with… is the normal tool when I want to change settings while keeping the conversation.

#### Decision

Keep the current plain warning wording without trying to carve out manually re-entering the same conversation ID.

#### Why

Almost everyone opening Replace with… intends a fresh conversation or a different agent, and the short sentence is
immediately clear. Adding a legalistic caveat ("unless you enter the same conversation ID below") would make the warning
harder to scan for everyone else. Suppressing the warning only when the IDs match is also not free: `SessionInfo`
intentionally omits the captured conversation ID from the desktop app, so the launcher cannot tell whether a typed ID
matches the source session or a different one without exposing that ID or a digest on the wire.

#### What the user would still run into

Anyone who manually pastes the source session's own conversation ID into Replace with… still sees the standard warning.
Nothing fundamental prevents sending a comparable identifier to the app or hedging the wording, so this is avoidable,
but a typical user would use Restart with… instead and is not harmed by an over-cautious note.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I open Replace with… on an ended session and deliberately type or paste its existing conversation ID so the new session
continues that chat under different settings. Seeing "you can't use Restart to resume this conversation in Farhelm"
makes me wonder whether Farhelm is ignoring the ID I entered or destroying the chat. Saying instead that replacing
deletes _this_ session so I can't restart _it_ to resume the conversation tells me the exact truth without getting in
anyone's way.

#### Decision

Reword the Replace with warning now to say that replacing deletes this session so you can't restart it to resume this
conversation in Farhelm, and keep showing it even if a conversation ID is typed.

#### Why

The current sentence makes a broader claim about Restart anywhere in Farhelm, which is false when the user enters the
same conversation ID. Narrowing the subject to _this session_—for example, "Replacing deletes this session, so you can't
restart it to resume this conversation in Farhelm."—fixes the inaccuracy at the same length and clarity, with no awkward
"unless…" exception and no protocol change to expose saved IDs for comparison. Even if the GUI could compare IDs, a
typed ID is only a request until the new agent actually opens and reports it. The cost is a one-line string edit in
`session_list/replace.rs` (plus matching test assertions).

#### What the user would still run into

Farhelm still shows the warning when you type the same conversation ID, and cannot guarantee beforehand that the new
launch will successfully reopen and re-capture that conversation. That uncertainty is necessary because only the new
agent run can confirm it.

#### Doubts

None.

#### What changed

Changed from Option A to Option B. Member B showed that scoping the warning to _this session_ eliminates the false
global claim without adding a legalistic caveat or sending captured conversation IDs over the wire—a framing I missed in
round 1.

Option: B Confidence: confident Limits: necessary

### Q3: A, first answer

#### As the user

After a host reboot, I use Replace with to switch models. The form now tells me I'd give up resuming the old
conversation, right beside the button I'm about to press. If I also had an unsent draft there, it tells me about that
too. That is what I'd want to know, and there's no second question to click through.

#### Decision

Nothing else needs doing.

#### Why

I checked the report's other consequences against current main:

- **Late warning:** if Restart becomes available while the form is open, Enter waits until the new warning has been on
  screen.
- **No extra permission:** accepting the warning doesn't allow stopping an agent or closing tabs that appear afterwards.
- **Background jobs:** the landing noted that Replace with's help didn't mention them. A later plan's report says the
  launch button's help now does.
- **Drafts and failed messages:** later work added that loss to the same form.

Running sessions keep their existing warning, which already says the conversation is discarded. The report lists no
other open item beyond the two in Q1 and Q2.

#### What the user would still run into

None beyond the limits in Q1 and Q2.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q3: B, first answer

#### As the user

I open Replace with, change the model, then discover that the old agent finished or another terminal tab opened while I
was editing. I want to see what launching will affect before I press Enter. If I have to correct a failed launch, I
still want that information in front of me.

#### Decision

Keep the existing single confirmation in the launcher, with the recovery coverage and wording changes above. I see no
additional work from this report.

#### Why

The launcher follows changes to the old session and requires a newly relevant conversation warning to appear before the
action can proceed. It also keeps the warning through a failed launch or a wait for another launch. Those are useful
safeguards without another interruption.

The report's observation about background jobs has been overtaken by subsequent work. The current Replace with launch
button uses the shared cleanup help, which warns that background jobs can stop even after the agent or shell exits. That
addresses the consequence relevant to replacement. Restart's separate explanation about terminal tabs surviving would be
misleading here.

Current main also includes the later protection for unsent drafts and recovery text. Those losses remain relevant even
when the agent has ended.

#### What the user would still run into

Someone using only Enter might miss the background-job help. Putting it permanently beside the action would remove that
limitation, but it would add another warning to every replacement for jobs Farhelm doesn't track. The established help
treatment seems proportionate for this separate risk.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

After a host reboot or clean exit with no open tabs, opening Replace with… on a resumable session clearly tells me I
will lose the ability to resume the conversation with Restart in Farhelm. If Restart becomes available while the form is
open, Farhelm shows the warning before Enter can submit. Running sessions, sessions with open tabs, and sessions with
unsent drafts or recovery text still show their warnings alongside it. I cannot think of another gap here.

#### Decision

Leave the rest of this change as it stands; nothing else needs doing.

#### Why

Beyond the two leftovers addressed in Q1 and Q2, current main already integrates this warning cleanly with the later
draft-loss warnings (`launcher/view.rs` combines both when applicable) and background-job help (`cleanup_help` on
Replace with). Late-arriving resume offers are gated behind a drawn frame (`SourceConsent::shows_replace_warning`) so
keyboard confirmation cannot race past a newly shown warning. Automated GUI tests cover live, ended, failed,
interrupted, and late-offer cases; the skipped Mac, real-agent, and screen-reader checks do not warrant manual testing.

#### What the user would still run into

None beyond the Q1 and Q2 limits already weighed separately.

#### Doubts

None.

Option: A Confidence: confident Limits: none

## Maintainer review

No reason given.
