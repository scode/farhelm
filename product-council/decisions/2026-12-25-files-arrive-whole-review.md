# Follow-ups after making file transfers arrive whole and truthful

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of files-arrive-whole
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: partly, 2026-12-25

## The question

Recent changes made file transfers more reliable and honest: files downloaded on a Mac now carry macOS's standard
downloaded-file warning and can save to drives like exFAT or FAT USB sticks—which do not support hard links—by reserving
the destination filename with an empty file first and replacing it with the finished download; downloads keep running
after you switch sessions or close a tab instead of being silently cancelled (whether you chose to just save the file or
save and open it); quitting Farhelm waits for an in-progress final save step so it does not leave an empty reserved file
behind; uploads state truthfully when nothing was stored on the host; and when an agent is waiting on a question or a
terminal program has ended, Farhelm shows the uploaded file's remote path in a message strip floating over the terminal
(the same strip that reports upload errors) instead of typing the path into the terminal. Eight follow-up questions came
out of reviewing what landed:

1. **Mac downloads to network drives that use hard links and companion download-mark files:** On drives that support
   hard links, Farhelm normally places a finished download by linking it into the Downloads folder so it never
   overwrites an existing file. However, if your Mac's Downloads folder sits on a network drive that supports hard links
   while storing macOS's download mark in a separate companion file beside the saved file, linking the file leaves its
   companion file behind. Farhelm currently downloads the whole file and then refuses to save it, making that drive
   unusable for downloads. Should Farhelm keep refusing saves on those drives, plan a follow-up to use the same
   reserve-and-replace method already used for drives like exFAT and FAT (accepting its brief overwrite risk) after
   verifying it on a real Mac, or keep refusing those drives while detecting them before transferring the file?
2. **Banner style for successful background downloads:** When a download finishes after you switch to another session or
   tab, Farhelm shows a persistent banner across the top of the window until you dismiss it. Right now, a successful
   download uses the same red alert banner style as errors and warnings. Should Farhelm leave all persistent top banners
   in the existing red style, add a neutral (non-error) banner style for successful completion notices like finished
   background downloads while keeping errors, refusals, and failed opens in the alert style, or plan a broader redesign
   covering every top notice in the app?
3. **Real-Mac verification of the download warning:** The new Mac download-mark behavior and companion-file check were
   built without ever running on a real Mac, and Apple does not document its download-warning format. Should Farhelm
   ship without a manual Mac check, run a manual check on a real Mac before the next release (confirming the download
   mark is applied, opening a downloaded sample from Finder to confirm macOS's warning, and checking a drive like exFAT
   or FAT, planning code work only if something fails), or build automated Mac verification first?
4. **Seeing progress and cancelling active downloads:** Downloads now continue after you switch sessions or close a tab,
   but once you leave the original session nothing on screen shows that a download is still running, whether it is
   making progress, or how to stop it—and even inside its own session you see only "Downloading…" with no filename,
   progress, or Cancel button. Should Farhelm leave background downloads invisible and uncancellable, add a lightweight
   background indicator with filename and Cancel (without progress), or add one compact active-downloads list showing
   filename, progress, and Cancel for all running downloads?
5. **Quitting Farhelm if a network Downloads drive stalls while finalizing a download:** Quitting Farhelm already cleans
   up unfinished download folders on the Downloads drive, and now also waits for any in-progress final save step to
   finish so it does not leave an empty reserved file behind on drives like exFAT or FAT. If your Downloads folder is on
   a network drive that stops responding while a download is active or finalizing, Quit can hang until the drive
   responds. Should Farhelm leave Quit waiting, add a short timeout on Quit's wait (risking an empty or partial file
   when the timeout expires), or redesign how Quit handles download cleanup so a stalled drive never blocks Quit
   indefinitely?
6. **Large uploads refused partway showing the host's real reason:** When a large upload fails partway through—for
   example because the host's disk fills up—Farhelm can still lose the host's refusal message while stopping the upload
   and report a lost connection or that it could not confirm whether the file arrived. Should Farhelm leave large
   mid-transfer refusals as they are, or plan a follow-up so the host's actual refusal reason and "not uploaded" outcome
   reliably reach the user?
7. **Copying a shown-only uploaded file path:** When Farhelm shows an uploaded file's remote path in the message strip
   floating over the terminal instead of typing it in (for example while an agent is waiting on a permission question),
   the strip has no buttons and its text cannot be selected, so you have to retype the path by hand or upload the file
   again. Should Farhelm leave the message strip non-selectable with no buttons, add a Copy button coordinated with a
   separate Dismiss control for messages in that strip, or ship selectable text or a Copy button by itself without
   waiting for Dismiss?
8. **Anything else needed now that these file-transfer changes have landed:** Considering everything that landed, does
   anything else need a fix or follow-up?

## As the user

1. My Mac's Downloads folder lives on a file server at work. Before this update, downloading files from a session worked
   fine. Now I click a 60 MB file an agent produced, wait for the whole transfer to finish, and Farhelm refuses to save
   it—even though other apps save there with macOS's normal warning and saving to a USB stick works in Farhelm. I want
   the file saved with the usual Mac download warning, provided that warning actually holds on that drive.
2. I click a file in one session and switch to another session where I am answering an agent's question. Moments later,
   a bright red banner appears across the top of the window. I stop what I am doing expecting a failure, only to read
   that my file was saved to Downloads. After a few false alarms like that, I start ignoring red banners and miss real
   trouble.
3. On my Mac, I download a script or small program from a remote host and open it from Finder. I expect the same macOS
   download warning I get from a browser. If the mark format is subtly wrong, macOS could silently skip the warning
   without me ever knowing, or marking could fail and break every download on a Mac.
4. I start a 90 MB download from a slow remote host—or two downloads at once—and switch sessions. Minutes later, I
   realize I clicked the wrong file, or I want to know whether the transfer is still moving or stuck forever on a
   stalled remote drive. Nothing on screen shows that anything is running, and even returning to the original session
   only shows "Downloading…" with no filename, no progress, and no way to cancel short of quitting Farhelm.
5. My Downloads folder sits on an office network drive. I lose access to the network drive while a download is running
   or finishing and press Quit. Farhelm freezes until the drive comes back or I force-quit it, much like Finder hangs on
   a dead network mount. My remote sessions keep running unaffected, and on a normal drive Quit is instant and never
   leaves an empty file behind.
6. I drop a 200 MB archive onto a remote session whose disk fills up partway through. Instead of saying the disk is full
   and nothing was uploaded, Farhelm says it lost the connection and could not confirm whether the file arrived. I blame
   my network, retry the 200 MB upload, and hit the same misleading error again while worrying I left a half-written
   file on the host.
7. An agent pauses to ask a permission question. I drop a screenshot onto the session so I can reference it next.
   Farhelm sensibly avoids typing the path into the question and shows the long remote path in the message strip
   floating over the terminal. After answering the question, I try to copy that path and cannot—dragging over the strip
   selects the terminal text underneath, and there is no Copy button. Worse, if I upload another file first, the earlier
   message disappears, and once I finish using the path there is no way to dismiss the strip.
8. Four other rough edges stand out in everyday use. First, I drop three files and a folder together; all three files
   upload and appear in the session, yet a red message claims "nothing was uploaded" because of the folder. Second, I
   copy a remote file's contents to my clipboard and switch sessions (or the host drops away) while it is still reading;
   the copy is silently cancelled without a word, so my next paste inserts yesterday's clipboard. Third, now that
   downloads and dictated voice recordings keep running when I switch sessions, I drop a large file to upload and switch
   away—only to have the upload cancelled without a clear reason why one direction survives switching and the other does
   not. Fourth, if I wait for an in-session download while working in another app, the "Saved" message fades after five
   seconds before I come back (so I can miss the final name if a duplicate got numbered), and if an in-session download
   fails, the failure message omits which file failed.

## Decision

Three council members weighed each question independently and debated where they differed.

1. **Mac downloads to network drives with hard links and companion download-mark files — tentative:** Unanimous
   recommendation (all three council members, with one unsure and another flagging an avoidable limit): plan a follow-up
   to use the existing reserve-and-replace method (already used on drives like exFAT and FAT) when a companion
   download-mark file is present, contingent on a real-Mac check confirming the download mark holds throughout the save
   on a matching network drive; keep refusing saves there if it does not. Failing earlier before transferring the file
   was turned down because it only makes a needless refusal quicker on drives that can actually hold the mark.
   - _Limits:_ During the brief moment between reserving the destination filename with an empty file and replacing it
     with the finished download, another program that writes to that exact same name without checking whether it already
     exists can have its file overwritten (files already on the drive beforehand are safe), and a crash at that instant
     can leave an empty file behind. Two council members judge this necessary on macOS because there is no supported
     single step to put a file and its separate companion file in place without replacing anything (and the same gap is
     already accepted for drives like exFAT and FAT), whereas one member marks it an avoidable limit that matters on
     shared network drives until real-Mac testing shows how long the exposure lasts and whether a safer path exists.
     Separately, a drive that rejects the download mark altogether still transfers the full file before refusing
     (avoidable by checking whether the drive accepts the mark on an empty temporary file before transferring the
     contents; small because macOS creates companion files on nearly all drives that lack built-in download marks).
2. **Banner style for successful background downloads — confident:** Add a neutral (non-error) top-banner style for
   successful completion notices such as finished background downloads (including downloads that saved and opened
   cleanly), while keeping failures, refusals, and downloads that saved but failed to open in the existing alert (red)
   style. Redesigning every top banner in the app at once was turned down as unnecessary churn because finished
   background downloads are the only pure-success top notice today, while making the neutral style reusable lets future
   completion notices adopt it.
   - _Limits:_ Each finished background download still needs to be dismissed (avoidable by auto-fading, which would risk
     hiding where the file went when you are away; small). Other persistent notices that are not hard failures—such as a
     notice that Farhelm could not confirm whether a new session started, or a dictated voice recording waiting for
     you—stay in the alert style (avoidable by adding a separate warning style or moving them; small because they still
     call for attention).
3. **Real-Mac verification of the download warning — confident:** Run a manual check on a real Mac before the next
   release—running the Mac test already written for download marking, saving a small program from a host and opening it
   from Finder to confirm macOS's download warning appears (including when saving a second copy of the same file with a
   numbered name), and saving to a real drive without hard links such as exFAT or FAT—and plan code work only if
   something fails. (If item 1's follow-up is approved, checking a matching network drive is added before enabling item
   1.) Building automated Mac verification first was turned down because automated checks can verify that the download
   mark was written, but cannot easily confirm that Finder actually shows the warning dialog.
   - _Limits:_ A future macOS update could change how Apple handles its undocumented download-warning format, and macOS
     itself decides which file types warrant a prompt so Farhelm cannot promise a warning on every file type (both
     necessary). Future changes to Mac download marking will not be exercised automatically during routine non-Mac
     checks (avoidable by adding automated Mac checks; small because this behavior changes rarely and pre-release Mac
     checks cover it).
