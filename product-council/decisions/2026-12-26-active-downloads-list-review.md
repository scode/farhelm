# Interrupted download messages and follow-ups after adding the Downloads list

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of active-downloads-list
- Commit: 2b379b798c4bb63b18d10fba221fcd8ec303e71d
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Several updates to file downloads were recently added to Farhelm:

- **A Downloads list in the navigation rail:** A compact **Downloads** list now shows active file downloads with live
  progress and a **Cancel** button that stops a download immediately and removes any partial file.
- **File names on download failures:** In-session download failure messages in terminals and chats now include the file
  name. Unlike saved messages (which fade out after five seconds), a download failure stays on the session's status line
  until you click or press a key inside that terminal or chat.
- **Keeping missed download results:** When a download finishes while Farhelm's window is inactive, while a dialog is
  open, or when a newer download message replaces an earlier one on a session's status line, Farhelm now keeps the
  result in **Downloads** until you view it and close the list (in addition to showing it on the session's status line
  when that session is open).

Two follow-up questions came up afterward:

1. **What should happen when the unreachable-host card covers a saved-download message within five seconds:** Suppose
   you click a file link to download (or download and open) a file in your open terminal or chat while Farhelm is active
   and no dialog is open. The download finishes — either saving normally, or saving to your Downloads folder after
   failing to open in its system app — and Farhelm shows the saved message on the session's status line, where it
   normally fades out after five seconds. If the remote host drops within those five seconds, the unreachable-host card
   covers the session and hides that status line. Today, a failed download on the status line moves to a dismissible top
   banner, a download that finishes _after_ the card is already up gets a top banner, and a download that finishes while
   a dialog is open or Farhelm is inactive waits in **Downloads** until seen — yet a saved download whose message was
   already fading on screen simply fades away behind the card with neither a top banner nor an entry in **Downloads**.
   The file is already saved on disk, so what can be missed is its final numbered filename (when a file with the same
   name already existed) or the reason opening it failed. Should Farhelm leave this as it is, keep the covered
   saved-download message in **Downloads** until seen (without adding a top banner), or promote it to a dismissible top
   banner?
2. **Anything else needed after these Downloads list updates:** Beyond item 1, does anything else across the
   **Downloads** list, live progress and cancellation, in-session failure messages, or missed-result retention need a
   follow-up or fix right now, or should the rest of these updates be left as they are?

## As the user

1. I click a file link in my open terminal or chat to download and open a report, or to save a file that collides with
   an existing copy and gets a numbered name. The status line at the top of the session flashes the saved message —
   possibly noting that the file was saved to my Downloads folder but could not be opened, and why. A second later the
   remote host drops and the unreachable-host card covers the session before I finish reading. Five seconds later the
   message is gone: no banner and nothing in **Downloads**. I did not choose to look away; the host dropped out from
   under me right when a report failing to open is most confusing. Once things settle, I want to find the saved filename
   and any failed-open reason in **Downloads** without another dismissible banner piled on top while I deal with the
   disconnected host.
2. I start downloads, switch sessions or tabs, check progress or click **Cancel** in **Downloads**, and find results I
   missed while in another app or dialog. Switching to another tab inside the same session keeps the hidden tab and its
   status line alive, whereas switching to another session in the sidebar closes the terminal or chat view I just left.
   If I click a file link and immediately switch to another session in the sidebar, and the download fails a split
   second _after_ I leave, a top banner tells me why. If it failed a split second _before_ I leave, though, the failure
   flashes on the status line and vanishes the instant switching sessions closes that view — leaving me later with no
   file in my Downloads folder and no explanation anywhere. Successful saves are different: after a file saves, I
   routinely open it right away (which brings the external app to the front) or switch straight to another session or
   folder, and I do not want every ordinary download piling up in **Downloads** as an unread item to clear.

## Decision

