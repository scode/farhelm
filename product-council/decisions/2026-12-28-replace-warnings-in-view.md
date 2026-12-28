# Must a warning that Replace closes a terminal stay in view while the user answers?

- Outcome: confident
- Reserved: yes, the user can lose a terminal and what runs in it
- Asked by: triage of two findings about warnings that are scrolled out of view
- Commit: 18aa078e2f2dc8613d75801b7d21501c6e4a89ee
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-28

## The question

Replacing a session closes its terminal tabs. Farhelm asks before it does that, and the question says so. That warning
can be out of view while the button that agrees to it is in view:

- When several sessions are replaced at once, their list scrolls and the buttons stay below it. Only a session's own row
  says that its terminals close. Stopping or deleting several sessions shows a fixed summary above the list, but
  replacing them doesn't.
- With "Replace with", the user starts a new agent in the launcher in place of an old session. If the new agent may act
  without asking, the launcher asks whether to allow that, and the answer also starts the replacement. The warning about
  the old session is at the top of a small scrolling area and the answers are at the bottom.

A terminal can also appear while the question is open, because the user asked for one earlier and the host was slow.
Then the warning changes where the user may not see it.

The choices were:

- keep the warning in view in both places;
- do that only for the question about several sessions;
- stop such a late terminal from opening;
- change nothing, and state in Farhelm's written rules that a warning counts as shown even when it is scrolled away.

## As the user

I mark twelve sessions and choose Replace. The first rows look harmless and the button is right there, so I confirm. Row
ten said that two terminals would close, and one of them was running my dev server.

## Decision

Keep the warning in view in both places. Replacing several sessions gets the same fixed summary above the list that Stop
and Delete have. The launcher keeps its warning about the old session visible while the user answers.

Both also change when a late terminal appears. What remains: the summary gives counts, so the user scrolls to see which
sessions are affected, and in a very small window the warning may still scroll. Both are necessary, because the space is
limited.

Stopping the late terminal was turned down. It wouldn't help with a long list, which is the ordinary case.

## Why

The long list needs no unlucky timing. A question exists so that what the user sees is what they agree to, as the
maintainer said on 2026-12-24. Most of the summary for Stop and Delete can be reused. In the launcher, the same warning
also covers a working agent and an unsent draft. The estimate is 70 to 140 lines with tests.

## Where the members differed

All three chose this in the first round, so there was no debate. B also wanted a changed warning to have been on screen
before an answer counts, and to be brought into view if it can't stay beside the answers. A would accept bringing it
into view as a cheaper version for the launcher. The best argument against is that nobody has seen the launcher's
warning scroll away at ordinary window sizes; that part is an estimate from the code.

## Members' answers

### A, first answer

#### As the user

I mark twelve ended sessions and choose Replace. The first few rows look harmless and the button is right there, so I
confirm. Row ten said that two terminals would close, and one was running my dev server. I'd feel tricked, especially
since Stop and Delete put that at the top.

In the launcher, I'm reading the permission question while a warning about the old session appears above it, out of
view. I'd answer without knowing.

#### Decision

Keep the losses in view in both places. The bulk question says at the top how many sessions will lose open terminals or
unsent text. The launcher keeps its warning about the old session visible while I answer.

#### Why

The long list is ordinary use and needs no unlucky timing. Bulk Replace already uses the same question as Stop and
Delete, and only its summary is left empty, so that part is cheap.

For the launcher, the late tab alone wouldn't convince me, since it would be a fresh shell. But the same warning line
also says that the agent is working and will be stopped (in Restart with), and that an unsent draft will be lost. Those
can change while the question is open, and they cost real work. Pinning the line covers all of them.

The maintainer has said that the point of a question is to certify that what you're looking at is what you're agreeing
to. Option D contradicts that.

#### What the user would still run into

- **The summary gives counts, not names.** I scroll to see which sessions are affected. This is necessary, because a
  long list can't fit in the window.
