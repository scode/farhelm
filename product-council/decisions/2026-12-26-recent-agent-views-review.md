# Follow-ups after keeping the five most recently visited chats connected

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of recent-agent-views
- Commit: 1b297ea01c96fb5b24594d992a8e4e094121290e
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

The desktop app now keeps the five most recently visited Farhelm agent chats connected in the background (counting the
open one) for as long as the desktop app stays open, so switching back to a connected chat skips reloading the
conversation history and immediately shows replies that arrived while you were away. Visiting plain terminal sessions
leaves the five alone, visiting a sixth drops the least recently visited one without stopping the agent, background
replies do not reorder the five, and chats with unfinished work (such as a message still being sent, a pending answer,
or a banner about an unsent message) stay connected even outside the five. Only unfinished work keeps shell tabs alive
out of view; ordinary recent visits drop shell tabs and restore your remembered tab when you return.

Two follow-up questions came up afterward:

1. **Text-size shortcut still changes the shared text size on a recovery screen or empty pane when an unshown shell tab
   exists:** Farhelm's keyboard shortcut for making terminal and chat text larger or smaller is meant to work only while
   a terminal or chat is shown on screen. With ordinary recent chats parked in the background without shell tabs,
   pressing that shortcut on a recovery screen or an empty pane does nothing. However, if another chat is parked in the
   background with unfinished work and an open shell tab — or if the recovering session itself has an unshown shell tab
   sitting in its tab strip — pressing the shortcut still steps the shared text size for every open terminal and chat
   and saves that new size as your shared preference (which also applies on other computers sharing that preference). On
   a recovery screen (except for sessions whose agent Farhelm no longer supports), the header's text-size control still
   displays the changing number even though the recovery screen text itself does not grow; on an empty pane there is no
   control on screen at all. Should Farhelm leave this as it is for good, fix the shortcut in a small follow-up so it
   acts only when the currently shown screen displays a terminal or chat, or set it aside for later review?
2. **Anything else needed after keeping the five most recently visited chats connected:** Keeping recent chats connected
   also affects how transfers and memory behave across switches — in particular, a remote file-contents copy (or file
   upload) started in one of the five recent chats now continues after you switch away (a copy cancels only if you copy
   something else inside Farhelm or if the chat leaves the five, and replaces your clipboard if it finishes after you
   switch away — while copies and uploads in plain terminals or ordinary shell tabs still cancel on switch unless
   unfinished work keeps the shell tabs). Looking across the whole update (including file copies, uploads, memory use,
   and documentation), does anything else beyond item 1 need a fix, follow-up, or decision?

## As the user

1. I open a session that needs recovery — or look at an empty pane with no terminal or chat shown — and press the
   keyboard shortcut for larger text, either out of habit or expecting the recovery text to grow. The recovery
   instructions do not change size (though on a recovery screen the number in the header's text-size control still steps
   up; on an empty pane nothing moves at all), so I may press it a couple more times. When I return to a terminal or
   chat — or another computer sharing my text-size preference — every terminal and chat has jumped in size, and whether
   that happened depends on whether an unshown shell tab happened to exist in this session's tab strip or in some
   unrelated background chat with unfinished work.
2. I move between my active chats all day and they appear right away with new replies already there, without reloading
   the conversation history. When I click to copy a remote file's contents in one chat and switch straight to another
   chat to paste it, I want the copy to finish so my paste works immediately. At the same time, if the remote copy is
   slow and I copy a command from my editor while waiting, a late finish can overwrite my editor copy and cause me to
   paste the file's contents into the wrong chat instead.

## Decision

1. **Restrict the text-size shortcut to a visible terminal or chat — tentative (2–1 recommendation for the maintainer to
   confirm):** Recommend fixing the shortcut in a small follow-up so the text-size keyboard shortcut acts only when the
   screen currently shown actually displays a terminal or chat, ignoring both background shell tabs kept open for
   unfinished work and a recovering session's own unshown shell tabs. Leaving this as it is (the minority view, noting
   that the header's text-size control remains visible on recovery screens) was turned down by the majority because
   whether the shortcut works still depends on invisible shell tabs, and on an empty pane it changes a saved shared
   preference with zero visual feedback; making the shortcut enlarge recovery instructions themselves was not pursued
   because Farhelm has no general interface zoom and the shortcut is specifically for terminal and chat text.
   - _Limits:_ Recovery screen instructions stay at the regular interface size when you press the shortcut, and on a
     recovering session that has surviving shell tabs you must select a shell tab before the shortcut works (on most
     recovery screens, the header's `−`/`+` buttons intentionally stay visible and clickable if you want to adjust the
     shared terminal and chat text size explicitly, though they also do not resize the recovery screen). Avoidable by
     adding general interface zoom or by tying the shortcut to the visible header control; small because the shortcut
     targets terminal and chat text and selecting a shell tab re-enables it right away.