4. **Seeing progress and cancelling active downloads — confident:** Plan a follow-up to provide one compact,
   keyboard-accessible list of all active downloads reachable from any session or tab—showing each file's name, source
   session, progress (bytes received, plus total size when known), and a Cancel button—while staying out of the way when
   nothing needs to be shown. (Whether that list should also hold unseen finished download results until you return is
   weighed separately in item 8.) A lightweight background-only indicator without progress was turned down because a
   single line inside a session cannot cleanly handle multiple downloads at once, controls would move or vanish when
   switching back to the original session, and without progress you cannot tell a slow 90 MB download from a stalled
   remote drive that never times out. A permanent downloads window with full history was turned down as more than this
   needs.
   - _Limits:_ Clicking Cancel just as the file is being put into its final place can arrive too late, in which case
     Farhelm reports the completed save rather than deleting it (necessary). Quitting Farhelm or losing contact with the
     host still stops active downloads (avoidable only by keeping transfers running after Quit or adding resumable
     downloads; small because quitting is your choice and active downloads will now be visible). Finished downloads are
     not kept in a permanent history list (avoidable; small because the in-session saved message or top banner reports
     where the file landed). Progress cannot predict whether a stalled host will recover (necessary).
5. **Quitting Farhelm if a network Downloads drive stalls while finalizing a download — confident:** Leave Quit waiting
   for any in-progress final save step to finish, preserving the guarantee that an ordinary Quit on a working drive
   never leaves an empty reserved file behind. Adding a short timeout on Quit was turned down because it risks leaving
   empty or partial files on slow-but-working drives, and redesigning Quit around an interactive "wait or quit anyway"
   shutdown flow was turned down as disproportionate complexity for a rare network-drive stall when Quit already touches
   that same drive to remove unfinished download folders.
   - _Limits:_ If your Downloads folder is on a network drive that stops responding while a download is active or
     finalizing, Quit hangs until the drive recovers or you force-quit Farhelm, and force-quitting can leave hidden
     temporary files or rarely an empty file under the expected name (avoidable by running cleanup with a short timeout
     or adding an interactive shutdown flow; small because it requires an unavailable network Downloads drive during a
     download, remote sessions keep running, and the file stays on the host).
6. **Large uploads refused partway showing the host's real reason — confident:** Plan a follow-up so large uploads
   refused before or partway through the transfer reliably deliver the host's actual refusal reason (such as a full
   disk) and "not uploaded" outcome to the user instead of turning into a lost-connection or "couldn't confirm" message.
   Leaving this as is was turned down because large files are the exact uploads most likely to fill a host's disk, and a
   wrong lost-connection message sends users troubleshooting the wrong problem and retrying a doomed upload.
   - _Limits:_ If the connection genuinely drops after all bytes are sent during the host's final save step, Farhelm
     still reports that it could not confirm whether the file arrived and that retrying could create another copy
     (necessary, because nobody can know whether the host kept the file once contact is lost). An older host may also
     provide less detail until updated (avoidable by updating the host; small).
7. **Copying a shown-only uploaded file path — confident:** Plan one coordinated follow-up adding a keyboard-accessible
   Copy button on shown-only uploaded paths and a Dismiss control for messages in that strip, keeping each shown-only
   path visible in the strip across later uploads and session switches until you dismiss it while preserving
   drag-to-select on the terminal underneath. Making the message text directly drag-selectable was turned down because
   dragging over the message strip intentionally selects terminal output underneath, and shipping Copy alone without
   Dismiss was turned down because both controls belong on the same strip and keeping paths across later uploads depends
   on being able to dismiss them.
   - _Limits:_ You still paste the copied path yourself rather than having an Insert button or automatic typing once the
     agent is ready (avoidable with an Insert button; small because copy-and-paste works in every state and avoids
     typing into the wrong place). Quitting and reopening Farhelm clears the message strip even though the uploaded file
     remains on the host (avoidable by saving messages across restarts or offering an attachment browser; small because
     paths are normally used right away).
8. **Anything else needed now that these file-transfer changes have landed — tentative:** Unanimous recommendation (all
   three council members confident) on three follow-ups beyond items 1–7, while keeping background downloads as landed:
   (1) fix the mixed dropped-folder message so dropping files alongside a folder speaks only of the skipped folder
   rather than falsely saying nothing was uploaded; (2) stop silent drops and hidden failures when switching sessions or
   losing a host during a file-contents copy, showing a notice naming the file instead of silently leaving stale text on
   your clipboard; and (3) plan a separate follow-up so file uploads also finish across session switches like downloads
   and dictated voice recordings do (keeping the uploaded path—or the attached file in chat sessions—waiting when you
   return without typing into an unattended terminal, or falling back to a clearer cancellation notice if background
   uploads prove unexpectedly costly). Split recommendation (two of three council members): also retain unseen finished
   download results inside item 4's active-downloads list (including final numbered filenames and failed filenames)
   until you have had a chance to see them; the third member recommends keeping item 4's list strictly for active
   downloads and deferring unseen download results (via a simpler fix that pauses the five-second fade until the Farhelm
   window is active) and missing failure filenames to the regular follow-up queue. All three agree that remaining minor
   error-wording polish and conveniences stay in the regular follow-up queue, and updating the user guide waits for the
   next documentation refresh.
   - _Limits:_ A file-contents copy cancelled by switching sessions still needs to be repeated (avoidable by letting the
     copy finish in the background, which risks silently overwriting newer text you copied elsewhere; small because you
     are told immediately and repeating it is quick). If unseen download results are not kept in item 4's list, a
     finished download in the open session can still fade after five seconds while Farhelm is behind another app and an
     in-session download failure still omits which file failed until addressed separately (avoidable; two council
     members want unseen results handled with item 4 while one prefers deferring them to a window-active timer fix).
     Some transfer error messages still use internal wording (such as "supervisor connection lost") instead of plain
     language, and the user guide lags until the next documentation refresh (both avoidable; small).

## Why

1. The maintainer's ruling in `plans/queue/files-arrive-whole.md` refused saves on drives that _cannot hold_ the macOS
   download mark (`R-4NRBB`), whereas drives that synthesize AppleDouble companion files can hold it—the refusal comes
   from `NativeSave::publish` (`crates/farhelm-helm/src/downloads.rs`) hard-linking the temp file without its companion.
   Skipping the hard link when a companion file exists and routing directly through `publish_on_any_drive` reuses the
   already-tested reserve-mark-rename fallback (`R-SH24Q`), removes the fragile trial link (where a transient trial-link
   failure followed by a real link could strand the companion), and switching `companion(...).exists()` to
   `try_exists()?` prevents I/O errors from silently bypassing the check. Because neither AppleDouble rename behavior
   nor the duration of the empty-file reservation window on a shared network drive has been tested on a real Mac, making
   the follow-up contingent on Mac evidence protects the security boundary while leaving the maintainer to weigh
   extending `R-SH24Q`'s overwrite race to shared drives.
2. Color is read before words, and switching sessions during a download is ordinary Farhelm use. Inspecting `notices.rs`
   and `main_view.rs` confirms every other persistent top `Notice` reports trouble or an action-needed interruption, so
   a finished background download is the only pure-success banner today. Adding one reusable neutral variant to `Banner`
   (with readable text and buttons in both themes and a small spec update to `R-M97AP`) fixes the false-alarm problem
   immediately without Option C's full notice-system redesign. Downloads that saved but failed to open keep the alert
   style so the failed open stands out.
3. `mark_as_downloaded` writes an undocumented Apple extended attribute (`com.apple.quarantine` as
   `0081;<hex-time>;Farhelm;`), and `#6289` was only cross-checked with `cargo clippy --target aarch64-apple-darwin` on
   Linux. Because Farhelm refuses saves it cannot mark, a subtle macOS bug could either silently drop Gatekeeper's
   warning or break all Mac downloads. Running the existing `a_saved_file_carries_the_download_mark_from_the_start` unit
   test on a real Mac alongside a live Finder open test (using a sample known to trigger a warning from a browser, plus
   a numbered duplicate) and a real exFAT/FAT volume directly verifies what headless CI cannot.
4. Allowing downloads to survive session switches (`#6290`) removed closing the tab as the accidental way to abort a
   mistaken or stuck transfer, and `supervisor/src/service/downloads.rs` has no read timeout on a stalled remote mount.
   Without byte progress, a user cannot distinguish a slow 90 MB download from a permanent hang; without one unified
   list, controls vanish or shift when returning to the source session and a single terminal status line breaks on
   multiple concurrent downloads. `Operations` already owns every active `Work::Download` and cleans up on drop; the
   only new plumbing is periodic received-bytes reporting from `save_download`'s chunk loop (with filename, known size,
   and Cancel as an obvious first cut if streaming grows).
5. In `downloads.rs`, `file.flush()` runs before taking `NATIVE_STAGING`, so Quit only waits on fast metadata steps
   during `publish_on_any_drive`. Releasing the lock during publish (Option C as framed) breaks `#6288`'s safety fix on
   healthy exFAT/FAT drives and still does not avoid a Quit hang, because `NativeStaging::cleanup` calls synchronous
   `remove_dir_all` on that same stalled drive (and `NativeSave::create` already holds the same lock across filesystem
   I/O). Building an interactive "wait or quit anyway" flow on top of GPUI's synchronous `on_quit` teardown
   (`bootstrap.rs`) across every quit trigger adds heavy shutdown machinery for a rare broken-mount case `R-DCCV6`
   explicitly accepts, while a blind timeout (Option B) risks leaving empty reservations on slow-but-working drives.
6. PR 6 (`#6286`) set out to replace "couldn't confirm" with the host's truthful reason, yet large files—the ones most
   likely to fill a host's disk—still defeat it: `crates/farhelm-helm/src/uploads.rs` drops the unread request body on
   early refusal, closing the loopback socket while `farhelm-helm-client` is still writing so the client hits
   `TransferError::Lost` before reading the response body and `x-farhelm-upload-outcome: definitely-unpublished` header.
   Because both ends of the loopback transfer are Farhelm's own crates, reading early responses concurrently with body
   writes (or coordinated draining/HTTP/2) fixes the root cause for uploads of any size and honors the 2026-12-24 ruling
   that messages must tell the truth (`review_feedback_queue/refused-large-upload-hides-reason.md`).