1. **Keep the covered fading saved-download message in Downloads until seen, without posting a top banner — confident:**
   When the unreachable-host card covers a fading saved-download message on the session's status line, keep that result
   (including its final filename and any reason opening the file failed) in the **Downloads** list until you open and
   close the list, without posting a dismissible top banner.
   - _Why alternatives were turned down:_ Leaving the message to fade unseen behind the card was turned down because the
     unreachable-host card is involuntary — unlike choosing to switch sessions or apps, the host drops out from under
     you mid-read and hides the numbered filename or failed-open explanation right when a file that did not open is most
     confusing. Promoting the covered save to a dismissible top banner was turned down because you were already looking
     at the session when the save finished, and adding a persistent banner for a saved file adds noise to dismiss while
     you are handling a disconnected host. Guessing whether you had enough seconds to read the line before the card
     appeared was turned down because Farhelm cannot reliably tell what you finished reading, and a reading-time cutoff
     would add complexity while still risking dropping explanations you missed.
   - _Limits:_
     - If you had already finished reading the saved message before the host dropped, that result still waits in
       **Downloads** until you open and close the list. This is necessary because Farhelm cannot know whether you
       finished reading the line before the card covered it, and small because a host dropping within five seconds of a
       save is rare and the extra row waits quietly in **Downloads**.
     - A saved file that failed to open still waits in **Downloads** as a saved result without the red error badge that
       failed downloads get and without a top banner, matching other waiting saved results. Adding a red badge or banner
       for failed opens would avoid this, so it is avoidable; it is small because the file is safely saved on disk,
       **Downloads** stays visible in the navigation rail, and the explanation is shown inside the list.
     - A download that finishes _after_ the unreachable-host card is already up still posts a top banner rather than
       going silently to **Downloads** (avoidable by sending saves that finish after the card is already up only to
       **Downloads**; small, and reasonable because you never had a chance to see them in the session).
     - A fading saved message can still go unread if you switch sessions, open Settings or another dialog, or switch
       apps yourself within five seconds (avoidable by keeping those too, as addressed in item 2; small because you
       chose to move on and the file is already saved in your Downloads folder).
2. **Fold one narrow addition into item 1's follow-up — keep an undismissed download failure in Downloads when switching
   sessions closes its view, and leave successful saves untouched — confident:** When switching to another session in
   the sidebar closes a terminal or chat view while an undismissed download failure is still on its status line, keep
   that failure in **Downloads** until you view it and close the list. Failures that were already sent to **Downloads**
   (for instance, because they arrived while a dialog was open or Farhelm was inactive) and then viewed and cleared
   there are not added back when you later leave the session, and hidden tabs inside the same session already keep their
   own status line and need no change. Leave successful saves untouched when you switch sessions, tabs, dialogs, or apps
   yourself, and leave the rest of the **Downloads** list updates as they are.
   - _Why alternatives were turned down:_ Doing nothing beyond item 1 was turned down because clicking a file link and
     immediately switching sessions is ordinary work, and losing a download failure that arrived just before you left
     leaves you with no file and no explanation anywhere — a silent failure. Broadening the follow-up to keep fading
     saved-download messages in **Downloads** whenever you switch sessions, switch tabs, open a dialog, or switch apps
     was turned down because it would pile clutter into **Downloads** during everyday use: clicking a file link to open
     it immediately launches and focuses the external app right after saving, and moving straight to another session or
     your file manager after seeing a saved message is routine, so nearly every normal download would wait in
     **Downloads** to be cleared. Expanding this follow-up to name running downloads cut off by a lost server connection
     or to add open, reveal, and copy-path buttons, file names when copying a file's contents to the clipboard fails, or
     timeouts on stalled network mounts was turned down because the general connection-lost notice is an accepted
     boundary for an uncommon event and the other improvements are already tracked separately.
   - _Limits:_
     - A download failure you had already read on the status line before switching sessions via the sidebar (without
       clicking or pressing a key inside the terminal or chat to dismiss it) will appear once in **Downloads**. This is
       necessary because Farhelm cannot tell whether a failure sitting on the status line was read earlier or arrived a
       split second before you switched; it is small because download failures are uncommon and an extra row waiting
       quietly in **Downloads** costs far less than silently losing a failure.
     - A fading saved-download message cut short when you switch sessions, switch tabs, open a dialog, or switch apps
       yourself is still not kept in **Downloads**, so you can miss a numbered filename or why opening failed.
       Broadening retention to cover user-initiated switches would avoid this, so it is avoidable; it is small because
       the file is safely saved in your Downloads folder and preventing routine clutter in **Downloads** matters more.
     - A failed attempt to copy a file's contents to the clipboard (a separate file-link action from downloading a file)
       can still vanish from the status line when switching sessions closes the view (avoidable by preserving or posting
       a banner for it too; small because retrying a copy is quick).
     - If Farhelm loses its connection to the server managing your sessions (the helm), running downloads disappear from
       **Downloads** and only the general connection-lost notice appears without naming each file (avoidable by keeping
       interrupted downloads in **Downloads** across reconnect; small because losing that connection mid-download is
       uncommon and re-clicking to download is quick).
     - Cancelling a download at the exact instant saving to disk begins can still leave the complete file in your
       Downloads folder without a message, and a file that grows while being downloaded can exceed its initial size with
       the progress bar clamped at full. Both are necessary — finishing the file save cannot be undone mid-step, and the
       host cannot predict future file growth — and small.
     - Saved entries in **Downloads** do not yet have buttons to open, reveal, or copy the file path; progress and
       failure messages when copying a file's contents to the clipboard do not yet name the file; stalled downloads on
       unresponsive network mounts have no automatic timeout; and Linux Downloads folder paths containing unusual
       characters that cannot be displayed as text show placeholder characters in messages while still saving to the
       real folder path. All four are avoidable (the first three are already tracked separately, and placeholder
       characters for unreadable path text are an existing policy); all are small because files save reliably and hung
       downloads can now be cancelled.
     - The **Downloads** list clears when you quit Farhelm rather than keeping a persistent download history across
       restarts (avoidable by storing history on disk; small, since saved files already live in your Downloads folder).

