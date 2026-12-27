# Follow-ups after background file-upload changes

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of background-file-uploads
- Commit: 2b379b798c4bb63b18d10fba221fcd8ec303e71d
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Background file uploads were recently added to Farhelm, where sessions run terminals or chats connected to a host:

- **Uploads continue across session and tab switches:** Dropping files, pasting images, or using **Paste via File
  Upload** (which uploads clipboard content as a file) now keeps uploading in order after you switch to another session
  or tab.
- **Away-finished results stay safe:** When a file finishes uploading to a terminal while you are elsewhere, Farhelm
  never types the remote path into the unattended terminal; instead, the path waits in that terminal's upload strip (the
  bar inside a session that tracks attachment progress and results) with a note that you were elsewhere. When an upload
  to a chat finishes while you are elsewhere, Farhelm attaches it to your unsent chat draft (counting toward the
  32-attachment limit).
- **Failures and cut-offs are reported:** An upload that fails while you are out of view, or while the session is dimmed
  because its host is unreachable, posts a dismissible top banner. Deleting a session, replacing it with a fresh one,
  retiring (closing out) a session, losing a tab, having a session fall back to a recovery screen on its main view,
  losing the connection to the host, or quitting Farhelm still cuts off running and waiting uploads.

Three follow-up questions came up afterward:

1. **Three-file cap on grouped interrupted-upload top banners:** Suppose you drop or attach files into a session — in
   one drop, across several separate drops, or across the session's main view and shell tabs — and switch elsewhere
   before they finish. If something interrupts those uploads while you are away (such as deleting, replacing, or
   retiring that session, or losing the connection), Farhelm posts up to two grouped top banners for that session: one
   for files that were already being sent (whose arrival on the host is uncertain) and one for waiting files that never
   started. Because each tab in a session (its main terminal or chat plus any shell tabs) runs its own upload queue at
   the same time, four or more tabs can each have a file being sent at once. Today, whenever either banner holds more
   than three files, it names only the first three and summarizes the rest as "and N more files." Meanwhile,
   interruptions shown inside a session's upload strip, single-file upload failure banners, and Farhelm's written
   product rules all name every file with no three-file cap. Should Farhelm keep the three-file cap on grouped top
   banners and update the written rules to match, remove the cap so grouped top banners name every interrupted file
   (matching the written rules and upload strip), or leave the behavior and written rules out of step?
2. **Copy and Dismiss buttons on terminal upload paths that finished while you were elsewhere:** When a terminal upload
   finishes while you are on another session or tab, its remote path waits in that terminal's upload strip instead of
   being typed into the terminal. Earlier design notes assumed the upload strip was text-only and said those waiting
   paths would have no Copy or Insert buttons. Before this update shipped, the upload strip gained Copy and Dismiss
   buttons for every path shown there instead of typed into the terminal, so away-finished paths now show Copy and
   Dismiss as well (omitting Copy while the terminal is dimmed because its host is unreachable, and still offering no
   Insert button), alongside an open revisit reminder asking whether to keep that choice. Should Farhelm keep Copy and
   Dismiss on terminal paths that finished while you were elsewhere and close the open revisit reminder, or remove Copy
   specifically for away-finished paths?
3. **Anything else needed after these background upload updates:** Beyond items 1 and 2, does anything else left over
   from these updates need a follow-up change or decision?

## As the user

1. I drop several screenshots into a session, then add a couple of logs (or start uploads across the main view and a few
   shell tabs), and switch to another session. Before they finish, the connection drops or the session is deleted. When
   I recover, a top banner names three files followed by "and 5 more files." Because the files came from separate drops
   or tabs — and paths from earlier files that finished uploading in a terminal may have scrolled off screen, making it
   hard to work out what is missing by comparison — I cannot tell from the banner alone which exact files might already
   have arrived and which ones I still need to upload again without guessing or uploading duplicates.
2. I drop a log file or screenshot into a terminal and switch to another session while it uploads. When I come back,
   Farhelm rightly did not type the path into the terminal while I was away, and instead shows the long remote path in
   the upload strip. Because dragging across that strip selects terminal output behind it rather than the strip's text,
   the Copy button is the practical way to grab that exact path, paste it where I want in my command, and click Dismiss
   to clear the notice. Leaving Copy off only because I happened to switch sessions during the upload would look like a
   bug.
3. Two things can still go wrong after uploads moved into the background. First, I accidentally drop a 300 MB recording
   into a remote session on a slow link instead of the screenshot sitting beside it. The upload strip says it is
   attaching with no progress and no Cancel button, and the screenshot I paste next waits behind it. Leaving the session
   used to stop a mistaken upload; now it carries on wherever I go, leaving me with no way to stop it short of deleting
   or replacing the session, closing a shell tab, or quitting Farhelm. Second, on Linux (Wayland), I copy a screenshot
   from another app, paste it into a session (or use **Paste via File Upload**), and switch sessions right away before
   the other app finishes handing over the clipboard data. When I return — perhaps after copying something else in the
   meantime — there is no upload, no path or attachment, and no notice that Farhelm dropped my paste.

## Decision