7. Making shown-only uploaded paths common for waiting agents (`#6283`) and ended programs (`#6282`) turns an uncopyable
   path into a frequent dead end. Drag-selectable text conflicts with `R-QGTVP`'s deliberate drag-through to the
   terminal underneath. Coordinating `uploaded-path-cannot-be-copied.md` with
   `attachment-failure-line-cannot-be-dismissed.md` lets one change solve the strip's first interactive controls—focus
   return, click interception, keyboard access, retaining shown-only lines across later uploads and terminal recreation,
   and updating `R-QGTVP`—once rather than twice.
8. Three gaps stood out directly beside what landed. First, `DIRECTORY_TEXT` in `attachments.rs` falsely says "nothing
   was uploaded" on mixed file-and-folder drops (`review_feedback_queue/dropped-folder-says-nothing-uploaded.md`), a
   one-line fix beside PR 1's truthful non-UTF-8 wording. Second, `session-switch-drops-contents-copy-silently.md`
   leaves file-contents copies silently cancelled on session switch or hidden behind an unreachable-host card, causing
   wrong pastes; posting a clear notice avoids risking late overwrites of newer clipboard text from other apps. Third,
   landing background downloads (`#6290`) beside background voice recordings turns cancelling ordinary file uploads on
   session switch (`session-switch-cancels-running-upload.md`) into an unpredictable asymmetry (and the user guide
   already describes uploads as running in the background), warranting its own plan. Retaining unseen finished download
   results inside Q4's list (including numbered filenames and failed filenames) is a genuinely close scoping call
   against leaving `download-result-fades-unseen.md` in ordinary triage with a window-active timer fix. All three agreed
   `#6290` should stay as landed despite exceeding its line estimate, and docs updates belong in the regular docs
   refresh.

## Where the members differed

- **Q1:** In round 1, all three members chose Option B (use the reserve-and-rename fallback when a companion file is
  present, verified on a real Mac), with A and C confident (`Limits: necessary` / `small`) and B unsure with
  `Limits: avoidable` because AppleDouble rename behavior and the overwrite-race window on shared network drives have
  not been verified on a real Mac. In round 2, all three held Option B and agreed on gating the change behind a real-Mac
  check on a matching drive and removing the fragile trial link (`try_exists()`): A stayed confident (`Limits: small`),
  B moved to confident on planning the follow-up while maintaining `Limits: avoidable` on extending the overwrite race
  to shared drives without verification, and C shifted to `unsure` (`Limits: small`), concluding that extending the race
  to shared network drives belongs behind Mac evidence and an explicit maintainer nod. Best argument against: keeping
  refusal until Mac testing confirms AppleDouble rename behavior and exposure time avoids introducing an overwrite race
  on shared network drives. Result: unanimous Option B, `tentative` (C unsure; B flagged an avoidable limit).
- **Q2:** Agreed from the start in round 1 (unanimous Option B, all confident, no avoidable limit that matters), with
  all three noting that a download which saved but failed to open should remain in the alert style.
- **Q3:** Agreed from the start in round 1 (unanimous Option B, all confident, no avoidable limit that matters), with
  all three noting the existing Mac unit test should be run alongside the live Finder warning and exFAT/FAT checks.
- **Q4:** In round 1, A chose Option B (filename and Cancel split across the session line and a background indicator,
  without byte progress given the 100 MB cap) while B and C chose Option C (one compact active-downloads list for both
  current-session and background downloads with filename, source session, progress, and Cancel). In round 2, A moved
  confidently to Option C after confirming remote download reads have no timeout—making progress necessary to separate a
  slow 90 MB download from a stalled host—and agreeing that one list handles concurrent downloads more cleanly. Best
  argument against: streaming byte progress from the helm adds moderate plumbing, so all three noted shipping the
  unified list with filename, known size, and Cancel first if progress reporting grows unexpectedly. Result: unanimous
  Option C, `confident`.
- **Q5:** In round 1, A and C chose Option A (leave Quit waiting) while B chose Option C unsure (decouple download
  cleanup from shutdown and offer a "wait or quit anyway" prompt if a drive stalls). In round 2, B moved confidently to
  Option A after weighing the scope of an interactive shutdown flow against existing synchronous cleanup hangs on dead
  mounts and `R-DCCV6`, noting `file.flush()` already runs before the wait. Best argument against: a drive outage can
  itself prompt the user to quit (not two independent coincidences), and a short cleanup timeout could prevent a hang at
  the cost of risking empty or partial files on slow-but-working drives. Result: unanimous Option A, `confident`.
- **Q6:** Agreed from the start in round 1 (unanimous Option B, all confident, no avoidable limit that matters).
- **Q7:** Agreed from the start in round 1 (unanimous Option B, all confident, no avoidable limit that matters), with
  all three flagging the already-queued `uploaded-path-cannot-be-copied.md` finding alongside
  `attachment-failure-line-cannot-be-dismissed.md` and noting an Insert button could be considered later.
- **Q8 (chair correction on script comparison):** The script compares option letters only and reported unanimous
  confident agreement on Option B in round 2, whereas the chair corrected Q8 to `tentative` because the three members
  split 2–1 on one item inside Option B. In round 1, all three chose Option B and agreed on fixing the mixed
  dropped-folder message and stopping silent drops/hidden failures on file-contents copies; A and B also wanted ordinary
  file uploads to finish across session switches (which C initially left in ordinary triage because switching posts a
  notice), and B also wanted recent download results retained in Q4's list. In round 2, C joined A and B on planning a
  separate follow-up for background ordinary uploads (citing the confusing asymmetry created by background downloads
  alongside background voice recordings), and A joined B on retaining unseen finished download results in Q4's list
  (narrowed by B to unseen outcomes rather than permanent history), while C held against folding finished results into
  Q4's active-downloads list, preferring to leave unseen results to ordinary triage with a simpler window-active timer
  fix. Best argument against including unseen results in Q4: keeping Q4 strictly to active downloads prevents history
  scope creep when pausing the five-second fade until the window is active solves the unseen-notice bug directly.
  Result: unanimous confident agreement on three follow-ups (folder message, contents-copy drops, background uploads)
  and 2–1 split on retaining unseen download results in Q4's list (`tentative`).

## Members' answers

### Q1: A, first answer

#### As the user

My Mac's Downloads folder is on a file server at work. I click a 60 MB file an agent made, wait, and am told it can't be
saved. Every file fails like this, and before the update they all worked. I'd be annoyed. I'd want the file saved with
the usual macOS warning.

#### Decision

Save the file on those drives too, marked as downloaded, the same way Farhelm already saves to exFAT and FAT drives.
Check it once on a real Mac with such a drive.

#### Why

This is a regression that makes downloads unusable for the few people with such a folder. The maintainer refused saves
on drives that _can't hold_ the mark, but these drives can: macOS keeps it in a second file. The refusal comes from how
Farhelm puts the file in place.

The fallback exists and marks the name before the contents arrive. The change mostly replaces a refusal with a path
already in use, so it adds little complexity. Failing earlier (C) only makes a needless refusal quicker.

#### What the user would still run into

- **Brief overwrite risk:** if another program creates a file with exactly the same name in the instant of saving, that
  file can be lost. Files that were there before are safe. This is necessary: I know of no supported macOS step that
  puts a file and its separate mark in place together without replacing anything. The maintainer accepted the same gap
  for drives without hard links.

#### Doubts

Nobody has seen this on a Mac, including the failure. Linking the second file into place directly might avoid the
overwrite risk, but it relies on macOS internals I couldn't check.

Option: B Confidence: confident Limits: necessary

### Q1: A, final answer

#### As the user

My Mac's Downloads folder is on a file server. Saving files there worked before the update. Now each file arrives in
full and is then refused, although other apps save there without trouble. I'd want the file saved, with the usual Mac
warning.

#### Decision

Save to those drives the way Farhelm already saves to exFAT and FAT drives, with the download mark. Before a release
includes it, confirm on a real Mac with such a drive that the saved file keeps the mark.

#### Why

The maintainer wanted to refuse files that can't carry the mark. These drives probably can, and the refusal comes from
how Farhelm puts the file in place.

The Mac check should decide whether this ships, because losing the mark would silently remove a protection. Q3's check
covers exFAT and FAT, so this kind of drive must be added to it. How long the overwrite gap lasts doesn't need measuring
first.

#### What the user would still run into

- **Brief overwrite risk:** the name is first taken by an empty file. A program that avoids existing names then picks
  another one. Only a program that overwrites that name without checking, in that moment, can lose its file. This is
  necessary: I know of no supported macOS step that puts a file and its separate mark in place together without
  replacing anything.
- **A crash in that moment can leave an empty file.** This is necessary for the same reason.
- **A drive that rejects the mark entirely still refuses only after the transfer.** This is avoidable by marking the
  empty file at the start. It is small, because such drives should be very rare.

#### Doubts

If the Mac check shows that the mark is lost, keep refusing.

#### What changed

Member B is right that the Mac evidence should come before release, so I made that a condition. B also found a real
flaw: if the trial link fails for a passing reason and the real one then works, the mark is left behind. Going straight
to the fallback fixes that.

I don't agree that the overwrite risk is avoidable. B's alternative is to refuse, which means no downloads there at all.
A shared drive makes a clash slightly likelier, but the other program must still overwrite without checking.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

My Mac saves downloads to a network drive. I click a large report an agent produced, wait for it to arrive, and then
learn that Farhelm can't save it. Every retry ends the same way. Other applications can save files there. I'd want
Farhelm to work there too, with the usual Mac protection.

#### Decision

Use the fallback on drives that keep the download mark in a companion file, provided a real Mac check confirms that the
protection holds throughout the save. Keep refusing saves where it doesn't.

#### Why

The maintainer wanted to refuse files that can't carry the mark. These drives may well be able to carry it. The
difficulty is how Farhelm puts the file in place.

The fallback already marks the empty destination before replacing it with the completed file. When a companion is
present, go straight to that method. The current probe also has a weakness worth fixing. A failed trial link doesn't
establish that the next link, which publishes the file, will fail too. An error checking for the companion shouldn't
count as proof that it's absent either.

#### What the user would still run into

