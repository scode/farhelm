# Uploads and downloads finish or say why

A file you save from a session keeps downloading when you open another session, and Farhelm tells you how it ended. A
file you hand to an agent either arrives where you expect it or leaves a message that is true, stays readable and says
where the file went.

## Goal

- Saving a file works when the Downloads folder is on a drive without hard links (exFAT, FAT, some network shares). The
  save still never overwrites a file that was there before it and still leaves no partial file when it fails.
- After you open another session or close the tab, a running save goes on. When it ends, a notice names the file and the
  session and says where the file was saved or why it failed. A save that ends while its terminal or chat is the one
  shown reports on its status line, as today.
- On a Mac, a file saved by the desktop app carries the system's downloaded-file mark from the moment its contents
  appear under its saved name.
- A refused download says in words why the file can't be downloaded. No internal code word appears.
- A failed upload says "couldn't confirm" only when Farhelm really doesn't know. A full disk, a stalled transfer, a
  refused start or a connection lost before the final step reads as not uploaded.
- An upload whose reply has no usable path no longer says both that it succeeded and that this can't be confirmed.
- A file dropped or pasted on a terminal whose program has ended is refused with that reason. If the program ends during
  the upload, the message shows where the file was stored.
- When Farhelm sees the agent waiting on a question as the upload finishes, the path is shown and not typed.
- A file whose name or folder isn't valid UTF-8 is refused by name. The other files offered with it are still uploaded.
- A drop or paste of which nothing is uploaded leaves the earlier messages, with their paths, in place.
- However many attachment messages there are, they cover a bounded part of the terminal, and every one can be reached by
  scrolling, with the pointer or, while the terminal can be used, the keyboard.
- A click on an attachment message opens no link hidden under it and sends no click to the program. A selection drag
  that starts or ends there still works.

## Outcomes

- `trailing-attachment-bad-reply-contradicts-itself.md` (`fix code`): the text for a reply without a usable path stops
  claiming success, so that it agrees with the ending that follows it. PR 1.
- `non-utf-file-name-altered-on-upload.md` (`fix code`): refuse a file whose name isn't valid UTF-8 with a message, as a
  folder is refused, and don't upload it under an altered name. PR 1.
- `refused-drop-erases-uploaded-path.md` (`fix code`): a refused drop keeps the lines already shown, as the chat view
  does. PR 1.
- `upload-into-ended-terminal-vanishes.md` (`fix code`): refuse the file when it is offered to an ended program, and
  show the saved path when the program ended during the upload. PR 2.
- `upload-path-typed-into-open-question.md` (`fix spec+code`, R-FSQB0, R-PGWZB, R-4MQ7F): while the agent waits on a
  question, show the uploaded path and don't type it, as dictation does. The rules state it. PR 3.
- `attachment-failure-strip-unbounded.md` (`fix code`): cap the strip's height and let it scroll like the chat view's,
  or show a few lines and a count, or add a dismiss button. This plan takes the first. PR 4.
- `attachment-message-click-opens-link.md` (`fix code`): ignore plain clicks inside the strip while drags still pass
  through. The entry asks to do it together with a neighboring finding; see `## Dependencies`. PR 5.
- `definite-upload-failure-reported-unknown.md` (`fix code`): the helm marks a failure as definitely not stored when no
  commit was sent or the supervisor says so, and the app reads that mark. The entry allows a smaller shape for endings
  before the commit only; this plan does the full one. PR 6.
- `download-refusal-shows-code-word.md` (`fix code`): replace the internal status word with a plain sentence for each
  reason. PR 7.
- `downloads-need-hard-link-support.md` (`fix code`): without hard links, publish by an exclusive rename, or reserve the
  free name with an exclusive create and rename over it. This plan takes the second. PR 8.
- `saved-files-lack-macos-quarantine.md` (`fix spec+code`, R-4NRBB): on a Mac, set the quarantine attribute on the
  staged file before publishing it, and reverse the rule. PR 9.
- `session-switch-cancels-download-silently.md` (`fix spec+code`, R-X7G70): the download finishes in the background
  after a session switch and how it ended is reported there. If that needs much more than the estimate of about 120
  lines, a notice naming the file is the minimum. The rule states the behavior. PR 10.

No entry states a size gate; the line counts in them are estimates.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

The maintainer decided, on 2026-12-24:

- What is dropped or refused is reported where you acted, or in the notifications if you have moved on. A download goes
  on when you switch sessions, and the notifications say when it is done. The only reason not to fix such a thing would
  be a rare, minor case against extreme complexity.
- Every message that is untrue or gives useless advice gets the smallest correction that makes it true. A few need
  Farhelm to find out first what really happened.
- Whatever Farhelm does to be faster falls back to the slower way when it fails.
- Stray input is ignored as the council advised, which covers the click on an attachment message and the path typed into
  an open question.
- Files saved on a Mac get the normal warning for downloads. This reverses the choice confirmed on 2026-09-07 that
  R-4NRBB records.
- When a file saved on a Mac can't be marked as downloaded, refuse the save and say why. Every save to a drive that
  can't hold the mark then fails.
- The new texts of R-4NRBB, R-SH24Q, R-ESSR9, R-039HR, R-4MQ7F, R-FSQB0, R-PGWZB, R-ZQQ17 and R-E2PP7 under
  `### Must change` are approved: each rule's first "Proposed" text, and R-SH24Q's detail. The other details, headings
  and coverage lines follow from them and were not shown to the maintainer. The approval includes R-SH24Q's accepted
  gap: on a drive without hard links, a file that another program creates under the same name at that moment can be
  overwritten or deleted.

The planner chose:

- **Reserve and rename, with no exclusive rename.** The outcome offers both and says that this one works on every
  filesystem. Others' published tests on macOS report that exFAT refuses the exclusive rename as well as the hard link.
- **The fallback is for desktop saves only.** This is the planner's reading: the outcome says "when hard links aren't
  supported" without naming a caller, and the finding describes the Downloads folder and says of attachments "that use
  is not claimed here". Their folder sits beside the supervisor's database. Leaving them alone keeps R-YWXPG and R-8QVF2
  true as written: a crash between the two steps could otherwise leave an empty attachment.
- **Any link error except "already exists" tries the fallback.** Systems report a missing hard link feature with
  different errors. A drive with a real fault fails the fallback too, and that error is reported.
- **"The notifications" means the banner that already reports a cut-off upload** (R-DYVZK), staying until dismissed. The
  Decision settles that the notifications report it ("the notifications say when it is done"); which surface, and that
  it stays, are the planner's choices. The rail bell holds notices the helm keeps about hosts and the app, and the
  session bell holds what agents send.
- **A save ends with its window connection.** The operation store holds running saves, which is where work that outlives
  a view belongs (R-6HJWY), so a reset still ends them and the generic notice covers them (R-EYM56, R-2N7QS, R-KD04V).
  Quit still ends them too.
- **The strip scrolls; it has no count and no dismiss button.** A line can be the only record of where a file landed, so
  none may be hidden for good. A Dismiss button alone would be less code but would leave the height unbounded. The strip
  gets the keyboard stop every scrolling region needs (R-A06TZ).