## Why

1. **Keeping a fading saved-download message covered by the unreachable-host card (Q1):** For the user, the
   unreachable-host card is an involuntary interruption that hides the status line right when a file that failed to open
   or saved under a numbered name is most confusing. Leaving the result to fade behind the card drops that explanation
   silently, while promoting it to a dismissible top banner interrupts the user as they deal with a dropped host.
   Keeping it in **Downloads** reuses the existing missed-results surface with zero new UI. In
   `crates/gui/farhelm-gui/src/terminal/files/download.rs`, `FileLinks::download_ended` records a visible
   in-active-window save (including `Opening::Refused`) with `Leaves::Fading` (5-second `SUCCESS_SHOWN`) and already
   stores the complete `EndedDownload` in `status.if_replaced` when it has not already been placed in `Waiting`.
   `FileLinks::dimmed` is already the dedicated hook that rescues covered failures (`status.failures`) when the card
   covers a session, so handing `status.if_replaced` into `Waiting` for `Leaves::Fading` there takes only a few lines, a
   test, and one clause in `CONTRACT/file-links.md` (`R-9XT34`).
2. **Keeping undismissed download failures on view close and leaving the rest of `active-downloads-list` as is (Q2):**
   For the user, clicking a file link and immediately switching sessions is ordinary work, and losing a download failure
   that arrived a split second before the switch leaves no file and no explanation anywhere — directly violating the
   maintainer's 2026-12-24 ruling against silent failures
   (`product-council/decisions/2026-12-24-no-silent-failures.md`). Because download failures are uncommon, occasionally
   showing an already-read failure once in **Downloads** when leaving via the sidebar is a small cost — the same
   tradeoff `FileLinks::dimmed` already accepts. By contrast, keeping fading saves (`Leaves::Fading`) across
   user-initiated session, tab, dialog, or app switches would constantly clutter **Downloads**: Cmd-clicking a file to
   open it immediately focuses the external app right after `download_ended` runs, and switching sessions or moving to
   Finder right after seeing a saved message is routine. In `crates/gui/farhelm-gui/src/terminal/files/copy.rs`,
   `FileLinks::owner_released` currently handles only an in-flight contents copy (`self.copying`), not `self.status`.
   When a session switch closes a terminal or chat view (outside a reset or quit), moving `status.if_replaced` for
   `Leaves::AtPress` into `Waiting` inside `FileLinks::owner_released` takes a few lines alongside Q1 and automatically
   leaves failures already sent to `Waiting` alone so acknowledged failures never reappear; hidden tabs keep their own
   status line and need nothing. Everything else landed in `#6842`, `#6853`, and `#6864` works cleanly (live streamed
   progress, instant cancellation with clean partial-file removal and double-click protection, 0 Hz rail redraws when
   closed, parked-chat banners, live `publishing` rechecks). Remaining wishes are either already tracked
   (`efforts/user-experience-tweaks/download-result-fades-unseen.md`,
   `efforts/user-experience-tweaks/download-failure-names-no-file.md`,
   `review_feedback_queue/download-has-no-progress-or-cancel.md`) or accepted boundaries (`R-TQH4R` / `R-BN1BE` for
   general helm-reconnect notices, `R-039HR` for lossy display of non-UTF-8 Linux paths, and no routine manual macOS
   pass when no macOS-specific download code changed).

