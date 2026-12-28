# Which upload results should be visible after a disconnect?

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of name-interrupted-uploads
- Commit: 8f7cccd6c04df585b25d59d866ff18f6f9befc27
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: disagree 2026-12-28

## The question

Which upload results should be visible after a disconnect?

## As the user

You drop a batch of files, switch sessions and lose the connection. The last filenames can push the status of the file
that was sending out of sight. You can’t tell which files to add again.

## Decision

**Change — put both upload outcomes in view (confident).** Today a long list or a later connection notice can hide an
outcome. Show counts for files that may have arrived and files never sent together when a batch is interrupted. Long
lists and several affected sessions can still require scrolling.

**Change — start at the first new notice (tentative).** Today the last notice can take priority. Start at the first new
one, even on reconnect. A later connection warning can then start out of view. Keeping it visible too would take a
different layout.

**Change — explain what reached your message (confident).** Today “may or may not have arrived” leaves you guessing. Say
that no attachment or terminal path was added. Add it again manually. A second copy may remain on the host. Tracking
transfers to prevent duplicates would add substantial complexity. Matching filenames can still be hard to distinguish.

## Why

You need the status before deciding what to retry. Usually only one file per queue is in progress, so its name and the
next heading may fit even in a short window. Check that with long names.

## Where the members differed

A initially favored leaving it alone. All agreed on both outcomes and adopted B’s wording advice. A and C’s ‘other’
answers favor scrolling to the first notice. B would also reserve room for the connection warning because even one name
can wrap.

## Members' answers

### Q3: A, first answer

#### As the user

I drop a large batch of files into a session, switch to another, and the connection breaks. When it returns, I want to
know what to send again. With a handful of files, everything fits on screen. With a huge batch or a tiny window, I might
see only names at first and have to scroll up. That is a brief annoyance.

#### Decision

Leave it as it is.

#### Why

It takes three things at once: a very long list, leaving the session, and an interruption. The notices can use half the
window at full width. By my estimate, an ordinary window fits dozens of long filenames before anything is hidden, and a
chat message holds at most 32 files.

Farhelm sends one file at a time per queue, so the "may have arrived" notice usually names a single file. The tall one
lists files that were never sent, which are safe to retry. Missing the first notice would at worst mean uploading one
file twice.

Reserving room for each group's status would add layout rules for a rare case, and could work against the request to
show every name.

#### What the user would still run into

With a very long list, the delivery status can start out of view. Nothing fundamental requires this. A cheaper fix than
B is to open the area at the first new notice instead of the last, which is a small change plus tests. A typical user is
unlikely to reach this, and scrolling shows everything.

#### Doubts

My size estimate comes from the text size and layout, not a measurement. People who often use tiny windows would see it
sooner.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

My connection drops while files are uploading in a session I'm not viewing. When it returns, I want to see straight away
that one file may have arrived and the rest were never sent. I can scroll for the names. Finding only trailing
filenames, with no hint that something is above, would mislead me.

#### Decision

When an interruption is reported, both outcomes and their counts must be in view on arrival, even if a connection notice
follows. Do this by opening the notice area at the first new notice, as a small fix now. Don't redesign the banners.

#### Why

B and C are right about what the user needs. We differ only on what it takes.

The "may have arrived" group comes first, and each queue sends one file at a time, so that group normally takes a line
or two. The "never sent" group starts directly below with its own count and status, before its names. Starting at the
top therefore shows both, however long the second list is. That includes terminal batches of any size. A later
connection notice no longer moves the view.

This changes where the area scrolls, one rule and a few tests. Separate scrolling lists inside each banner would add
nested scrolling, keyboard stops and new layout limits. The extra benefit is confined to rarer combinations.

Test one uncertain file with a long name, a very long unsent list and a following connection notice, at the smallest
window size.

#### What the user would still run into

- After a very long list, the connection notice starts out of view below. Removing this takes the banner redesign. The
  user has already seen the reconnecting screen, and the upload notices give the more specific news.