- **A program that has ended is read from the terminal itself**, and a waiting agent from its session row, as dictation
  does. The blocked mark is ignored (R-3N5WK).
- **An unknown status still types the path.** No Enter follows an ordinary upload, and withholding it would lose the
  ordinary behavior on hosts that report nothing.
- **The supervisor says "not stored" with the message that already means it.** `UploadAborted` says that nothing was
  published, and the supervisor already sends it before the error when it aborts with a commit queued. Sending it for a
  failure at the commit itself is new and reverses what one test asserts (PR 6). A new reply would say the same thing a
  second way. Avoiding a protocol bump is not the reason (R-Y8JWQ).
- **The whole path has to be valid UTF-8, not just the name.** The outcome speaks of the name; R-039HR refuses both, and
  the check is no larger.

## Implementation outline

Line counts include tests. Nothing here was run or tried; every statement about today's behavior comes from reading the
code. Each PR also adds its tests to the `enforced_by` of the rules it changes, and its history entries
(`### Must change`).

### PR 1: small attachment messages

All in `crates/gui/farhelm-gui/src/terminal/attachments.rs`.

- `NO_PATH_TEXT` becomes a sentence that claims nothing about success, for example "The server's reply didn't include a
  usable file path". The unknown ending stays, since the file may be there.
- `Attachments::attach` takes the name with `to_string_lossy`. First check the whole path with `to_str`, since R-039HR
  refuses any path that isn't valid UTF-8, folders included. When it fails, add a line beside `DIRECTORY_TEXT` that
  names the path with the undecodable bytes replaced, and go on with the other files. This also covers the chat view,
  which uses the same function.
- `Attachments::refuse` clears every line. Make it behave as `refuse_preserving_failures` does and drop the second name,
  updating its callers in `attached.rs` and `direct_agent/view.rs`. A repeated refusal must still not pile up lines.
- `attach` clears every line before it looks at the files, so an offer holding only a refused name or only a folder
  would still erase an earlier path. An offer replaces the lines that were there when it was made, and only once its
  first item passes its checks (a file: valid UTF-8 and not a folder). The folder check runs later, off the main thread,
  so mark the earlier lines when the offer is made and drop the marked ones then; lines added in between stay. The line
  for a refused name isn't a `refusal` line, which `live` would remove.

Tests, in `attachments/tests.rs`: extend `each_failure_says_whether_the_file_was_attached`; a non-UTF-8 name and a good
name in a non-UTF-8 folder are refused while a neighbor is uploaded (Linux only, as macOS refuses to create such names
on its usual filesystem); a refused drop, an offer of only a non-UTF-8 name and one of only a folder each leave an
earlier landed path showing; an offer of a folder and then a good file shows the folder's refusal and drops the earlier
lines.

### PR 2: a terminal whose program has ended

- `AttachedTerminal::offer` (`terminal/attached.rs`) checks only `is_live() && !inert`. Add one helper that says why
  this terminal can't take input now: not connected, inert, or its program has ended (the committed view's state carries
  an exit). `offer` and `attachment_uploaded` both ask it, and pass its words to `refuse` and `not_typed`. No second
  type for the reasons is needed.
- `voice_attach` calls the same `refuse`, so it uses the helper too and stops saying "Not connected" for an ended
  program. Dictation's delivery doesn't change.

Not built: any other change for dictation. `trailing-terminal-voice-fails-open-on-ended-status.md` is in another plan
and may build on this helper.

Tests: a drop on an exited terminal is refused with that reason and uploads nothing; an exit during the upload leaves
the path in the strip and sends no input. R-7BF1B (the ended terminal stays viewable) is why both states can occur.

### PR 3: a waiting agent

- `upload_input` (`terminal/attached.rs`) returns the paste for an ordinary upload before it reads the status. For the
  session's agent terminal (not a shell session, not a tab), read the status its session row carries, and when it is
  waiting call `not_typed` with words that say so. Paste via file upload takes the same way (R-E2PP7).
- Share the row lookup with `voice_destination_status`, but not its other conditions: that function also requires the
  session to be selected.

Not built: any gate on text pastes or typing (R-4MQ7F), or on chips in the chat view. Nothing is typed later when the
question is answered; the path stays in the strip. A question that Farhelm doesn't recognize, or whose agent never
reports waiting (R-FN3KM), still gets the path.

Tests: an upload that ends while the agent reads waiting types nothing and shows the path; running, idle and unknown
still type it; a shell tab of a waiting agent still gets it.
`a_voice_upload_shows_the_path_instead_of_answering_a_waiting_agent` is the pattern.

### PR 4: a bounded strip

- `Attachments::strip` has no height cap. `InFlowStrip` in the same file has one, with a scroll handle and
  `overflow_cue`. Use the same handle and cue for the terminal's strip, with a cap relative to the pane. `add` already
  scrolls to the newest line.
- Make the strip a named scroll stop, as the chat view's is: status role, a name that reads every line, the scroll keys
  (R-W4PPP, R-A06TZ, R-KNSJK, R-R6TZG). It is drawn beside the terminal's body and outside its key context, so Tab in
  the focused terminal still goes to the program (R-Y35VV) and the stop is reached from the controls around the
  terminal. There is no stop while the terminal is inert.