## Where the members differed

- **Q1 (saved-download message covered by the unreachable-host card):** In round 1, Member A picked Option A (leave as
  is, confident), arguing that the five-second window is narrow and the unreachable-host card is only one of several
  interruptions (such as opening Settings or switching sessions) that cut the fade short, while Members B and C picked
  Option B (confident: keep the covered fading saved-download message in **Downloads** until seen, without a top
  banner). In round 2, Member A moved to Option B (confident), recognizing that unlike switching sessions or apps, the
  unreachable-host card is involuntary and takes away the explanation right when a disconnect makes a failed open most
  confusing, and that host drops right after a save are rare enough not to cause clutter. That settled Q1 3–0 confident.
  The best argument against keeping the covered save is that the five-second overlap after a completed download is
  narrow, the file is already saved on disk, and the user was looking at the active session when the save finished, so
  leaving it as is (Option A) would avoid even a tiny follow-up and never repeat an already-read message in
  **Downloads**.
- **Q2 (anything else needed after `active-downloads-list` — chair split of round 2 Option B):** In round 1, Members A
  and C picked Option A (nothing else needed beyond Q1, confident), while Member B picked Option B (confident) for a
  broader follow-up keeping both fading saves and undismissed failures in **Downloads** across session, tab, dialog, and
  app switches. In round 2, the council split three ways (though both A and B wrote Option B, they proposed different
  scopes, which the chair separated for round 3): Member A narrowed Option B (confident) to keeping only undismissed
  download failures when switching sessions closes the view while leaving successful saves untouched; Member B held its
  broader Option B (confident) for both fading saves and undismissed failures; and Member C held Option A (confident),
  warning that keeping fading saves across user-initiated switches would dump routine Cmd-click opens (which immediately
  focus the external app) and normal post-download switches into **Downloads** as clutter, and that rescuing unpressed
  failures in `FileLinks::owner_released` would resurface failures the user already read before switching via the
  sidebar. In round 3, Member B narrowed its Option B to failures-only on view close (confident), convinced by Member
  C's Cmd-click open clutter argument, and Member C moved from Option A to the same failures-only Option B (confident),
  convinced by Member A's silent-failure argument and by confirming that `status.if_replaced` under `Leaves::AtPress`
  lets `FileLinks::owner_released` rescue unacknowledged failures in a few lines without re-adding failures already seen
  in **Downloads**. That settled Q2 3–0 confident on Member A's narrow Option B. The best argument against Q2's addition
  is that the split-second window before a session switch is short, and because `FileLinks::owner_released` cannot tell
  a brand-new failure from an older one the user read earlier without clicking inside the session, rescuing unpressed
  failures will occasionally show a read failure once in **Downloads**; stopping at Q1 alone (Option A) therefore
  remained defensible.

## Members' answers

### Q1: A, first answer

#### As the user

I click a file and see "Saved to …/report-2.pdf" at the top of the session I'm looking at. Two seconds later the host
drops, and the unreachable card covers everything. By then I've probably read the message, and I care about the host. If
I later want the file, it's in Downloads, newest first. If I asked Farhelm to open it and it didn't open, I noticed that
too.

#### Decision

Leave it as it is. A saved message that appeared in front of me counts as shown, even if something covers it before it
fades.

#### Why

This needs a download to finish and the host to drop within five seconds. Nothing is lost, only the end of a message
that was already on screen.

The card is also not the only thing that can cut those five seconds short. Farhelm checks once, when the download ends,
whether I could see the result. If I open Settings or switch sessions a second later, the message also goes without
being kept. Option B would fix one of several equivalent cases.

The change would be tiny, about one line that keeps the result when the card goes up, plus a test and a rule. It would
also put results I've already read back into Downloads for me to clear. C is worse, because it adds a banner about a
success while I'm dealing with a dead host.

#### What the user would still run into

I could miss the numbered file name, or the reason a file didn't open. Nothing fundamental requires this, and B would
remove it for this case. A typical user would rarely hit it and wouldn't be bothered, since the file is there and can be
opened by hand.

#### Doubts

B is cheap enough that adding it to other work in the same code would be harmless.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I ask Farhelm to open a report. "Saved to …/report-2.pdf · not opened: …" appears, and a second later the host drops and
the card covers it. I didn't cause that and couldn't finish reading. When things settle, I'd like to find that line
again.