- If several sessions had long batches interrupted together, the later sessions' outcomes need scrolling. The redesign
  would help here too, but it takes several large background uploads at once.
- Reading a very long list takes scrolling. That is necessary in a finite window.

Nothing fundamental requires the first two, but a typical user is unlikely to meet them or be bothered.

#### Doubts

I read the code but measured nothing. If the smallest-window test can't show both outcomes, C's bounded lists are the
right next step.

#### What changed

I now state the requirement as B does: both outcomes visible on arrival, because scrolling alone doesn't reveal that a
second outcome exists. My fix stays the same. C's best argument is that a tall first banner would hide the second. For
one session, that would need many uploads in progress at once, and a queue sends only one at a time.

Option: other Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I drop a batch of files into a remote session and switch to another task. Farhelm reconnects. I see a long list of
filenames and a connection warning, or a notice saying several uploads never started.

I'd reasonably assume that explains the whole batch. I might retry everything without realizing that some files could
already be on the host.

#### Decision

Plan a focused desktop change now. Show the counts and delivery status of both groups together when an interruption is
reported, keeping them visible when the connection notice arrives. Give the filenames the remaining space.

#### Why

Whether I should retry is the first question the notification needs to answer. The two outcomes call for different
decisions. A list that hides one of them can actively mislead me.

The desktop already separates the groups correctly. The shared banner area scrolls to the latest interrupted upload, or
to the bottom when a different notice arrives. Changing which single banner gets priority would merely move the problem.

This is moderate layout work. Keep the half-window limit, independent dismissal and keyboard scrolling. Test both groups
together, a subsequent connection notice, long names, resizing and dismissal without moving focus.

#### What the user would still run into

Long lists still require scrolling. With many affected sessions, even their summaries may exceed the available room.
Keep an obvious indication of additional groups and make each outcome visible with its names. A finite window requires
some prioritization.

The outcome of an upload interrupted before acknowledgement can remain unknown.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: B, final answer

#### As the user

I return after a disconnect and see that some files never started uploading. Before retrying, I want to know whether any
others might already have arrived. I shouldn't have to discover that distinction by scrolling in the right direction.

#### Decision

Plan a small desktop follow-up. Show both delivery counts and outcomes together for an interrupted batch, alongside any
subsequent connection warning. Give filenames the remaining space, with every name reachable by scrolling.

#### Why

The in-progress group ordinarily contains one file, which makes starting at the first notice a reasonable improvement.
But even one filename or session title can wrap, and a long queued list can push the connection warning out of sight.

The product requirement should be that filenames give way before delivery information. A compact summary above the names
could achieve that without separate scrolling controls for every banner. Preserve independent dismissal, keyboard access
and the half-window limit.

This is moderate layout work. I wouldn't require a general redesign of unrelated notices or guarantee that arbitrary
numbers of simultaneous interruptions fit.

#### What the user would still run into

Long filename lists require scrolling. When several sessions have interrupted uploads, even their summaries may exceed
the available space. A finite window requires prioritization. Make additional groups discoverable and keep each outcome
associated with its filenames.

#### Doubts

None.

#### What changed

A's observation about one active upload per queue persuaded me to narrow the layout requirement. I wouldn't prescribe
C's nested scrolling design. I still favor B because changing the initial scroll position alone leaves important
information dependent on filename length and notice order. Neither proposed size estimate has been measured.

Option: B Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

I drop 15 files into a session and switch away, or my connection drops while they upload. One file was already in flight
(it may or may not have arrived, so I must check before retrying) and 14 were still queued (never sent). Today, when the
second tall banner arrives—or when the disconnect banner arrives right after—the notice area scrolls to the bottom,
hiding the first banner completely or showing only the last few filenames with no count, session name, or delivery
status in sight. I could miss an uncertain file or retry blindly without realizing I need to scroll up. I want to see
the delivery status for every group right away.

