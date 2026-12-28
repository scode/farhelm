# Where should download results go when the view changes?

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of retain-covered-download-results
- Commit: 95537137245ec8a82a43cd918d4ca07fcdf79efc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Should failures survive a lost helm connection? Should a chat rewriting a reply count as hidden?

## As the user

I lose the connection before reading a download error. After reconnecting I can find saved files in Downloads but the
warning is gone.

## Decision

**Disconnect (confident)** Move undismissed download failures from terminal and chat tabs to Downloads once, even on
hidden tabs. Don’t revive dismissed errors. Quitting still clears results, and a disconnect can leave an unfinished
save’s outcome unknown.

**Live chat (confident)** Keep download results and copy failures in the visible chat during reply updates. Reserve
background notices for genuinely covered or inactive chats. A voluntary switch can still let a fading success disappear,
avoiding clutter.

## Why

A failure matters at least as much as a success after reconnecting. Replacing a reply briefly removes clickable links
even though the chat remains visible.

## Where the members differed

All wanted failures retained. A initially accepted an extra banner but joined B and C after checking that the chat
already knows whether it’s visible.

## Members' answers

### Q5: A, first answer

#### As the user

I click a file and look away. The download fails and the message sits at the top of the session. Then Farhelm loses its
connection and rebuilds the window. I see "Lost connection to the helm", but the download failure is gone. Later I look
for the file and can't tell what happened. A successful download would have been kept, so losing the failure seems
backwards.

#### Decision

Fix it now. When the window resets, download failures I haven't dismissed move to Downloads, including those on hidden
tabs, just as they do when I switch sessions.

#### Why

A failure matters more than a success, because I have to act on it. The intended behavior is settled: failures already
survive a session switch or an unreachable host, and Downloads already survives a reset.

The helm runs inside the app, so this is rare. The fix is also very small. The step that hands failures over on a
session switch already exists and avoids repeating ones I've cleared. It needs to run in the two places where a terminal
or chat shuts down on a reset, plus tests and one sentence in the written rule.

#### What the user would still run into

- A download still running at the reset gets only the general connection message. That's necessary, because the
  connection that would report its outcome is gone.
- A "Copy failed" message still on screen disappears. That's avoidable by keeping it as a notice. It's small, because
  copying again is one click.
- A failure I read but didn't dismiss appears again in Downloads. Farhelm can't know that I read it.

#### Doubts

I confirmed this from the code, not by running it. The plan left it out only because its request covered session
switches.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I download a file from a session. An error appears just as Farhelm loses its connection to the helm. When it reconnects,
the error has gone. I check Downloads and cannot tell whether the file was refused, whether it saved under another name
or whether I should try again.

I would especially want the reason if several files were coming down together.

#### Decision

Move undismissed download failures into Downloads before a lost helm connection clears the session views. Include
terminal and chat tabs, even hidden ones. Keep each result once, until I have seen it in Downloads and closed the list.

#### Why

A connection problem can hide the very explanation I need. Farhelm already keeps successful results through this
interruption and failed results when I switch sessions. Requiring me to switch sessions just before a disconnect to
preserve an error makes no sense.

The finished result already contains the file, session and reason. Reuse the existing handoff for failed downloads when
the views retire, independently of the visibility check for fading successes. Preserve the existing promotion to a
notice when a host becomes unreachable, and never reconstruct a result already cleared. The cost is small, mainly
testing both surfaces, hidden tabs and repeated resets.

#### What the user would still run into

A download still running when the connection breaks can have an unknown outcome. Farhelm cannot report a result it never
received. Quitting still clears waiting results. Retaining them across launches would require persistent history, which
seems disproportionate for this temporary list.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

A file download fails and its error message sits at the top of my terminal or chat. Before I finish reading or acting on
it, Farhelm loses its connection to the helm and reconnects. When the window comes back, the failure message is
completely gone—not on screen, not in Notices, and not in Downloads. Yet if that same download had succeeded just before
the disconnect, its confirmation would be waiting for me in Downloads. Missing a failure right when a network or helm
drop happens is backwards: failures are the result I most need to see.