1. **Remove the three-file cap on grouped interrupted-upload top banners — confident:** Remove the three-file cap in a
   small follow-up so every interrupted file is named in the grouped top banners, separated by whether files were
   already being sent or never started, with the count and outcome stated before the filenames (matching the written
   product rules and the in-session upload strip). Keeping the three-file cap and editing the written rules was turned
   down because interruptions are grouped across separate drops and across a session's tabs, so the hidden names are not
   always an obvious tail of one drop and the cap can even truncate files whose arrival is uncertain when four or more
   tabs upload at once. Uncapping only files that were already being sent while still capping waiting files was turned
   down because waiting files across separate drops or tabs pose the same recovery problem and a single naming rule is
   simpler. Leaving the behavior and written rules out of step was turned down because written rules and behavior must
   agree. Adding an expandable list inside top banners for large batches was turned down because the banner area already
   caps its height at half the window and scrolls, putting the count and outcome first keeps large batches scannable,
   and interrupting a huge batch out of view is rare.
   - _Limits:_
     - Interrupting an unusually large batch (for example, twenty or thirty files) out of view creates a tall banner
       that can temporarily occupy up to half the window and require scrolling until dismissed (avoidable by adding an
       expandable detail list inside the banner; small because the count and outcome come first, ordinary batches are
       small, and one click dismisses it).
     - Farhelm still cannot confirm whether a file that was already being sent arrived on the host (necessary because
       the host never sent a confirmation before the interruption).
2. **Keep Copy and Dismiss on terminal upload paths that finished while you were elsewhere — confident:** Keep Copy and
   Dismiss on waiting terminal paths (omitting Copy while the terminal is dimmed because its host is unreachable,
   keeping automatic typing off, and still offering no Insert button), and close the open revisit reminder. Removing
   Copy specifically for away-finished paths was turned down because it would create an unguessable special case
   compared to every other path shown in the upload strip instead of typed into the terminal, and would force manual
   retyping of long remote paths. Auto-typing the path on return was turned down because the terminal's prompt or
   running program may have changed while you were away. Adding an Insert button was turned down because Copy and Paste
   already works safely in every terminal state without another control. Adding per-path dismissal or persisting strip
   messages across quitting was turned down because a terminal strip normally holds only a few attachments at a time.
   - _Limits:_
     - You still paste the copied path yourself instead of clicking an Insert button or having Farhelm auto-type it on
       return (not auto-typing on return is necessary because the terminal state may have changed; omitting an Insert
       button is avoidable by adding one, and small because Copy and Paste works safely in every state).
     - Copy is omitted while the host is unreachable and the terminal is dimmed (avoidable by keeping Copy enabled while
       dimmed; small because the remote path is of little use until the host comes back, and the button returns then).
     - Dismiss clears every message in that terminal's upload strip at once, so you copy any other needed paths first
       (avoidable by adding per-path dismiss controls; small because a strip normally holds only a few attachments).
     - Nothing outside that session alerts you when an away upload finishes, and quitting Farhelm clears the strip
       (avoidable by posting completion notices or keeping strip messages across launches; small because you need the
       path when you return to the session).
3. **Add upload Cancel and progress, and also handle in-flight Wayland clipboard pastes dropped on session switch —
   tentative (recommendation, 2–1):** Keep the background upload changes and follow up in two parts (nothing else across
   the background upload updates needs follow-up beyond items 1 and 2; quitting still stops uploads immediately, and
   user-guide pages wait for the next routine documentation refresh):
   - **Upload Cancel and progress (all three council members agree):** Update the existing backlog entry on missing
     upload progress and cancellation (which still says leaving the session stops an upload) and turn it into a
     follow-up change that adds per-upload Cancel controls (for running and waiting uploads, letting the rest of the
     queue continue) and shows progress for slow uploads inside the session's upload strip.
   - **In-flight clipboard reads on Linux (Wayland) dropped on session switch (recommended 2–1; one council member
     dissents):** Two of the council's three members recommend also scheduling a small follow-up so that when you paste
     a file or image or use **Paste via File Upload** on Linux (Wayland) and switch sessions before the other app
     finishes handing over the clipboard data, Farhelm either lets the transfer finish for its original session (while
     never typing delayed plain text into an unattended terminal, since an ordinary Paste does not know whether the
     clipboard holds text or a file until the other app finishes handing over the data) or visibly reports that it had
     to abandon the paste instead of dropping it silently. **Dissent (1 council member):** The third council member
     recommends scheduling upload Cancel and progress only and recording the Wayland clipboard case in the backlog of
     user-facing issues for ordinary triage instead of scheduling it now, because it requires Linux (Wayland), a slow
     clipboard handoff, and an immediate session switch, while preserving paste order and safely filtering plain text
     until data arrives adds non-trivial subtlety.
   - Doing nothing was turned down because letting uploads survive session switches removed the only non-destructive
     escape from a mistaken large upload in a main terminal or chat. Adding an app-wide uploads list (like Downloads)
     was turned down because attachments are usually ordinary files such as screenshots and documents, so controls in
     the session's upload strip avoid adding an extra window-wide panel. Delaying Quit or prompting before quitting
     while uploads run was turned down because Farhelm intentionally lets Quit stop uploads immediately without blocking
     exit.
   - _Limits:_
     - Until the Cancel and progress follow-up ships, a mistaken large upload on a slow link cannot be stopped in a main
       terminal or chat without deleting or replacing the session or quitting Farhelm, though a completely stalled
       upload still times out after about a minute (avoidable by shipping the follow-up; temporary until it ships).
     - Even after the Cancel follow-up ships, cancelling an upload requires returning to that session's upload strip
       rather than using a window-wide uploads list (avoidable by adding an app-wide uploads list; small because
       attachments are normally ordinary files).
     - Cancelling a running upload at the last moment can still leave an unused complete copy on the host until the
       session is deleted, and Farhelm should note when arrival is uncertain (necessary because the host may finish
       saving the file before the cancel arrives; small and harmless).
     - Under the dissenting approach (or until the clipboard follow-up ships), on Linux (Wayland) a file or image paste
       or **Paste via File Upload** followed immediately by a session switch can disappear without notice if the other
       app has not finished supplying the clipboard data yet, and copying something else afterward prevents pasting
       again (avoidable by finishing file or image pastes and **Paste via File Upload** for their original session or
       reporting abandonment; small in frequency on fast clipboards, though a silent drop when it occurs).
     - If another application withdraws its clipboard offer before supplying the data, Farhelm cannot recover it
       (necessary because the source application never supplied the data).
     - Quitting Farhelm stops running and waiting uploads without waiting or warning (avoidable only by delaying or
       prompting on Quit, which Farhelm intentionally rejects; small because you chose to quit).
     - User-guide documentation pages wait for the next routine documentation refresh (avoidable by updating docs
       alongside feature changes; small because the app explains the behavior directly).