#### Decision

Keep the covered message in Downloads until I've seen it there. Don't add a banner.

#### Why

The card takes the message away without my doing anything, and Downloads already exists for results I may have missed.
The result is already held in the right form when the card goes up, so this is a few lines, a test and a rule clause.

It can share one small change with Q2.

#### What the user would still run into

- If I had already read the message, it waits in Downloads until I open and close the list. This is necessary, because
  Farhelm can't know what I've read.
- The numbered name can still fade unread if I open Settings or switch apps myself within five seconds. This is
  avoidable by keeping those too, but it's small, because I chose to move on and the file is in Downloads.

#### Doubts

The timing is narrow and the file is safe, so leaving it alone would do little harm.

#### What changed

I argued that the card was just one of several things that cut the message short. B's point that the disconnect removes
the explanation exactly when things get confusing made me see the difference: the others are my own actions, while the
card isn't. My objection about clutter doesn't apply either, because this is rare.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I download a report from a remote session and ask Farhelm to open it. The host disconnects, the session dims, and no
report opens. I want to know whether I got the file, where it went and why it didn't open. I might have had a fraction
of a second to read the answer.

#### Decision

Keep the interrupted Saved message in Downloads until I've seen it there. Include the final filename and any explanation
of why the file didn't open.

#### Why

The disconnect makes the outcome more confusing precisely when Farhelm takes away the explanation. The file is safe, but
I could easily download another copy unnecessarily.

Downloads already handles successes whose messages another result cuts short. The same treatment fits here and avoids
making me dismiss another banner while dealing with the disconnected host.

The shared download status code already holds the complete result in `if_replaced`. The card can hand that result to
Downloads just as a replacement does, leaving results already handed over alone. That makes this worth fixing despite
the narrow timing window.

#### What the user would still run into

I might see a result again if I read it just before the card appeared. Removing that repetition would require guessing
how much time I needed to read it. It costs little because the result waits quietly alongside other downloads.

A save finishing just after the card appears still gets a banner. That's reasonable because I never had a chance to see
it in the session.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I ask Farhelm to download and open a report. The host disconnects, the session dims, and the report doesn't open. I want
to know whether I got the file, where it went and why it didn't open. The explanation might have appeared for only a
fraction of a second.

#### Decision

Keep the interrupted Saved message in Downloads until I've seen it there, including the final filename and any
explanation of why opening failed.

#### Why

The disconnect makes the outcome more confusing precisely when Farhelm takes away the explanation. The timing window is
narrow, but the remedy is inexpensive.

`FileLinks::dimmed` already handles covered failures. The fading success's `if_replaced` holds the complete result
unless it has already gone to Downloads. Transferring that result to the existing list needs no new interface or
reading-time estimate.

A persistent banner would demand more attention while I'm dealing with the disconnected host.

#### What the user would still run into

If I read the message before the card appeared, I'll find it again in Downloads. Farhelm cannot know whether I finished
reading it. The extra row costs little.

A file that failed to open still counts as saved and gets no red badge. Distinguishing those results visually would be
possible, but the file is available and the explanation remains accessible.

#### Doubts

None.

#### What changed

A correctly points out that several other events can interrupt the same message. That strengthens my case for the
broader follow-up in Q2. It doesn't make losing the explanation here preferable.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I click a file link in my open session—maybe Cmd-clicking to open a report, or saving a file that collides with an
existing copy and gets a numbered name. The status line at the top of the session flashes "Saved to…" (or says why
opening it failed). A second later the host drops and the unreachable-host card covers the session. Five seconds later
the message is gone: no banner, nothing in Downloads. If I had not finished reading the numbered filename or why it did
not open, that information vanished.

#### Decision

Plan a small follow-up so that when the unreachable-host card covers a fading saved-download message, Farhelm keeps that
result in the Downloads list until seen, without posting a top banner.

#### Why

A user looking at the active session when a save finishes has often already seen the line, so promoting it to a
persistent top banner (Option C) creates a dismissible interruption while they deal with an unreachable host. Leaving it
to vanish (Option A) silently drops the explanation of a failed open or a numbered filename just because the host
dropped a second after the transfer rather than a second before.