Another program replacing the empty reservation before Farhelm finishes could lose its file. A crash then can also leave
an empty file. The maintainer accepted these risks on drives without hard links. Extending them deserves an explicit
decision, particularly on shared drives. Removing the overwrite risk would take a way to publish the marked file
exclusively in one operation, or refusal where that's unavailable.

#### Doubts

Neither the companion behavior nor the duration of that gap on a network drive has been verified. I'd want the Mac
evidence before enabling this.

Option: B Confidence: unsure Limits: avoidable

### Q1: B, final answer

#### As the user

My Mac saves downloads to a file server. Farhelm used to save files there. Now every download runs to the end and fails,
even though other applications can save files there with the usual Mac warning. I'd want that fixed without putting
existing work on the server at risk.

#### Decision

Plan the fallback for these drives. Enable it once a real Mac check on a drive with both characteristics confirms that
the download protection survives the save.

#### Why

The maintainer's decision concerns whether the drive can hold the mark. A companion file may accomplish that perfectly
well.

The fallback already marks the reserved name before replacing its contents. Use it directly whenever a companion is
detected. A failed attempt to make a hard link inside the staging folder shouldn't be taken as proof that linking into
Downloads will also fail.

The ordinary Mac and exFAT checks in Q3 are valuable, but neither exercises this particular combination of capabilities.
Include a representative network drive before enabling the change.

#### What the user would still run into

A program that replaces the reservation before Farhelm finishes could lose its file. Files already present when the name
is reserved are safe. A crash can leave an empty reservation.

Removing the overwrite risk would require a publication method that preserves the mark and refuses replacement
atomically, or declining unsupported saves. The maintainer accepted the gap on drives without hard links. I would
explicitly extend that decision here, subject to verification.

#### Doubts

The actual duration of the exposure on a network drive remains unknown.

#### What changed

I am confident about planning the follow-up because verification is part of B. I still disagree that the overwrite risk
is established as necessary or small. We haven't established that every affected drive lacks a safer alternative, and
losing another program's file matters.

Option: B Confidence: confident Limits: avoidable

### Q1: C, first answer

#### As the user

My Mac's Downloads folder is on a network drive. Before this change, downloading files from a session worked fine. Now
Farhelm downloads a 50 MB file all the way to the end and then refuses to save it, saying the drive keeps the download
mark in a separate file—even though saving to a USB stick works. I would be annoyed that a working setup broke and
baffled why a network drive that _can_ hold the download warning fails anyway. I would want the file saved with its
normal Mac download warning.

#### Decision

Plan a follow-up so Mac downloads to drives that keep the download mark in a companion file use the existing
reserve-and-rename fallback instead of failing, and verify the behavior on a real Mac.

#### Why

Refusing those drives makes a previously working Downloads folder unusable for a reason no user could guess, while exFAT
and FAT drives already succeed using the exact same fallback. The maintainer already accepted the millisecond overwrite
race on drives without hard links; extending it to companion-file drives keeps every download properly marked and avoids
a needless regression.

In `downloads.rs`, skipping the hard link when `companion(temp_path).exists()` and going straight to
`publish_on_any_drive`'s reserve-mark-rename path is actually simpler than the current probe-and-refuse check, and
reuses tested code. Verifying on a real Mac is essential because AppleDouble behavior during rename has only been
inferred from reading.

#### What the user would still run into

- Another program creating the exact same filename during the brief moment between reserving the name and renaming over
  it can be overwritten, and a crash right then can leave an empty file. This is necessary on macOS: hard links do not
  carry AppleDouble companion files, and network shares do not universally support atomic exclusive rename.
- A drive that rejects the download mark altogether still transfers the file before failing. This is avoidable by
  marking the empty staged file at creation time before transferring, and small because macOS synthesizes companion
  files on nearly all non-xattr drives.

#### Doubts

None has tested on a real Mac whether reserving, marking the empty file, and renaming over it preserves the quarantine
warning cleanly on SMB/NFS; the Mac check must confirm this before relying on it.

Option: B Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

My Mac's Downloads folder is on a network drive. Before this update, downloading files from a session worked fine. Now
Farhelm transfers a 60 MB file to the end and refuses to save it, even though saving to a USB stick works. I would want
the file saved with its normal Mac download warning, provided that warning actually works reliably on that drive.

#### Decision

Plan a follow-up to use the existing reserve-and-rename fallback on Mac drives that keep the download mark in a
companion file, contingent on Q3's real-Mac check confirming the download warning holds throughout the save; keep
refusing if it does not.

#### Why

Refusing drives that _can_ hold the mark turns a working setup into a guaranteed failure because of how Farhelm
publishes files. Skipping the hard link when a companion file is present reuses `publish_on_any_drive` and removes the
fragile trial link in `downloads.rs`; switching `companion(...).exists()` to `try_exists()?` also ensures an I/O error
never silently bypasses the check.

However, Member B is right that nobody has verified AppleDouble rename behavior or the duration of the empty-file
reservation window over a network drive on a real Mac. Extending the `R-SH24Q` overwrite race to shared network drives
that support hard links therefore belongs behind Mac evidence and an explicit maintainer nod.

#### What the user would still run into

- Another program creating the exact same filename during the brief reserve-to-rename window can be overwritten, and a
  crash right then can leave an empty file. This is necessary on macOS: hard links do not carry AppleDouble sidecar
  files, and network shares do not universally support single-step atomic exclusive rename; refusing all saves instead
  avoids the race only by making the drive unusable.
- A drive that rejects the download mark altogether still transfers the file before failing. This is avoidable by
  marking the empty staged file at creation time, and small because macOS creates companion files on nearly all
  non-xattr drives.

#### Doubts

Neither AppleDouble behavior during rename nor how long the reservation window stays open on a high-latency shared drive
has been verified on a real Mac; a maintainer could reasonably prefer waiting for Mac evidence or a user report before
extending the overwrite race to network shares.

#### What changed

I kept Option B and `Limits: small` (disagreeing with Member B that the overwrite race is `avoidable`, since macOS
offers no atomic single-step publish for a file plus its AppleDouble sidecar), but changed `Confidence` to `unsure`,
made the follow-up explicitly contingent on Q3's Mac check, and adopted Member B's `try_exists()` check fix.

Option: B Confidence: unsure Limits: small

### Q2: A, first answer

#### As the user

I click a file, switch to another session, and a red band appears across the top of the window. I stop and read it,
expecting trouble. It says my file was saved. After a few of these I stop taking red bands seriously, and then I miss a
real one.

#### Decision

Show a finished download in a calm, neutral band. Keep red for failures, and for a file that was saved but couldn't be
opened as asked.

#### Why

Users read the color before the words. This now happens in ordinary use, whenever a download finishes after you switch
sessions, which is what Farhelm is built for.

The rule that notices keep their present look dates from when almost all of them reported trouble. All bands share one
component with one red fill, so a second style is a small change: a neutral fill, a button that reads on it, and new
reference pictures.

A review of every notice (C) isn't needed first. The new style should be reusable, so that other notices that aren't
about trouble can adopt it later.

#### What the user would still run into

- **Each success has to be dismissed:** several downloads give several bands. This is avoidable by letting them fade,
  but then someone away from the screen would miss where the file went. It is small.
- **Other notices that aren't failures stay red,** such as one about a dictated recording that is waiting for you. This
  is avoidable by moving them to the new style. It is small, because they usually do need attention.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I start a download and switch to a session where I'm concentrating on an agent's question. A red band appears across the
window. I stop to see what broke, only to read that my download succeeded. After a few of those, I'll pay less attention
to the red band when something really does break.

#### Decision

Give successful background downloads a neutral banner. Keep the persistent notice, the saved location and Dismiss. Keep
warnings and failures visually distinct from success.

#### Why

The color makes a claim before I've read the words. A routine success shouldn't demand the attention that an interrupted
upload deserves.

The shared banner currently always uses the danger color, and its buttons are designed for that background. Give that
component a neutral variant with readable text and controls in both themes. Update the existing-style rule to allow it.
Other notices can use the variant when appropriate without waiting for a review of every notice in Farhelm.

Classify the whole request. If I asked Farhelm to save and open a file and it couldn't open it, I still want the warning
and the path to the saved file.

#### What the user would still run into

None. The same information remains available until dismissed, including when several downloads finish together.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q2: C, first answer

#### As the user

I click a file link in one session and switch to another while it downloads. Seconds later, a bright red banner appears
across the top of the window. I stop what I am doing because red means something broke—only to read "Saved report.pdf to
Downloads." Good news shouldn't look like an error; after a few false alarms, I'll start ignoring red banners and miss
real failures.

#### Decision

Add a neutral (non-error) top-banner style for successful completion notices such as finished background downloads,
while keeping failures, refusals, and warnings in the existing alert style.

#### Why

A user scanning the window should immediately tell "your download finished" apart from "connection lost" or "upload
interrupted." Inspecting `notices.rs` and `main_view.rs` confirms every other persistent banner in the app reports a
failure, interruption, or problem needing attention (including undelivered voice recordings). A saved background
download is the only pure-success notice in the app, so Option C's four-tier visual system for all notices would add
design churn nobody needs today.

Adding one neutral style to `Banner` (`components/banner.rs` is ~85 lines, using existing palette tokens) is tiny, fixes
the real problem immediately, and gives future completion notices one standard style to reuse. Clean saves (`Saved` /
`Saved · opened`) should use the neutral style, while download failures (and failed opens) keep the alert style.

#### What the user would still run into

Uncertain or action-needed notices (such as an unconfirmed launch or a kept voice recording) still share the red alert
style with hard errors. This is avoidable by adding a separate warning banner style, and small because both mean
"something didn't go as planned and needs your attention," unlike a finished download.

#### Doubts

Whether a saved file whose automatic open was refused should use the neutral style (since the file saved) or the alert
style (since opening failed) is a minor call; alert is safer so the user notices it didn't open.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

On my Mac I save a script that an agent wrote and open it from Finder. I expect the warning I get for anything
downloaded. If it doesn't appear, I won't notice that a protection is missing. If the marking itself fails, no download
works at all, and I notice at once.

#### Decision

Before the next release, try it on a real Mac: save a small program from a host, open it from Finder and look for the
warning. Also save to an exFAT or FAT drive. Plan more work only if something fails.

#### Why

A release note promises this protection, and it has never been seen working. The mark's format comes from published
descriptions, not from Apple. Farhelm refuses to save what it can't mark, so a mistake could break every download on a
Mac. A few minutes of checking is cheap against that.