## Why

1. **Removing the three-file cap on grouped interrupted-upload top banners (Q3):** When an interruption hits uploads
   across separate drops or across multiple tabs of one session while you are elsewhere, the top banner may be the only
   record of which files need to be re-uploaded (earlier terminal paths can scroll away). In the code, `SessionUploads`
   runs uploads sequentially per tab keyed by `UploadTarget { session, tab }`
   (`crates/gui/farhelm-gui/src/terminal/attachments.rs`), while connection resets (`SessionUploads::retire`) and
   session deletion or replacement append every tab's interrupted files into one `Carried` entry per session.
   `post_window_uploads` partitions that session's list by `sent` and posts up to two `InterruptedUploads` banners, and
   `InterruptedUploads::sentence` (`crates/gui/farhelm-gui/src/notices.rs`) applies `NAMED_FILES = 3` to both
   `sent == true` and `sent == false`. That means the cap can hide not only waiting files across multiple drops or tabs
   but also uncertain-outcome (`sent == true`) files when four or more tabs upload at once. Meanwhile, the top banner
   stack in `crates/gui/farhelm-gui/src/main_view.rs` already bounds its height at
   `.max_h(relative(0.5)).overflow_y_scroll()`, so listing every filename cannot crush the workspace off-screen. Putting
   the count and outcome before the filenames keeps large batches scannable, simplifies `InterruptedUploads::sentence`
   with no new UI controls, and brings the code into line with `R-DYVZK`, `R-6YTCT`, `R-2N7QS`, and `R-EYM56` (as well
   as the upload strip and single-file failure banners).
2. **Keeping Copy and Dismiss on away-finished terminal upload paths (Q4):** Switching away while an upload finishes is
   now ordinary behavior, and dragging over the upload strip selects terminal output underneath rather than the strip's
   text, so Copy is the only practical way to grab a long remote path without retyping it while preserving the safety
   guarantee that Farhelm never types into an unattended terminal. The original plan's "no Copy or Insert buttons" note
   was written when the upload strip was text-only and meant to reuse the strip unchanged. Once the strip gained Copy
   and Dismiss for every untyped path (`R-FSQB0`, `R-QGTVP`), keeping them on away-finished paths
   (`Attachments::deliver` / `not_typed` with `LANDED_WHILE_AWAY` in
   `crates/gui/farhelm-gui/src/terminal/attachments.rs`, omitting Copy while dimmed and offering no Insert button)
   requires zero code changes, preserves the path across later uploads and session switches, avoids an unguessable
   special case, and closes the `TODO.md` "Plan decisions to revisit" entry.
3. **Upload Cancel and progress, plus Linux/Wayland async clipboard reads (Q5):**
   - **Cancel and progress (unanimous):** Letting uploads survive session switches removed the only non-destructive way
     to abort a mistaken large upload in a main terminal or chat (leaving only deleting/replacing the session, closing a
     shell tab, quitting Farhelm, or waiting ~60s for a completely stalled transfer to time out) — mirroring why
     background downloads led directly to download progress and Cancel.
     `review_feedback_queue/upload-has-no-progress-or-cancel.md` already tracks this, notes that the lower layers
     already support aborting uploads and counting bytes, and is now factually stale where it says _"The only ways out
     are to leave the session, close the tab or quit."_ Updating that entry and promoting it into a follow-up plan
     concentrates the work in the upload strip (individual Cancel for running and queued items without dropping the rest
     of the queue, progress for slow uploads, and an uncertain-outcome note on late cancels).
   - **Wayland async clipboard reads (2–1 split):** Both `AttachedTerminal::start_paste`
     (`crates/gui/farhelm-gui/src/terminal/attached.rs`) and `DirectAgentView` (`self.paste` in
     `crates/gui/farhelm-gui/src/direct_agent/view.rs`) own the `cx.read_from_clipboard_payload_async()` task on the
     view itself, so switching sessions drops the view and cancels any pending read silently before the attachment ever
     reaches `Attachments`. Platform inspection narrows the real delay to Linux/Wayland: on macOS
     (`vendor/gpui_platform_macos/src/platform.rs`), `read_from_clipboard_payload_async()` reads the pasteboard
     synchronously and returns `Task::ready(...)` (waiting at most a foreground executor tick or behind an earlier paste
     task); on Linux/Wayland (`vendor/gpui_platform_linux/src/linux/wayland/client.rs`), it genuinely reads
     asynchronously over a Wayland pipe on the background executor while checking `keyboard_focused_window.is_some()`,
     which remains true across in-app session switches. The silent drop is therefore Farhelm's own view-teardown
     cancellation on a supported platform rather than an OS clipboard failure (`R-3FK26`). Two members recommend a small
     companion follow-up to either keep attachment-capable reads alive under the UI session (preserving destination and
     ordering while still dropping ordinary delayed text so nothing types into an unattended terminal) or visibly report
     abandonment; the dissenting member notes that preserving ordering while filtering paste types whose kind is unknown
     until bytes arrive adds non-trivial subtlety for a narrow Wayland timing window, and prefers recording it in
     `review_feedback_queue/` for ordinary triage instead.
   - **Rest of `#6875`:** No other gaps remain. Quit stopping uploads immediately is intentional (`R-WP6AH`, `R-W5BYY`);
     website docs pages (`work-in-a-session.mdx`, `antigravity.md`) belong to the dedicated docs refresh
     (`releasing/changelog.d/background-uploads.md` is already committed); and `#6875` touched no macOS-specific code,
     so no manual Mac test is warranted.

