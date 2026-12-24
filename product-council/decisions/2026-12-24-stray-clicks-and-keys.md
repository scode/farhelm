# When a click or key lands on something other than what you aimed at, should Farhelm ignore it?

- Outcome: tentative
- Reserved: no
- Asked by: triage of the review feedback queue's highest-priority findings, 2026-12-24
- Commit: c755f4a1f0471669c576790a45e0dabbacaa4531
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-24)

## The question

You click or press a key meaning one thing. The screen changes, the key repeats, or a second tap arrives, and Farhelm
applies it to something else. Reviews had found 21 such cases. Nine come from ordinary habits, for example:

- You double-click Launch. A warning about starting a paid sandbox opens where the button was, and the second click
  accepts it unread.
- You hold Enter slightly too long on a session in the sidebar or on Allow, and the repeats are typed into an agent.
- An agent asks permission. You type "no, use the other folder" and tap Enter twice. The first sends your message and
  the second approves the request.
- With confirmations off, you double-click a terminal tab's close button. The next tab slides under the pointer and is
  closed too.
- "Replace with…" ends a session and starts a new one in its place. You used it on session A, the launch failed, and you
  moved on. Later you use it on session B, but A's old form opens. Launching deletes A.

The other twelve need unlucky timing. For example, the agent finishes just as you reach for Stop in a menu, and Delete
slides under your pointer. Or an answer you meant for an old permission request approves a newer one. The rest are
variations on these: menus and buttons that move, questions that change while you click, and keys pressed just before
the screen updates.

The choices were to leave them all (A), to fix only the nine habits (B), or to fix all 21 (C).

## As the user

I tap Enter twice after objecting to a request and find I approved it. Or I double-click out of habit and start
something I pay for. I would stop trusting Farhelm with approvals. I would probably never meet most of the timing cases,
but if one deleted a session I would think Farhelm was broken, not that I was unlucky.

## Decision

Recommended: fix all 21. A click or key counts only for what it was aimed at. Otherwise it does nothing, and you can
press again.

- If you keep holding a key after its button or window has gone, the repeats are ignored. Letting go and pressing again
  works at once.
- The second click of a double-click never answers a question or closes another tab.
- Right after you send a message, a waiting permission request takes no answers for a moment. You can keep typing.
- "Replace with…" on session B opens B's form, and A's unfinished form stays available.

It is a recommendation, not a decision, because it partly reverses one. In November the maintainer, who decides what
Farhelm does, looked at pressing Enter on an approval card and the same Enter then reaching the agent. They said that
was fine, and holding Enter down was part of what they looked at. Two of the 21 cases would change that, but only for a
key that is still held down.

What you would still run into:

- A quick new tap of Enter can still reach an agent in a terminal, and a second click slower than a double-click still
  counts. Both are unavoidable, because they look like deliberate input.
- Closing two tabs very fast may need another click. This is unavoidable too, and small.
- A menu closes if its items change, and you have to open it again. Greying out the missing item would avoid that.
  Having to reopen a menu is rare and costs one click, so it is small.
- Today a screen reader's press on a button that is scrolled out of view can hit something else. After the fix it does
  nothing. Scrolling to the button first would be better and could be added, but the fix doesn't depend on it.

## Why

Several of these can't be undone: a deleted sandbox, a cleared conversation, an approved command. The difference between
a habit and a coincidence means little to someone who just lost work. The maintainer had said the day before, about a
switch that changes while you click it, that nobody should have to be on the lookout for such races unless the fix is
exceedingly complex.

The fixes are about a dozen small changes, roughly 1,300 lines with tests, that mostly extend guards Farhelm already
has. Held Enter is already ignored after a dialog closes, and approval requests already ignore keys for a moment after
they appear.

## Where the members differed

All three chose to fix everything from the start, confidently. The debate was about the November ruling, which the brief
had left out. A had found it, and the chair confirmed it and sent it to everyone. A and B then became unsure, because
the change reverses a stated outcome for two of the cases: holding Enter on Allow, Clear or Dismiss, and holding the key
that ends a quick-launch sequence. C stayed confident, reading that ruling's own wording as saying a held key's repeats
aren't new presses. A pointed out that the wording concerns only whether the user has "moved on".

The best argument against is that the maintainer already looked at held Enter there and called it fine.

The brief said a permission switch case had been agreed with the council "yesterday", which refers to 2026-12-23.