An automated test (C) can show that the mark is attached, but not easily that Finder warns, which is what matters. A Mac
test for the mark is already written, but neither the Mac part of the release checks nor the on-demand Mac job runs the
tests of that part of Farhelm. Run it during this check, and add it to the release checks if that is as simple as it
looks.

#### What the user would still run into

- **A later macOS version could change how it treats the mark.** This is necessary, because Apple doesn't document the
  format.

#### Doubts

The check needs somebody with a Mac, or the Mac test machines used for releases. If nobody is assigned, it won't happen.

Option: B Confidence: confident Limits: necessary

### Q3: B, first answer

#### As the user

I download a program produced on a host and open it later from Finder. I'd expect the same precautions my Mac takes with
a browser download. If Farhelm silently missed a step, I might never know that I was missing a warning.

#### Decision

Before the next release, verify the warning on a real Mac and check a real drive without hard links. Run the existing
Mac test as part of that check. Fix any failure before relying on the protection.

#### Why

There already is a Mac-only automated test. It reads the attribute before and after publication and simulates the
absence of hard links. The separate companion-file test creates its own companion files. Neither establishes what Finder
actually does or how a real exFAT volume handles the rename. The report records compilation only.

Use a harmless sample that demonstrably gets a warning when obtained through a browser on that Mac. Compare fresh copies
through Farhelm, including a numbered duplicate. Make sure the sample can actually be opened in the intended way.
Farhelm creates ordinary files without execute permissions, so an inability to run a bare executable wouldn't establish
that the mark worked.

Check the mark on the final file and confirm that the companion follows it. Include the network-drive case before
enabling Q1.

#### What the user would still run into

macOS decides which files warrant a warning. A successful check doesn't mean every file will prompt, and Farhelm
shouldn't promise that.

#### Doubts

The actual Mac behavior remains unverified. That's the reason to require the check.

Option: B Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

When I download a script or binary from an agent running on a remote host, I expect macOS to warn me before running it,
just like a browser download. If Farhelm's mark format is subtly wrong, macOS could silently skip the warning—leaving a
broken security boundary I'd never notice until too late—or fail every download on my Mac.

#### Decision

Run a manual check on a real Mac before the next release—running the existing macOS download-mark test, saving a small
program from a host and opening it from Finder to confirm macOS's download warning, and testing a mounted exFAT/FAT
drive—and plan a code follow-up only if something fails.

#### Why

The quarantine mark is a security boundary built on an undocumented Apple xattr format (`0081;<hex>;Farhelm;`), and
neither `setxattr`, `fchmod` on macOS exFAT/FAT, nor AppleDouble companion-file detection has ever executed on macOS.
Shipping security-boundary code untested on its only target OS is unacceptable.

Option C's automated macOS CI job is not the right answer here: Farhelm's CI is Linux-focused and on-demand, the Rust
unit test `a_saved_file_carries_the_download_mark_from_the_start` already exists in `downloads.rs`, and a headless CI
runner still cannot prove that Finder and Gatekeeper show the actual warning dialog. A quick pre-release check on a real
Mac tests both the Finder warning and real macOS filesystems directly.

#### What the user would still run into

- Future edits to download marking won't run the macOS unit test automatically on Linux CI. This is avoidable by adding
  a macOS CI job, and small because this code rarely changes and Mac release testing covers it.
- A future macOS update changing Apple's undocumented quarantine behavior can only be caught on a real Mac, which is
  necessary.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I click a file on a slow remote host and move on. Ten minutes later I wonder whether it is still coming, or whether I
clicked at all. Or I clicked the wrong 90 MB file and want it to stop. Nothing on screen helps. Even in the session
itself I see only "Downloading…", with no name and no way to stop it.

#### Decision

While a download runs, show its file name and a Cancel button. In its own session, that goes in the existing
"Downloading…" line. After you leave, a small, quiet indicator elsewhere in the window shows the same.

#### Why

Letting downloads continue was right, but it took away the only way to stop one short of quitting. A download from a
host that stops responding can now stay stuck, unseen. Quitting also ends downloads that the user may have forgotten.

Farhelm already keeps running downloads in one place, and dropping one there stops it and cleans up. So Cancel is cheap,
and most of the work is the display. The same finding is in the review queue, and one change should cover both places.

A downloads window with history (C) is more than this needs, since files are limited to 100 MB. The indicator mustn't be
a full-width band, which would get in the way.

#### What the user would still run into

- **No percentage:** you see that a download runs, not how far it is. This is avoidable by having the part that saves
  the file report its progress. It is small with the 100 MB limit, a visible name and Cancel.

#### Doubts

Where the indicator goes needs design care. On very slow connections people may want progress sooner than I expect.

Option: B Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I start a 90 MB download from a slow host and switch sessions. Later I wonder whether it is still moving or stuck, or I
realize it was the wrong file. Nothing shows it. Even in its own session I see only "Downloading…", and clicking that
line removes it for good.

#### Decision

Show one compact list of running downloads that can be reached from any session. Each entry has the file name, its
session, how much has arrived and a Cancel button. The list appears only while there is something to show, and works
from the keyboard.

#### Why

One place that always works is easier to learn than a line in one session and an indicator elsewhere. It also handles
several downloads at once, which the single line can't.

Progress is worth its cost because a download has no time limit when the host stops sending. Without progress, a slow
transfer and a stuck one look the same, and I can't tell whether to cancel.

Farhelm already tracks every running download in one place, and dropping one cleans up after it. The new work is
reporting the amount received, because today the answer comes only at the end. That is moderate, contained work. If it
grows, ship names, sizes and Cancel first.

#### What the user would still run into

- **Cancel can come too late,** when the file is already being put in place. This is necessary, and Farhelm should then
  say that it was saved.
- **Quitting still ends downloads.** This is avoidable only by keeping Farhelm running after you quit. It is small,
  because the user chose to quit and can now see what is running.

#### Doubts

The list must stay small. A permanent downloads window with history would be too much.

#### What changed

I moved from B to C. The others pointed out that a stalled download never times out, and I confirmed that in the code. I
had listed "is it still coming?" as a main worry, and then chose a design that couldn't answer it. One list is also
simpler than my two displays.

Option: C Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I start three downloads from a remote session, switch to another agent, and realize I clicked the wrong archive. I want
to stop that one and see whether the other two are moving. Going back to the original session should help, but even
there a single “Downloading…” doesn't tell me which files are running.

#### Decision

Give the window one compact, keyboard-accessible list of active downloads, with the file, source session, progress and
Cancel for each. Make it available regardless of which session or tab is open.

#### Why

Whether I happen to be looking at the original terminal shouldn't change my control over the transfer. A background-only
indicator would disappear precisely when I went back to investigate.

Farhelm already tracks each save independently above the terminal, including repeated downloads of the same name. The
additional work is reporting progress from the helm, which currently replies only at the end, and making cancellation
truthful. Show bytes received, with an estimated total when useful. The file can change size during the read.

Keep the list compact when idle. There's no need for a permanent download history to solve this.

#### What the user would still run into

Cancellation may come too late once the file is being put in place. Report the actual result if the save wins. Never
delete a completed file to make Cancel appear to have worked.

Quitting still interrupts active transfers. Continuing across Quit would require independent transfer ownership or
resumable downloads. That's a small limitation given the deliberate choice to quit and the ability to start again.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q4: B, final answer

#### As the user

I start two downloads from a remote host. One is a small report and the other a 90 MB archive. Five minutes later I'd
like to know whether the archive is nearly done, still moving slowly, or has stopped making progress. If I clicked the
wrong one, I want to cancel just that download without going back to its session.

#### Decision

Provide one compact, keyboard-accessible list of active downloads across the window. Show the filename, source session,
progress and Cancel for each. Keep it out of the way when nothing is running.

#### Why

A filename tells me which transfer I'm waiting for. Progress tells me whether waiting is worthwhile. The 100 MB limit
bounds the amount of data, but says little about the time involved. A stalled remote file read has no deadline.

The window already tracks individual saves independently of the terminal. Reporting bytes received requires additional
communication from the helm, which currently answers only when the save ends. That's worth doing. Occasional updates
suffice, and showing bytes received avoids promising an exact percentage when the source file can change during
transfer.

One list also handles several simultaneous downloads without squeezing several controls into a terminal's single status
line.

#### What the user would still run into

Progress cannot predict whether a stalled host will recover. Cancellation can arrive after the final save has begun, in
which case Farhelm should report the actual result.

Quitting still interrupts downloads. Supporting continuation across Quit would require resumable transfers or
independent ownership. That's a small limitation for an explicit Quit.

#### Doubts

None.

#### What changed

A's proposal is a useful first delivery if progress reporting takes longer. I wouldn't stop there. The user deciding
whether to cancel a slow transfer needs evidence that it is moving, whatever the size limit.

Option: C Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I click a 90 MB file on a slow connection and switch to another session to keep working. A minute later, I realize I
clicked the wrong file—or the host's drive stalled and it's hanging forever. Right now, once I leave that session,
nothing on screen shows the download is still running, how far along it is, or whether it's moving, and there is no way
to cancel it short of quitting Farhelm. Even while staying in the session, all I see is "Downloading…" with no filename,
progress, or Cancel button.

#### Decision

Plan a follow-up to show a compact active-downloads list with filename, progress, and a Cancel button for all running
downloads—whether started in the current session or continuing in the background—appearing only while downloads are
active.

#### Why

Letting downloads survive switching sessions removed the old (accidental) escape hatch of closing the tab to stop a
mistaken or stalled transfer. Showing Cancel only for _background_ downloads (Option B) would create a baffling quirk
where you cannot cancel a download while looking at its session, only after switching away. And because
`supervisor/src/service/downloads.rs` has no read timeout on a stalled remote mount, progress is what lets a user
distinguish a slow 90 MB transfer from a permanent hang.

In the code, `Operations` already owns every active `Work::Download` across sessions, and dropping its task already
aborts the host transfer and cleans up staging. Adding progress does require the helm to report received bytes instead
of replying once at EOF, which is moderate work, not extreme complexity.

#### What the user would still run into

- Quitting Farhelm or losing the connection to the helm still stops active downloads; this is necessary because the
  embedded transfer stops with the app.
- Finished downloads are not kept in a persistent history list with a "Reveal in Finder" control; this is avoidable by
  retaining completed entries, and small because the status line or banner already names the saved path.

#### Doubts

Streaming byte progress from the helm is the one non-trivial piece; if it turns out unexpectedly complex, shipping
filename, known size, and Cancel for all active downloads first still removes the worst trap.