## Where the members differed

- **Correction to `scripts/product-council.ts`'s comparison on Q5:** Because the script compares option letters only, it
  misreported Q5 in both Round 1 and Round 3. In Round 1, it grouped Members A and B as a majority for Option `B` even
  though they named completely different follow-ups (A proposed upload Cancel and progress; B proposed in-flight async
  clipboard reads dropped on session switch), while Member C picked Option `A`. In Round 3, the script reported
  `agreed, all confident` because all three picked Option `B` with `Confidence: confident` and `Limits: small`. Reading
  their actual decisions shows unanimity on part 1 (upload Cancel and progress) and a **2–1 split** on part 2 (B and C
  recommend also filing a small follow-up for Wayland async clipboard reads; A recommends planning Cancel and progress
  only and recording the Wayland clipboard case in `review_feedback_queue/` for ordinary triage). Q5 — and therefore the
  record's top-level `Outcome` — is `tentative`, not `confident`.
- **Q3 (three-file cap on grouped interrupted-upload top banners):** In Round 1, Members A and C picked Option A (keep
  the three-file cap and update the written rules), both relying on the brief's inaccurate premise that at most one file
  can be in flight per session so the cap only ever summarizes unsent queued files. Member B picked Option B (name every
  interrupted file, grouped by sent/unsent with outcome and count first) after verifying in the code that uploads run
  one at a time per tab (`UploadTarget { session, tab }`), interruptions are grouped across tabs of a session,
  `NAMED_FILES = 3` applies to both sent and unsent banners, and `main_view.rs` already caps the banner stack at half
  the window with scrolling. After the chair verified those code facts for Round 2, Member C moved from A to B with
  confidence; Member A held Option A, arguing that four simultaneous in-flight tabs in one session is rare and long
  lists can still take up to half the window (while noting under Doubts that dropping the cap for uncertain
  `sent == true` files alone would be cheap). In Round 3, Member A moved from A to B with confidence once the count and
  outcome come before the filenames (answering the "wall of names" objection and recognizing that comparing against what
  arrived is unreliable in terminals or across multiple drops). The best argument against is that interrupting an
  unusually large batch out of view can temporarily occupy up to half the window and require scrolling until dismissed,
  whereas four simultaneous in-flight tabs are rare.
- **Q4 (Copy and Dismiss buttons on away-finished terminal upload paths):** All three members agreed from the start in
  Round 1 with confidence on Option A (keep Copy and Dismiss, omit Copy while dimmed, keep no Insert button, and close
  the `TODO.md` revisit entry). The best argument against is that you still paste the copied path yourself instead of
  using an Insert button, and Dismiss clears every message in the strip at once.
- **Q5 (anything else needed after `background-file-uploads`):** In Round 1, Member A picked Option B for upload Cancel
  and progress (updating and promoting `review_feedback_queue/upload-has-no-progress-or-cancel.md`), Member B picked
  Option B for view-owned async clipboard reads dropped silently on session switch, and Member C picked Option A
  (nothing else needed). After the chair verified both findings in the code for Round 2, Member B added A's Cancel and
  progress item alongside its clipboard item, and Member C moved from A to B adopting both items; Member A held to
  Cancel and progress only, pointing out that macOS reads the clipboard synchronously and that carrying an unresolved
  paste across session switches adds ordering and plain-text-filtering complexity. For Round 3, the chair verified that
  macOS uses synchronous `Task::ready(...)` while Linux/Wayland reads asynchronously over a pipe with
  `keyboard_focused_window.is_some()` remaining true across in-app switches. All three then agreed on updating and
  promoting upload Cancel and progress. On the Wayland clipboard item, Members B and C held to filing a small follow-up
  (preserving attachment-capable reads across switches or visibly reporting abandonment, noting that visibly reporting
  abandonment is a low-cost fallback and that copying something else after switching prevents pasting again), while
  Member A moved to recording the clipboard case in `review_feedback_queue/` for ordinary triage without planning it
  now. The best argument against promoting Cancel and progress is that most attachments are small and finish quickly, so
  ordinary triage could handle it; the best argument against planning the Wayland clipboard follow-up now (Member A's
  dissent) is that nobody has measured how often real Wayland clipboard transfers outlast a session switch, so ordinary
  triage avoids spending a plan on subtle paste-ordering and plain-text-filtering logic for an unmeasured edge case.

## Members' answers

### Q3: A, first answer

#### As the user

I drop ten screenshots into a session, move to another one, and the connection drops. One banner names the file that was
being sent. Another says "Attaching b.png, c.png, d.png and 5 more files to Build artifacts was interrupted before they
were sent, so nothing was uploaded." I understand that: the rest of my batch didn't go, so I drop those files again. I
don't want a banner listing every name.

#### Decision

Keep the short banner that names three files and counts the rest. Correct the written rules to say so.

#### Why

The banner tells me what I need: which session, how many files, and that none of them were uploaded. The one file with
an uncertain outcome always gets its own banner with its name. Files go in order, so the unsent ones are the tail of
what I dropped, and the ones that finished are already in the session as paths or attachments. My originals are
untouched.

A long list of names would push the workspace down for little gain. The strip inside a session can list every file
because it's small and scrolls.

The maintainer has said that rules and behavior should always be brought into line, which excludes C. Here the behavior
is the better of the two. This is a small text correction and can ride along with other rule corrections.