## Members' answers

### A, first answer

#### As the user

I double-click Launch out of habit, and a paid sandbox starts from a warning I never read. I type "no, use the other
folder", tap Enter twice, and approve the thing I was refusing. I would be shocked, and I would stop trusting Farhelm
with approvals. I would probably never meet most of the timing cases. If one deleted a session, though, I would think
Farhelm was broken, not that I was unlucky.

#### Decision

Fix all 21. A click or key counts only for what it was aimed at; otherwise it does nothing and I can press again.

I add one requirement. "Replace with…" on session B opens B's form, and the unfinished form for A must still be there
when I return to A, not be silently discarded.

#### Why

Several cases can't be undone, and nobody should have to watch for them. In yesterday's switch decision the maintainer
wrote that users shouldn't be "on the lookout for" such races, and that only exceedingly complex fixes justify leaving
them. Nothing here looks that complex. Most cases share a few guards, and Farhelm already has similar pauses and checks
elsewhere.

B would leave the reused approval number and the hidden move to Delete, which are rare but serious. If a mild case such
as the link press proves much harder than estimated, drop that one.

#### What the user would still run into

- A second click slower than a double-click still counts. This is necessary, because Farhelm can't tell it from a
  deliberate click.
- A quick second tap of Enter, as opposed to a held key, can still reach a terminal agent. This is necessary too,
  because blocking it would also swallow real typing.
- If a menu closes just as I click, the click lands on whatever is behind it, usually a session row, which merely opens.
  Greying out the vanished line instead would avoid this. It's rare and harmless.
- For a moment after I send a message, an answer key types a letter instead of answering. That is visible and easily
  deleted.

#### Doubts

The brief omits an earlier ruling. On 2026-11-18 the maintainer kept held or repeated Enter as it was after approval
cards and quick-launch sequences. The principle recorded that day protects fresh presses and says a held key's repeats
aren't new presses. Ignoring only the repeats fits that principle, but it does change that outcome.

Several button overlaps were calculated, not seen on screen.

Option: C Confidence: confident Limits: small

### A, final answer

#### As the user

An agent asks permission. I type "no, use the other folder", tap Enter twice, and approve the thing I was refusing. Or I
hold Enter a moment too long on Allow, and the leftover Enters send a half-written message to my agent. I didn't press
anything twice, so I'd have no idea what happened.

If I really do press Enter again, I expect it to count.

#### Decision

Fix all 21 and leave none out, with these boundaries for the three disputed cases:

- **Holding Enter on Allow, Clear or Dismiss:** ignore only the held key's automatic repeats. A new tap still reaches
  the agent at once.
- **Ending a quick-launch sequence:** the same for Enter. Escape gets the half-second protection it already has after
  dialogs, so tapping it twice doesn't interrupt the agent.
- **Double-tapped Enter after sending:** a waiting request briefly takes no answers. Typing still works.

"Replace with…" on session B opens B's form, and A's unfinished form stays available.

#### Why

The November ruling protects deliberate new presses, and this keeps them. Held repeats after a dialog closes are already
ignored today, for Enter too. Approval cards and quick-launch sequences are the exception, for a reason no user could
guess.

The double-tapped Enter is different because the second tap grants permission. Chat requests already ignore new presses
for 0.4 seconds after they appear, so sending a message would restart an existing pause.

Read broadly, the principle also reaches the three double-click cases: Launch, Delete and closing a tab. I'd still fix
them. The ruling was about something going away after I answered it. Here something new appears under my pointer, and I
haven't read it or chosen it.

#### What the user would still run into

- A new second tap of Enter can still reach a terminal agent. This is necessary, because Farhelm can't tell it from real
  typing.
- A second click slower than a double-click still counts, for the same reason.
- Closing two tabs very quickly may need another click. This is also necessary.
- A menu that changes closes and must be reopened. Keeping the vanished line greyed out would avoid that. It's rare and
  costs one click.
- A screen reader press on a scrolled-away button does nothing. Scrolling it into view first would fix that, and is
  worth doing if it's easy.

#### Doubts

The maintainer explicitly chose to leave the approval-card and empty quick-launch cases alone, and that finding
mentioned held Enter. As far as the record shows, held repeats and new taps were judged together. I think separating
them is right, but it reverses a stated outcome, so the maintainer should confirm those two. I have no reservation about
the rest.