Option: C Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I start two or three downloads from a slow remote host—one of them a 90 MB archive—and switch to another session. A
minute later I want to cancel one I clicked by mistake and check whether the others are still moving or stuck. Right now
nothing on screen shows them once I leave, and even inside the original session a single "Downloading…" line gives no
filename, no progress, and no Cancel button.

#### Decision

Add one compact, keyboard-accessible list of all active downloads—both in the current session and in the
background—showing each file's name, source session, progress, and Cancel button, and staying out of the way when no
downloads are running.

#### Why

All three members agree users need filename and Cancel in both places without a browser-style download history manager.
One compact active-downloads list beats Member A's split design (editing the terminal's one-line status bar plus adding
a separate background indicator) because a single status line cannot cleanly represent multiple concurrent downloads in
one session, and controls shouldn't vanish or move when you switch back to check on a transfer.

Byte progress is also worth the helm reporting change despite the 100 MB cap: on a slow link 90 MB takes minutes, and
`supervisor/src/service/downloads.rs` has no read timeout on a stalled remote mount. Without progress (bytes received,
plus total when known), you cannot tell a healthy slow download from a permanent hang. `Operations` already owns every
active `Work::Download` and cancels cleanly on drop; reporting received bytes from `save_download`'s existing chunk loop
is moderate, bounded work.

#### What the user would still run into

- Clicking Cancel right as the file finishes publishing may lose the race; Farhelm should report the completed save
  rather than deleting it. This is necessary.
- Quitting Farhelm or losing the connection to the helm still stops active downloads; this is necessary because the
  embedded transfer stops with the app.
- Finished downloads are not kept in a persistent history list; this is avoidable, and small because the status line or
  banner already reports where the file landed.

#### Doubts

If streaming byte progress from the helm turns out unexpectedly complex, shipping the unified active-downloads list with
filename, known size, and Cancel first still removes the worst trap.

#### What changed

I held Option C and answered Member A's points directly: Option C needs no history window or full-width band, avoids
splitting one feature across two surfaces that break on parallel downloads, and justifies byte progress because stalled
remote reads have no timeout. I also added Member B's late-cancel race case.

Option: C Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

My Downloads folder is on a network drive. I leave the office with a download running, the drive drops away, and I quit
Farhelm. The app freezes and I force-quit it. It's irritating, but I'd blame the drive, which freezes Finder too. My
sessions keep running. I'd have to be very unlucky to hit the exact moment of the final save.

#### Decision

Leave it. Quit may wait for a drive that has stopped responding.

#### Why

This needs an unusual Downloads folder, a drive that stalls and a Quit at that moment. The harm is a force-quit and a
download to repeat.

The problem is also older and wider than the question says. Quit has always deleted unfinished downloads from that same
drive, so it could already hang there while a download ran. Option C therefore wouldn't fix it, because the deletion
still has to touch the stalled drive. Farhelm's rules also accept trouble caused by a broken drive on your own computer.

If somebody reports this, the right fix is to give all of Quit's work on that drive a couple of seconds and then exit.

#### What the user would still run into

- **Quit can freeze while the drive is stalled,** and a force-quit may leave an empty or partial file. This is avoidable
  with the time limit above. It is small: a typical user keeps Downloads on their own disk, and the original file is
  still on the host.

#### Doubts

A time limit might take only a few lines, and another rule says that Quit is prompt. Somebody could reasonably choose B
for that reason.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

My Downloads folder is on an office network drive. The connection drops while a file is downloading, and I quit. Farhelm
freezes, and I force-quit it. That's annoying, but my sessions keep running and I can download the file again.

#### Decision

Leave it. Quit may wait for a Downloads drive that has stopped responding.

#### Why

It needs an unusual Downloads folder, an outage and a running download. The harm is a force-quit and a repeated
download.

Member B's proposal is the more complete design, but it is a lot for this case. It needs a window that stays alive while
the app shuts down, a new question, and a cleanup that can be abandoned halfway. Those are new states in the part of the
app that most needs to be simple, and Quit can also come from logging out or restarting the computer. At the end the
user still chooses between waiting and leaving debris, which is what force-quit offers today.

Shortening the lock alone doesn't help, as all three of us found, because Quit also deletes unfinished downloads from
the stalled drive. Farhelm's rules accept trouble from a broken drive on your own computer.

#### What the user would still run into

- **Quit can freeze while the drive is stalled,** and a force-quit may leave a hidden folder, or rarely an empty file
  under the expected name. This is avoidable by doing the cleanup in the background and exiting after a couple of
  seconds. It is small: a typical user keeps Downloads on their own disk, and the original is still on the host.

#### Doubts

If somebody reports this, I'd add the short time limit and no question.

#### What changed

My answer didn't change. B is right that an outage can be the reason for quitting, so the two aren't independent
coincidences. That makes the freeze somewhat likelier for people with such a folder, but there are still few of them and
the harm is still small.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I download something to my office network drive, lose the connection, and quit Farhelm to leave for the day. If the app
stops responding, I'll eventually force-quit it. I'd like it to close normally, and I'd be especially unhappy to find an
empty report under the name I expected the next morning.

#### Decision

Keep Quit responsive and separate download cleanup from other shutdown work. If a drive won't respond and Farhelm can't
safely finish cleanup, explain what's stuck and offer a choice to wait or quit anyway with a warning about leftovers.

#### Why

A drive outage can itself be why I quit. The timing isn't necessarily two independent coincidences.

Shortening the lock alone won't solve this. Creating staging files takes the same lock, and Quit itself removes
directories synchronously on the main thread, before other cleanup. A timeout that silently abandons everything risks
leaving an apparently successful file behind.

Stop admitting saves promptly. Keep each save responsible for finishing or undoing its reservation, allow unrelated
cleanup to proceed, and keep the window responsive if that work stalls. This is more involved than changing the lock,
but preserves the ordinary Quit guarantee on working drives.

#### What the user would still run into

A drive that doesn't answer cannot confirm whether a rename or cleanup succeeded. Choosing immediate exit then may leave
hidden staging or an empty reservation. Avoiding the empty reservation altogether would require a different publication
method on those drives. Waiting retains the chance of clean completion.

#### Doubts

The project deliberately accepts hangs on unhealthy filesystems. A special shutdown path may be disproportionate if real
drive stalls here are exceedingly uncommon.

Option: C Confidence: unsure Limits: small

### Q5: B, final answer

#### As the user

I leave the office while a download is running and lose access to my network drive. I quit Farhelm, it stops responding,
and eventually I force-quit it. My sessions are still running, but I may have to download the file again. I'd be
irritated, especially if I found an empty file in Downloads.

#### Decision

Keep the current Quit behavior for now. Preserve the guarantee that an ordinary Quit on a working drive won't leave an
empty reservation behind.

#### Why

The file contents are flushed before the part that Quit waits for. The new wait protects the short interval in which
Farhelm claims the destination name and puts the complete file there.

A stalled drive can already block Quit while Farhelm creates or removes temporary download folders. Fixing the whole
problem would require moving all that work off the shutdown thread, coordinating outstanding saves and keeping the app
responsive enough to offer a meaningful choice during shutdown.

That is substantial machinery for an unusual destination combined with a drive outage. A simple timeout would introduce
a new failure on slow but functioning drives. The project's existing tolerance for unresponsive filesystems weighs in
favor of leaving this alone.

#### What the user would still run into

Quit can freeze until the network drive responds. Force-quitting can leave temporary files or an empty destination.
Avoiding the freeze would require the broader shutdown work above. The limitation is small because it requires an
unavailable Downloads drive during an active save, and the original file and remote sessions survive.

#### Doubts

I'd reconsider if users report this happening regularly.

#### What changed

The strongest argument was the scope of a correct fix. I still think losing access to a drive can prompt someone to
quit, so the timing isn't entirely coincidental. But the existing cleanup can hang too, and the added wait excludes the
expensive content flush. The broader redesign is difficult to justify on present evidence.

Option: A Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I am done working and press Quit. If my Downloads folder happens to live on a network drive that stopped responding at
the exact moment a download is finishing, Farhelm would hang on Quit until the drive comes back or I force-quit. In
ordinary use with a normal drive, Quit is instant and never leaves an empty file behind.

#### Decision

Leave Quit waiting for any in-progress final save step to finish, accepting that a hung network Downloads drive at Quit
time requires waiting for the drive or force-quitting Farhelm.

#### Why

Checking `downloads.rs` reveals two facts that undermine the alternatives. First, Option C (releasing the lock during
`publish`) breaks what `#6288` fixed—Quit could fall between creating the empty reserved file and renaming over it on
healthy exFAT/FAT drives—and wouldn't even prevent a Quit hang, because `NativeStaging::cleanup` itself calls
`std::fs::remove_dir_all` synchronously on that same stalled network drive (and `NativeSave::create` already held that
same lock across filesystem I/O).

Second, `file.flush()` already runs _before_ the lock, so the locked publish step is only fast metadata operations.
Hanging requires both keeping Downloads on a network drive and that drive stalling at the exact moment of Quit while a
download is active—a rare double coincidence that `R-DCCV6` explicitly accepts, with small consequences since remote
sessions live on supervisors and force-quitting loses no user work. Adding Option B's timeout would require detaching
cleanup threads and risking empty or partial files on slow-but-working drives.

#### What the user would still run into

If Downloads is on a network drive that stalls while a download is active or finalizing, Quit hangs until the drive
responds or you force-quit. This is avoidable by running Quit's download cleanup on a helper thread with a short timeout
(at the risk of leaving an empty or staging file behind), and small because the combination is rare and force-quitting
loses no sessions or work.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I finish working and press Quit. If my Downloads folder is on a network drive that just stopped responding while a
download is active or finalizing, Farhelm hangs until the drive recovers or I force-quit it—just like Finder hangs on a
dead network mount. My remote sessions keep running unaffected, and on any normal drive Quit is instant and never leaves
an empty file behind.

#### Decision

Leave Quit waiting for any in-progress final save step to finish, accepting that a stalled network Downloads drive at
Quit time requires waiting for the drive or force-quitting Farhelm.

#### Why

Member B makes a fair point that a drive outage can itself prompt the user to quit, so the two events aren't always
independent. Even so, Member B's proposed fix—intercepting Quit to run download cleanup off the main thread and showing
an interactive "Wait / Quit anyway with leftovers warning" dialog—is disproportionate complexity for a rare failure
mode.