#### What the user would still run into

With more than three unsent files, I have to work out the remaining names from what did arrive. Nothing fundamental
requires this. Listing every name, or an expandable banner, would remove it. A typical user would rarely see it and
would simply drop the batch again.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I've dropped files into a few tabs of one session and moved elsewhere when the connection drops. I want to know how many
were interrupted, whether they might have arrived, and which ones they were. If the banner starts with the count and the
outcome, I can stop reading there or go through the names.

#### Decision

Name every interrupted file, in separate banners for files that were sent and files that weren't. Put the count and
outcome before the names.

#### Why

The names are what I need to finish the job, and the banner may be the only place that has them. Paths that were typed
into a terminal earlier may have scrolled away, so comparing with what arrived isn't always easy.

A follow-up is needed in any case, because the written rules and the behavior disagree. Removing the limit makes the
behavior match the rules and the strip inside the session, which already names every file. Failed uploads out of view
aren't limited either, since each gets its own banner.

Long lists stay manageable because the banner area scrolls and never takes more than half the window.

#### What the user would still run into

- A large interrupted batch makes a tall banner until I dismiss it. This is avoidable with an expandable list, but
  small, because it's rare, the important part comes first, and one press removes it.
- Farhelm can't say whether a file that was already being sent arrived. This is necessary, because the confirmation
  never came.

#### Doubts

None.

#### What changed

I moved from A to B. My main objection was a wall of names with the outcome buried at the end, and putting the count and
outcome first answers it. I had also relied on people comparing with what arrived, which is weaker for terminals and for
several separate drops. What's left of my objection is a tall banner in a rare case, and that's better than missing
names in the same rare case.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I attach a selection of screenshots and logs, then lose the connection while working elsewhere. After reconnecting I
need to know which files to attach again. “And 3 more files” leaves me reconstructing the selection, possibly after I've
made several separate drops.

I especially need to distinguish files that definitely never went out from ones that might already have arrived.

#### Decision

Name every interrupted file, grouped by whether it was sent. Put the outcome and file count first so I can understand a
large batch before reading all its names.

#### Why

The names are the information I need to recover. Farhelm already knows them, and the banner may be the only place I can
get them.

The brief understates the problem. Uploads run one at a time **per tab**. The main terminal and several shell tabs can
all have requests outstanding. On reset, `SessionUploads::retire` hands those queues over, and `post_window_uploads`
groups interruptions by session and sent status. The three-name cap applies to both groups. It can therefore hide even a
file whose outcome is uncertain.

The banner stack already wraps and scrolls within half the window. Keeping the existing groups and showing all their
names needs much less machinery than adding an expandable details view.

#### What the user would still run into

A large batch can take scrolling to read. An expandable list could save space, but ordinary screenshot and document
batches should fit reasonably well, and the outcome comes first.

Farhelm still cannot establish whether an unanswered request completed without confirmation from the host.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: B, final answer

#### As the user

I drop several screenshots into a session, then add a couple of logs while the first upload is still running. The
connection drops after I've switched away. I want to know exactly which files I need to attach again, without
reconstructing both selections or uploading duplicates.

#### Decision

Name every interrupted file, grouped by whether it was sent. Give the outcome and count before the filenames.

#### Why

Four simultaneous uploads across tabs are unusual. Four waiting files from multiple drops into one tab are much easier
to imagine. In either case, the banner may be my only record of what I need to retry.

The cap applies to both groups. Removing it only for uncertain uploads would preserve the most important names but still
make me reconstruct which files never went out.

Farhelm already retains every name. The banner stack wraps, scrolls and occupies at most half the window. Removing the
cap gives the existing written rules and both reporting surfaces one consistent behavior.

#### What the user would still run into

A large interrupted batch could temporarily occupy half the window and require scrolling. An expandable list would
reduce that disruption. I wouldn't add that interaction for an event requiring both a large batch and an interruption
while the session is out of view.

Farhelm cannot establish whether an unanswered upload completed without confirmation from the host.

#### Doubts

None.

#### What changed

A's argument persuaded me that four uncertain uploads alone would be a weak reason to change the banners. My decision
still holds because ordinary queued files across separate drops present the same recovery problem, and the existing
scrolling behavior limits the cost of showing their names.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I drop ten screenshots into a session and switch away. Before they finish, the session is deleted or the connection
resets. One top banner names the single file that was already uploading, because I need to know whether it might have
gone through. A second banner tells me the other nine queued files were never sent. Naming the first three plus "and 6
more files" tells me immediately that the batch never started without turning the top of my window into a wall of
filenames.

#### Decision

Keep the three-file cap on grouped top banners for interrupted queued uploads, and update the written rules in a small
follow-up so they describe this cap accurately.

#### Why

Uploads run one at a time, so at most one file is ever in flight (`sent == true`) and `InterruptedUploads::sentence`
always names it in full. The `NAMED_FILES = 3` cap only affects the separate banner for queued files that never started
(`sent == false`), where nothing was uploaded. Unlike the height-capped, scrollable upload strip, top banners in
`main_view.rs` push the workspace down; listing up to 32 chat attachments (or an unbounded terminal drop) without a cap
would flood the top of the window.

Leaving the spec and code out of sync (Option C) contradicts the maintainer's 2026-12-24 ruling that inconsistencies
must be reconciled. Updating `R-DYVZK`, `R-6YTCT`, and `R-2N7QS`/`R-EYM56` is tiny and keeps the right user behavior.

#### What the user would still run into