#### Decision

Fix this now so that when the app loses its helm connection, any undismissed download failure on a terminal or chat
(including hidden tabs of the session) moves into Downloads without creating a duplicate or resurrecting a failure I
already cleared.

#### Why

Losing an undismissed failure on disconnect violates the principle against silent failures and creates an arbitrary gap
against successful saves and sidebar switches. The cause is clear in `terminal/files/download.rs`,
`terminal/attached.rs`, and `direct_agent/view.rs`: `retire()` calls `files.covered(cx)` only for
`!self.hidden && !self.inert`, and `FileLinks::covered` acts only on `Leaves::Fading` (successes). Because `Waiting`
(`store/downloads.rs`) already survives window resets specifically for missed download results and `status.if_replaced`
already tracks each failure's one-shot handoff (never populated for copies and cleared once sent to Downloads), handing
off undismissed download failures on `retire()` for every non-inert surface (shown or hidden) takes roughly ten lines, a
sentence in `CONTRACT/file-links.md` (`R-9XT34`), and focused terminal and chat reset tests.

#### What the user would still run into

- Undismissed clipboard copy failures on screen still vanish on a helm disconnect. Preserving them in notices or a list
  would avoid this, which is small because copying is immediate and easy to retry.
- Downloads still in progress when the helm connection resets still end under the generic disconnect notice; this is
  necessary because after a reset Farhelm cannot tell whether an aborted save completed.
- Waiting results in Downloads still clear when quitting Farhelm. Persisting them across quits would avoid this; small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

A download finishes while I'm looking at the chat, at the exact moment a reply is being replaced. I get a notice saying
where the file was saved instead of the brief line at the top. I dismiss it. I wouldn't think anything was wrong.

Otherwise this does what I'd want. A result hidden by a disconnect or left behind in another session is waiting in
Downloads.

#### Decision

Nothing more is needed beyond the previous question.

#### Why

The leftover is an extra notice with correct information. It loses nothing, needs very exact timing and is older than
this change. The same visibility check also decides how clipboard copies report, so changing it risks hiding a message
that matters in order to remove a harmless one.

The report's other leftovers are code style warnings with no effect on users.

#### What the user would still run into

- The occasional unnecessary notice described above. Nothing fundamental requires it. Removing it would mean checking
  whether the chat is on screen instead of whether its links are currently drawn. A typical user would rarely see it and
  wouldn't be bothered.
- Quitting Farhelm clears the results waiting in Downloads. Saving them on disk would avoid that. It's small, because
  saved files stay where they are and a failed download can be started again.

#### Doubts

I relied on the executor's report for the timing case and didn't reproduce it.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I'm watching a chat when my download finishes, just as the agent replaces its reply. Instead of the brief line at the
top, I get a notice that stays until I dismiss it, as if I'd been somewhere else. It's a small annoyance, but it makes
no sense to me, because I never left.

#### Decision

Fix it now. If the chat is on screen, a finished download or a failed copy shows in the chat, even while a reply is
being replaced. Notices remain for chats that are hidden or dimmed.

#### Why

When a reply is replaced, Farhelm briefly turns off its links so that a click can't hit outdated text. That precaution
is right and should stay. The mistake is using "are the links active?" to answer "can the user see this chat?"

The chat already tracks whether it's hidden or dimmed, and terminals use exactly that for the same decision. Making chat
match is about one line, plus tests for a download and a failed copy finishing in that gap, and for a chat that really
is hidden.

The timing is rare and the harm is small, so I wouldn't support anything larger. The principles make an exception for
extremely simple fixes, and this is one.

#### What the user would still run into