In `crates/gui/farhelm-gui/src/terminal/files/download.rs`, `FileLinks::dimmed` already handles covered failures, and
`status.if_replaced` already holds the exact `EndedDownload` for a fading save not yet in `Waiting`. Moving
`if_replaced` into `Waiting` there (about four lines, one test, and one clause in `R-9XT34`) reuses existing state with
zero new UI and matches results hidden by dialogs or replaced lines.

#### What the user would still run into

- If you already read the Saved line before the host dropped, the Downloads button stays in the rail until opened and
  closed. Necessary: Farhelm cannot know whether you finished reading the line.
- A saved file that failed to open waits in Downloads without a red badge, matching other waiting results. Avoidable by
  giving failed opens a red badge or banner; small, because the file is saved and the button remains visible.

#### Doubts

The five-second overlap after a completed save is narrow and the file is already on disk, so a sensible person could
leave it as is to avoid another small follow-up.

Option: B Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I click a file link in my open session—maybe Cmd-clicking to open a report, or saving a file that collides with an
existing copy and gets a numbered name. The status line flashes "Saved to…" (or says why opening failed). A second later
the host drops and the unreachable-host card slams over the session. Five seconds later the message is gone: no banner,
nothing in Downloads. If I had not finished reading the numbered filename or why it did not open, that explanation
vanished.

#### Decision

Plan a small follow-up so that when the unreachable-host card covers a fading saved-download message, Farhelm keeps that
result in the Downloads list until seen, without posting a top banner.

#### Why

Unlike switching apps, switching sessions, or opening Settings, the unreachable-host card is involuntary: the host drops
out from under you and covers the line mid-read, especially confusing when a Cmd-click file did not open. Keeping the
result in Downloads avoids Option C's dismissible banner while preserving the filename and any failed-open reason.

In `crates/gui/farhelm-gui/src/terminal/files/download.rs`, `FileLinks::dimmed` is already the dedicated hook for
results covered by the card, and `status.if_replaced` already holds the `EndedDownload` for a fading save not yet in
`Waiting`. Handing `if_replaced` to `Waiting` there reuses existing state in a few lines with negligible false-positive
clutter, since host drops right after a save are uncommon.

#### What the user would still run into

- If you already read the Saved line before the host dropped, the Downloads button stays in the rail until opened and
  closed. Necessary: Farhelm cannot know whether you finished reading it.
- A saved file that failed to open waits in Downloads without a red badge, matching other waiting results. Avoidable by
  adding a red badge or banner; small, because the file is saved and the button stays visible.

#### Doubts

The five-second overlap after a completed save is narrow, so leaving it as is (Option A) remains defensible to avoid
even a tiny follow-up.

#### What changed

Held Option B. Member A's strongest argument—that switching apps, opening Settings, or switching sessions also cuts
short the five-second fade—fails to equate those cases with Q1: those are user-initiated and happen routinely right
after downloads (including every Cmd-click open focusing the opened app), whereas an unreachable-host card is
involuntary and already has the `dimmed()` rescue path.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I start a large download, switch sessions and open Downloads. I see the file, how far along it is, and Cancel. If I was
in another app when it finished, the result waits for me. That's what I'd want. Next I'd like to open the file or show
it in its folder from there.

#### Decision

Nothing else needs to happen. Approve the plan.

#### Why

The list covers what was missing: progress, a way to stop a download, and results I might not have seen. The remaining
wishes, such as opening or revealing a saved file and naming the file when copying its contents fails, are already
tracked.

The accepted rough edges are reasonable:

- The progress bar stops at full if a file grows during the download.
- A Cancel at the very last moment can leave a complete file.
- Redraws for progress happen only while the list is open.

I found nothing in the code I read that contradicts the report. Not having tried it on a Mac isn't a reason for a
follow-up.

#### What the user would still run into

- If the app loses its connection to the helm, running downloads disappear from the list. The only report is the general
  "Lost connection to the helm" notice, which doesn't name them, although interrupted uploads are named. Nothing
  fundamental requires this. The list already survives a reconnect, so it could keep them as interrupted. The written
  rules deliberately accept the general notice, losing this connection is uncommon, and downloading again is one click.
- I can't open or reveal a saved file from the list. This is avoidable and already tracked.

#### Doubts

If connection losses turn out to be common during long downloads, naming the interrupted files would be worth doing.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I click a file and press the keys for another session. The download failed just before I left, so the message flashed by
and is gone. Later the file isn't in Downloads and nothing says why. That would bother me.

After a success I often open the file or switch away at once. The file is there, so I don't want an entry to clear each
time.