- **In a very small window, even the summary may scroll.** This is necessary for the same reason.

#### Doubts

I read the layout code but didn't see it at real window sizes. If pinning crowds the launcher, scrolling back to the
warning whenever it changes would be an acceptable cheaper version.

Option: A Confidence: confident Limits: necessary

### B, first answer

#### As the user

I mark a dozen sessions after a host problem and choose Restart/Replace. I check which conversations will start over,
then scroll back up. If one of the replacements will also close a shell, I want to know before I press the button. I
shouldn’t have to reread every row to find out whether something changed.

In the launcher I’m concentrating on whether to allow the new agent to run without asking permission. I could easily
miss a warning about the old session appearing above what I can see.

#### Decision

Keep the loss warning visible alongside the answers in both places. Summarize the risks across the batch, retain the
details on each row, and require the updated warning to have appeared before accepting either a click or Enter.

#### Why

The long list alone justifies doing this. Farhelm already gives me that summary for Stop and Delete. Replace can end
exactly the same shell.

In the launcher, the warning and the permission question share a scrolling area capped at less than a quarter of the
window height. Waiting for the contents to finish updating does nothing to ensure I saw the warning.

Both fixes can reuse existing confirmation behavior. Cancelling a late terminal opening would introduce a separate
failure and leave the ordinary long-list problem intact.

#### What the user would still run into

I’ll have to scroll to identify every affected session in a large batch. A very short window may also require scrolling
to see the warning before answering. Available screen space imposes both limits. Farhelm should bring a changed warning
into view if it cannot keep it beside the answers.

#### Doubts

I couldn’t establish how often the launcher overflows at ordinary window sizes. The decision holds even if it happens
only in small windows.

Option: A Confidence: confident Limits: necessary

### C, first answer

#### As the user

I select fifteen sessions and click Replace. The confirmation dialog opens with a scrollable list; the visible top rows
have no terminal tabs, so I confirm—and lose a running shell in a session scrolled out of sight near the bottom, or one
whose delayed New terminal just finished. Similarly, when I use "Replace with" from the launcher in a modest laptop
window and a permission question opens at the bottom, the warning that the old session's terminal tabs will close
scrolls out of view above the answers. I confirm and lose a shell I was never visibly warned about. I expect any warning
about what I am about to lose to stay in view before I can agree.

#### Decision

Keep the loss warnings pinned outside the scrolling area in both places: give bulk Restart/Replace the same fixed
summary above its list that bulk Stop and Delete already have, and keep the launcher's old-session warning visible above
its scrolling question.

#### Why

A confirmation exists to prove you saw what you agreed to; hiding the consequence above or below a scroll fold defeats
that purpose. Crucially, this is not just about rare late-arriving tabs—it happens in ordinary use whenever a bulk list
is long or a launcher window is laptop-sized.

In `bulk.rs`, `warnings()` explicitly skips `Guard::Start(_)`, omitting the pinned top band that Stop and Delete already
render; extending it to summarize open tabs, any running agents, and unsent drafts or recovery text reuses the exact
existing mechanism. In `launcher/view.rs`, placing the source warning inside the `notices` box (capped at 24% of window
height in `dialog.rs`) lets inline permission questions push it off screen. Pinning both takes ~70 to 140 lines plus
updated launcher screenshots—far simpler than Option C's protocol change, which still wouldn't fix ordinary scrolling.

#### What the user would still run into

- In an unusually short window, the entire dialog must scroll so controls stay usable, which can still move warnings out
  of view. This is necessary because of finite screen height.
- The bulk summary counts affected sessions rather than listing every off-screen session by name. This is necessary
  because a long list cannot fit in a fixed header, and the summary alerts the user to scroll before confirming.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

## Maintainer review

The maintainer agreed and gave no reason. In triage they chose "Keep the warning in view in both places". If the
launcher's window is too small for that, a changed warning is brought into view, as B and A suggested. B's further
condition, that an answer counts only once the changed warning has been on screen, was not part of the chosen option.