In `farhelm-gui/src/bootstrap.rs`, `on_quit` runs synchronously during GPUI's app-quit teardown, not behind a
cancellable pre-quit flow. Building an interactive shutdown path across every quit trigger (Cmd+Q, menu, window close,
signals) with its own UI, focus, and recovery states would add substantial subtle complexity to handle a hung
local/mounted filesystem that `R-DCCV6` explicitly accepts—and Quit already performed synchronous `remove_dir_all` on
that same drive before `#6288`. Force-quitting loses no remote sessions or agent work, and the file remains on the host.
If real users ever hit this, a simple short timeout on Quit's cleanup (Option B) would be far simpler than a new
shutdown dialog, without risking empty files on slow-but-working drives today.

#### What the user would still run into

If Downloads sits on a network drive that stalls while a download is active or finalizing, Quit hangs until the drive
responds or you force-quit (which may leave a partial or empty file). This is avoidable with a timed cleanup thread or
Member B's shutdown prompt, and small because network Downloads drives stalling at Quit are rare and force-quitting
loses no sessions or work.

#### Doubts

None.

#### What changed

I held Option A after weighing Member B's revised Option C proposal and checking `bootstrap.rs`. While Member B rightly
noted a drive outage can trigger Quit, adding an interactive pre-quit interception and dialog flow is far too heavy for
a rare hung-mount case explicitly accepted under `R-DCCV6`.

Option: A Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I drop a 200 MB archive on a remote session, and the host's disk fills up. Farhelm says that it lost its connection and
can't tell whether the file arrived. I check my network, try again and get the same answer. I'd never think of the disk.
If it said "the disk is full", I'd fix it in a minute.

#### Decision

When a host refuses or stops an upload partway, always show the host's reason and say that the file was not uploaded.

#### Why

A full disk on a development machine is ordinary, and large files are the likeliest to hit it. The message is worst
exactly when it is needed, because it sends the user after the wrong problem.

The maintainer has already decided that messages which are untrue or point the wrong way get corrected. This plan did
that for uploads, and this case undoes it for large files.

Farhelm knows the reason, but the answer can be lost because it stops listening while the app is still sending. The fix
is contained: accept and discard the rest of the file within a limit, or have the app look for an answer before it
reports a lost connection. The second also covers very large files. The finding is already in the review queue.

#### What the user would still run into

- **"Couldn't confirm" after a real disconnection in the final step.** This is necessary, because nobody can know then
  whether the host kept the file.

#### Doubts

The race is documented in the code, but nobody has measured how often it happens. The fix should be tested by refusing
many large uploads partway.

Option: B Confidence: confident Limits: necessary

### Q6: B, first answer

#### As the user

I attach a large archive. A minute later Farhelm says it lost the connection and can't confirm whether the file arrived.
The session still works. I try again and waste another minute. If the host ran out of space, I want to know that so I
can free some.

#### Decision

Make sure a host's refusal gets through, including the reason and whether anything was stored. Keep saying the outcome
is unknown when the answer really was lost.

#### Why

Farhelm already knows the difference between a failed write and a lost answer during the final save. Losing that
distinction because the app is still sending bytes defeats the work that went into obtaining it.

The current client test explicitly accepts either the refusal or a lost connection. Both have been observed for an early
refusal. The host's disk failure also produces a concrete reason that can be lost on the same route.

Arrange for the client to receive the refusal while stopping the upload. Avoid making the user send the entire remaining
archive just to hear that it was rejected. Verify an early refusal and a failure partway through a large transfer,
alongside a genuinely lost final reply.

#### What the user would still run into

If contact is lost after the host may have stored the file but before it answers, Farhelm cannot know the outcome from
that exchange. A retry can create another copy. Say so. An older host may also supply less information until updated.

#### Doubts

The frequency of lost mid-transfer refusals is unknown. The misleading diagnosis and the cost of repeating a large
upload justify the follow-up.

Option: B Confidence: confident Limits: necessary

### Q6: C, first answer

#### As the user

I drop a 200 MB archive onto a remote session whose disk fills up after 40 MB. Instead of telling me "disk full — not
uploaded," Farhelm says the connection to the helm was lost and that it couldn't confirm whether the file uploaded. The
helm is right on my machine and fine, so I think it's a flaky glitch, retry the 200 MB upload, and hit the same
misleading error again while worrying I left half a file on the host.

#### Decision

Plan a follow-up so large uploads refused before or partway through the transfer reliably deliver the host's actual
reason and "not uploaded" outcome to the user instead of turning into a lost-connection / "couldn't confirm" error.

#### Why

PR 6 specifically aimed to replace "couldn't confirm" with the truth when a host's disk fills up, yet large files—the
exact uploads most likely to fill a disk—still break it. In `uploads.rs`, returning an early error drops the unread
request body, closing the loopback TCP socket while `farhelm-helm-client` is still writing; the client hits a write
error (`TransferError::Lost`) before reading the response carrying both the host's error text and
`x-farhelm-upload-outcome: definitely-unpublished`.

Both ends of this loopback link are Farhelm's own crates (`farhelm-helm` and `farhelm-helm-client`). Using full-duplex
early-response reading on the client (or HTTP/2 over loopback, or coordinated half-close/draining) fixes the root cause
for uploads of any size without arbitrary caps, and directly honors the 2026-12-24 ruling that messages must tell the
truth.

#### What the user would still run into

If the connection to the host genuinely drops after every byte has been sent during the final commit step, Farhelm still
reports "couldn't confirm whether it uploaded." This is necessary: nobody can know whether the host published before the
link died.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q7: A, first answer

#### As the user

I drop a log file on a session just as the agent asks for permission. Farhelm rightly doesn't type the path into the
question and shows it in a message instead. I answer, and now I want to give the agent that path. It's long, it has a
random identifier in it, and I can't select it. I'd drop the file again, grumbling. If I attach something else first,
the message with the path disappears.

#### Decision

Put a Copy button on every message that shows an uploaded file's path, and a close button on attachment messages. A
message with a path stays until you close it, even if a later upload succeeds.

#### Why

Farhelm shows the path so that you can use it, and today you can't. Not typing into questions was the right change, and
it made this more common.

Copy and close belong together. The messages have no close button because one can be the only record of a path. Once you
can copy the path and close the message yourself, Farhelm no longer needs to clear it for you. Doing both at once avoids
designing the same small area twice.

The brief missed that this is already in the review queue, as `uploaded-path-cannot-be-copied`. That item also suggests
an Insert button.

#### What the user would still run into

- **You still paste the path yourself,** which replaces what was on your clipboard. This is avoidable with an Insert
  button that works once the agent is ready. It is small, because copy and paste is familiar and quick.

#### Doubts

Insert might turn out to be the button people want most. It can be added later without changing the rest.

Option: B Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

I drop a screenshot while an agent is asking for permission. Farhelm sensibly leaves the question alone and shows me a
long path. I answer the question, then want to put that path in my next prompt. Dragging over it selects the terminal
underneath. Uploading another screenshot can make the first path disappear altogether.

#### Decision

Give each shown-only path a keyboard-accessible Copy path button and a separate Dismiss action. Keep the path available
across later uploads and session switches until I dismiss it. Never type it later on my behalf.

#### Why

The path is the useful result of the upload. Copy lets me decide when and where to use it. Selecting message text would
compete with the deliberate ability to drag through the overlay to select terminal output.

There is already a separate queued finding for copying uploaded paths, `uploaded-path-cannot-be-copied.md`, as well as
the dismissal finding. Handle them together. Successful uploads and recordings currently clear earlier lines, so adding
a button alone leaves an ordinary way to lose the opportunity to use it.

Keep the actual path with the message when the terminal is recreated. Use the existing clipboard control so an older
pending contents copy can't subsequently replace it.

#### What the user would still run into

After quitting and reopening Farhelm, the uploaded file remains on the host but the message won't be there. Recovering
it would require saving these messages or offering a way to browse the session's attachments. Most users will use the
path while composing the current prompt.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q7: C, first answer

#### As the user

My agent pauses to ask a permission question. I drop a screenshot into the session so I can refer to it next. Farhelm
wisely doesn't type the path into the prompt and instead shows the uploaded remote path in a message above the terminal.
After answering the agent's question, I try to select or copy that path—and can't. I either have to retype a long random
path by hand or drop the file a second time, creating a duplicate. Worse, even after I finish using the path, the
message stays pinned over the bottom right of the terminal with no way to dismiss it.

#### Decision

Plan one coordinated follow-up to add a Copy button on shown-only uploaded paths and a Dismiss control for attachment
messages, keeping drag-to-select on the terminal underneath working.

#### Why

Making shown-only paths vastly more common (PR 3 for waiting agents, PR 2 for ended programs) turns an uncopyable path
into an immediate usability dead end. It should be a Copy button rather than drag-selectable text because PR 5
deliberately passes drags through the overlay strip so users can select terminal text covered by it (`R-QGTVP`).

Coordinating Copy with the queued Dismiss finding (`attachment-failure-line-cannot-be-dismissed.md`)—and the
already-queued `uploaded-path-cannot-be-copied.md`—is clearly better than Option C: today the strip has zero buttons and
a single `OnPress::Keep` scroll stop. Adding the first interactive controls requires solving focus return, click
interception, keyboard tab order, and updating `R-QGTVP` once instead of twice, and lets users clear the strip right
after copying the path.

#### What the user would still run into

- Uploading another file that succeeds still clears earlier attachment messages, including an earlier uncopied
  shown-only path, unless shown-only lines are kept until dismissed. That is avoidable (keep shown-only lines until
  dismissed or copied) and small—and easy to include in the same follow-up.
- You still paste the path yourself rather than Farhelm auto-typing it once the question closes, which is
  necessary/intentional because you may no longer want it typed there.

#### Doubts

Whether to also add an "Insert" button alongside Copy when the terminal is ready is a nice-to-have; Copy alone works in
every state, including ended terminals and pasting into another session.

Option: B Confidence: confident Limits: small

### Q8: A, first answer

#### As the user

I've learned that a download keeps going when I switch sessions. So I drop a large file on a session and switch, and
that upload is cancelled. I can't guess why one direction works and the other doesn't.

Another time I drop three files and a folder together. Farhelm says "nothing was uploaded", although the three files
were.

#### Decision

Yes, three things:

- An upload should also finish after you switch sessions, with its path or attachment waiting when you return.
- The folder message should speak only of the folder.
- Copying a file's contents should say so if switching sessions cancels it.

#### Why

Switching sessions is the most ordinary thing in Farhelm, and it shouldn't undo work. Dictated recordings and downloads
already survive it, so ordinary files are the odd one out. That is the largest of the three and needs its own plan.