- `components::scroll_stop` takes focus on a press. This one must not, or PR 5's drags would lose the terminal's focus.
  The component layer already has the other choice (`OnPress::Keep`, used by the reply table's stop); add the variant
  there and not in the terminal. The queued plan `card-presses-hit-their-target.md` hands the same choice through
  `scroll_stop_on_axis`; reuse that if it has landed. When the strip goes away while its stop has focus, focus goes to
  the terminal (R-S0XCJ).
- The terminal's `wheel` handler would also act on a turn over the strip, since GPUI's scroll listener doesn't stop the
  event. Return early when the strip shows something, overflows and lies under the pointer. `ScrollHandle::bounds()` and
  `max_offset()` already say so; keep no second record of the bounds.
- The strip is also drawn in the voice overlay (`strip(voice.is_some())`), so check the cap there too.

Tests: many failures leave most of the terminal uncovered; a wheel turn over the strip scrolls it and neither scrolls
the history nor reports to the program; the strip is reached by keyboard from the controls around the terminal and the
scroll keys show its first and last line, while Tab in the terminal still reaches the program; a press on it leaves
focus in the terminal; focus returns to the terminal when the strip goes; `the_strip_never_resizes_the_terminal` still
passes. The strip's goldens change if they show enough lines to reach the cap.

### PR 5: clicks on the strip

- `AttachedTerminal::press` treats a primary press inside the strip as carrying no link, so `link_released` opens
  nothing (R-2VP7A, R-G9KB0, R-DVRZ1). Hover shows no hand or link display there either. The bounds come from the scroll
  handle, as in PR 4.
- The local selection still starts, so a drag passes through. A press there counts as a plain single one: a double,
  triple or Shift-click neither selects nor copies text hidden under the strip, and a quick Alt-click there types no
  arrow keys (`alt_click`). A drag that starts with Shift still extends the selection once the pointer moves to another
  cell.
- Under mouse reporting, a plain click there must not reach the program, whichever button it is, but a drag must. Hold
  the press event. On the first move to another cell, run what an ordinary reported press runs (`report_press`, and
  `drag_notice.pressed` for the primary button) and then report the move; on a release in place, drop it. `report_moved`
  and `report_released` already do nothing until `report_press` ran, and a press on a link Farhelm opens is already kept
  from the program (`withholds_press`). Everything that cancels a pending link press (R-DVRZ1) drops the held press too.
- Establish this first, with the two mouse-reporting tests below. The code gives no sign that it can't work. Both halves
  are the outcome, a click does nothing and a drag passes, so if they can't be had together that is a block for this
  finding and not a reason to drop one.

Not built: a general check of what covers a link, or a change to the top message line, which is another plan's finding.

Tests: a click on the strip over a printed address opens nothing; the same address beside it opens; a drag from the
strip selects; under mouse reporting a click of each button on the strip sends nothing and a drag is reported; without
it, an Alt-click sends nothing and a double click leaves the clipboard alone; with text selected, a Shift-click leaves
it alone too, with and without mouse reporting.

### PR 6: definite upload failures

Today any 5xx reads as unknown in `TransferError::upload_outcome` (`crates/farhelm-helm-client/src/transfers.rs`), and
the helm knows more than it says.

- **Mark.** Add a response header with one value beside `CREATE_OUTCOME_HEADER` in `crates/farhelm-proto/src/http.rs`,
  for example `x-farhelm-upload-outcome: definitely-unpublished`. The client's `check_status` reads it into
  `TransferError`, and `upload_outcome` honors it. Without the header everything reads as today, and an unmarked 500
  stays unknown.
- **Before the commit.** In `crates/farhelm-helm/src/uploads.rs`, `upload_attachment` marks every failure until it hands
  over `CommitUpload`: a refused begin, a failed chunk, a stall, a lost connection. Set it in one place. The supervisor
  publishes only on a commit.
- **After the commit.** A recorded `UploadAborted` makes the failure definite, because that message says that nothing
  was published. `UploadProgress` has to record that the supervisor sent it: a lost connection, a bad acknowledgement
  and the helm's own stall end the transfer too and prove nothing here. `UploadGuard::commit` in `client.rs` polls the
  commit's reply first, and a supervisor that aborts with a commit queued sends `UploadAborted` and then an `Error` for
  the commit. So when the reply is an error, look at the recorded abort before calling the outcome unknown.
- **The supervisor.** `commit_upload` (`crates/farhelm-supervisor/src/service/uploads.rs`) answers a failed publication
  and an unconfirmed one with the same `ErrorKind::Internal`. For the first only (`DiskStage::Done` with an error,
  "nothing was stored"), send `UploadAborted` and then today's `Error`, both on the same sender, as `fail_upload` does
  with a queued commit. Both carry the same text, because the helm may show either. A timeout, a cancellation and a
  published path that can't be reported stay as they are.
- **A test that asserts the opposite.** `a_commit_time_filesystem_fault_is_a_correlated_error_with_no_debris`
  (`crates/farhelm/tests/e2e/attachment_uploads.rs`, R-69QAJ) expects only the `Error` and that nothing follows it.
  Change it to expect `UploadAborted`, then the commit's `Error`, then nothing more and no debris, and rewrite its doc
  comment to say why both are sent. Its name stays true. The rule stays true as well and gains the supervisor's side of
  what the helm now relies on.
- Refusals that already read as not stored (a size mismatch, a deleted session, a cancellation before publication) keep
  their kinds.

No new message and no protocol bump. The message exists and already means that nothing was published, and it already
precedes the error when a commit was queued behind a failure. Sending it for a failure at the commit itself is new. A
supervisor of the same version without the change sends only the error, which reads as unknown, as now, and a helm
without the change still reports that failure as unknown. If the executor finds that the helm would rely on more than
that, bump the version (R-BHMV9, R-Y8JWQ).

The mark comes only from the helm's own typed knowledge, never from message text (R-YFS7C). State beside the code why
each case is definite (R-R73TB). Update the docs of `CommitUpload` and `UploadAborted` in
`crates/farhelm-proto/src/lib.rs`, which say that every failure at commit is only an `Error` and that an abort comes
before the commit.

Not built: finding out later whether an unconfirmed upload landed, retries, or removal of a file (R-EH4TX, R-Z73JE).

Tests: marked for a refused begin, an abort mid-stream, a connection lost before the commit, an abort during the commit,
an abort followed at once by the queued commit's error, and a failed publication; unmarked for a connection lost after
the commit and for the supervisor's timeout, which sends no `UploadAborted`. In the client, marked reads as not
published and the unmarked 500 in `transfers/tests.rs` stays unknown. In the app, the full-disk line doesn't say
"couldn't confirm".

### PR 7: download refusals in words

`start` in `crates/farhelm-supervisor/src/service/downloads.rs` formats the status with `{:?}`. Replace it with an
exhaustive match on `DownloadFileStatus` that gives a sentence per reason (missing, folder, over the 100 MB limit, not
readable, not a regular file), reusing the limit wording the file already has. No wire change: the reason is text today.

Test: every status gives its sentence, and none contains the variant's name. R-0GZCQ and R-XRKHP bind.

### PR 8: Downloads without hard links

- `StagedStream::publish_no_clobber` (`crates/farhelm-common/src/files.rs`) publishes through `FaultSeam::link` only.
  Add the fallback as something only the desktop save asks for, by a setting on the stream or a second method over the
  same body, so that the supervisor's call and the existing tests don't change.
- When the link fails with anything but "already exists": create the candidate name exclusively, then rename the staged
  file over it. If the name is taken, go on to the next candidate. If the rename fails, remove the reservation and
  report the failure, including a failed removal.
- **Quit.** Quit's cleanup removes the staging folders and the app then exits without running destructors, so it could
  fall between the two steps and leave the empty file. Link, reserve, rename and, when the rename fails, remove the
  reservation while holding the lock that cleanup takes (`NativeStaging`), and only if that registry is still open;
  otherwise the save fails as quitting. Quit then comes before the reservation, or after the rename or the removal that
  follows a failed one (R-NVVVC). Flush the file before taking the lock, so that Quit stays prompt (R-WP6AH). This is a
  lock within the process, so R-7NVTN doesn't apply.
- Route the exclusive create through the seam so that tests can fail it. Update the docs that describe hard links as the
  only way or publication as unable to clobber: in `files.rs` the module docs and those of `StagedStream`,
  `publish_no_clobber`, `FaultSeam::rename` and `remove_temp`; in `downloads.rs` those of `NativeSave::create`,
  `NativeSave::publish`, `save_download` and `candidates`. Cite R-SH24Q beside the fallback for the gap.

Not built: an early check of the folder, a second destination, or anything for the supervisor.

Tests, in `files.rs`: with `link` failing, the file is published whole under the first free name and an existing file is
untouched; a failed rename leaves neither a reservation nor a staged file, and when the first name was taken, that file
is unchanged; when the rename and the removal both fail, the error names both; a stream that didn't ask for the fallback
still fails. In `downloads.rs`: the save path; a cleanup by Quit that already ran makes the save fail without creating
the name; a cleanup that arrives between the two steps waits for the rename and, when the rename fails, for the removal
of the reservation.

Establish first, before writing the fallback: on an exFAT and a FAT volume (disk images do), on a Mac if the run can
reach one and otherwise on Linux where the kernel offers them, whether `NativeSave::create` gets through its private
folder and file modes, what the hard link returns, and whether the rename over the reservation works. Others' published
tests report "not supported" for hard links on both under macOS; none was found for network shares or for the modes. The
outcome to keep in every case is that a save on such a drive succeeds whole and overwrites no file that was there before
it.

- If a mode can't be set there, only the desktop save goes on without it, for the error the drive really returned.
  `open_staged_temp` also serves uploads and launch specs, which can hold credentials, so every other caller still
  fails. R-ESSR9 then changes too.
- If no such volume can be mounted, build it as described without that step, test it through the seam, and say in the
  report that no real drive was tried.

### PR 9: the Mac's downloaded-file mark

In `NativeSave::publish`, before publication and on macOS only, set `com.apple.quarantine` on the staged file. The mark
belongs to the file, so it follows both the link and the rename. The value has the usual form of flags, time in
hexadecimal and the app's name. `farhelm-helm` already depends on `libc`; `farhelm-supervisor` sets an attribute through
`rustix` in `installation/mod.rs`, which is the pattern if that crate is preferred.

Not built: a mark for the contents copy, uploads or files on Linux; a setting; a change to what a Cmd-click opens.

Tests: a macOS test that a saved file carries the attribute as soon as its contents exist under its name, by either way
of publishing, and a test on every platform for the value's form.

Establish first, on a Mac if the run can reach one: the mark a browser download gets there
(`xattr -p com.apple.quarantine <file>`), and that a file marked with the chosen value is treated the same way when
opened from Finder. The value to start from is `0081;<time>;Farhelm;`, which published descriptions read as "downloaded,
check still due"; Apple documents none of it. The outcome to keep is the normal warning for downloads, so if another
value is what gives it, use that. If no Mac is reachable, use the starting value, keep the macOS code compiling as
`.agents/validation.md` says, and state in the report that neither the test nor the warning was seen.

If the mark can't be set, the save fails, says why and leaves no file. macOS is reported to keep such marks in companion
files on exFAT and FAT, so this should be rare. Include a marked save in PR 8's check on such a volume, and check that
the companion file moves with the rename. A test makes setting the mark fail and expects the reason and no file.

### PR 10: saves outlive their terminal

- `FileLinks::download` (`terminal/files/download.rs`) keeps the save's task in the terminal's `FileLinks`, so dropping
  the terminal drops the request and the helm removes what it staged. Run each save through the operation store instead
  (`Operations::run` in `operations.rs`, R-6HJWY). It exists for requests that aren't helm commands, owns the waiting
  task, and drops it at once when a reset retires the store. Give each save a numbered key, as pending launches have,
  because a key admits one request at a time and saves are independent, also when they have the same name.
- `FileLinks` keeps only the ids of its running saves, which its status line needs to go back to "Downloading…".
- When the save ends: if the terminal or chat surface it was started in is the one shown (its session is selected, its
  tab is the chosen one and the surface still exists), report on its status line as today (R-9XT34, R-GJ3JZ). Otherwise
  post a notice. A `FileLinks` that exists proves neither: an open file display's popover can keep it after its terminal
  has closed. `AttachedTerminal` already knows when another tab is shown (`hidden`).
- Either way, take the save's id out of a `FileLinks` that still exists. If the save was reported in a notice and that
  line says "Downloading…", go back to what still runs, as `status_left` does, so that a parked chat or a hidden tab
  doesn't keep saying it. A failure showing there stays.
- Add a `Notice` variant beside `InterruptedUpload` (`notices.rs`, `main_view.rs`): its own identity per save, the file,
  the session title captured at the click (left out when empty, as R-DYVZK does), and the result, drawn as a
  `HostSentence` (R-07RYQ, R-V5WP6). It stays until dismissed. Keep the types separate: one reports a batch whose end is
  unknown, the other one save whose end is known.
- `FileLinks::saved` already words the result (saved to, opened, not opened and why, failed and why). Move that wording
  into one function that the status line and the notice share.
- A parked chat session's saves already finish (R-CZFGC); they now report the same way when the chat isn't shown. A
  Cmd-click save still opens its file when it finishes.

Not built: progress in the notices, a cancel button, saves that survive Quit or a reset, a list of downloads, or a
change to the contents copy and the file check, which still end with their terminal. A save that ended just before the
user moved on has reported on its status line, which goes with the terminal; no notice repeats it.

Correct the docs that this makes untrue: the module docs of `operations.rs`, which say that work run through
`Operations::run` is no exception to R-1ZM6T and that dropping a waiter never cancels the helm's work (still true of
everything there but saves), those of `Operations::retire`, and the comment in `download.rs` that a closed terminal's
save is abandoned.