- If four or more files are queued across separate drops and interrupted out of view, the banner omits the fourth and
  later filenames. Avoidable by listing every filename or adding an expandable detail view; small, because the uncertain
  in-flight file is always named, none of the summarized files were uploaded, and four-plus interrupted queued files out
  of view is uncommon.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I upload files from my main session and shell tabs—or drop several screenshots in two separate batches—and the
connection resets or the session is deleted while I am elsewhere. When I recover, I need to know every file that was
interrupted, especially every in-flight file whose fate is uncertain, without guessing what "and N more files" hid.

#### Decision

Remove the three-file cap on grouped interrupted-upload top banners in a small follow-up so every interrupted file is
named, grouped by whether it was sent or never sent, with the count and outcome stated before the filenames.

#### Why

Uploads run per tab (`UploadTarget { session, tab }`), while `Carried` and `post_window_uploads` group interruptions by
session, so `NAMED_FILES = 3` can truncate even uncertain-outcome (`sent == true`) files when multiple tabs upload at
once. Even for unsent files (`sent == false`), grouping across independent tabs and separate drops means the omitted
names are not necessarily the obvious tail of one drop—and the banner may be the user's only record of them.

The banner region in `main_view.rs` already caps its height at half the window and scrolls
(`.max_h(relative(0.5)).overflow_y_scroll()`), and putting the count and outcome first keeps large batches immediately
scannable. Dropping the cap simplifies `InterruptedUploads::sentence` rather than introducing two naming rules, and
aligns the code with the existing written rules (`R-DYVZK`, `R-6YTCT`, `R-2N7QS`, `R-EYM56`).

#### What the user would still run into

- Interrupting an unusually large batch (e.g., 20–30 files) creates a taller banner that can take up to half the window
  and require scrolling until dismissed. Avoidable with an expandable detail view; small, since the outcome and count
  come first and ordinary attachment batches are small.
- Farhelm still cannot confirm whether an interrupted in-flight upload arrived on the host. Necessary.

#### Doubts

None.

#### What changed

Held Option B. Member A's best point—that four simultaneous in-flight tabs in one session is rare and large lists can
occupy up to half the window—did not change my mind because unsent files can also span separate drops and tabs, dropping
the cap is simpler than a split rule, and the existing half-window scroll cap bounds the layout impact.

Option: B Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I drop a log file into a terminal, switch to another session while it uploads, and come back. The strip says where the
file landed and that the path wasn't inserted because I was elsewhere. I want that path in my prompt, so I press Copy
and paste it. Without Copy I'd have to retype a long path or upload the file again.

#### Decision

Keep Copy and Dismiss on these paths, and remove the "Plan decisions to revisit" entry.

#### Why

This is the ordinary result of switching away during an upload, so it should be easy to finish. Every other path in that
strip that wasn't typed has the same buttons, and leaving Copy out only here would look like a bug.

The plan's "no Copy" wording described a strip that had no buttons yet. It wasn't a judgment that Copy is harmful. Copy
also keeps the important safety property, because nothing goes into a terminal until I put it there. Removing it would
take extra work to make the product worse.

#### What the user would still run into

- Copy is missing while the host is unreachable and the terminal is dimmed. Nothing fundamental requires this, but the
  path is of little use until the host returns, and the button comes back then.
- There's no Insert button, so it takes a copy and a paste. This is avoidable by adding one, but a typical user wouldn't
  be bothered.
- Nothing outside that session says the upload finished. I find out when I return, which is when I need the path.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I drop a file into a terminal, check another session and return. The uploaded file has a long path on the remote
machine. I want to copy that exact path, put it where it belongs in my command, then clear the message.

I'd be surprised if the same message offered Copy when the agent was waiting for an answer but omitted it because I'd
switched tabs.

#### Decision

Keep Copy and Dismiss, with neither control available while the terminal is dimmed. Keep automatic insertion off for
paths that finished while I was away, and close the revisit TODO.

#### Why

The reason Farhelm withheld the path makes no difference to what I need when I return. Copy lets me choose the
destination and timing without risking input into a changed prompt.

The earlier plan assumed a text-only strip. The subsequent decision to make shown paths copyable resolved the underlying
usability problem for all of them. The current implementation already preserves the original path for Copy and keeps it
through later uploads and session switches. Removing Copy for this case would create an exception with no compensating
benefit.

#### What the user would still run into

I have to paste the path myself. An Insert button could save a step, but checking the destination before pasting is
useful here.

Dismiss clears all the strip's messages, so I should copy any other paths I need first. Individual dismissal would
require more controls. The shared Dismiss is reasonable for the usual small number of attachments.

Quitting clears the strip. Recovering it afterward would require keeping messages across launches or providing an
attachment browser.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I drop a screenshot into a terminal and switch to another session while it uploads. When I come back, Farhelm rightly
did not type the path while I was away, and instead shows the remote path in the upload strip. Because dragging over
that strip selects terminal output underneath, the Copy button is the only way to grab that long path without retyping
it by hand—and Dismiss clears it once I have used it.

#### Decision

Keep the Copy and Dismiss buttons on terminal upload paths that finish while you are elsewhere (omitting Copy while the
terminal is dimmed, with no Insert button), and remove the revisit entry from `TODO.md`.

#### Why

The original plan said "no Copy or Insert buttons" only because the upload strip was text-only when the plan was
written; its intent was to reuse the existing strip unchanged. Once the strip gained Copy and Dismiss for every untyped
path (`R-FSQB0`, `R-QGTVP`), stripping Copy out for away-finished paths alone would create an unguessable special case
and force manual transcription of long host paths. Keeping it requires zero code changes and matches the maintainer's
earlier decision that shown-only paths should be copyable and dismissible.

#### What the user would still run into