2. **Leave the rest as it is, including letting recent-chat file copies finish across switches — tentative (2–1
   recommendation for the maintainer to confirm):** Recommend scheduling nothing else beyond item 1, keeping the current
   behavior where a file-contents copy started in one of the five recent chats finishes across switches unless
   superseded by another copy inside Farhelm or cancelled when the chat leaves the five. Showing a **Copy now** button
   in a completion notice instead of writing directly to the clipboard after switching away — or checking whether
   another application changed the clipboard first and falling back to **Copy now** when that cannot be confirmed — was
   turned down by the majority because an extra click interrupts the common workflow of starting a copy, switching
   chats, and pasting right away, while detecting cross-app clipboard changes reliably across platforms adds complexity
   for a risk that already exists whenever you switch apps without leaving the chat.
   - _Limits:_
     - A slow file-contents copy started in one of the five recent chats can still overwrite something you copied in
       another application if it finishes after you switch away (avoidable by monitoring cross-app clipboard changes
       where supported or by offering a **Copy now** button in a completion notice after you switch away; rated small by
       the majority because it requires a slow copy and tight timing, already happens when switching apps without
       leaving a chat, and any newer copy inside Farhelm cancels the older one — though the dissenting member treats the
       risk of pasting unintended file contents into another chat as an avoidable limit that matters, and one majority
       member noted this departs from an earlier decision to cancel copies on switch partly to prevent late clipboard
       overwrites and warrants maintainer confirmation).
     - File-contents copies and file uploads behave differently between recent chats (where they continue while the chat
       stays among the five) and plain terminal sessions or ordinary shell tabs (where they cancel on switch with a
       notice) (avoidable by handling transfers outside individual open sessions; small for copies because they are
       brief and post a cancellation notice, while uploads are already set aside for later review).
     - Memory stays bounded by five connected chats rather than by the total size of their conversation histories
       (avoidable with a size budget; small and already accepted for now).
     - Two older inaccuracies noticed in the user guide during review (about interrupted audio and clearing a chat with
       waiting prompts) remain for a routine documentation update (avoidable; small and unrelated to this change).

## Why

1. **Restricting the text-size shortcut to a visible terminal or conversation (Q1):** Changing a saved, shared helm
   preference should happen only with visible feedback and never depend on hidden state. Checking the code showed the
   problem is broader than background conversations alone: in `crates/gui/farhelm-gui/src/terminal/text_size.rs`
   (`any_terminal_open`, lines 137–147), #6818 added a `!view.read(cx).is_hidden()` guard for `DirectAgentView` but left
   every live `AttachedTerminal` returning `true` unconditionally, and `AttachedTerminal::hidden` starts `false` in
   `crates/gui/farhelm-gui/src/terminal/attached.rs` (lines 476, 734). As a result, even a recovering session's own
   unshown shell tab enables the shortcut on a recovery card, and a protected conversation's kept-alive shell tab
   (`SessionPane::park` in `crates/gui/farhelm-gui/src/session_pane.rs`, lines 898–940) enables it even on an empty
   pane. Asking `SessionPane` directly whether the currently mounted pane displays a terminal or chat (rather than
   scanning the global `Terminals` weak-reference list) is a small, clean root-cause fix that matches `R-WQ1JJ`
   (`CONTRACT/terminal-core.md`), `R-Q52B9` (`CONTRACT/direct-agents.md`), and the maintainer-reviewed stray-keys
   principle (`2026-12-24-stray-clicks-and-keys.md`). The counter-argument is that the session header still renders the
   text-size control on most recovery screens (so the displayed number changes there and its tooltip advertises the
   shortcut), and an accidental step is reversible.