#### Decision

Along with Q1, keep a failed download in Downloads if I leave its session while its message is still showing. Don't keep
successes when I move on myself.

#### Why

A lost failure leaves me with no file and no explanation, which is what the maintainer's ruling on silent failures is
about. Switching right after clicking is ordinary, and a refused download can come back quickly.

C is right that Farhelm can't tell a failure I read earlier from one that just arrived. But downloads seldom fail, and
the repeat waits quietly in Downloads. Farhelm already repeats read failures when the unreachable card goes up, for the
same reason. A repeat costs one glance, while a lost failure costs a missing file.

C's clutter argument does settle the broader version. Opening a file brings another app forward right after the save, so
keeping interrupted successes would fill the list during normal use.

#### What the user would still run into

- A failure I'd already read can appear again. This is necessary, because Farhelm can't know what I've read.
- A success can go unread if I leave at once. This is avoidable with the broader version, but small, because the file is
  in Downloads.
- A failed copy of a file's contents can vanish the same way. This is avoidable with a banner, but small, because
  copying again is quick.
- A lost helm connection doesn't name the downloads it ended. This is avoidable by keeping them as interrupted, but
  small, because it's uncommon and has a general notice.

#### Doubts

If the repeats prove annoying, failures that were visible for several seconds could be left out.

#### What changed

Nothing in my choice. C's point about opening files strengthened my case against keeping successes. Its point about
stale failures is fair, but it's the smaller harm.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I click a file and switch sessions immediately. If the download finishes just before I switch, I can miss the filename
entirely. If it finishes just afterward, I get a banner. The same problem arises if I switch to another app just as the
result arrives.

I particularly care when I've downloaded several versions of the same file or the download failed.

#### Decision

Include a broader follow-up with Q1. Keep results in Downloads when leaving the session or tab, opening a dialog or
switching apps cuts short the opportunity to read them. Preserve failures that would otherwise disappear with the
session view.

#### Why

Switching away during a download is exactly the ordinary workflow this plan supports. The order of two events a fraction
of a second apart shouldn't determine whether I can find the answer.

`FileLinks::download_ended` checks visibility when the result arrives. The fade continues while the window is inactive,
and leaving an ordinary terminal session normally destroys its view. `owner_released` handles a pending contents copy
but doesn't preserve the download result on the line.

Use the existing waiting list and result identities. Keep explicit dismissal and ordinary uninterrupted fades working as
they do today. I found no separate reason to reopen the agreed progress, cancellation or publication choices.

#### What the user would still run into

Some results I've already read would wait in Downloads. Avoiding that would require more elaborate reading-time
estimates or explicit acknowledgment. A quiet extra row is a small cost.

The list still clears on Quit. Persistent history would take additional storage and management, with little benefit for
ordinary completed downloads.

#### Doubts

The exact point at which a brief appearance counts as seen is a judgment call. I'd favor the existing five-second
interval for successes.

Option: B Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

I click a file and immediately switch sessions. If the download fails just before I leave, I can miss the explanation
entirely. When I return, there's no file and no indication of what went wrong.

A successful download is different. I often go straight to another app to use the file. I don't want a growing list of
successful downloads to clear afterward.

#### Decision

Add one follow-up beyond Q1. When leaving a session destroys its terminal or chat view, preserve any undismissed
download failure in Downloads. Leave successful saves alone when I switch sessions, tabs or apps, or open a dialog.

#### Why

Losing the explanation of a missing file is considerably worse than missing the confirmation of a successful save.

The existing `owner_released` hook can preserve a download failure that would otherwise disappear. Use the result still
held in `if_replaced` so that failures already acknowledged in Downloads don't reappear. A hidden tab that retains its
failure needs no additional report.

#### What the user would still run into

A failure I read without dismissing can appear again in Downloads. Farhelm cannot tell whether I read it.

I can still miss a numbered filename or an explanation of why a saved file didn't open. Broader retention would prevent
that, but at the cost of accumulating ordinary successful downloads. The file remains available.

#### Doubts

None.

#### What changed

I've narrowed my recommendation. C's example of opening a downloaded file convinced me that my previous proposal would
routinely treat successful use of the feature as a missed result. A's distinction between successes and failures
preserves the more important protection without that clutter.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I can start several downloads, switch sessions or close tabs, open Downloads from the navigation rail to check progress,
cancel a wrong or stuck download cleanly, see which file failed in my terminal or chat, and find results I missed while
in another app or dialog—even after a reconnect. Everything promised works as expected.