#### Decision

Plan a small follow-up that keeps each interrupted-upload banner's delivery status and Dismiss button visible when
multiple notices arrive together (including after a disconnect), giving long filename lists a bounded scrollable area
inside their banner.

#### Why

This is not an obscure edge case: `post_window_uploads` always posts the uncertain (`sent`) group before the queued
(`unsent`) group, and `session.rs` deterministically posts `Notice::ConnectionLost` right after retiring uploads on
reconnect. Because `main_view.rs::notice_banners` special-cases only `posted.last()` being an `InterruptedUpload` and
lets one banner's inline filename list grow taller than the entire half-window notice stack, both common paths hide the
delivery outcome.

Giving each interrupted-upload banner a fixed summary line (count, outcome, session) above a compact scrollable filename
list—still inside the half-window stack—fixes the root cause so `sent`, `unsent`, and `ConnectionLost` all fit in view
even at minimum window height, and lets us drop the fragile last-item scroll special case. Because this touches banner
structure, keyboard scrolling, accessible text, goldens, and `R-PNXHJ`/`R-DYVZK`, it merits one small GUI-only plan
rather than an ad-hoc edit.

#### What the user would still run into

- Very long filename lists require scrolling within their banner to read later names; necessary to keep delivery
  outcomes and the workspace visible together.
- If many unrelated notices pile up, older ones still scroll off the top of the half-window notice area; necessary so
  notices cannot crowd out the terminal or chat.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: C, final answer

#### As the user

I drop a batch of files into a session, switch away, and the connection drops and reconnects. One file was already
sending (so I must check before retrying) and the rest never left the queue (safe to retry). Today, because the notice
area jumps to the bottom of the newest banner, I can miss the uncertain file sitting above a tall queued list—or see
only trailing filenames above the reconnect warning with no delivery status in sight. I want the notice area to open
right at the start of the new notices so I immediately see both delivery outcomes.

#### Decision

Scroll the notice area to the top of the first new notice when one or more notices arrive, rather than jumping to the
bottom of the last one. Do this as a small fix now without redesigning banners into nested scrolling boxes.

#### Why

Checking `terminal/attachments.rs` confirms each upload queue runs one file at a time (`self.running`), so the uncertain
(`sent`) banner normally names a single file (1–2 lines) and is posted directly before the queued (`unsent`) banner.
Opening at the top of the first new notice (`scroll.scroll_to_top_of_item(first_new)` in `main_view.rs`) puts the
uncertain banner at the top and the queued banner's count and delivery status right beneath it, even when
`Notice::ConnectionLost` follows—while deleting the fragile `posted.last()` special case.

One implementation detail matters: `main_view.rs:453` currently clears `drawn_banner_sequence = None` while
disconnected, which would treat old banners as new on reconnect. Keeping the last seen sequence across disconnects (with
a separate rebuilt flag falling back to the latest notice when nothing new arrived) handles reconnects cleanly in ~15
lines plus tests and a short update to `R-PNXHJ`. By contrast, putting scrollable filename lists inside an
already-scrolling banner stack adds nested mouse-wheel traps, extra keyboard stops, and layout complexity for rare
multi-session overflow.

#### What the user would still run into

- After a very long interrupted list, the reconnect notice—or a second session's banners if several sessions had huge
  batches cut off together—can start below the fold until you scroll down. Avoidable via bounded per-banner scrollers,
  but small because you already saw the reconnecting screen and simultaneous huge multi-session interruptions are rare.

#### Doubts

None.

#### What changed

Moved from Option B to `other`, persuaded by Member A's simpler scope. Verifying `attachments.rs` confirmed the
uncertain group is normally one file per queue, so scrolling to the top of the first new notice (while preserving the
last seen sequence across disconnects) shows both delivery outcomes immediately without introducing nested vertical
scroll regions.

Option: other Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

My upload was cut off and I need to know which files to send again. Now I see every name, with files that may have
arrived kept apart from files that never left. I check the first group on the host and drop the rest in again.