Tests: `a_save_outlives_the_hover_but_not_the_terminal` (renamed, also in R-X7G70's `enforced_by`) turns into one that
the save finishes after the terminal goes and posts one notice with file, session and path. Also: a failure posts its
reason; a save that ends in the terminal shown posts no notice; one that ends while another tab of its session is shown
posts one, and one that ends in a parked chat leaves no "Downloading…" behind; a reset drops the request when it happens
and posts only the generic notice; two saves of one name give two notices, and dismissing one leaves the other. The
helm's `cancelled_desktop_save_removes_staging_and_aborts_the_host` stays. Add a golden for the notice.

If this grows far past 120 lines, the outcome's minimum applies: the save still ends, and a notice names the file.

## PR stack

| #  | Bookmark                 | Findings                                                                                                                                | Lines | Rule files edited                                                                                                                |
| -- | ------------------------ | --------------------------------------------------------------------------------------------------------------------------------------- | ----- | -------------------------------------------------------------------------------------------------------------------------------- |
| 1  | `attachment-messages`    | `trailing-attachment-bad-reply-contradicts-itself.md`, `non-utf-file-name-altered-on-upload.md`, `refused-drop-erases-uploaded-path.md` | 60    | `CONTRACT/global.md` (detail and coverage of R-039HR)                                                                            |
| 2  | `ended-terminal-uploads` | `upload-into-ended-terminal-vanishes.md`                                                                                                | 70    | `CONTRACT/attachments.md`                                                                                                        |
| 3  | `waiting-agent-uploads`  | `upload-path-typed-into-open-question.md`                                                                                               | 60    | `CONTRACT/attachments.md`, `CONTRACT/agent-integration.md`, supervisor `service/core` CONTRACT                                   |
| 4  | `bounded-strip`          | `attachment-failure-strip-unbounded.md`                                                                                                 | 90    | GUI `terminal` and `components` CONTRACTs                                                                                        |
| 5  | `strip-clicks`           | `attachment-message-click-opens-link.md`                                                                                                | 40    | GUI `terminal` CONTRACT                                                                                                          |
| 6  | `upload-outcome`         | `definite-upload-failure-reported-unknown.md`                                                                                           | 130   | `crates/farhelm-helm/CONTRACT.md`, supervisor `service` CONTRACT, `CONTRACT/attachments.md` (tests), two manifests               |
| 7  | `download-refusals`      | `download-refusal-shows-code-word.md`                                                                                                   | 35    | none                                                                                                                             |
| 8  | `save-without-links`     | `downloads-need-hard-link-support.md`                                                                                                   | 100   | helm `sessions` CONTRACT and INTERNALS, `CONTRACT/file-links.md`, desktop INTERNALS, one manifest                                |
| 9  | `mac-download-mark`      | `saved-files-lack-macos-quarantine.md`                                                                                                  | 40    | `CONTRACT/file-links.md`                                                                                                         |
| 10 | `background-saves`       | `session-switch-cancels-download-silently.md`                                                                                           | 120   | `CONTRACT/file-links.md`, GUI `terminal` INTERNALS, GUI `layers`, `store` and `direct_agent` CONTRACTs, the GUI crate's manifest |

PRs 2, 3, 8, 9 and 10 also add entries under `spec-lore/`. PR 3 uses PR 2's helper and the words it passes to
`not_typed`, PR 5 builds on PR 4's strip, and PR 9 marks the staged file that both of PR 8's ways publish. PRs 6, 7 and
10 stand alone.

## Dependencies

None.

- `keep-dictated-speech.md` (queued) works in the same upload code, but on dictation only. This plan changes ordinary
  uploads and leaves R-D30DP alone. Whichever lands second rebases.
- `top-message-click-acts-underneath.md`, which the click finding is to be done with, is in the plan
  `terminal-links-open-whole`, planned in a later batch. It fixes another element, the message line at the top of a
  terminal, through other code. The second to land should reuse the first's check if it fits.
- `trailing-terminal-voice-fails-open-on-ended-status.md` is in the plan `voice-stops-and-sends` and may use PR 2's
  helper. It doesn't need it.
- Queued plans also edit four rules whose text changes here: `keep-typed-messages.md`, `menus-act-on-what-you-chose.md`
  and `direct-agent-antigravity-questions.md` edit R-CZFGC, `direct-agent-codex.md` edits R-4MQ7F,
  `warn-sessions-end-at-logout.md` edits R-RY5HT, and `card-presses-hit-their-target.md` edits R-PQ114. The pending
  outcome `trailing-refused-host-unknown-product-spec-conflict.md` also edits R-4MQ7F's detail. Whichever lands second
  keeps both changes. `card-presses-hit-their-target.md` can collide in code too, in `components` (PR 4).
- `keep-dictated-speech.md` and the pending outcome `reset-upload-report-rules-conflict.md` add exceptions for dictation
  and uploads to R-EYM56 and R-2N7QS. This plan relies on those rules for downloads only, which stay under the generic
  notice.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/files-arrive-whole`: after claiming the plan, find its directory with
`cargo xtask records path plan/files-arrive-whole`, then invoke the `agent-resumeable` skill with that file's absolute
path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the version-control
state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/files-arrive-whole/<nn>-<short-name>`. Never mark a PR
ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking a
correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-files-arrive-whole-watchdog.json` in the parent directory of the executing checkout, never in the record.
Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory, and any
build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check` before
every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-EDBS2: upload failures are visible, and an attachment never disappears silently.
- R-632BV: a failure response tells a definitely unpublished upload from an unknown one, and never claims that nothing
  was stored when that is unknown.
- R-EH4TX, R-Z73JE: an abandoned publication may still land and stays an ordinary attachment.
- R-8QVF2, R-YWXPG, R-69QAJ, R-AR0S4, R-61HN9, R-3N6VC, R-49MEY: attachments are published whole, by hard link, in their
  place, over the existing route and without a size cap.
- R-DYVZK, R-6YTCT, R-P79B4: the notice for a cut-off upload, and lines carried over a reset, keep their behavior.
- R-9A5T9, R-6KW0W, R-DMFXM, R-ZT4FW, R-PRYFD, R-1S9PD: folder refusal, what is intercepted, plain text and the 32
  attachment slots stay as they are.
- R-039HR: a path that isn't valid UTF-8, its folders included, is refused with a clear message and never converted.
- R-D30DP, R-3N5WK, R-HSP22, R-H041Z, R-9PXZ6, R-FN3KM, R-GK71Z, R-PR742, R-ZXCRA, R-ECBZT, R-2FVZK: dictation keeps its
  rules; status is a heuristic that is only read, and the blocked mark isn't one.
- R-6Z7RJ, R-5AZYG, R-D8ZF7, R-4ANQM, R-4DZA6, R-AM9XZ: agent-requested prompts, Restart's use of status, the relay and
  the idle clock are unchanged.
- R-7BF1B, R-X6VMT, R-E29QB: an ended session's terminal stays viewable, a tab that ends is reaped as today, and a
  terminal gets no composer.
- R-W4PPP, R-A06TZ, R-KNSJK, R-R6TZG, R-N004A, R-S0XCJ, R-QTNR6, R-7Q1B1: the scrolling strip is a named keyboard stop
  from the component layer whose keys are its own only while it has focus, new failures are announced, and focus is
  never left on a strip that is gone.
- R-Y35VV: Tab in the focused terminal stays the program's.
- R-2VP7A, R-G9KB0, R-DVRZ1, R-Y6G4A, R-TDWGH, R-VW7J4, R-AKPGS, R-E8249, R-PKRA3, R-5QGED, R-FYYPX, R-D132T, R-TASG4: a
  click acts on what was shown, a link click is one undisturbed gesture, and drags never open a link.
- R-FQ0R9: presses still pass through status pills, which the strip isn't.
- R-NVVVC, R-WP6AH, R-W5BYY, R-ZBSXP: a failed, cancelled or quit save leaves nothing behind, the reservation included;
  Quit is prompt and still ends transfers.
- R-2CQ24: staged files stay private wherever the filesystem has modes.
- R-45469, R-5CAC5, R-W79B6: no promise about power loss is added, no lasting damage is possible, and the maintainer
  accepted the one way to lose a file (R-SH24Q's gap).
- R-N7S0F, R-EDXZZ, R-TYWK4, R-E25N5, R-XH6XQ, R-M5XPE, R-NQW57, R-WS0GA, R-20RCH: only an explicit click opens a save,
  what may open is unchanged, and a failed opening never turns a save into a failure.
- R-2K6VH, R-8D3PZ, R-FS5ZT, R-31V1J, R-4AXJE: only the helm touches saved files, and there is no saving without a
  Downloads folder.
- R-GJ3JZ: one status line per terminal, failures first, and it names only what still runs.
- R-6WGM2, R-1JGRX, R-NY7J3: the contents copy keeps its rules; this plan doesn't change it.
- R-XRKHP, R-0GZCQ, R-TN67E, R-BRQB7, R-VRBXS, R-FVFVW: which files can be fetched doesn't change, and each refusal is
  concrete.
- R-M53EJ, R-5NSZ7, R-99B7G, R-PRFPG, R-YQ1ZW, R-HPH6N: transfer ownership, chunks, credit and queueing stay as they
  are.
- R-97RYH, R-HTCR3, R-EKDXV, R-NBRS5, R-APDH7, R-S6GA7, R-TPNGF: a started transfer reports its own outcome, travels as
  plain HTTP and stays cancellable.
- R-SWM7Z, R-2N7QS, R-EYM56, R-KD04V, R-PFA82, R-PT9X1, R-B403W, R-YDC47: a reset drops running saves at once, under one
  generic notice.
- R-1ASHS, R-6HJWY, R-F8C4B, R-TS3PM, R-4K6V3, R-V608W: running saves belong to the operation store, independent of each
  other and never detached; the new kind of work neither creates a session nor changes the host registry.
- R-V4P1S, R-51X61: a save that ends after the user moved on takes no focus, opens no dialog and switches no session.
- R-07RYQ, R-KBW56, R-7KPFS, R-N9C6S: file names, session titles and reasons in a notice are typed and escaped as host
  text.
- R-48FS7, R-M97AP, R-PNXHJ, R-7GGBZ, R-FVDZW, R-35JH4, R-GF2M4: the notice center posts the new notice, in an existing
  style; it takes no focus and is neither a system notification nor a rail notice. The decision is what requires it.
- R-YFS7C, R-WFG7C, R-4NHYT, R-CMWST, R-DDPSF, R-R73TB: the upload mark comes from typed knowledge and never from words,
  the create mark keeps its scope, and each translation is reasoned where it happens.
- R-KT45S, R-BN9KY: a supervisor's word counts only for its own host.
- R-Y8JWQ, R-GHG95, R-BHMV9, R-62WE3, R-AF6SM, R-0776A, R-HECB1, R-7H7DZ, R-JS9B1, R-5V0X2: the wire shape comes first,
  a bump follows if it is needed, and other versions get no shim.
- R-DCCV6, R-CH45P, R-7NVTN: no recovery machinery for broken disks, no new start-up sweep and no lock between
  processes.
- R-X654M: no new outbound connection.
- R-MVW53: `farhelm-common` still depends on no other Farhelm crate.
- R-SMCM7, R-F64VS, R-4DGJ9: changed decisions are recorded, and what cites them is reconciled.

### Must change

For a rule marked "approved", the maintainer approved the "Proposed" text on 2026-12-24, and R-SH24Q's detail with it;
use those word for word. Other details, headings and coverage lines may be corrected as long as they don't change what
was approved. Everything else follows from the outcome named with it.

- **R-FSQB0** (approved), `CONTRACT/attachments.md`, PRs 2 and 3, from `upload-into-ended-terminal-vanishes.md` and
  `upload-path-typed-into-open-question.md`.
  - Current: "An upload must not block the terminal or prompt editor: typing continues, and the path is inserted at the
    cursor position current when the transfer completes (or becomes a chip on the next prompt)."
  - Proposed: "An upload must not block the terminal or prompt editor: typing continues, and the path is inserted at the
    cursor position current when the transfer completes (or becomes a chip on the next prompt). If the terminal can't
    take it then (its agent reads waiting, its program has ended, or it is unavailable or not connected), the path is
    shown and not typed." PR 2 writes it without "its agent reads waiting,", which PR 3 adds with the behavior.
  - Detail, added by PR 3: "Waiting is the status the session row carries, ignoring the blocked mark (R-3N5WK). Running,
    idle and unknown don't withhold the path. A shell tab has no agent to wait. A path that was shown is not typed
    later."
- **R-PGWZB** (approved), `CONTRACT/attachments.md`, PR 2, from the same outcomes.
  - Current: "Pasted or dropped files and images are uploaded to the session's host and their host-side path is inserted
    at the cursor, or in a directly integrated agent's session attached to the next prompt as a removable chip (up to 32
    per prompt, R-PRYFD)."
  - Proposed: "Pasted or dropped files and images are uploaded to the session's host and their host-side path is
    inserted at the cursor (or shown, when the terminal can't take it: R-FSQB0), or in a directly integrated agent's
    session attached to the next prompt as a removable chip (up to 32 per prompt, R-PRYFD)."
- **R-ZQQ17** (approved), `CONTRACT/attachments.md`, PR 2, from `upload-into-ended-terminal-vanishes.md`.
  - Current: "A terminal or directly integrated agent's surface that is not connected refuses Paste via file upload
    visibly, as it refuses files and images, rather than dropping the text."
  - Proposed: "A terminal or directly integrated agent's surface that is not connected, or whose program has ended,
    refuses Paste via file upload visibly, as it refuses files and images, rather than dropping the text." Heading: "A
    terminal that can't take input refuses visibly".
- **R-E2PP7** (approved), `CONTRACT/attachments.md`, PR 3, from `upload-path-typed-into-open-question.md`.
  - Current: "**Paste via file upload** also uploads plain text, as exact UTF-8 bytes named `pasted-<n>.txt` (numbered
    with pasted images), and inserts the host path instead of the text (a chip, in a directly integrated agent's
    session)."
  - Proposed: "**Paste via file upload** also uploads plain text, as exact UTF-8 bytes named `pasted-<n>.txt` (numbered
    with pasted images), and inserts the host path instead of the text (a chip, in a directly integrated agent's
    session; shown instead when R-FSQB0 says so)."