#### Decision

Approve `active-downloads-list` with no further work beyond settling Q1.

#### Why

Inspecting the landed helm streaming (`crates/farhelm-helm/src/downloads.rs`), client NDJSON reader
(`crates/farhelm-helm-client/src/transfers.rs`), store (`store/downloads.rs`), and popover (`layers/downloads.rs`)
confirms clean cancellation (the save future lives inside the response body and cleans up before errors), double-click
protection, live `publishing` rechecks, 0 Hz rail redraws when closed, and parked-chat banner coverage.

Every remaining rough edge in the report is either already tracked in the right place (opening/revealing/copying saved
paths in `efforts/user-experience-tweaks/download-result-fades-unseen.md`; copy-contents naming and stalled
network-mount timeouts in `download-failure-names-no-file.md` and `download-has-no-progress-or-cancel.md`) or an
already-confirmed policy (lossy display of non-UTF-8 Linux Downloads paths under `R-039HR`; no routine manual Mac pass
when no macOS-specific download code changed).

#### What the user would still run into

- Cancelling at the exact instant saving to disk begins can still leave the complete file in Downloads without a
  message, and a file growing while read can exceed its initial size with the bar clamped at full. Necessary:
  publication cannot be undone mid-step and the host cannot predict future growth.
- No open/reveal/copy button on saved results, unnamed contents-copy progress/failures, no automatic timeout on stalled
  network mounts, and replacement characters for non-UTF-8 Linux Downloads paths. Avoidable (the first three are already
  tracked); small, since files save reliably and hung downloads can now be cancelled.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I click a file link in a terminal and immediately switch to another session. If the download fails a split second after
I switch, a banner tells me why. If it fails a split second before I switch, the failure flashes on the terminal's
status line and disappears the instant I leave—leaving me with no file in Downloads and no explanation anywhere.

Successful saves are different: I routinely Cmd-click a file to open it (which brings the external app to the front) or
see "Saved to…" and move on to Finder or another session. I do not want every ordinary download piling up in Downloads
for me to clear.

#### Decision

Fold one narrow addition into Q1's follow-up: when switching sessions closes a terminal view while a download failure is
still on its status line, keep that failure in Downloads until seen. Leave successful saves untouched when the user
switches sessions, tabs, dialogs, or apps.

#### Why

A lost failure means a missing file with zero explanation, directly violating the 2026-12-24 silent-failure ruling.
Failures are uncommon, so occasionally seeing one again in Downloads after leaving via the sidebar without clicking
inside the terminal is a small cost—the same tradeoff `FileLinks::dimmed` already accepts.

In `crates/gui/farhelm-gui/src/terminal/files/download.rs`, `status.if_replaced` when `Leaves::AtPress` already holds
the exact unacknowledged failure not yet in `Waiting` (leaving failures already sent to `Waiting` alone so acknowledged
ones never reappear). Moving it to `Waiting` inside `FileLinks::owner_released` (when not resetting or quitting) is a
few lines beside Q1. By contrast, Member B's broader scope would dump routine Cmd-click opens (which immediately
deactivate Farhelm) and normal post-download switches into Downloads as clutter.

#### What the user would still run into

- A download failure you already read before switching sessions via the sidebar appears once in Downloads. Necessary:
  Farhelm cannot tell whether you finished reading it.
- A fading success cut short by switching sessions, dialogs, or apps is still not kept in Downloads (avoidable with
  Member B's broader version; small, because the file is saved and preventing false-positive clutter matters more).
- Running downloads ended by a helm reset still rely on the general reconnect notice, and open/reveal/copy actions,
  contents-copy naming, and stalled-mount timeouts remain tracked separately (avoidable; small).

#### Doubts

The split-second window before a session switch is short, so leaving Q2 at Q1 alone (Option A) is still defensible.

#### What changed

Changed from Option A to Option B (failures only on view close), adopting Member A's narrower scope. Member A convinced
me that a vanished download failure is a real silent failure that is rare enough to rescue without cluttering Downloads,
and verifying `status.if_replaced` confirmed it takes only a few lines in `owner_released` without re-adding
already-seen failures. I still hold against Member B's broader scope for successes because of constant false positives
on Cmd-click opens and routine switches.

Option: B Confidence: confident Limits: small