#### Decision

No other work.

#### Why

The old message named three files and counted the rest, which left me guessing. That is fixed. The two scrolling cases
are covered in Q3 and aren't worth a follow-up.

A Retry button would save me from finding the files again, but nobody has asked for it. It would also need to keep the
files' locations and pasted content after the session view is gone. I wouldn't start that without signs that
interruptions are common.

#### What the user would still run into

- I have to find and drop the files again myself. Nothing fundamental requires this. Removing it means building Retry.
  Interrupted background batches should be uncommon, and the original files are still on my computer.
- For a file that was being sent, Farhelm can't say whether it arrived. That is necessary, because the connection broke
  before the host answered.

#### Doubts

A pasted screenshot appears under a generated name, so I may not recognize it, and I can only paste it again if the
clipboard still holds it. That predates this change and should be rare, since pasted images are usually small and upload
quickly.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

Farhelm says a file may or may not have arrived. What I need to know is whether my message has it. It doesn't, so I have
to add the file again whatever happened on the host.

#### Decision

Reword the uncertain notice: the file wasn't attached, the host may already have a copy, and adding it again is fine but
may leave a second copy. Ship it with Q3.

#### Why

The file goes to the session's private attachments folder, so "check the destination" isn't useful advice. The message
shown inside an open session already says that no path was inserted. The banner leaves that out.

This is a wording and test change. The words must suit both terminals, which insert a path, and chats, which attach a
file. Automatic retry or reconciling with the host isn't worth building.

#### What the user would still run into

- Farhelm can't say whether the file reached the host. That is necessary, because the connection ended before an answer.
- Adding it again can leave an unused copy until the session is deleted. Preventing that would mean tracking each
  transfer on the host. It is harmless to most people.
- Two files with the same name look alike in the list. Showing folders would fix it, but this should be uncommon.

#### Doubts

None.

#### What changed

B changed my mind. I had said I would check the first group on the host, but an ordinary user can't easily do that, and
it wouldn't get the file into the message anyway. The missing fact is that nothing was attached.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I see that an upload might have arrived. I know the filename I dropped, but I don't know whether Farhelm attached it to
my message, whether the agent can see it or what happens if I drop it again.

The instruction to check the destination is less helpful when the destination is a private attachments folder and I
never received the uploaded path.

#### Decision

Add a short explanation to the uncertain-delivery notice that Farhelm couldn't insert or attach the file and retrying
may create another copy. Keep the separate list of files that never started.

#### Why

There are two outcomes I care about. The host may have received my file, and my request may still need that file
attached.

Farhelm can distinguish those facts. An interrupted upload can finish publishing on the host without returning its path.
A subsequent upload can create another copy under a different name. Ordinary upload failures already explain whether
anything reached the draft or terminal.

This is a small wording and test change alongside Q3. I wouldn't add automatic retries or a system for reconciling
uploads with the host.

#### What the user would still run into

Two files from different folders can have the same displayed name. Repeating the name preserves the count and order, but
doesn't distinguish their origins. Showing enough of the source folders to distinguish collisions would require carrying
that information into the notice. This matters mainly when someone uploads same-named files from different folders and
the interruption splits them across outcomes.

A lost acknowledgement still leaves delivery uncertain. Confirming it later would require tracking individual transfers
on the host.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: B, final answer

#### As the user

Farhelm says my upload might have arrived. Does that mean my agent received the file? Should I attach it again? I cannot
check the exact destination if Farhelm never showed me its path.

#### Decision

Add a short explanation that an uncertain upload didn't supply a path to the terminal or an attachment to the draft, and
retrying may create another copy. Include this wording with Q3.

#### Why

The host can finish storing a file after the desktop stops waiting. Farhelm knows whether it received the path and
passed it along, even when it cannot establish whether the host kept a copy.