- **R-4MQ7F** (approved), `CONTRACT/agent-integration.md`, PR 3, from the same outcome, which names it.
  - Current: "Status never gates or delays the user's own typing. It affects Restart and Suspend prompts (R-4ANQM,
    R-0AT2H), agent-requested prompt delivery (R-6Z7RJ), terminal dictation delivery (R-D30DP) and idle auto-suspend of
    billed environments (R-AM9XZ)."
  - Proposed: "Status never gates or delays the user's own typing. It affects Restart and Suspend prompts (R-4ANQM,
    R-0AT2H), agent-requested prompt delivery (R-6Z7RJ), terminal dictation delivery (R-D30DP), whether an uploaded
    file's path is typed (R-FSQB0) and idle auto-suspend of billed environments (R-AM9XZ)."
  - Detail, first paragraph: "The user's own terminal input resets the idle clock independently of the detected status.
    A wrong status can affect whether Restart or Suspend asks, whether the supervisor delivers an agent-requested
    prompt, whether an uploaded file's path is typed or only shown, and whether an environment freezes after the idle
    timeout. When a voice upload finishes, a terminal agent reading waiting gets neither paste nor Enter, and one
    reading unknown gets no automatic Enter (R-D30DP). When an ordinary upload finishes while a terminal agent reads
    waiting, the path is shown and nothing is typed (R-FSQB0). Running, idle and unknown don't withhold it. A question
    that Farhelm doesn't recognize, or that its agent never reports as waiting (R-FN3KM), still gets the path. None of
    those decisions is on the path of the user's own typing."
  - Detail, second paragraph: "For dictation and for an uploaded file's path the desktop app uses the status the session
    row carries, ignoring the blocked mark (R-3N5WK)." The rest of that paragraph stays.