2. **Keeping the rest as it is (Q2):** Commit `d9ecf9d57` (#6818) cleanly implements `R-SXBM3`
   (`CONTRACT/session-view.md`) and `R-CZFGC` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) for visit order,
   protection handoff, unavailable hosts, late rows, filtered versus proven removal, and reset or displacement, and the
   maintainer already settled on keeping five conversations without benchmarking. On file-contents copies (`R-NY7J3` in
   `CONTRACT/file-links.md`, updated during landing), `R-1JGRX` already cancels an older copy whenever a newer clipboard
   write happens inside Farhelm and posts a notice if eviction cancels it. Requiring **Copy now** on every departed copy
   would break the fast copy-switch-paste flow, while monitoring cross-app clipboard changes reliably across platforms
   adds non-trivial platform state right after `R-NY7J3` was landed. However, keeping five chats attached did widen the
   cross-app overwrite window as a side effect compared with the 2026-12-25 file-transfer review (which cancelled
   departed copies partly to limit late overwrites), which is why the outcome is tentative for maintainer confirmation.
   Terminal-versus-chat upload asymmetry is already tracked in
   `review_feedback_queue/session-switch-cancels-running-upload.md`, and the two older mistakes on
   `website/src/content/docs/docs/using/work-in-a-session.mdx` belong to a dedicated docs refresh (`website/AGENTS.md`).

## Where the members differed

- On **Q1**, the council split **2–1** in both rounds (`tentative`). In round 1, Member A picked Option A (`confident`),
  arguing the shortcut still does what its name says, is easy to reverse, and needs two rare conditions at once; Members
  B and C picked Option B (`confident`) and both spotted that `AttachedTerminal::hidden` starts `false`, so a recovering
  session's own unshown shell tab also triggers the shortcut. After the chair verified that fact for round 2, neither
  side moved: Members B and C held Option B (`confident`, `Limits: none`) because asking `SessionPane` directly is tiny
  and removes silent preference changes driven by unshown tabs; Member A held Option A (`confident`, `Limits: small`)
  with a stronger counter-argument — that on a recovery screen (except unsupported agents) the header's text-size
  control stays visible, shows the changing number, and advertises the shortcut, so blocking the shortcut there makes it
  disagree with the buttons beside it (suggesting that if changed later, the shortcut should follow the visible control
  instead).
- On **Q2**, the council also split **2–1** in both rounds (`tentative`), with both A and B softening to `unsure` in
  round 2. In round 1, Members A and C picked Option A (`confident`) while Member B picked Option B (`confident`),
  proposing a unified **Copy now** completion notice for all departed file-contents copies across chats and terminals so
  slow copies cannot overwrite something copied in another application. In round 2, Member A kept Option A but moved to
  `unsure` after realizing its round-1 citation of the background-downloads ruling was wrong — the 2026-12-25
  file-transfer review had separately chosen to cancel departed clipboard copies partly to avoid late overwrites, so
  keeping five chats attached reversed that choice as a side effect and needs maintainer confirmation. Member B kept
  Option B (`unsure`, `Limits: avoidable`) after A and C persuaded it that requiring **Copy now** on every departed copy
  penalizes the common copy-and-switch-to-paste flow, revising its proposal to detect cross-app clipboard changes where
  platforms allow and fall back to **Copy now** only when unchanged status cannot be confirmed (while remaining unsure
  about cross-platform detection reliability). Member C held Option A (`confident`, `Limits: small`), viewing the
  cross-app overwrite window as already present when switching apps without leaving the chat and not worth disrupting
  copy-and-switch-to-paste or adding payload-holding notice state.

## Members' answers

### Q1: A, first answer

#### As the user

A session needs recovery, so I see a card with no terminal. I press the shortcut for larger terminal text. Nothing on
screen changes, but the next terminal I open is one point bigger. That is roughly what I asked for. If I didn't want it,
one press of the opposite shortcut undoes it. I can't think of a situation where this would bother me.

#### Decision

Leave it as it is. The shortcut can occasionally change the shared text size while no terminal is in view.

#### Why

The key does what its name says, just later than expected. It touches no session and loses nothing. It also needs two
unusual things at once: a hidden conversation with unfinished work and an open shell tab, and a press of this shortcut
on a screen with no terminal.

The fix looks small: ask the open session whether it shows a terminal or chat. Copying the check used for hidden chats
would not be enough, because a shell tab that was restored but never viewed isn't marked hidden. Even a small fix costs
a change, a test and a review, for something nobody would notice.