- You still paste the copied path yourself instead of clicking an Insert button or having Farhelm auto-type it on
  return. Not auto-typing on return is necessary because the terminal's program state may have changed; omitting an
  Insert button is avoidable by adding one, and small because Copy and Paste works safely in every state.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I drop a 300 MB recording into a remote session when I meant the screenshot beside it. The strip says "Attaching
recording.mov…" with no amount and no way to stop it. The screenshot I paste next waits behind it.

Before this change, leaving the session stopped the upload. Now it carries on wherever I go. To stop it in the agent's
main terminal or chat, I'd have to delete or replace the session, or quit Farhelm. I want a Cancel button.

#### Decision

Keep what landed, and plan a follow-up that lets the user cancel an upload, whether it's running or waiting, while the
rest of the queue continues. It should also show how much of a slow upload has been sent.

#### Why

Finishing in the background is right, but it removed the easiest way to stop a mistaken upload. Downloads just gained
progress and Cancel for the same reason.

The problem is already in the review queue as `upload-has-no-progress-or-cancel`, so this needs no duplicate. That entry
still says that leaving the session is a way out, which is no longer true. It should be corrected and moved up into a
plan. It says the layers below already support stopping an upload, so most of the work is in the strip.

Everything else looks settled. Quit stopping uploads is intentional, and the docs pages belong to the next docs refresh.

#### What the user would still run into

- Until the follow-up lands, a wrong large file on a slow link can't be stopped without drastic action. A completely
  stalled upload does fail by itself after about a minute.
- After it lands, I'd have to return to that session to cancel. This is avoidable with a window-wide uploads list, but
  few people would need one.
- A Cancel at the last moment can still leave an unused copy on the host until the session is deleted. That's harmless.

#### Doubts

Most attachments are small and finish quickly, so someone could reasonably leave this to ordinary triage.

Option: B Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I drop a huge recording into a remote session by mistake. It carries on wherever I go, my screenshot waits behind it,
and only drastic actions stop it. I want Cancel and some sign of progress.

I can also imagine pasting a screenshot and switching sessions so fast that Farhelm hasn't received it yet. I'd come
back, see nothing, and paste again. That's annoying, but it would seldom happen.

#### Decision

Plan upload Cancel and progress only, and correct the queued finding that still says leaving the session stops an
upload. Record the clipboard case in the review queue for ordinary triage, without planning it now.

#### Why

The landed change took away the easy way to stop a wrong upload, so Cancel follows directly from it. All three of us
agree on that.

The clipboard loss is real, but it needs a Linux Wayland desktop, another program that is slow to hand over its data,
and a switch within that moment. The original is normally still there to paste again. The gap also existed before this
change.

Fixing it properly isn't trivial. Until the data arrives, Farhelm doesn't know whether an ordinary paste is text, which
mustn't reach a terminal I've left, or a picture, which should continue. It would also have to keep several pastes in
order. That's a lot of subtlety for a rare, small loss. Recording it keeps it from being forgotten.

#### What the user would still run into

- On Wayland, a paste followed at once by a switch can be lost without a word. This is avoidable by letting the read
  finish for its original session or by showing a notice, but small for the reasons above.
- I have to return to the session to cancel an upload. This is avoidable with a window-wide list, but small, because
  attachments are usually ordinary files.
- A last-moment Cancel can leave an unused copy on the host until the session is deleted. This is harmless.

#### Doubts

Nobody has measured how long real Wayland clipboard reads take. If large screenshots often take a second or so, the
clipboard case deserves a plan too.

#### What changed

I now want the clipboard case recorded, because B and C are right that Farhelm itself drops the paste, and a real
failure shouldn't go untracked. The confirmed platform facts still make it too narrow to plan alongside Cancel.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

On Linux I copy a screenshot from another application, paste it into a terminal and immediately switch sessions. I
expect the screenshot to upload while I work elsewhere. When I come back, I could find no path, no upload in progress
and no explanation.

Using Paste via File Upload for a block of text makes my intent especially clear. I shouldn't have to wait for an
“Attaching” message before switching.

#### Decision

Follow up on pastes still waiting for the clipboard when the user switches sessions. Let file and image pastes and
explicit Paste via File Upload finish for their original destination, or visibly explain when Farhelm has to abandon
them.

#### Why

The new behavior starts a little later than the user's action. `AttachedTerminal::start_paste` owns the asynchronous
clipboard read in the terminal view. Switching sessions normally drops that view. Only after the read completes does the
attachment enter the queue that survives switching.

Wayland genuinely reads another application's clipboard asynchronously. The regression test for a late invalid paste
deliberately keeps the hidden tab alive. Leaving the session altogether is different.

This is distinct from the accepted possibility that the operating system fails to supply clipboard contents. Farhelm
itself can discard the pending operation. Preserve the original destination and paste ordering without sending ordinary
delayed text to an unattended terminal.

#### What the user would still run into

If the clipboard owner withdraws its offer before supplying the data, Farhelm cannot recover those bytes. The existing
Quit and connection interruption behavior can stay.

#### Doubts

I verified the ownership and cancellation paths by reading the code. I couldn't establish how frequently a real
clipboard transfer outlasts a session switch. A focused automated case with a delayed clipboard answer would settle the
behavior.

Option: B Confidence: confident Limits: necessary

### Q5: B, final answer

#### As the user

I accidentally drop a large recording into a remote session. The screenshot I actually wanted waits behind it. I want to
cancel the recording and see whether the screenshot is progressing.

Another time, I paste a screenshot and switch sessions immediately. I might copy something else while working there. If
the screenshot never uploaded, pasting again may no longer recover it.

#### Decision

Recommend both follow-ups. Give running and queued uploads individual Cancel controls and show progress for slow
transfers. Preserve pending file and image pastes and Paste via File Upload across session switches, or visibly report
when Farhelm abandons them.