- Quitting Farhelm clears the results waiting in Downloads. Saving them on disk would avoid that. It's small, because
  saved files stay where they are and a failed download can be started again.

#### Doubts

I confirmed the cause in the code but didn't reproduce it.

#### What changed

I had said that changing this check might hide a copy message that matters. Having read it, I think that was wrong. The
check is used only for finished downloads and failed copies, and both should appear in a chat that's on screen. B and C
were also right that the needed information already exists, so the fix is much smaller than I assumed.

Option: B Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I click a file in a chat and keep reading while the agent updates its reply. Sometimes I get a persistent background
notification for the download even though I never left the chat. I can still find the file, but I have to dismiss a
notification that would ordinarily have faded on its own.

#### Decision

Report a download in the visible chat even while the agent replaces a reply. Use the same distinction for clipboard-copy
failures. Keep background notices when the chat really is hidden or unavailable.

#### Why

An agent rewriting its reply has no bearing on whether I can see the download result. The link I clicked may no longer
exist, but I still asked for the file.

The chat temporarily invalidates clickable links so an old press cannot act on changed text. The transfer completion
check mistakes that precaution for the chat going out of view. The view already knows separately whether its tab is
hidden or dimmed. Use that information for reporting, preserving the stricter checks for clicks.

This looks like a small correction. Extend the existing reply-replacement test to finish the download during the redraw
gap, and cover clipboard failures, genuinely hidden tabs and a disconnect immediately afterward. There is no reason to
delay completion or keep obsolete links active.

#### What the user would still run into

None from the reply replacement itself. A result covered by a genuine disconnect should follow the Downloads behavior
discussed in Q5.

#### Doubts

The current consequence is minor and requires a narrow timing overlap. I favor fixing it because the distinction needed
to do so already exists.

Option: B Confidence: confident Limits: none

### Q6: B, final answer

#### As the user

I'm reading a chat while the agent revises its reply. A download finishes, and occasionally I get a persistent
notification instead of the usual brief confirmation in the chat. The information is correct, but I have to dismiss it
even though I never switched away.

#### Decision

Use the visible chat's normal status line for downloads and clipboard-copy failures during reply replacement. Keep
background notices for genuinely hidden or dimmed chats.

#### Why

The distinction between a visible chat and clickable links already exists. Replacing a reply temporarily invalidates the
old links to prevent clicks acting on outdated text. The chat itself remains visible.

The completion check can use the chat's existing hidden and dimmed states, as the terminal already does. The landed
change uses that distinction when preserving confirmations during disconnects. Applying it to completion as well is a
small, consistent correction.

Extend the existing reply-replacement test to finish a download and fail a clipboard copy before the next redraw. Check
that real background failures still produce notices. Successful copies already show their normal confirmation without
consulting this visibility check.

#### What the user would still run into

None from the reply replacement itself. The existing rules for voluntary session switches, disconnections and Quit
remain unchanged.

#### Doubts

The inconvenience is minor. I would leave it alone if it required new timing or visibility tracking.

#### What changed

A makes a reasonable case that an accurate extra notification is harmless. C's comparison with terminal behavior
reinforces my original conclusion that the correction is simple enough to justify. I verified that the shared visibility
check affects failed clipboard copies, not successful ones.

Option: B Confidence: confident Limits: none

### Q6: C, first answer

#### As the user

I'm watching an active chat while the agent streams and revises a reply, and a file download or clipboard copy I started
finishes at that moment. Even though I'm looking straight at the chat, Farhelm occasionally pops up a dismissible
background notice banner at the top of the window saying the file was saved or copied in this session, instead of
showing the normal fading confirmation line in the chat.

#### Decision

Fix that chat visibility check now so a download or copy finishing during a live reply update shows on the visible
chat's status line instead of posting a stray background notice, and leave everything else in this change as landed.

#### Why