- **R-76E2N**, `crates/farhelm-supervisor/src/service/core/CONTRACT.md`, PR 3, from the same outcome.
  - Current: "The desktop app separately checks status before typing a voice prompt (R-D30DP)."
  - Proposed: "The desktop app separately checks status before typing a voice prompt (R-D30DP) or an uploaded file's
    path (R-FSQB0)."
- **New rule**, `crates/gui/farhelm-gui/src/terminal/CONTRACT.md`, from `attachment-failure-strip-unbounded.md` (PR 4,
  first sentence) and `attachment-message-click-opens-link.md` (PR 5, second sentence).
  - Proposed: "A terminal's attachment messages cover a bounded part of it and scroll past that, with every line
    reachable by pointer and, unless the terminal is inert, by keyboard (R-W4PPP). A click on them opens no link,
    selects no text under them and is not passed to the program; a drag that starts or ends there is the terminal's."
- **R-2ZY9Q**, `crates/gui/farhelm-gui/src/components/CONTRACT.md`, PR 4, from the same outcome ("scroll like the chat
  view's").
  - Current: "(the status role for a direct agent's upload strip)".
  - Proposed: "(the status role for an upload strip, a terminal's or a direct agent's)", and the same words in the
    detail, which calls it the one exception.
- **R-PQ114**, same file and PR; it follows from "still letting drags through" in
  `attachment-message-click-opens-link.md`.
  - Current: "Only a reply table's stop differs: a press on it doesn't take focus (detail)."
  - Proposed: "Only a reply table's stop and a terminal's upload strip differ: a press on them doesn't take focus
    (detail)." Added to the detail: "A press on a terminal's upload strip doesn't take focus either, so a click or a
    selection drag that starts there leaves the terminal focused. A direct agent's upload strip takes focus as other
    stops do (R-7Q1B1)."
- **R-YFS7C**, `crates/farhelm-helm/CONTRACT.md`, detail only, PR 6, from `definite-upload-failure-reported-unknown.md`.
  - Current list: the authentication 401, the create outcome and the stale-connection precondition.
  - Proposed new entry: "The definitely-unpublished upload outcome comes only from the helm knowing that it sent no
    commit, or from the supervisor's `UploadAborted` for that upload (R-69QAJ)."
- **R-69QAJ**, `crates/farhelm-supervisor/src/service/CONTRACT.md`, PR 6, from the same outcome ("or the supervisor says
  so"). No rule says what `UploadAborted` promises, and the helm now relies on it. It belongs here, because a change to
  the supervisor's upload code is shown this rule and not R-YFS7C.
  - Current: "A write or fsync failure reported before publication publishes nothing and shows a visible error, never a
    truncated file at the published path."
  - Proposed: the same, followed by "`UploadAborted` is sent only for an upload that published nothing and no longer
    can; an unconfirmed publication gets only an `Error`."
  - Added to the detail: "The helm reports an upload as definitely not stored on the strength of `UploadAborted`
    (R-YFS7C), so changing when it is sent is a change to relied-on behavior (R-BHMV9). When the publication itself
    fails, `UploadAborted` goes out before the commit's `Error`." `enforced_by` gains the test of the supervisor's
    timeout; `a_publication_that_outlives_its_bound_frees_the_session` reaches that case.
- **R-M10FN**, `CONTRACT/file-links.md`, PR 8, from `downloads-need-hard-link-support.md`, which offers this way of
  publishing.
  - Current: "and leaves no partial file on failure (except a crash or force-quit mid-transfer)."
  - Proposed: "and leaves no partial file on failure (except a crash or force-quit)." Added to the accepted gap in the
    detail: "Where the Downloads drive has no hard links, a crash or force-quit while the finished file is put in place
    can leave an empty file under the saved name."
- **R-KE4A4**, `crates/farhelm-helm/src/sessions/CONTRACT.md`, detail only, PR 8, following R-M10FN, which it restates.
  - Current: "(no partial file after a failure or interruption, except a crash or force-quit mid-transfer)."
  - Proposed: "(no partial file after a failure or interruption, except a crash or force-quit)."
- **R-SH24Q** (approved), `crates/farhelm-helm/src/sessions/CONTRACT.md`, PR 8, from the same outcome.
  - Current: "Saves publish atomically without clobbering: `report.pdf`, `report (1).pdf`, and so on, keeping the final
    extension."
  - Proposed: "Saves never overwrite a file that was there before them, and a save's contents appear whole:
    `report.pdf`, `report (1).pdf`, and so on, keeping the final extension. Without hard links, the name first appears
    as an empty file (detail, with one accepted gap)."
  - Detail, after the current sentence: "Where the Downloads filesystem refuses hard links, the save creates the free
    name as an empty file, going on to the next name if it is taken, and renames the complete file over it. Quit never
    falls between the two steps. Accepted gap: a file that another program puts at that name between them is replaced,
    or removed if the rename fails."
- **R-ESSR9** (approved), `crates/farhelm-helm/src/sessions/CONTRACT.md`, PR 8, only if the check there shows that modes
  can't be set.
  - Current: "A `save_to_downloads` request stages privately in the desktop's Downloads filesystem and publishes only
    after successful EOF."
  - Proposed: "A `save_to_downloads` request stages in the desktop's Downloads filesystem, privately where that
    filesystem has file permissions, and publishes only after successful EOF."
- **R-BC6W2**, PR 8: moves, with its ID, from `crates/farhelm-desktop/INTERNALS.md` to
  `crates/farhelm-helm/src/sessions/INTERNALS.md`, whose module owns the cleanup it describes. Its meaning doesn't
  change. In its detail "The quit handler" becomes "The desktop app's quit handler
  (`crates/farhelm-desktop/src/lib.rs`)", and the empty **Quit** heading goes from the file it leaves.
- **R-4NRBB** (approved), `CONTRACT/file-links.md`, PR 9. It reverses the choice confirmed on 2026-09-07, by the
  decision "files saved on a Mac get the normal warning for downloads", the completion criteria ("reverse the sentence
  in R-4NRBB") and the answer of 2026-12-24 on a file that can't be marked.
  - Current: "The desktop app deliberately does not set the macOS quarantine flag on files it downloads."
  - Proposed: "On a Mac, the desktop app sets the macOS quarantine flag on every file it saves, before the file's
    contents appear under its saved name; a save whose file can't be marked fails and says why."
  - Heading: "Saved files are marked as downloaded". Detail: "macOS then treats a saved file as it treats a browser
    download, its warnings included, whoever opens it. A contents copy (R-6WGM2) saves no file and has no mark." The
    `scope` line of the file says "no quarantine" and changes to "the Mac downloaded-file mark".
- **R-X7G70**, `crates/gui/farhelm-gui/src/terminal/INTERNALS.md`, PR 10, from
  `session-switch-cancels-download-silently.md`, which names it.
  - Current: "Closing a terminal abandons its file check or unfinished save, and the helm removes what that save
    staged."
  - Proposed: "Closing a terminal abandons its file check; an unfinished save goes on and reports in a notice
    (R-9XT34)." Heading: "File checks end with their terminal, saves don't". Detail: "The operation store holds running
    saves, so a save outlives its terminal but not a reset or Quit, after which the helm removes what it staged."
- **R-9XT34**, `CONTRACT/file-links.md`, PR 10, from the same outcome ("the notifications say when it is done").
  - Current: "Download status shows at the top of that terminal: success fades after a few seconds; a failure stays
    until the next click or download there."
  - Proposed: the same, followed by "A download goes on after its session is left or its tab closed (Quit and a window
    reset still end it). If the terminal or chat it was started in isn't the one shown when it ends, a notice that stays
    until dismissed names the file and, when it has a nonempty title, the session, and says where the file was saved or
    why it failed."
- **R-V5WP6**, `crates/gui/farhelm-gui/src/layers/CONTRACT.md`, PR 10, from the same outcome.
  - Current: "An interrupted upload's banner carries host names as `HostText` drawn in a `HostSentence`."
  - Proposed: "The banners for an interrupted upload and for a download that reports in a notice (R-9XT34) carry host
    text as `HostText` drawn in a `HostSentence`." Added to the detail: "A download's banner carries the file name, the
    session title captured at the click, and the saved path or the failure's reason the same way."
- **R-HNHN8**, same file and PR.
  - Current: "Each upload interruption has its own banner identity."
  - Proposed: "Each upload interruption and each download that reports in a notice (R-9XT34) has its own banner
    identity." Its detail then speaks of both.
- **R-53H0K**, same file and PR.
  - Current: "The interrupted-upload banner stays posted across resets until dismissed."
  - Proposed: "The banners for an interrupted upload and for a download that reports in a notice (R-9XT34) stay posted
    across resets until dismissed." Heading: "Transfer banners survive resets".
- **R-CZFGC**, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, detail only, PR 10, from the same outcome.
  - Current: "a download, a Cmd-click save that then opens the file, or a contents copy that then writes the clipboard
    finishes rather than being cut off by the switch."
  - Proposed: the same, followed by "A download that ends while the chat isn't shown reports in a notice (R-9XT34)."
- **R-RY5HT**, `crates/gui/farhelm-gui/src/store/CONTRACT.md`, detail only, PR 10, following from R-6HJWY.
  - Current: "pending launches and host adds (numbered, since neither has its ID yet)"
  - Proposed: the same, followed by ", saves into Downloads (numbered, since each is independent)".
- **R-1ZM6T**, same file and PR; it follows from R-TPNGF and R-EYM56, which don't change.
  - Current: "Dropping a waiter never cancels work the helm accepted."
  - Proposed: "Dropping a waiter never cancels work the helm accepted, except a save into Downloads, which ends with a
    reset (detail)." Added to the detail: "A save into Downloads is different: its waiting task owns the HTTP transfer
    (R-TPNGF), so a reset that drops the task ends the save, and the helm removes what it staged (R-KE4A4)."
- **R-039HR** (approved), `CONTRACT/global.md`, detail and coverage only, PR 1. The summary already says "every surface
  that meets one refuses it", so the obligation doesn't change; the detail's list and the coverage catch up with it.
  - Current: "This covers a working directory, a checkout root, the location of the farhelm program and its state
    directory."
  - Proposed: "This covers a working directory, a checkout root, the location of the farhelm program, its state
    directory and a local file attached to a session, its folders included."
  - Coverage: "the tests pin the state-directory, hook-setup, configuration-bundle and attachment refusals; other
    surfaces are review."

R-632BV keeps its text and gains PR 6's tests. These manifests gain `implements_rules` entries, because the modules
carry the rule and routing misses it: R-632BV in `crates/farhelm-helm/src/client/CONTRACT.md` and
`crates/farhelm-proto/CONTRACT.md` (PR 6), R-M10FN and R-8QVF2 in `crates/farhelm-common/CONTRACT.md` (PR 8), R-DYVZK in
`crates/gui/farhelm-gui/src/layers/CONTRACT.md`, R-9XT34 in `crates/gui/farhelm-gui/src/store/CONTRACT.md`, and R-DYVZK
and R-9XT34 in `crates/gui/farhelm-gui/CONTRACT.md`, which owns `main_view.rs` (PR 10).

History entries, each dated 2026-12-24, naming the rules and its triage outcome as the source, in
`spec-lore/HISTORY.md`:

- PR 2 (R-FSQB0, R-PGWZB, R-ZQQ17): a terminal whose program has ended refuses files, and shows the path if it ended
  during the upload.
- PR 3 (R-FSQB0, R-E2PP7, R-4MQ7F, R-76E2N): the path is shown and not typed while the agent reads waiting, as for
  dictation. Some questions accept free text, where the path would have been welcome; that cost is accepted.
- PR 8 (R-M10FN, R-SH24Q, R-KE4A4): the second way to publish, preferred to an exclusive rename because it works on
  every filesystem. The maintainer confirmed its two accepted gaps on 2026-12-24 (R-SMCM7): a file that another program
  puts at the name at that moment can be replaced or removed, and a crash or force-quit then can leave an empty file.
- PR 9 (R-4NRBB): the normal warning for downloads, reversing the choice confirmed on 2026-09-07, and the maintainer's
  confirmation that a save whose file can't be marked is refused (R-SMCM7).
- PR 10 (R-9XT34, R-X7G70, R-1ZM6T): a download goes on after a session switch, and the notifications say how it ended;
  a reset still ends it.

### Concerns

- R-3BX7G (helm and supervisor messages): yes. PR 6 has the supervisor send an existing message, `UploadAborted`, also
  when the publication itself failed, before the error it sends today. Read: the contracts of `crates/farhelm-proto` and
  its grid, direct-agent and launch submodules, the agent-relay and agent-credentials shared contracts, and
  `CONTRACT/durability-and-upgrades.md`. Only the versioning rules bear on it (R-GHG95, R-BHMV9, R-62WE3). No frame,
  field or variant changes, and a peer without the change leaves the outcome unknown, as today.
- R-6D400 (running terminal and agent hosts): no. No host frame, replay or stored screen changes.
- R-RDJKN (release site, web and feedback): no. Nothing is fetched from or sent to them.
- R-ZM4W8 (what survives a restart): no. Nothing new is stored, and a running save still ends with the app.
- R-QMPWJ (older sessions): no. The changes read only the session status and exit state that exist today.
- R-C5698 (installer, updater and release): no. The mark is set only on files the user saves.
- Does an older or newer component see something else? Yes: the abort before the error, and a new HTTP header between
  the helm and its app. A missing one reads as unknown, as today.
- Does something else survive a restart, or does a running session need something after an update? No, as for R-ZM4W8.
- The installer's or updater's layout, the Mac bundle or the release site? No.
- The CLI agents are taught, or what an agent sees in its terminal? The CLI, no. The terminal, yes: a path is no longer
  typed while the agent reads waiting, and clicks on the attachment messages no longer reach the program. R-FSQB0,
  R-PGWZB, R-E2PP7, R-4MQ7F and R-76E2N were read and change with it.
- An outbound connection, credential flow, trust decision or destructive action? Yes, a trust decision: PR 9 turns on a
  system warning for saved files (R-4NRBB). No connection or credential flow is added. PR 8 removes only the empty file
  it just created; but if another program puts a file at that name in the same instant, the rename can replace it, or
  the cleanup after a failed rename can remove it, which R-SH24Q then states.
- A branch per agent or provider? No. The waiting check reads the shared status.

## Release note

No release note needed.