#### What changed

I still choose C, but I'm no longer confident. I had said that ignoring repeats fits the November principle. That
overstated it: its sentence about held keys only concerns whether the user has "moved on". I had also missed that its
wording reaches the double-tapped Enter.

The current code supports the fix, since held Enter is already ignored after dialogs. I added the Escape protection, and
took the screen reader limit from C.

Option: C Confidence: unsure Limits: small

### B, first answer

#### As the user

An agent asks to run something in the wrong folder. I type “no, use the other folder” and press Enter twice. I'd be
horrified to discover I'd just approved it.

I'd feel much the same about clicking Stop and getting Delete because the agent finished while I was reaching for the
menu. I shouldn't have to anticipate what might move under my pointer.

#### Decision

Fix all 21 cases. Keep each action tied to what I saw and chose, and require a fresh gesture when its meaning changes.

#### Why

The distinction between habits and coincidences makes little sense to someone who just lost work. Even the unlikely
cases include permanent deletion and granting permission for an unseen action. The maintainer's decision about a switch
changing during a click applies here too.

Several protections already exist in some places. Extend them consistently. The supervisor must also refuse answers from
an obsolete connection. A pause in the app alone cannot establish which request I answered.

Keep refused launch drafts available through their notices when I choose another session. Fixing the wrong-session
problem shouldn't cost me the earlier draft.

#### What the user would still run into

I might have to click again to close consecutive tabs, reopen a changed menu, or wait briefly before answering a
request. Show when answers are unavailable. Keep ordinary typing and deliberate key repeats within the same terminal
working.

Two rapid intentional clicks can look exactly like an accidental double-click. Distinguishing them perfectly is
impossible. Keeping menu positions stable instead of closing changed menus could save an occasional retry, but would
require managing obsolete choices.

#### Doubts

Some of the exact button overlaps are unverified. The underlying problems warrant fixing even without those particular
overlaps.

Option: C Confidence: confident Limits: small

### B, final answer

#### As the user

I hold Enter slightly too long while answering an approval. The agent sends a draft I hadn't finished. I'd be surprised
that one press did two things.

If I release Enter and deliberately press it again to send that draft, I'd be equally surprised if Farhelm ignored me.

#### Decision

Fix all 21. Stop held keys from carrying over to another action, preserve fresh presses after dismissal, and briefly
withhold newly available permission shortcuts when the message box empties.

#### Why

There's a useful distinction between receiving input and treating it as consent. A fresh Enter after answering a card
should reach the terminal immediately. A fresh Enter after sending a message should reach the chat editor immediately
too, but approval has just become available through that key. Give it the same short pause as a newly presented request.

The earlier ruling also reaches the three double-click cases. Count the second click as user activity, including for
deciding whether to switch sessions after a launch. Don't let it confirm a new question or close a different tab.

The sidebar case involves a held key changing destinations. The remaining cases don't depend on suppressing fresh input
after deliberate dismissal.

#### What the user would still run into

Rapid intentional approvals or consecutive tab closes may require another press. A menu whose choices change may need
reopening. Keeping vanished choices disabled in place would avoid that minor inconvenience.

A fresh terminal keystroke can still have unintended consequences. Farhelm cannot distinguish it from deliberate typing.

#### Doubts

The maintainer explicitly accepted held Enter reaching the terminal after an approval or quick-launch dismissal. I'd
revisit that decision.

#### What changed

I missed that explicit acceptance. The later permission ruling supports distinguishing repeats from fresh presses,
although it doesn't reverse the earlier decision. I still favor protecting against repeats because this preserves
immediate deliberate keyboard use.

Option: C Confidence: unsure Limits: small

### C, first answer

#### As the user

I double-click Launch and accept a paid-sandbox or autonomous-agent warning unread. I hold Enter a beat too long on a
sidebar session or Allow button and repeats type into the agent. I type an objection to a permission request, double-tap
Enter, and approve what I just rejected. Or I open a session's menu to click Stop right as the agent finishes, Delete
slides under my pointer, and the session is gone. I should never have to watch out for timing traps or guard against
normal keyboard and mouse habits; clicks and keys should act only on what I aimed at.

#### Decision

Fix all 21 cases so stray clicks, held repeats, shifting menus, stale forms, out-of-view buttons, and pre-reconnect
answers are ignored. Keep slower deliberate clicks working tab after tab on tab close buttons.