The reviewed decision on stray clicks and keys covered presses that approved, deleted or sent something. This one
doesn't.

#### What the user would still run into

- The text size can change by a point while a recovery card is showing. Nothing fundamental requires this. Removing it
  takes the small check above. A typical user would not run into it or be bothered.

#### Doubts

If someone is already changing this shortcut, they should fix it then.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

A session needs recovery and I press the shortcut for larger terminal text. The number in the text size control at the
top of the session goes up. The recovery text doesn't grow, because that control only covers terminals and chats. If I
went too far, the control is right there to put it back.

#### Decision

Leave it as it is. If anyone changes this later, the shortcut should work whenever the text size control is on screen,
rather than being blocked on recovery screens.

#### Why

The others say the change is invisible. From the code, it isn't on a recovery screen. The session's top row still shows
the size control, its buttons change the same shared size, and its help names this shortcut. Only sessions whose agent
Farhelm no longer supports lack it.

So the fix they propose would make the shortcut do nothing while the buttons beside it, which advertise it, still work.
That seems no better for the user. The present behavior is inconsistent, but the inconsistent press does what the
control promises.

With no session open there is no size control, so the change really is unseen there. That still needs a hidden
conversation with unfinished work and an open shell tab. The effect is a point or two, and easy to reverse.

#### What the user would still run into

- On a recovery screen the shortcut works only sometimes. Nothing fundamental requires this. Tying it to the visible
  control would remove it. A typical user would rarely press it there and could use the buttons.

#### Doubts

An existing test requires the shortcut to do nothing on a recovery screen when only a hidden chat is kept, so someone
did intend that.

#### What changed

My answer stands, with a better reason. B and C are right that a session's own unviewed shell tab also triggers this, so
it is less rare than I said. Their strongest argument was the lack of feedback, and the size control answers that on
recovery screens.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I open a session that needs recovery and try to enlarge the text so I can read the explanation. Nothing visibly changes,
so I press the shortcut twice more. When I return to work, every terminal and conversation has enormous text, including
on my other computer. I wouldn't connect that change to whether another conversation had a message pending.

#### Decision

Make the shortcut work whenever the current pane shows a terminal or conversation, wherever keyboard focus is. Ignore it
on a recovery screen or empty pane.

#### Why

The shared preference makes an invisible action surprisingly consequential. The maintainer has already agreed that keys
should act on what the user can see.

There's a simpler way to encounter this than the brief suggests. A recovering session can have its own surviving shell
tabs, attached before the user ever selects one. The shortcut currently counts those too. Checking each terminal's
hidden flag alone would miss this case because a newly attached terminal starts with that flag cleared.

Use the current pane's knowledge of which surface it shows. That also handles a shell selected beside a recovery card
correctly and avoids tying keyboard behavior to future changes in background retention.

#### What the user would still run into

The shortcut still won't enlarge the recovery instructions themselves. Farhelm has no general interface zoom. Adding one
would be a separate accessibility improvement. This is a small limitation of a shortcut specifically for terminal and
conversation text.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I open a session that needs recovery and press the shortcut for larger text. Nothing changes, so I press it again. When
I return to work, every conversation and terminal is larger, including on my other computer.

Whether that happens depends on whether a shell tab exists somewhere out of sight. I'd have no reason to expect that
connection.

#### Decision

Make the shortcut work whenever the current pane shows a terminal or conversation, wherever keyboard focus is. Ignore it
on recovery screens and empty panes.

#### Why

The shortcut changes a saved, shared preference. Without visible feedback, I don't know whether it worked or how many
times I changed it.

The recovering session's own shell tabs are enough to cause this. They can be attached before the user ever selects
them, and their hidden flag initially says they're visible.

The session pane already knows which surface it shows. Asking it directly removes the need to infer visibility from the
existence of attached terminals and conversations. It also handles switching between a recovery card and a surviving
shell tab correctly.

#### What the user would still run into

None. Selecting a surviving shell tab makes the shortcut work again.

#### Doubts

None.

#### What changed

A makes a fair point that an accidental size change is reversible. But the user has to discover it first, and the
recovering session's own tabs eliminate one of the unusual conditions A relied on. The consequences are modest enough
that I wouldn't introduce complicated tracking to fix this. The existing pane already has the answer.

Option: B Confidence: confident Limits: none

### Q1: C, first answer

#### As the user