#### Why

Background uploads removed an incidental way to stop mistaken transfers. Update and promote the existing
`upload-has-no-progress-or-cancel.md` finding.

The clipboard gap is narrower but real. On Wayland, the originating view can disappear while another application is
still supplying the clipboard contents. Switching sessions inside Farhelm leaves the window focused, so the clipboard
offer can remain valid. Farhelm itself abandons the operation.

Preserve the original destination and ordering. If continuing safely proves complicated, explaining the interruption is
sufficient. Ordinary delayed text must never reach an unattended terminal.

#### What the user would still run into

Cancelling from the upload strip requires returning to the session. An app-wide list could remove that extra step.

A late cancellation can leave a complete copy on the host. Farhelm should explain that possibility. Clipboard contents
withdrawn before they arrive cannot be recovered.

#### Doubts

None.

#### What changed

A correctly narrowed the clipboard concern to a genuine asynchronous wait on Wayland. That reduces its priority, but
doesn't justify silently abandoning a valid request. Reporting the interruption remains an inexpensive alternative to
elaborate ordering machinery, and pasting again depends on the clipboard still containing the original material.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I drop files or paste screenshots into a terminal or chat, switch sessions or tabs, and the uploads finish cleanly in
order. Coming back to a terminal shows away-finished paths ready to copy without ever typing into an unattended shell;
coming back to a chat shows the new attachment chips on my draft; failures while I am away appear in dismissible
banners; and deleting, replacing, retiring, losing a tab, hitting a recovery card, or resetting reports cut-offs once.

#### Decision

Approve `background-file-uploads` with no further work beyond settling Q3 and Q4.

#### Why

Checking `#6875` across `terminal/attachments.rs`, `terminal/attached.rs`, `direct_agent/view.rs`, `drafts.rs`,
`session.rs`, `session_pane/card.rs`, and `session_list/delete.rs` confirms the tricky edge cases are handled and
tested: overlapping views, voice recording handover and Quit guards, filtered-list `gone` proof without re-notifying
observers, parked chats, and single-report failure/interruption routing.

The remaining report leftovers need no extra action: Quit stopping uploads immediately is deliberate (`R-WP6AH`,
`R-W5BYY`); website docs updates belong to the dedicated docs refresh (`website/CONTRACT.md` maps both
`work-in-a-session.mdx` and `antigravity.md` to `attachments`, and `releasing/changelog.d/background-uploads.md` is
committed); and no macOS-specific code changed, so no manual Mac test is warranted.

#### What the user would still run into

- Quitting Farhelm stops running uploads without waiting or warning. Avoidable by delaying Quit or prompting, which
  Farhelm explicitly rejects; small because you chose to quit.
- Unlike downloads, background uploads have no app-wide progress/Cancel list—you switch back to the session to see that
  it is attaching. Avoidable by adding an uploads list; small because attachments are meant for ordinary files like
  screenshots and documents.
- User-facing docs pages lag until the next docs refresh. Avoidable by editing docs in code plans; small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

Two gaps remain after background uploads landed. First, if I accidentally drop a huge video onto a remote session on a
slow link instead of the screenshot beside it, later pastes wait behind it and switching sessions no longer stops
it—leaving deleting/replacing the session or quitting Farhelm as my only escapes. Second, on Linux (Wayland), if I paste
a screenshot from another app or use Paste via File Upload and switch sessions immediately before the clipboard transfer
finishes, my upload vanishes silently instead of running in the background.

#### Decision

Approve `background-file-uploads`, and pursue two follow-ups: (1) update `upload-has-no-progress-or-cancel` and promote
it to a plan adding upload progress and Cancel (for running and queued items) in the upload strip; and (2) file a
smaller follow-up so in-flight async clipboard reads for file/image pastes and Paste via File Upload are preserved
across session switches, or visibly reported if Farhelm must abandon them.

#### Why

Removing session-switch cancellation leaves mistaken large uploads with no non-destructive escape, mirroring why
`files-arrive-whole` led directly to download Cancel and progress. The lower layers already support aborting uploads and
counting bytes, and the queued finding is now factually stale.

On Wayland, `read_from_clipboard_payload_async()` genuinely reads over a pipe on the background executor while
`keyboard_focused_window.is_some()` stays true across in-app session switches. Only dropping the view's `self.paste`
task kills the paste silently before it reaches `Attachments`. That is Farhelm abandoning a live read—not an OS
clipboard failure under `R-3FK26`—on a first-class supported platform (`R-76AVN`). Keeping attachment-capable reads on
the UI session (still dropping plain text so nothing types unattended) or visibly reporting abandonment closes that
silent drop cleanly.

#### What the user would still run into

- Cancelling an upload in the strip still requires returning to that session rather than a window-wide list (avoidable;
  small, since attachments are ordinary files).
- Quitting Farhelm stops uploads without waiting or warning (avoidable only by delaying Quit, which Farhelm rejects;
  small).
- If another app withdraws its clipboard offer before supplying bytes, Farhelm cannot recover it (necessary).
- Website docs pages lag until the next docs refresh (avoidable; small).

#### Doubts

Because macOS reads the clipboard synchronously and Wayland delays are often brief, a reasonable person could handle the
async-paste item through ordinary triage rather than alongside Cancel and progress.

#### What changed

Held Option B with both follow-ups. Checking the verified platform code narrowed Item 2 to Wayland (not macOS), which
lowers its frequency, but confirmed that Wayland keeps the clipboard offer alive across in-app session switches—making
the silent drop purely a view-ownership artifact worth a small companion follow-up (either preserving the read or
visibly reporting abandonment) alongside promoting upload Cancel and progress.

Option: B Confidence: confident Limits: small