#### Why

Every case here lets input act on something other than what was on screen, and most carry irreversible harm: deleting
sandboxes, sessions, or trash, granting standing permissions, approving unseen commands, clearing conversations, or
overwriting the clipboard. Option B would leave serious hazards behind—such as Delete sliding under Stop when an agent
finishes, Linux approval clicks silently moving focus from Cancel to Delete in a sandbox-deletion dialog, and reused
request IDs after a gap approving an unseen command. All 21 collapse into about a dozen small, local guards that mostly
reuse or generalize existing mechanisms (`Prompt`, `focus::note_closing`, `Arming::observe`, `scrollable_question`,
`tab_hidden`, `shown_over`, core generations), matching the maintainer's precedent that users should not have to watch
out for UI races when fixes are straightforward.

#### What the user would still run into

- Clicking a tab's close button faster than double-click speed ignores the second click, and brief pauses after sending
  a chat message or an approval card moving ignore immediate deliberate input. Both are necessary tradeoffs of safety
  guards.
- A row or group menu closes if its items change while open, requiring a reopen (keeping vanished items disabled in
  place would avoid this at more layout complexity; small).
- If a screen reader activates a scrolled-away control, refusing non-topmost presses ignores it instead of scrolling it
  into view (scrolling into view first would avoid this; small for typical users).

#### Doubts

Several button overlaps and the screen-reader path were derived from source without running them; testing them directly
may turn up minor layout or focus adjustments.

Option: C Confidence: confident Limits: small

### C, final answer

#### As the user

I double-click Launch and accept a paid-sandbox or autonomous-agent warning unread. I hold Enter a beat too long on a
sidebar session, Allow button, or quick-launch sequence and repeats type into the agent. I type "no, use the other
folder" to a waiting permission request, tap Enter twice, and approve what I was refusing. Or I open a session's menu to
click Stop as the agent finishes and Delete slides under my pointer. Input should act only on what I aimed at.

#### Decision

Fix all 21 cases; leave none out. For the held-key cases, ignore auto-repeats only, letting fresh next presses work
normally. For "Replace with…" on session B, open B's form while keeping session A's refused form reachable through its
notice.

#### Why

The 2026-11-18 principle explicitly states that auto-repeat of a held key is not a new press, and `focus.rs` already
swallows held Enter on dialogs and menus (`note_closing`); extending held-repeat-only guards to sidebar rows,
Allow/Clear/Dismiss, and quick-launch sequences makes them consistent without blocking fresh presses. The principle does
reach four fresh-input cases among the 21: double-tapped Enter after sending a chat message, plus the three double-click
cases (Launch warning, Delete-to-sandbox warning, and tab close). All four warrant a narrow consent exception: in each,
the user's first gesture changes what the exact same key or spot means into an unread approval, warning acceptance,
sandbox deletion, or shifted second tab close. Pausing plain answer keys for 400 ms after the chat box empties matches
existing permission-bar pauses without blocking ordinary typing.

#### What the user would still run into

- Rapid intentional tab-close clicks faster than double-click speed and deliberate input during brief 0.4 s / 0.7 s
  safety pauses are ignored, and a fresh second Enter after closing a control still reaches a terminal agent (necessary
  tradeoffs).
- A row or group menu closes if its items change, requiring a reopen; a click right then hits what is behind it, usually
  a session row (small).
- A screen reader activating a scrolled-away control is ignored rather than scrolled into view (small).

#### Doubts

The 2026-11-18 triage explicitly kept Enter fall-through unchanged on approval cards and quick-launch sequences, and
several button overlaps remain unverified on screen.

#### What changed

Kept Option C, `confident`, and `Limits: small`. Checking the 2026-11-18 ruling sharpened the boundary rather than
dropping cases: held-key fixes swallow repeats only (matching the principle and `focus.rs`), while the chat-view
double-Enter and three double-click cases justify a narrow consent exception. I also adopted Members A and B's point
that opening "Replace with…" on session B must keep session A's refused form available through its notice.

Option: C Confidence: confident Limits: small

## Maintainer review

> As a principle, it is clearly correct. The only reason we would not fix something like this is if the consequences are
> tiny and it's a ton of complexity to actually make it completely correct. That's the only ambiguity here.

In triage the maintainer chose to fix all 21, including the two November cases.