I'm looking at a recovery screen for a stopped session—or an empty pane with no terminal or chat on screen—and I hit the
text-size shortcut by mistake or out of habit. Nothing on screen changes size, so I have no idea anything happened.
Maybe I press it a couple more times wondering why nothing reacted. Later, when I switch back to any terminal or chat,
my font size has silently changed and been saved as my shared preference. Even weirder, this only happens when some
unrelated conversation in the background happens to have unfinished work and an open shell tab; otherwise the same
keypress does nothing.

#### Decision

Fix the underlying check in a follow-up so the text-size shortcut only acts when the session currently on screen
actually has a visible terminal or chat, ignoring shell tabs kept alive in the background just like background chats.

#### Why

Keys should act only on what is visible on screen, and changing a saved preference with zero visual feedback violates
that. Fixing the root cause is tiny and simplifies the design: `MainView` already owns `SessionPane`, which knows what
is mounted on screen versus parked in the background. Today's global weak-reference list (`Terminals` in `text_size.rs`)
is the wrong owner for that question—it needed a special `!view.read(cx).is_hidden()` band-aid for `DirectAgentView` in
#6818 while leaving `AttachedTerminal` unconditionally `true` (and an unshown shell tab starts with `hidden: false`
anyway). Asking `SessionPane` directly whether the mounted session currently shows a terminal or chat fixes the whole
pattern cleanly rather than queueing an obvious few-line bug for later triage.

#### What the user would still run into