The report flagged this pre-existing race for separate investigation, and checking the code shows the cause is a
one-line inconsistency. `AttachedTerminal` (`terminal/attached.rs`) checks `!owner.hidden && !owner.inert` for
`FileLinks`'s `on_screen` callback, and `#7111` itself switched `DirectAgentView`'s `set_inert` and `retire` checks to
`!self.hidden` so reply replacements wouldn't look hidden. Only `TranscriptLinks::new` (`direct_agent/links.rs`) still
checks `view.links.is_drawn() && !view.is_inert()`, while streaming reply replacements (`direct_agent/view.rs`,
`AssistantTextDelta { replace: true }`, `ThoughtDelta { replace: true }`, and `Snapshot`) temporarily set
`links.drawn = false` via `links.hidden(cx)` solely to retire stale link hit-targets until the next frame. Changing
`on_screen` to `!view.is_hidden() && !view.is_inert()` (matching `AttachedTerminal` and upload visibility) fixes both
downloads and clipboard copies in one line alongside Q5, with a regression test. Nothing else in the report—older Clippy
lints or manual runs—needs action.

#### What the user would still run into

- Switching voluntarily to another session while a save confirmation is fading still lets that success go without adding
  it to Downloads. Retaining successes on voluntary switches would avoid this, but is small and deliberately omitted to
  keep Downloads uncluttered.

#### Doubts

Because the single-frame race only produces an extra banner rather than losing information, a reasonable person could
choose Option A to avoid touching clipboard-copy visibility at all.

Option: B Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

I'm watching an active chat while the agent revises a reply, and a file download or clipboard copy I triggered finishes
right then. Even though I never left the chat, Farhelm pops up a persistent background notification banner saying the
file was saved or copied in this session, forcing me to dismiss a notice that should have appeared as the brief status
line in the chat.

#### Decision

Fix the chat's completion visibility check now so a download or clipboard copy finishing while the chat is visible
reports on the chat's status line even during a reply rewrite, while keeping background notices whenever the chat is
actually hidden, dimmed, or retired.

#### Why

Temporarily invalidating link hit-targets (`links.is_drawn()`) exists solely so a mouse click on the previous frame's
text can't act on rewritten rows (`direct_agent/view.rs`). Reusing that flag in `TranscriptLinks::new`'s `on_screen`
callback (`direct_agent/links.rs`) mistakes a live reply rewrite for the chat leaving the screen.

Member A worries that changing this shared check could hide an important clipboard-copy message. Checking the code rules
that out: every way the chat leaves view (`tab_hidden`, `set_inert`, `retire`) updates `hidden`, `inert`, and `retired`
immediately—the exact flags `AttachedTerminal` (`terminal/attached.rs`) and `DirectAgentView`'s own uploads,
`set_inert`, and `retire` already rely on. Using `!view.is_hidden() && !view.is_inert() && !view.is_retired()` (and
keeping `links.is_drawn()` strictly for pointer/hit-target guards) cannot hide a result on a hidden, dimmed, or retired
surface, since a user can only click a link after the chat has drawn. Because Q5 already touches this exact code, this
one-line alignment plus a regression test is trivial and removes the inconsistency at its cause.

#### What the user would still run into

- Switching voluntarily to another session while a save confirmation is fading still lets that success go without adding
  it to Downloads. Avoidable; small and deliberate so Downloads stays uncluttered.
- Quitting Farhelm still clears waiting results in Downloads. Avoidable by persisting them; small.

#### Doubts

Because the timing window is narrow and only produces an extra dismissible notice rather than losing data, Option A
remains a defensible alternative if we want zero extra touch outside Q5.

#### What changed

Held Option B and directly verified Member A's clipboard-copy safety concern in code: `tab_hidden`, `set_inert`, and
`retire` all flip `hidden`/`inert`/`retired` synchronously, matching `AttachedTerminal` and upload visibility, so
separating completion visibility from `links.is_drawn()` carries no risk of hiding messages on off-screen chats.

Option: B Confidence: confident Limits: small