Ordinary upload failure messages already distinguish these outcomes. The grouped interruption notice should do likewise.
This is a small wording and test change. It doesn't require automatic retries, retained file contents or a new
delivery-tracking system.

#### What the user would still run into

The host's actual delivery outcome can remain unknown without a later reconciliation mechanism. Retrying can therefore
create another copy.

Repeated filenames from different folders can still be difficult to distinguish. Carrying enough source-folder
information to distinguish those collisions would address it. The combination of same-named files and an interruption
splitting their outcomes makes this a small limitation.

#### Doubts

None.

#### What changed

A and C agree that uncertainty remains. Their answers assume the user can translate that into a safe next action. The
missing path is precisely why I would explain what happened to the attachment separately. I still wouldn't build Retry.

Option: B Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

When background uploads are interrupted, Farhelm now lists every affected filename in order—including repeated
names—grouped separately for files that were already sending (check before retrying) and files that never left the
queue. Each occurrence can be dismissed on its own, even across a reconnect. Once Q3 keeps each group's delivery status
in view alongside other notices, I have everything I need to decide what to retry safely.

#### Decision

No other work is needed beyond Q3.

#### Why

The landed change removes the three-file cutoff cleanly, isolates every filename as untrusted host text, preserves
independent dismissal across resets, and updates `CONTRACT/attachments.md` (`R-DYVZK`) and the changelog fragment.
Inline interrupted uploads in a visible terminal or chat already list every file individually in the bounded scrollable
attachment strip. The only remaining user-visible problems from the report are the two scroll-visibility issues
addressed by Q3; the three pre-existing Clippy warnings are unrelated.

#### What the user would still run into

- For uploads already in flight when cut off, Farhelm still cannot confirm whether the file arrived, and retrying can
  create a second copy. This is necessary because the connection ended before acknowledgement.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### Q4: C, final answer

#### As the user

A background upload is interrupted and the banner says the file "may or may not have arrived." I'm left wondering
whether it actually got attached to my prompt or typed into my terminal, and what happens if I drop it again. I can't
easily inspect a private attachments folder when Farhelm never gave me a path. I want the notice to tell me plainly that
nothing was added to my session and that uploading again could leave a duplicate copy on the host.

#### Decision

Alongside Q3, tighten the uncertain-delivery banner wording so it states that the interrupted files were neither
attached nor inserted, even though they may have reached the host, and that retrying may create another copy. Do not add
a Retry button or transfer reconciliation.

#### Why

Two separate facts matter to the user: whether the file reached their prompt/terminal (definitely no—interruption
happened before a path returned) and whether it may already sit on the host (unknown, and `R-Z73JE` means retrying can
create a second copy under another name). The inline terminal strip (`INTERRUPTED_UNKNOWN_TEXT` in
`terminal/attachments.rs`) already says "no path was inserted", while `InterruptedUploads::sentence` (`notices.rs`)
omits both points.

Clarifying those two sentences inside `notices.rs` alongside Q3's banner plan costs only a few lines and updates the
same tests and goldens. Adding a Retry button would require retaining local paths or pasted blobs after views close,
which isn't justified without evidence that interruptions are frequent.

#### What the user would still run into

- You still have to drop the files again yourself, and identical filenames from different folders aren't distinguished
  by folder path. Both are avoidable and small.
- Whether an already-sending file reached the host remains genuinely unknown after a cut-off; necessary.

#### Doubts

None.

#### What changed

Moved from Option A to Option B, persuaded by Member B. Checking `notices.rs` against `terminal/attachments.rs`
confirmed the window banner omits what the inline strip already states: nothing was attached/inserted and retrying may
leave a duplicate. Fixing that wording alongside Q3 is nearly free.

Option: B Confidence: confident Limits: small

## Maintainer review

I don't know. I don't see the value right now in spending more effort tweaking this for the rare cases of aborted
uploads. It's just going too far, and I feel like we need to stop at some point and not keep tweaking and fixing and
fixing and fixing until it's very perfect.