None. If a session shows a recovery card with shell tabs sitting in its tab strip, the shortcut won't fire until you
switch to one of those tabs (the header's `−`/`+` buttons remain visible if you want to step the size explicitly).

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q1: C, final answer

#### As the user

I open a recovering session—or an empty pane with no terminal or chat shown—and press the text-size shortcut expecting
to make text bigger, or just by mistake. Nothing on screen changes, so I press it a couple more times. When I return to
a terminal or chat (or another client sharing my preference), the text has jumped several sizes. I would never guess
this happened because either this session had an unshown shell tab sitting in its tab strip or another background
conversation kept a shell tab alive.

#### Decision

Fix the underlying check in a follow-up so the text-size shortcut only acts when the session currently on screen
actually displays a terminal or chat, ignoring both background conversations' shell tabs and unshown shell tabs beside a
recovery card.

#### Why

A's best argument is that the key still does what its name says and is easy to reverse, so even a small fix costs
change, test, and review for a rare two-coincidence case. That premise is narrower than reality: because
`AttachedTerminal::hidden` starts `false` (`attached.rs:476, 734`), any recovering session with its own unshown shell
tab triggers `any_terminal_open` (`text_size.rs:144`) even with no background conversation at all. Repeated silent
presses then mutate a shared helm preference with zero visible feedback. Asking `SessionPane` directly whether the
currently mounted pane shows a terminal or chat is a tiny root-cause fix that removes the fragile global surface scan
(`Terminals`).

#### What the user would still run into

None from this decision. Recovery card text itself still stays at UI size, which is intentional because Farhelm has no
interface zoom.

#### Doubts

None.

#### What changed

Held Option B (`confident`, `Limits: none`). Adopted B's verified point that a recovering session's own unshown shell
tab also triggers this bug, which undercuts A's claim that it requires two rare conditions at once.

Option: B Confidence: confident Limits: none

### Q2: A, first answer

#### As the user

I move between a few agent chats all day. Going back is now immediate, and replies that arrived meanwhile are already
there. That is what I wanted.

If I copy a file's contents in a chat and switch away, the copy finishes. I asked for it, so that is better than having
it cancelled. If I copy something else inside Farhelm first, the newer copy wins.

#### Decision

Nothing else needs to happen.

#### Why

I read the plan, its report, the changed rules and the code that decides what stays attached. Leaving the five never
stops an agent. Unfinished work stays protected outside the five. Deleted, replaced and recovered sessions are released.
Returning to the oldest of the five drops nothing.

Letting a file copy finish after a switch matches the reviewed decision that downloads should finish in the background.
The maintainer chose the number five and chose to skip benchmarks.

#### What the user would still run into

- A slow file copy can replace something I copied in another app in the meantime. Farhelm only tracks copies made inside
  itself. Avoiding this would mean checking whether the clipboard changed before writing. It takes a slow copy and bad
  timing, and I can copy again.
- A file copy started in a shell tab is cancelled when I switch, while one started in the chat continues. A notice says
  so. Removing the difference means letting copies outlive their tab.
- Uploads differ in a similar way between chats and terminals. That already waits in the review queue.

#### Doubts

The guide still says `/clear` discards waiting prompts, and the landing report says nothing tracks that mistake. It is
older than this change and harmless, but the next docs refresh should correct it.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I copy a file's contents and switch to the session where I want to paste them. I want the copy to finish. If I also
copied something in my editor during those few seconds, I'd be annoyed to paste the file instead. I would see it at once
and copy again.

#### Decision

Nothing else needs to be scheduled. A copy started in a recent chat finishes after I switch away. The maintainer should
confirm this, because it departs from an earlier decision.

#### Why

Finishing is what I asked for, and most copies take a moment. The overwrite needs a slow copy and another copy in a
different app in the same few seconds. It can also happen without leaving the chat, by going straight to my editor, and
the written rules already accept that.

B's **Copy now** notice is safer, but it adds a step to the common case, plus a stored result with its own lifetime.

#### What the user would still run into

- A slow copy can replace something copied in another app. Avoiding this needs a check for clipboard changes before
  writing, or B's notice. It is rare and quickly repaired.
- The same copy is cancelled, with a notice, if it started in a terminal. Removing that difference means letting copies
  outlive their terminal. Copying again is quick.

#### Doubts

The file-transfer review on 2026-12-25 chose to cancel such copies with a notice, partly to avoid late overwrites. The
maintainer's comments on that review didn't object. The plan that followed also declined to finish copies in the
background, because it would widen this gap. Keeping five chats attached now does so as a side effect, and nobody
decided that on its own merits.

#### What changed

I said this matched the reviewed decision that downloads finish in the background. That was wrong: the same area has a
separate decision about clipboard copies, and it went the other way. B's concern is therefore better founded than I
allowed. I still prefer finishing the copy, but I'm no longer confident.

Option: A Confidence: unsure Limits: small

### Q2: B, first answer

#### As the user

I start copying a remote file, switch conversations, then copy a command from my editor. I paste into the new
conversation expecting the command. Instead I get the file's contents. Depending on the file and where I'm pasting, that
could be embarrassing or much worse.

I also want to be able to start a copy and switch straight to where I intend to paste it.

#### Decision

Keep the five recent conversations. Give file-contents copies one consistent rule across conversations and terminals. If
I leave the source while a copy is pending, let it finish and offer **Copy now** in a notice, without automatically
replacing my clipboard.

#### Why

Whether a copy writes the clipboard should be independent of how many conversations I've visited or whether a message is
still sending.

Farhelm already prevents a late copy from overwriting a newer copy made inside Farhelm. It cannot currently detect
copies made in other applications. The previous file-transfer plan explicitly recognized this risk, and keeping ordinary
conversations attached broadens it considerably.

Keep one pending result, subject to the existing size limit, and discard it on dismissal, a newer Farhelm copy, or the
end of the UI session. Name the file and source in the notice. Report failures there too. This costs more than
cancelling on departure, but preserves the ordinary copy-and-switch workflow without making a late clipboard write a
surprise.

#### What the user would still run into

A slow copy needs one extra action after switching away. Avoiding that safely would require reliably detecting
intervening clipboard changes across applications. The extra action seems a small price for predictable pasting.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

I copy a remote file and switch to another conversation to paste it. I want the copy to finish. If I copy a command from
my editor while waiting, though, I expect my next paste to give me that command. Pasting the remote file into the wrong
conversation could disclose its contents.

#### Decision

Keep the five recent conversations and let pending copies finish across session switches. Protect newer clipboard
contents from other applications too. Where Farhelm cannot establish that the clipboard is unchanged, offer **Copy now**
in a completion notice after departure.

#### Why

A download produces a separate file. A clipboard write replaces something the user may already be relying on. Those
deserve different treatment.

Farhelm already handles newer copies inside the app correctly. Prefer a clipboard change indicator where the platform
provides a reliable one, without reading the clipboard's contents. Otherwise keep one bounded result available for an
explicit copy, with the filename and source, until dismissed, superseded or disconnected.

Apply the same rule to chats and terminals. Whether an unrelated prompt is awaiting delivery should have no bearing on
clipboard behavior.

#### What the user would still run into

Where clipboard changes cannot reliably be detected, switching away before completion costs an extra action. This is
avoidable with sufficiently reliable platform support. The extra action affects slow copies that outlast the switch and
could bother someone routinely copying between sessions.

#### Doubts

I haven't established how consistently Farhelm's supported platforms can detect intervening clipboard changes without
introducing substantial complexity.

#### What changed

A and C persuaded me that requiring another click on every departed copy would unnecessarily penalize the intended
workflow. I still disagree that overwriting another application's newer copy is fundamental or adequately addressed by
copying again. The user might discover the substitution only after pasting.

Option: B Confidence: unsure Limits: avoidable

### Q2: C, first answer

#### As the user

I switch back and forth among my active conversations and they appear right away with new replies already there, without
replaying the transcript. Switching to a terminal doesn't evict my recent chats, and opening a sixth drops the oldest
without stopping the agent. If I start copying a file's contents in one of my recent chats and switch away, it still
finishes unless I copy something else in Farhelm (which cancels the older copy so my newer one wins) or visit five other
chats (which cancels it with a notice).

#### Decision

Nothing else needs to happen for this change beyond Q1.

#### Why

The implementation in #6818 handles visit order, protection handoff, unavailable hosts, late rows, filtered versus
proven removal, and reset/displacement cleanly, and the maintainer already settled on a limit of five without
benchmarking. Letting a file-contents copy finish while its chat remains among the five is better than cancelling work
the user asked for, because `R-1JGRX` already cancels it on any newer clipboard write inside Farhelm and `R-NY7J3` posts
a notice if eviction cancels it. The two older guide mistakes on `work-in-a-session.mdx` are unrelated to this change
and belong to a docs refresh.

#### What the user would still run into

- A slow file-contents copy started in one of the five recent chats can overwrite something copied in another app if it
  finishes after you switch away. This is fundamental: Farhelm does not monitor other apps' clipboard writes, which is
  already true if you switch apps without leaving the chat.
- A copy or upload started in a recent chat survives switching away while among the five, whereas one started in a
  terminal session or a shell tab cancels immediately on switch. Moving transfer ownership out of the view would avoid
  that (uploads are already in the review queue; for copies this is small because copies are brief and cancellations
  post a notice).
- Memory use is bounded by five conversations rather than by transcript size (avoidable with a byte budget, but
  explicitly deferred by the maintainer as small for now).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I switch among my five recent conversations and they appear immediately with new replies already there. When I click to
copy a remote file's contents in a recent chat and switch straight to another conversation to paste it, the copy
finishes and my paste works right away. If I copy something else inside Farhelm before it finishes, Farhelm cancels the
older copy so my newer copy wins; if the chat drops out of the five, Farhelm cancels it and tells me.

#### Decision

Nothing else needs to happen for this change beyond Q1.

#### Why

B's strongest argument is that keeping five chats attached widens the window where a slow remote copy can overwrite
something you copied in another app, and creates an asymmetry between recent chats and terminals. Changing departed
copies to require clicking **Copy now** in a notice, however, breaks the much more common power-user flow: clicking Copy
in chat A, switching to chat B, and pressing Paste would paste stale clipboard contents until you notice and click
**Copy now**. Meanwhile, the cross-app overwrite window already exists whenever you switch apps without leaving the chat
(`R-1JGRX`), every copy inside Farhelm already cancels an earlier file copy, and holding file payloads in window-level
notices adds meaningful new state right after `R-NY7J3` was settled.

#### What the user would still run into

- A slow file-contents copy in a recent chat can still overwrite something copied in another app if it finishes after
  you switch away (fundamental without cross-app clipboard monitoring, already true when switching apps from the active
  chat).
- Copies and uploads survive switching away from a recent chat while among the five, whereas terminal and shell-tab
  copies/uploads cancel on switch (avoidable by moving transfer ownership out of views; uploads are already in the
  review queue, and for copies this is small since cancellations post a clear notice).
- Memory scales across up to five attached transcripts without a byte cap (small, explicitly deferred by the
  maintainer).

#### Doubts

None.

#### What changed

Held Option A (`confident`, `Limits: small`). B's **Copy now** proposal would solve the cross-app overwrite risk and
chat-vs-terminal asymmetry, but at the cost of degrading the ordinary copy-and-switch-to-paste workflow and adding
payload-holding notice machinery for a risk that already exists without switching sessions.

Option: A Confidence: confident Limits: small