The other two follow decisions the maintainer has already made: untrue messages get corrected, and cancelled actions
don't stay silent. The folder message is a change of one sentence.

All three are in the review queue but not yet triaged. The documentation page on working in a session is also out of
date, which the next docs refresh should pick up.

#### What the user would still run into

- **"Saved to …" fades after five seconds** in the session you have open, so you can miss it while in another app. This
  is avoidable by keeping it until you return. It is small, because the file is in Downloads.
- **Quitting ends running transfers.** This is avoidable only by keeping Farhelm running after you quit. It is small,
  because quitting is your choice.

#### Doubts

Finishing uploads in the background may cost more than expected, as it did for downloads. If so, the notice should at
least say that switching cancelled the upload and that the file must be attached again.

Option: B Confidence: confident Limits: small

### Q8: A, final answer

#### As the user

Downloads now survive switching sessions, so I expect uploads to as well. I drop a large file, switch, and it's
cancelled. Another time I copy a file's contents, switch, and paste yesterday's text. Or I drop files with a folder and
read "nothing was uploaded", although the files were.

#### Decision

These belong in the follow-up:

- **Folder message:** say that only the folder was skipped.
- **Copying a file's contents:** if switching sessions cancels it, or the host drops away, show a notice that names the
  file.
- **Uploads:** let them finish after a switch, with the path or attachment waiting when you return. This gets a plan of
  its own.

With Q4's list: keep a finished download's result until you have had a chance to see it.

These stay in ordinary triage: internal words in some upload errors. The outdated guide page goes to the next docs
refresh.

#### Why

The first two follow decisions already made: untrue messages get corrected, and nothing is cancelled silently. Both are
small.

Uploads are the larger item. The same switch now treats two similar transfers differently, for a reason no user could
guess. The cancellation has no reason of its own in the rules, and dictated recordings already survive it.

#### What the user would still run into

- **A cancelled copy has to be repeated.** This is avoidable by finishing it in the background, but a late result could
  replace something you copied since. It is small, because repeating it is quick and you are told.

#### Doubts

Background uploads may cost more than expected. If so, the notice should at least say that switching cancelled the
upload and that the file must be attached again.

#### What changed

I took up B's point about keeping recent results, because Q4's list gives them a natural place. It removes a limit I had
accepted.

C is right that a cancelled upload isn't silent, so it is less urgent than the other two. I still include it, because
the notice doesn't say that switching was the cause, and it says that Farhelm can't tell whether the file arrived.
Ordinary triage would only ask the same question again.

Option: B Confidence: confident Limits: small

### Q8: B, first answer

#### As the user

I drop a folder and two files together. Both files appear, but Farhelm says nothing was uploaded. Later I copy a remote
file's contents, switch sessions to paste them and get yesterday's clipboard instead. Or I wait for a download in
another app and come back to no indication of where it went.

#### Decision

Fix the mixed-drop message, make interrupted or failed contents copies visible, and make download results identifiable
and available when I return. Follow up separately on uploads interrupted by switching sessions. Keep the landed
background-download behavior.

#### Why

The folder message speaks for the entire drop even though each item is handled independently. “Skipped assets because
it's a folder. Only files can be attached.” would suffice. Chat failures should likewise talk about attachments rather
than paths being inserted.

A contents copy still belongs to its terminal. If leaving cancels it, tell me immediately. A failure hidden by an
unreachable-host card also needs a notice. A late clipboard write carries consequences that a late download doesn't.

The five-second download success timer ignores whether the window is active. A failure omits the filename and can
suppress another save's success. Use the Q4 list to retain recent results long enough to see them, including the final
numbered names.

Let ordinary uploads finish across session switches, keeping the path or attachment for my return without typing into an
unattended terminal. Refresh the session guide to explain these behaviors.

#### What the user would still run into

A cancelled copy needs repeating. Continuing it safely would require protecting newer clipboard contents, including
changes in other apps. A clear cancellation notice is a reasonable small compromise.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q8: B, final answer

#### As the user

I drop two files and a folder together. Both files arrive, yet Farhelm says nothing was uploaded. I copy a remote file's
contents, switch sessions and accidentally paste my old clipboard. Another time I switch sessions during an upload and
have to start it again, even though downloads and recordings keep going.

#### Decision

Follow up on the mixed-drop message, silent contents-copy interruptions and ordinary uploads cancelled by switching
sessions. Include unseen download results in Q4's work. Keep the background-download behavior that landed.

#### Why

The first two are straightforward applications of decisions the maintainer already made. Say which folder was skipped.
If a copy is cancelled or fails behind an unavailable-host card, report it where the user can see it.

Give continuing ordinary uploads their own plan. A cancellation notice explains the wasted transfer but doesn't justify
it. Keep the uploaded path or chat attachment available on return, without typing into an unattended terminal.

For Q4, retain results that finished unseen until the user returns, including the actual numbered destination and the
filename of any failure. This needn't become a permanent download history.

Leave general transfer-error wording and additional conveniences such as Reveal in Finder in ordinary triage. Update the
session guide through the normal docs refresh.

#### What the user would still run into

A cancelled contents copy needs repeating. Making it continue safely would require protecting newer clipboard contents,
including changes in other applications. A clear cancellation notice is a reasonable small compromise.

#### Doubts

None.

#### What changed

C convinced me to narrow the results proposal to outcomes the user had no opportunity to see. I still favor a separate
upload follow-up. Switching sessions is ordinary work, and telling someone afterward that it cancelled their upload
doesn't make restarting it reasonable.

Option: B Confidence: confident Limits: small

### Q8: C, first answer

#### As the user

I select three files and a folder and drop them on a session. All three files upload and their paths are typed into the
terminal, yet a red message appears saying "`assets` is a folder — only files can be attached, so nothing was uploaded."
That's false, so I may delete the paths or drop the files again. Separately, if I Shift-Cmd-click a large remote file to
copy its contents and switch sessions while it's reading, the copy is silently dropped without a word, leaving old text
on my clipboard so my next paste puts in the wrong thing.

#### Decision

Fix two remaining gaps right beside what landed: (1) correct the dropped-folder message so it says only the folder
wasn't uploaded (`dropped-folder-says-nothing-uploaded.md`), and (2) triage/follow up on silent drops when switching
sessions or losing a host during a file-contents copy (`session-switch-drops-contents-copy-silently.md`). Keep PR 10 as
landed rather than reverting it for line count.

#### Why

`DIRECTORY_TEXT` (`attachments.rs:257`) sits right next to PR 1's new `NOT_UTF8_TEXT` (which truthfully says "so it
wasn't uploaded") and is a one-line fix to a clear untruth violating the 2026-12-24 ruling; it can easily ride with Q7.
For file-contents copies, PR 10 fixed silent session-switch and host-drop losses for downloads on the same file links,
leaving Shift-Cmd-click copies as a silent failure that causes wrong pastes—fixing it (either finishing in the
background while respecting newer clipboard writes, or posting a notice) closes that inconsistency.

PR 10 (`#6290`) exceeded its 120-line estimate (~260 app lines plus ~620 test lines), but it reuses `Operations` and
`Notice`, delivers the exact user behavior requested, and is already tested and merged—reverting it would hurt users for
zero gain. The outdated docs page updates through the normal docs refresh from the changelog fragments already
committed.

#### What the user would still run into

Switching sessions still cancels ordinary file uploads (with a notice, not silently), a finished download in the active
terminal still fades after five seconds if Farhelm is in another app's background, and some transfer errors still use
internal phrasing like "supervisor connection lost." All three are avoidable, already tracked in
`review_feedback_queue/` for regular triage, and small relative to the silent-drop and false-message issues above.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q8: C, final answer

#### As the user

Now that downloads and voice recordings keep running when I switch sessions, I drop a large file onto a session and
switch away—and Farhelm cancels the upload instead, leaving me to guess why one direction works and the other doesn't.
In two other cases, dropping three files with a folder falsely says "nothing was uploaded" even though the files
arrived, and switching sessions while copying a remote file's contents drops the copy silently so my next paste puts in
yesterday's clipboard.

#### Decision

Follow up on three items beyond Q1–Q7, while keeping PR 10 as landed: (1) fix the mixed folder-and-files message so it
speaks only of the skipped folder, (2) stop silent drops and hidden failures of file-contents copies on session switch
or host drop, and (3) plan a separate follow-up so ordinary file uploads also finish across session switches (holding
the path or attachment for your return without typing into an unattended terminal). Leave other queued polish items to
ordinary triage.

#### Why

All three members agree on the one-line `DIRECTORY_TEXT` untruth (`dropped-folder-says-nothing-uploaded.md`) and the
silent contents-copy loss (`session-switch-drops-contents-copy-silently.md`, where a clear notice avoids risking late
overwrites of newer clipboard contents from other apps).

Members A and B convinced me that `session-switch-cancels-running-upload.md` belongs here too: landing background
downloads (beside background voice uploads) turns cancelling ordinary file uploads on session switch into a jarring
asymmetry users cannot predict, and the user guide already says uploads run in the background. It is larger and should
be its own plan (with clearer cancellation wording as a fallback if it proves unexpectedly costly).

By contrast, I would not fold Member B's recent-results retention into Q4's active-downloads list: keeping Q4 strictly
for active downloads avoids history-management scope creep, and `download-result-fades-unseen.md` (along with
`dropped-link-error-hides-unknown-outcome.md` and `download-failure-names-no-file.md`) belongs in ordinary triage—where
pausing the five-second fade until the window is active is a much cleaner standalone fix.

#### What the user would still run into

A finished download in the active terminal can still fade after five seconds while Farhelm is behind another app, an
in-session download failure omits the filename, and some transfer errors still use internal phrasing. All are avoidable,
already queued for ordinary triage, and small because no file or transfer is silently lost.

#### Doubts

Letting ordinary uploads finish across session switches could grow larger than expected, as background downloads did; if
so, clarifying the interruption notice is a reasonable fallback.

#### What changed

Members A and B convinced me to promote `session-switch-cancels-running-upload.md` from ordinary triage into Q8's
follow-up list because `files-arrive-whole` itself creates the confusing asymmetry where downloads and voice recordings
survive switching sessions while ordinary file uploads cancel. I held against Member B's suggestion to retain finished
results in Q4's list, leaving `download-result-fades-unseen.md` to ordinary triage with a simpler window-active timer
fix.

Option: B Confidence: confident Limits: small

## Maintainer review

The council should not be recommending manual tests unless something is extraordinarily risky and does not have
automated tests. This keeps coming up, and it's just not a thing.
