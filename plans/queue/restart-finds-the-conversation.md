# Restart brings back the right conversation

Restart resumes the conversation a session was last in, also when Claude's file has moved or Farhelm cannot see it, when
a file or process could not be read for a moment, and on hosts whose shell starts slowly. When Restart has to start a
new Claude conversation, the session's bell says so and names the old one.

## Goal

- **Claude, after a finished turn.** Once Claude has finished a turn in the conversation the session is in, Restart
  resumes that conversation by its ID, until the session moves to another one. It no longer matters whether Farhelm can
  see Claude's file: the folder may have changed, a wrapper may hide it, or it may be gone. When Claude itself cannot
  find the conversation, for example because it moved to another project folder, Restart does not start a new one
  instead. The session ends with Claude's error in its terminal and keeps the conversation's ID.
- **Never silently fresh.** No Claude Restart drops a conversation without a notification that names it and says how to
  try to reopen it, also when Farhelm cannot tell whether the new run started. A supervisor crash at that exact moment,
  or a database that cannot be written, is the accepted exception.
- **Claude, before a finished turn.** If the reported file does not exist, Restart still starts fresh, with that
  notification.
- **Failed reads are tried again.** When Farhelm cannot read the reporting process, or cannot read Codex's or Grok's
  conversation files, the conversation report waits and is tried again. After a fixed time it is settled as today, so a
  file that never becomes readable does not cause endless retries.
- **Codex with a large first record.** A Codex conversation whose header is over 64 KiB and at most 1 MiB is recorded
  and can be restarted.
- **Grok keeps a verified conversation.** A later report for the same conversation and file does not take Restart away
  because its check hit a passing read error.
- **Grok Restart on slow or noisy shells.** Restart works when shell startup takes up to 10 seconds, prints more than 4
  KiB, or leaves a background program holding the output. A timeout is reported as a timeout, and says whether the shell
  or `grok --version` was slow.
- **Long wrappers.** A wrapper of up to 256 words works for a new session, Restart with and a named start. The 64-word
  limit applies only to the other words of the command.
- **Session files.** A Pi or OMP session file can be given by a path of up to 4096 bytes, in the app and with
  `--conversation`. A refusal says which rule the value broke, and names the limit when it is too long and the ASCII
  rule when it has another character.

## Outcomes

- `claude-moved-transcript-restarts-fresh.md` (`fix spec+code`): say that Restart started fresh and name the dropped
  conversation, or resume by ID once the session has completed a turn. The rule states the behavior. Check whether one
  fix covers all three Claude findings. PR 4 meets this; PR 7 adds the resume by ID.
- `claude-restart-blank-behind-home-wrapper.md` (`fix spec+code`): remember that Farhelm has seen the reported
  transcript and start fresh only if it later disappears (replaced by the planning answer below: resume then too);
  otherwise try to resume. When a new conversation is started after all, say so and name the dropped one. The rule
  states the behavior. PRs 4 and 7; settled only by PR 7.
- `claude-remapped-home-restart-starts-fresh.md` (`fix spec+code`): tell the user when a Restart starts fresh and name
  the dropped conversation, so that Restart with can reopen it. "A stronger shape" is to resume anyway once a turn has
  completed, and let Claude report a missing conversation. The rule states the behavior. PR 4 meets this; PR 7 adds the
  stronger shape.
- `conversation-report-dropped-on-unreadable-process.md` (`fix code`): classify a failed process read as retryable, so
  the report is kept and tried again, in both handlers. Add a test. PR 1, together with the next one.
- `codex-report-dropped-on-transcript-read-error.md` (`fix code`): treat the errors the Restart check already calls
  transient as retryable, with a limit so that a permanently unreadable file does not retry forever. PR 1.
- `codex-large-header-blocks-capture.md` (`fix code`): give Codex's header its own larger bound, such as 1 MiB. It is
  still read once per report. PR 1.
- `trailing-grok-enrichment-overwrites-resumable.md` (`fix code`): when the session already had a verified conversation
  with the same ID and file, and the new check fails only with a retryable error, keep it ready. Restart checks again
  anyway. PR 2.
- `grok-restart-refused-by-slow-shell.md` (`fix code`): give shell startup its own longer allowance, start the short
  limits at the marker, stop waiting for the end of output once the shell has exited successfully, and report a timeout
  as a timeout. PR 3, together with the next one.
- `trailing-grok-restart-version-4k-rc-stdout-cap.md` (`fix code`): count the size limit only from the marker on, so
  that shell startup output does not use it up. PR 3.
- `wrapper-words-count-toward-resume-limit.md` (`fix code`): leave the wrapper words out of the count in all three
  places, since they have their own limit. PR 5.
- `session-file-selector-length-limit.md` (`fix spec+code`): give session files a path-sized limit (captured paths
  already allow 4096 bytes) and name the length and ASCII rules in the refusal. The rule states the behavior. PR 6.

None of these entries sets a size gate; their line counts are estimates.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding, except for the
clause that the planning answer replaces.

## Decisions already made

**By the maintainer, 2026-12-24**

- Nine of the findings, all but the two named below: Restart resumes a conversation it once saw. If it has to start
  fresh, it says so and names the conversation it dropped. A read that fails once is tried again. This covers Grok, Pi
  and OMP too. Extreme complexity for a rare case would be a reason to decide otherwise.
- `wrapper-words-count-toward-resume-limit.md`: the editor refuses with the reason, or the limit goes away.
- `session-file-selector-length-limit.md`: the smallest correction that makes the message true.
- Planning answer: when Claude's saved conversation file was there and is gone at Restart, and Claude had finished at
  least one turn, Restart still tries to bring the conversation back ("Try to bring it back"). If Claude cannot find it,
  the session ends with Claude's error, and Restart fails the same way until the user picks Replace. This replaces, for
  such conversations, the decision of 2026-11-26 that Restart starts a new conversation when the file is gone, and the
  words "start fresh only if it later disappears" in the Completion criteria of
  `claude-restart-blank-behind-home-wrapper.md`. The answer includes checking with a real Claude first, and leaving the
  change out if a conversation could be lost without a word.

**By the planner**

- _One mechanism settles the three Claude findings: a finished turn makes the stored conversation a plain ID._ Farhelm
  already resumes a plain Claude ID without looking for a file (R-D91AD), so there is no new field, column or format.
  Claude's `Stop` report is the proof. Seeing the file instead would not help behind a wrapper that hides it.
- _The notification and the resume by ID are separate PRs, and the second comes last._ Only the resume depends on what a
  real Claude does. If that turns out badly, the notification still ships, no Restart is silently fresh, and only the
  home-wrapper finding stays open.
- _When Claude cannot find the conversation, Farhelm does not fall back to a fresh start._ Farhelm would have to guess
  from a failed launch, and the wrong guess is the silent loss this plan removes.
- _A never-used Claude session still starts fresh, now with the notification._ Claude refuses to resume a conversation
  it never saved, so resuming always would break Restart there.
- _The notification stays unresolved,_ like the pin-correction ones (R-CSH0B). The session keeps no other copy of the
  old ID.
- _Report retries stop one minute after the first such failure since the session last settled a report,_ counted in
  memory. That covers a passing shortage of file handles, and bounds repeated reads and how long bulk Replace refuses
  because a report waits.
- _Grok gets the same retry, for its process read and for a check of its files that has no earlier verification to
  keep._ Its handler has the same line as the other two, and the decision names Grok. Without it, a read error on the
  last turn's report would leave a saved conversation without Restart, since no later report comes.
- _Shell startup gets 10 seconds, then `grok --version` its 5._ The app stops waiting for a Restart after 20 seconds
  (R-JEEEJ), so the 30 seconds used elsewhere in Farhelm would hide the refusal behind "the host timed out".
- _Codex's header limit shares PR 1._ It and one of the retry fixes change how the same Codex report is admitted, and
  each fix is about 40 lines or fewer. PRs 3 and 7 are larger because their entries ask for one common fix.
- _Wrapper words are left out of the count; the limit is not raised._ Raising it to 320 would also allow 320 words of
  Custom flags, which nobody asked for.
- _The session file limit is raised, not only the message corrected._ The entry's Completion criteria put the larger
  limit first and list R-MT5QX, which only that shape changes.
- _Only session files get the 4096-byte limit; conversation IDs stay at 128,_ since custom agents rely on that limit in
  their public contract. The supervisor's first check of `--conversation` does not know the agent yet, so it allows 4096
  and the helm applies the exact limit.

## Implementation outline

Paths without a crate are in `crates/farhelm-supervisor/src/`. No protocol change and no schema change.

### PR 1: try failed reads again, and read Codex's whole header

**Retry.** `service/report_files.rs`, `judge_report_file` puts a report back only for `ErrorKind::Internal` or a
relaunch race. Reuse that. Add one small helper on `Supervisor` that the callers below use. It answers "try again" until
one minute after the first failure of this kind since the session last settled a report, then "settle". Its docs say why
such a failure counts as `Internal` (R-R73TB). While it says "try again", the caller returns `Internal`; after that it
does what it does today.

Turn the set `report_retry_warned` into one map per session with two fields: whether the warning was logged, and when
the first such read failed. Only the helper sets the time, since store and terminal failures also use the warning, stay
unbounded and must not use up the minute. `admit_report_file` already removes the session's entry when a report settles.
Put the decision in a function that takes the current time, so tests need no waiting.

- `service/core/vendor/codex.rs`, `grok.rs` and `positional.rs`: an `Err` from `judge_report_pin` always means that the
  pinned process could not be read. Route it through the helper. In `positional.rs`, which Claude, Muse, Antigravity's
  terminal agent and custom agents share, this includes a quiet `Stop`, which can be the only report left of a new
  conversation. Once the minute is over, a `Stop` is ignored quietly, as today.
- `vendor/codex.rs`, the error from `locator.verify()`: use the helper when `record_read_is_transient`
  (`service/core.rs`) says so. Every other error stays the final refusal it is.

**Header.** `agent_kind/records.rs` `read_header` and the length check in `agent_kind/codex.rs` both use
`RECORD_PREFIX_BYTES` (64 KiB). Pass the bound to the reader, and give Codex its own constant of 1 MiB for both places.
Antigravity, Grok, Pi and OMP keep 64 KiB (R-4TKCD). Both admission and Restart's check read the header, so both get the
larger bound.

**Not built:** a retry queue, saved retry state, or a change to how fast retries follow each other. OMP's and Pi's own
checks are left alone: a neighboring finding about them was discarded. Antigravity's transcript check is not retried
either (R-4TKCD).

**Tests:** in each of the three handlers, a report whose process read fails is kept, and is admitted when the read works
again; Codex and Grok need the existing process fault passed in, as `positional.rs` does. A `Stop` of Claude and of Muse
is kept too, and ignored without a refusal after the minute. A Codex transcript that cannot be opened is retried, then
admitted; past the minute it is refused and removed. A malformed record is refused at once. A store failure before a
failed read does not use up the minute. A Codex header just over 64 KiB is admitted, one over 1 MiB is refused, and the
other readers still stop at 64 KiB. Existing tests in `service/core/tests/claude_pin.rs` that expect a refusal or an
ignored `Stop` on the first process fault change with this, among them
`claude_stop_silences_rivals_but_preserves_validation_and_write_errors` and its Muse twin.

**Manifest.** `service/core/vendor/CONTRACT.md` does not declare all that the module does. Add `harness-antigravity`,
`harness-custom` and `sessions-restart` to `implements`, `crates/farhelm-supervisor/src/service/status` to `depends`,
`implements_rules = ["R-H13YT", "R-VFKDN", "R-EZETZ"]` for the notifications it decides, and Claude, Antigravity and
custom agents to its `summary`.

### PR 2: keep a verified Grok conversation ready

`GrokLocator::verify` (`agent_kind/grok.rs`) turns every failed check into "not ready", and `vendor/grok.rs` stores that
over a ready one. Let `evidence::at_admission` return the error instead of `false`, and let `record_read_is_transient`
tell a read error from invalid records, as Restart's check already does. On a read error `vendor/grok.rs` then does one
of two things:

- It keeps the selection ready if the previous one was ready, names the same UUID and the same file, and the stored row
  is at ownership version 1. A row at version 0 was never proven, and admission would write 1 over it (R-YNEAA,
  R-WY4BR). `previous` is read only when the report is not an ancestor correction; take these facts there, before
  `merge_report` consumes it, and compare the file after the merge, since a report without a path inherits the earlier
  one. A correction never keeps readiness.
- Otherwise it stores the selection as not ready at once, as today, and then, while PR 1's helper allows it, returns
  `Internal` so that the report is also put back and its files are checked again. The earlier conversation must not stay
  on offer meanwhile (R-X7AK4, R-5JY58). The repeat has the same UUID and timestamp, which `merge_report` accepts, so it
  can only fill in readiness. After the minute the report settles as stored.

Missing or invalid records make it not ready at once, as today. Rewrite the comment that says readiness is never carried
forward. Restart's own check does not change (R-BJG3D, R-GPBTV).

**Tests:** a ready conversation followed by `Stop` with a read error stays ready. It does not with another UUID, another
file, ownership version 0, an ancestor correction, a missing record or a malformed one. A first report with a read error
is stored as not ready and kept, and offers Restart when the read works again; past the minute it settles. With A ready,
a `SessionStart` for B with a read error, and an ancestor correction with one, each withdraw the old offer at once and
become ready when the read works; the correction notifies once. `admission_retries_only_one_concurrent_change` is
adapted.

### PR 3: Grok's version check on slow and noisy shells

`launch.rs` `grok_restart_version_ok` runs the login shell, waits for a NUL marker and then expects the version, but
`grok_version_output` gives all of it 5 seconds and 4096 bytes. Add a marker-aware read to `GroupChild` in
`bounded_command.rs`, beside `finish`:

- Before the marker, discard output, with a 10-second deadline and no size limit.
- From the marker, allow 5 seconds and 4096 bytes.
- When the leader exits, take what is already in the pipe and stop. Do not wait for the end of output. After a
  successful exit nothing else is killed, as with `finish` today: a program the user's startup files left running is
  theirs. Timeouts, too much output and read errors still kill the group before the reap.
- A failed exit, too much output or a missing marker still proves nothing, and still refuses.

Return why the check failed instead of `false`, and let `check_restart_version` (`service/core/host_launch.rs`) choose
the words. Suggested: "Farhelm couldn't check the Grok version because the login shell on this host took more than 10
seconds to start." and "`grok --version` didn't answer within 5 seconds." Other failures keep `GROK_BUILD_REQUIRED`.
`shim_grok_version_ok` keeps its limits, since no shell runs there (R-XQKAZ).

**Uncertain:** whether some shells need more than 10 seconds. They stay refused, with nothing stopped and a message that
says why.

**Tests:** extend `grok_version_preflight_separates_shell_startup_from_the_program`: a banner over 4096 bytes, a
background program holding the output, a slow start inside its allowance, a hang before and after the marker with the
right reason each, and output over the limit after the marker. A background program survives a successful check. Pass
the limits in, so that no test waits for seconds.

### PR 4: say so when Restart starts a new Claude conversation

`Supervisor::relaunch` (`service/core.rs`) is the place: it knows the phase, which is `LaunchPhase::Start` only for this
fresh start, whether the old capture came back, and it runs to its end when the client disconnects. Its caller knows
none of that reliably. When the phase is `Start`, post a new `NotificationKind` through `notify_session` for
`claim.generation` whenever the old capture stays cleared:

- after a success;
- after a `Published` failure, which restores nothing;
- after an ambiguous failure;
- after a definitive failure whose `abort_relaunch` failed or restored nothing, unless the session is gone.

A definitive failure that put the old capture back (R-XV9Y4, R-MK6MW) posts nothing. Take the ID from
`claim.prior.cleared_capture`, which is what the relaunch really cleared, through `agent_kind::claude::session_id`. Post
after the session is back in the list. The new kind does not resolve on resume and does not require a launch without a
conversation. The log line names the ID too.

Suggested text, true in all four cases: "Restart did not resume this session's previous Claude conversation, <id>,
because Farhelm found no saved copy of it." Then, by launch:

- agent launch: "If you had used it, try reopening it by that ID with Restart with. If you moved it to another folder,
  try a new Claude session there instead. That isn't possible in a session's own sandbox or container."
- command launch and session from before launch kinds, whose Restart with cannot name a conversation (R-ANCKG, R-GAJC1,
  R-EY4Z6): "If you had used it, try opening it by that ID in a new Claude session in this folder, or in the folder you
  moved it to, with the same wrapper if you use one. In a session's own sandbox or container, use Replace with and
  choose Claude instead, which works only for this folder."

New cannot choose such a host (R-QNERE, R-WZERZ), Restart with and Replace with keep the folder (R-2S4A6, R-VG5KV), and
the supervisor does not know that its host is a sandbox or container (R-PHRDP). So each text names the limit.

The text promises nothing more, since PR 4 ships before PR 7 finds out what Claude can still open.

`website/CONTRACT.md` maps `agents/claude.md`, which describes this fresh start, without `sessions-restart`. Add it.

**Accepted gap:** a supervisor crash between clearing the capture and saving the notification, or a database that cannot
be written then, leaves only the log line (R-XJFA6, R-DCCV6). Making the two atomic is not worth it.

**Uncertain:** `notify_session` also writes nothing while `may_record()` is false. Check whether an orderly stop can
make it so before a running `relaunch` has posted. If it can, post before that point; do not widen the accepted gap.

**Tests,** in `service/core/tests/claude_restart.rs`: a fresh start posts one notification with the ID, with the first
ending for an agent launch and the second for a command launch and a legacy session; one is posted after an ambiguous
failure, a `Published` failure and an abort that restores nothing; a restored capture and an ordinary Restart post none;
one is posted when the client disconnects during the Restart; the new run's first report does not resolve it. Both
endings name the limit in a session's own sandbox or container.

### PR 5: wrapper words do not count toward the 64-word limit

`RESUME_TEMPLATE_ELEMENT_CAP` is checked in `CreateFields::check` (`crates/farhelm-proto/src/session_launch.rs`), and in
`validate_restart_with` and `validate_named_start` (`service/core.rs`). Add one function in `session_launch.rs` that
checks a command's length without the launch's `wrapper_prefix` words, and call it in all three. Command launches have
no such prefix and are counted as today. The byte limit on the whole launch still applies (R-D11RG).

**Tests:** a launch with 100 wrapper words passes all three checks. 65 other words are refused in each, with and without
a wrapper.

### PR 6: session files by their full path

In `crates/farhelm-proto/src/conversation.rs`, split the length from the other checks and add a 4096-byte limit for
session files. `MAX_SESSION_PATH_BYTES` (`agent_kind/mod.rs`) is that limit for captured paths: move it here and import
it in the supervisor, so that both stay one limit. Its comment cites R-G6Q9K, since it also bounds what is stored.

- `validate_launch_conversation` uses it when `named_conversation_is_file()` says so (Pi and OMP). The helm, the
  supervisor's `validate_named_start` and the launcher already call it.
- `fill_named_resume_argv` and the relay's `validate_agent_verb` (`service/handlers.rs`) do not know the agent and use
  the larger limit. The first has one caller outside tests, the helm's named start, which has applied
  `validate_launch_conversation` just before.
- `validate_named_conversation` keeps 128 for the custom reporter (`crates/farhelm/src/hook.rs`, `procs/positional.rs`).

The refusal says which rule was broken: too long, with the limit; a character that is not allowed, including anything
outside ASCII; or, for an empty value, a leading dash, a placeholder or a reserved prefix, that rule. Non-ASCII paths
stay refused.

**Tests:** a 4096-byte path passes for Pi and OMP and 4097 is refused with the limit named; a 129-byte ID is refused for
other agents, also when it came through the relay; `é` is refused with a message that names ASCII; a leading dash, a
placeholder and a reserved prefix are not reported as too long or as a character that is not allowed; an approval card
shows a 4096-byte value whole (extend `named_launch_cards_show_the_full_conversation_with_prompt_and_wrapper`);
`named_conversation_ids_keep_the_custom_agent_contract` stays as it is.

**Manifests.** Add `crates/farhelm-proto/src/launch`, which owns the limits, to the `participants` of
`crates/SHARED/agent-relay.md`. `service/CONTRACT.md` does not declare that `handlers.rs` uses `crates/terminal-host`:
add it to `depends`, and `crates/farhelm-proto/src/gui_api` too if that use is real.

### PR 7: Claude resumes what it finished a turn in

The maintainer decided on 2026-12-24 that this also covers a file that Farhelm saw and that is gone now.

**First, find out what Claude does.** Before writing code, run a real Claude as `.agents/real-agent-tui.md` describes,
with the arguments Farhelm uses, in fresh scratch folders. It costs a few short turns. Record the version, the commands
and the screens in the working log and the PR description. Establish:

1. After one finished turn in folder A and `/cd` to folder B, does `claude --resume <id>` started in A find the
   conversation? Check it both right after `/cd` and after one more finished turn in B.
2. When Claude does not find an ID, what is on the screen, does it name the ID, and does Claude exit?
3. When Claude does not find an ID, does it run its `SessionStart` or `Stop` hook before it exits, and with which
   session ID? Use a hook that records its input. A report with another ID would replace the stored one without a
   notification.

Correct what PR 7's rule texts say about Claude's own error to what was seen. That Farhelm resumes by ID, starts nothing
else and keeps the ID is the maintainer's decision and stays. What the answers mean:

- _Claude finds the moved conversation, and exits with an error for an ID it cannot find._ Build PR 7 as written.
- _Claude does not find the moved conversation, says so and exits._ Build PR 7 as written. The user sees the session as
  exited, with Claude's error in its terminal. Restart stays offered for the same ID and fails the same way. The
  conversation can still be opened by its ID in a new session in the folder it moved to, and Replace starts over.
- _The error does not name the ID, Claude reports another conversation through its hooks before it exits, or Claude does
  anything else for an ID it cannot find,_ such as opening a new conversation or a list to choose from. Do not build PR
  7: a user could lose the conversation without being told which.
- _Claude cannot be run,_ because it is not installed, not signed in or stops at an update screen. Do not build PR 7 and
  do not assume an answer.

In the last two cases block for `claude-restart-blank-behind-home-wrapper.md` alone, with the evidence. The other PRs
are finished and pushed, and PR 4 has settled the other two Claude findings. A moved or hidden conversation then still
starts fresh, with the notification.

**Remember a finished turn.** In `service/core/vendor/positional.rs`, the `StoredValue::ClaudeTranscript` arm calls
`claude::stored_conversation`, which stores the ID with the file. Store the plain ID instead when the report is a
`Stop`, or when the row already holds this same ID as a plain one, so that a later `SessionStart` does not undo it. A
report with another ID is a new conversation and gets its file again, also when the session comes back to one it had
left: the row holds one conversation, and remembering more would need new saved state. `unsaved_conversation_check`
(`agent_kind/mod.rs`) already answers "no check" for a plain ID, so Restart needs no change to resume.

**Existing sessions.** A capture stored with a file before the update keeps the file check until its next finished turn.
A Claude launch from before `Stop` was injected never sends one, so it keeps the check until it is relaunched (R-37YHE,
R-G0FD4). A first turn that was interrupted sends no `Stop`, a refused `Stop` does not count, and a session that returns
to an earlier conversation needs a new one. In all of these a hidden or moved file still starts fresh, with the
notification.

**Not built:** a "file was seen" flag, checks between Restarts, a search for moved transcripts, or reopening in the new
folder.

**Tests:** in `service/core/tests/claude_pin.rs`: `Stop` stores the plain ID, a later `SessionStart` for that ID keeps
it, a new ID gets its file, a report without a usable path stores a plain ID that stays plain, and Muse is unchanged. In
`service/core/tests/claude_restart.rs`: after a `Stop`, Restart with a missing file runs the resume command and posts
nothing; a capture stored with a file and no `Stop` starts fresh and notifies. So does one after `Stop` in A, a switch
to B and back to A, and one after `Stop` in A and a switch to B before B's first prompt.
`only_a_claude_report_stores_its_transcript_beside_the_id` expects a plain ID to get its file at the next report, which
this reverses. `crates/farhelm/tests/e2e/restart_with_resume.rs` expects the file beside the ID after a turn. The opt-in
drift test `real_agent_capture/drift/subagent_rejection.rs` reads the file's path from the stored value and has to take
it before the first `Stop`; it is adapted, not run (that needs a separate request).

### Comments

Several comments restate what these PRs change. Rewrite each in the PR that makes it false, citing the rule instead of
repeating it:

- PR 1: `report_positional_conversation` and "Unknown liveness retains the pin" in `service/core/vendor/positional.rs`;
  the settle and retry docs in `service/report_files.rs`.
- PR 2: `verify` in `agent_kind/grok.rs`, and "Never carry readiness forward" on `at_admission` in
  `agent_kind/grok/evidence.rs`.
- PR 3: `grok_version_output` and `GROK_BUILD_REQUIRED` in `launch.rs`.
- PR 4: `restart_session_named` in `service/core.rs` ("with no notice beyond this log line", "never saved, or removed
  after real turns"); the overview in `service/notifications.rs`.
- PR 5: `RESUME_TEMPLATE_ELEMENT_CAP` in `crates/farhelm-proto/src/lib.rs`, its note in `store.rs`, and `CreateFields`
  and `CreateFields::check`.
- PR 6: the docs in `conversation.rs` and `fill_named_resume_argv`.
- PR 7: `unsaved_conversation_check` and `conversation_saved` in `agent_kind/mod.rs`; the module docs and those of
  `stored_conversation`, `session_id` and `transcript` in `agent_kind/claude.rs`; `StoredValue::ClaudeTranscript` in
  `service/core/vendor/positional.rs` (R-XT70F); and the comment in `service/core.rs` that says a stored Claude ID can
  gain its transcript for the same conversation (R-MY1TD).

Do not edit the docs pages. `agents/claude.md` and `using/stop-restart-resume.mdx` will describe the old behavior, and
`using/session-list.mdx` does not know the new notification; PR 4 leaves one note in `website/docs-notes.d/`, and PR 7
extends it.

## PR stack

| # | Bookmark                 | Findings (`.md`)                                    | Size | Rule files |
| - | ------------------------ | --------------------------------------------------- | ---- | ---------- |
| 1 | `01-retry-reads`         | `conversation-report-dropped-on-unreadable-process` | ~130 | see below  |
|   |                          | `codex-report-dropped-on-transcript-read-error`     |      |            |
|   |                          | `codex-large-header-blocks-capture`                 |      |            |
| 2 | `02-grok-stays-ready`    | `trailing-grok-enrichment-overwrites-resumable`     | ~80  | see below  |
| 3 | `03-grok-slow-shell`     | `grok-restart-refused-by-slow-shell`                | ~120 | see below  |
|   |                          | `trailing-grok-restart-version-4k-rc-stdout-cap`    |      |            |
| 4 | `04-claude-fresh-notice` | `claude-moved-transcript-restarts-fresh`            | ~130 | see below  |
|   |                          | `claude-remapped-home-restart-starts-fresh`         |      |            |
| 5 | `05-wrapper-words`       | `wrapper-words-count-toward-resume-limit`           | ~45  | see below  |
| 6 | `06-session-file-path`   | `session-file-selector-length-limit`                | ~55  | see below  |
| 7 | `07-claude-resume-by-id` | `claude-restart-blank-behind-home-wrapper`          | ~110 | see below  |

Sizes are changed lines with tests. In full, the rule files are:

- PR 1: `service/capture/INTERNALS.md`, `service/core/vendor/INTERNALS.md`, `service/core/vendor/CONTRACT.md`
  (manifest), `agent_kind/INTERNALS.md`, `CONTRACT/harness-muse.md`.
- PR 2: `service/core/vendor/INTERNALS.md`, `service/capture/INTERNALS.md`, `CONTRACT/harness-grok.md`.
- PR 3: `launch/CONTRACT.md`.
- PR 4: `CONTRACT/sessions-restart.md`, `CONTRACT/notifications-notices.md`, `service/core/CONTRACT.md`,
  `service/core/INTERNALS.md`, `website/CONTRACT.md` (manifest), `spec-lore/HISTORY.md`.
- PR 5: `crates/farhelm-proto/src/launch/CONTRACT.md`.
- PR 6: `CONTRACT/session-creation.md`, `crates/SHARED/agent-relay.md`, `crates/farhelm-helm/src/launches/INTERNALS.md`,
  `service/CONTRACT.md` (manifest).
- PR 7: `CONTRACT/sessions-restart.md`, `CONTRACT/harness-claude.md`, `service/core/CONTRACT.md`,
  `service/core/INTERNALS.md`, `service/capture/CONTRACT.md`, `agent_kind/INTERNALS.md`, `spec-lore/HISTORY.md`.

## Dependencies

None.

- `agents-start-behind-wrappers` also changes how waiting reports are retried (R-ARERC, for
  `trailing-stale-report-file-terminal-less-spin-loop.md`). It should come after this plan, so that its slower retry
  pace also covers the retries added in PR 1.
- `approval-cards-tell-everything` can land before or after this plan. Its Restart card shows the start command for
  every Claude session, labelled as what runs only if no saved conversation is found. That stays true here: PR 4 doesn't
  change when Restart starts fresh, PR 7 only makes it rarer, and neither changes what `unsaved_conversation_check`
  answers, which its test relies on. If it lands first, its approval module implements R-KFY26, so check that label
  again when PRs 4 and 7 edit the rule.
- `remove-session-parent-tracking` can land before or after this plan. It edits other wording of R-MT5QX and R-N51DP, so
  PR 6 keeps both changes.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/restart-finds-the-conversation`: after claiming the plan, find its directory with
`cargo xtask records path plan/restart-finds-the-conversation`, then invoke the `agent-resumeable` skill with that
file's absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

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
when it resumes, never on another plan's PRs. Bookmarks are `plan/restart-finds-the-conversation/<nn>-<short-name>`.
Never mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by
stacking a correction on top.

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
`farhelm-plan-restart-finds-the-conversation-watchdog.json` in the parent directory of the executing checkout, never in
the record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch
directory, and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run
its `check` before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-3XDE5, R-0ASFV, R-3VMY2, R-H4XZZ, R-JY2D3, R-SMPC8 (`CONTRACT/sessions-restart.md`): Restart resumes the session's
  own conversation, known only from accepted reports, or is unavailable; a valid resume is never faked, and identities
  stored by earlier versions stay usable.
- R-2S4A6, R-C7SQB, R-K9YVJ, R-BPTZ2 (same file): what Restart and a named start may change, and that the accepted
  window after a replaced conversation stays brief.
- R-816JY, R-4D6R9, R-YM7VK, R-8XGJP (same file): what Restart's check of Codex and Grok files leads to, that Farhelm
  never polls them, and that a refused report changes nothing.
- R-S249S, R-KZ016, R-2AHS7 (same file), R-RZ3CE (`service/core/host_launch/CONTRACT.md`): no Restart after a fresh
  Claude start until the new run reports, what a failed new terminal leaves behind, and that consent and refusals come
  before anything is stopped.
- R-31KTP, R-K0Y45, R-0ZB62, R-MK6MW, R-3NW63 (`service/core/INTERNALS.md`): when and how the Claude file is checked,
  that both commands are prepared before the stop, how a cleared capture is restored, and that a failing start command
  means resuming unchecked.
- R-MJ1HM, R-AZTQ6, R-VCH5M, R-X7AK4, R-5JY58, R-J5WYD, R-YA6QK, R-ZWC3B, R-RQBTB (`CONTRACT/harness-grok.md`), R-P5SW6
  (`service/core/vendor/INTERNALS.md`): which Grok conversation is resumed, that a new selection or a correction
  replaces the old one at once, the order of reports, and that unproven reporters and old Grok stay refused.
- R-GPBTV, R-ARM0G, R-NNE7T (`service/core/vendor/INTERNALS.md`): Restart verifies the exact files, and a report is
  written in one step under its claim.
- R-YNEAA (`service/capture/CONTRACT.md`), R-WY4BR (`service/capture/INTERNALS.md`): ownership version 1 only for a
  proven capture.
- R-SV9JJ, R-3ZMF0, R-BDF3S, R-RGS9M, R-7BV4B (`service/capture/INTERNALS.md`): a rejected report changes nothing,
  drains do not overlap, every settled report leaves a verdict line, and capture and provenance clear together.
- R-SHFRY, R-R4BC1, R-37YHE (`CONTRACT/harness-claude.md`), R-5BT5N (`CONTRACT/harness-codex.md`): missing process
  evidence never releases a pin, a `Stop` the pin refuses stays silent, and old launches keep their command line.
- R-JCX4P (`service/capture/CONTRACT.md`), R-Q3FKG (`agent_kind/INTERNALS.md`): Claude's transcript is never verified,
  existing captures stay resumable, and an unusable path stores the plain ID.
- R-BT97N (`service/capture/INTERNALS.md`), R-NMAB1, R-JWRWJ (`service/capture/CONTRACT.md`), R-C0AHZ, R-CMP9H
  (`service/core/CONTRACT.md`), R-G6Q9K (`agent_kind/CONTRACT.md`): the steps of admission, report slots and the
  silent-hook clock, what a restored capture offers, and Pi's stored bounds.
- R-4TKCD, R-J9N9H, R-3325K (`CONTRACT/harness-antigravity.md`): Antigravity's 64 KiB limit and transcript check stay.
- R-9V221, R-YQAYC, R-XW9NN (`CONTRACT/harness-muse.md`): Muse shares Claude's pin rules and keeps plain IDs.
- R-S25PS, R-KNZ9K, R-7WX44, R-W6C2T, R-EZETZ, R-2S0ZX (`CONTRACT/notifications-notices.md`): what a notification says,
  one per launch, which kinds resolve, that a passing error never notifies, and how many are kept.
- R-7SHMM, R-92FCZ, R-H13YT, R-VFKDN, R-C7QWK, R-TPNTJ, R-X8YP0 (same file): what a notification may link to, and that
  the withdrawal, correction and silent-hook ones keep their triggers.
- R-QNERE (`CONTRACT/environments-sandbox-sessions.md`), R-WZERZ (`CONTRACT/launcher-composer.md`): New cannot choose a
  session's own host, so the notification must not say so.
- R-VG5KV, R-ENS24 (`crates/farhelm-helm/src/sessions/CONTRACT.md`), R-8885F (`CONTRACT/sessions-lifecycle.md`), R-NNPK9
  (`CONTRACT/environments-sandbox-sessions.md`), R-PHRDP (`CONTRACT/security.md`): Replace with keeps the host and the
  folder, and a supervisor does not know what kind of host it runs on, so one text covers every case.
- R-T396D (`CONTRACT/session-creation.md`), R-Q6EV7, R-6HGQG, R-7ST9B (`CONTRACT/sessions-restart.md`): what
  `{conversation}` means, that never learning a conversation is a defect, that waiting reports are applied, and when a
  named Restart with clears the capture.
- R-WBQ3F, R-QCJ51 (`service/status/CONTRACT.md`): which kinds resolve, and which ones a stored conversation suppresses.
  The new kind is neither.
- R-XZ82Q (`crates/farhelm-helm/src/launches/INTERNALS.md`), R-CWSC0 (`crates/farhelm-proto/src/launch/CONTRACT.md`):
  which agents take a session file, and that a directly integrated agent has no resume command to count.
- R-DDMCR, R-CSH0B (`service/status/CONTRACT.md`), R-2Q321, R-JPCEW (`service/status/INTERNALS.md`): a notification's
  kind never goes on the wire, and an unresolved one stays, one per launch and kind.
- R-ANCKG, R-2H1PS, R-EKYNT, R-TGTSF, R-34SJ0 (`CONTRACT/session-creation.md`), R-GJ2XP
  (`crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md`): where a conversation can be named, that app and helm share
  one check, that the value stays one literal argument that is not saved, and the 64 KiB limit on a create.
- R-GAJC1, R-0B625, R-XF9CS, R-19H3A (`CONTRACT/sessions-lifecycle.md`), R-EY4Z6
  (`CONTRACT/durability-and-upgrades.md`): when Restart with is offered, what it can edit, and that it is validated
  before anything stops.
- R-AR07K, R-TM4A8, R-K6R66 (`service/core/CONTRACT.md`): the byte limits on a request, and the protocol gate on a named
  start.
- R-JEEEJ (`crates/farhelm-helm/src/sessions/CONTRACT.md`): the app waits at most 20 seconds for a Restart.
- R-2EJVX, R-ERPMS (`CONTRACT/launch-agent-options.md`), R-D11RG (`crates/farhelm-proto/src/launch/CONTRACT.md`): the
  wrapper's own limits and place, and the byte limit on a launch.
- R-716X2, R-QYJS7, R-N51DP (`crates/SHARED/agent-relay.md`): the relay's check is a doorway and never relaxes the
  helm's.
- R-0BF8P (`crates/farhelm-helm/src/launches/CONTRACT.md`), R-MD34X, R-W1XCE (`store/CONTRACT.md`): a named conversation
  is never saved with the launch, and create fingerprints keep their encoding.
- R-PQBQ7, R-NXJE0 (`CONTRACT/agent-cli-approvals.md`), R-Q6W9B (`crates/farhelm-helm/src/agent_requests/CONTRACT.md`):
  an approval card shows the whole named conversation, now up to 4096 bytes.
- R-3QHX9, R-B7AM8, R-BGB8Z, R-8FZZA, R-BHV21, R-1N9V1, R-MNKMN (`CONTRACT/harness-custom.md`), R-VFZYM
  (`crates/farhelm-helm/src/launches/INTERNALS.md`), R-1T5YZ (`CONTRACT/agent-cli-launch.md`), R-A6JEC
  (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`): IDs of custom agents and Antigravity (Farhelm) stay at 128
  bytes, so the public contract page does not change.
- R-BHMV9, R-GHG95, R-62WE3, R-M429Y (`crates/farhelm-proto/CONTRACT.md`), R-CH7N8 (`CONTRACT/session-list.md`): when
  the protocol version changes, and that bulk Replace refuses a session whose reports are unsettled.
- R-K9R36 (`crates/farhelm/src/agent/CONTRACT.md`), R-B9YFG, R-CRBR1 (`CONTRACT/agent-cli-core.md`), R-QK3AE
  (`crates/farhelm-helm/src/approvals/CONTRACT.md`): an agent's Restart takes the same path and runs only the stored
  launch its card showed.
- R-0GZCQ, R-EF0DR, R-DCCV6, R-2N1JJ (`CONTRACT/global.md`): refusals are concrete, and nothing beyond the bounded retry
  and the shell allowance is added for slow or failing hosts.
- R-A2BX8, R-9GJ9F (`SHARED/running-sessions.md`): what a running session holds stays accepted.
- R-48XTJ, R-S6GA7, R-R73TB, R-F64VS, R-4DGJ9 (`INTERNALS.md`): no new branch on single agents in shared code, the
  server finishes accepted work, error translation is explained where it happens, and confirmed decisions are raised
  before they change and reconciled everywhere after.

### Must change

Every change below follows from the outcomes and the maintainer's planning answer. PR 7's texts reverse the decision of
2026-11-26 for conversations with a finished turn, as that answer says (R-F64VS). No security, approval or global rule
is touched. "Add" means that the quoted text stays.

**PR 1**

- R-ARERC (`service/capture/INTERNALS.md`). Summary now: "Settled reports are deleted; unreadable, `Internal`-refused or
  generation-raced ones are put back unless the slot was refilled, ending that session's pass; anchor mismatches are
  discarded." It stays. Detail now: "An `Internal` refusal is a store or terminal host that could not be read."
  Proposed: "An `Internal` refusal is a store or terminal host that could not be read, or a reporting process or a Codex
  conversation file that could not be read. The process and file failures count as `Internal` for at most one minute
  from the first of them since the session last settled a report. After that the report is refused, or ignored as
  unproven."
- R-JZY2N (`service/core/vendor/INTERNALS.md`). Now: "When pin liveness evidence is unavailable, the Codex report is
  refused and the current binding is kept." Proposed: "When pin liveness evidence is unavailable, the current binding is
  kept and the Codex report is tried again for a limited time (R-ARERC), then refused."
- R-XEC2N (same file). Detail now ends: "dead-pin release only outside the full incoming chain, and refusal on unknown
  liveness." Proposed: "dead-pin release only outside the full incoming chain, and, on unknown liveness, keeping the
  binding and trying the report again for a limited time (R-ARERC) before refusing it."
- R-SQ07F (`CONTRACT/harness-muse.md`). Summary now: "Muse `SessionStart` and `Stop` both select the current UUID; a
  rival `Stop` is acknowledged without mutation or warning, even when pin liveness is unavailable." Proposed: "Muse
  `SessionStart` and `Stop` both select the current UUID; a rival `Stop` is acknowledged without mutation or warning.
  When pin liveness is unavailable, a `Stop` is tried again for a limited time (R-ARERC), then acknowledged the same
  way."
- R-B30XK (`agent_kind/INTERNALS.md`). Add to the detail: "The record may be up to 1 MiB; other harnesses' first records
  are held to 64 KiB." The likely reason, that Codex copies long custom base instructions into this record, comes from
  the finding and was not checked against a real Codex, so do not state it as fact.

**PR 2**

- R-WAVPT (`service/core/vendor/INTERNALS.md`). Summary now ends: "and again just before Resume, which substitutes the
  UUID, never a path." Proposed: "and again just before Resume, which substitutes the UUID, never a path; when only the
  read fails at admission, an earlier proven verification of the same UUID and file stands (exceptions in detail)."
  Detail now: "Beyond R-BJG3D, admission verifies the required records under the shared claim." Add after it: "When that
  read fails, a selection an earlier report verified for the same UUID and file, stored at ownership version 1, stays
  ready, since Restart verifies again. Otherwise the selection is stored as not ready at once, so that an earlier
  conversation or a corrected child's is never left on offer, and the report is tried again for a limited time
  (R-ARERC). An ancestor correction, and missing or invalid records, never keep readiness."
- R-ARERC (`service/capture/INTERNALS.md`). Add to PR 1's text: "A Grok report whose conversation files could not be
  read is tried again for the same time, after it was stored without a Restart offer (R-WAVPT). Such a report was
  admitted, not refused (R-8XGJP); only its file check is repeated."
- R-BJG3D (`CONTRACT/harness-grok.md`). Summary now ends: "A filename alone never suffices." Add: "When only the read
  fails at admission, an earlier proven verification of the same path and UUID stands, except on an ancestor correction
  (R-WAVPT)." Add to the detail: "A later report for the same path and UUID whose read fails keeps the earlier proven
  verification, since Restart verifies again; an ancestor correction does not (R-WAVPT). Missing or invalid records make
  the selection not ready."

**PR 3**

- R-XQKAZ (`launch/CONTRACT.md`). Detail now: "Restart runs login startup twice. It checks through a login shell with
  pipes before stopping the old agent." Add after it: "There, shell startup has its own time limit and its output does
  not count; the version check's limits start once startup is over."

**PR 4**

- R-KFY26 (`CONTRACT/sessions-restart.md`). Summary now: "When Claude's reported transcript file is missing after stop,
  Restart runs the start command and clears capture silently (R-XV9Y4) — the only case Restart runs a fresh command (see
  R-X7AK4; named/bare-ID/pre-stop exceptions in detail)." Proposed: "When Claude's reported transcript file is missing
  after stop, Restart runs the start command, clears the capture (R-XV9Y4) and notifies, naming the dropped conversation
  — the only case Restart runs a fresh command (see R-X7AK4; named/bare-ID/pre-stop exceptions in detail)."
  - Why now: "Farhelm cannot tell "never saved" from "removed later", and the conversation is gone either way."
    Proposed: "Farhelm cannot tell "never saved" from "removed later" or from a file that was moved or that a wrapper
    hides, so it starts fresh and names the old conversation."
  - The queued `trailing-r-p529b-and-r-kfy26-dropped-obligations.md`, in another plan, adds a clause about Restart with
    to this detail. Keep it if it is there.
- R-8DKG3 (same file). Summary now: "Claude's transcript check only tests whether the file exists and never refuses,
  withdraws or notifies; a missing file makes Restart run the start command (R-KFY26) …". Proposed: "Claude's transcript
  check only tests whether the file exists and never refuses or withdraws; a missing file makes Restart run the start
  command and notify (R-KFY26) …". Detail: drop "It posts no notification."
- R-NWSAY (same file). Detail now: "with the reported file gone there is no Resume to turn into anything, so Restart
  starts fresh, without telling the user, and that is the only case in which Farhelm runs a fresh command." Proposed:
  "without the reported file Farhelm knows of no Resume to turn into anything, so Restart starts fresh and tells the
  user, and that is the only case in which Farhelm runs a fresh command."
- R-75ND8 (same file). Detail now: "A Claude session whose reported transcript does not exist has nothing to resume and
  starts fresh (R-KFY26)." Proposed: "A Claude session whose reported transcript does not exist starts fresh and says so
  (R-KFY26)."
- New rule in `CONTRACT/notifications-notices.md`, "Session-tracking notifications". Make the ID with
  `scripts/spec-for new-id`.
  - Summary: "When Restart gives up a Claude conversation to run the start command (R-KFY26), a notification on the new
    launch names the dropped conversation's ID and says how to try to reopen it, or where that is not possible; it stays
    unresolved (accepted gap in detail)."
  - Detail: "An agent launch is pointed to Restart with. A command launch and a session from before launch kinds cannot
    name a conversation there (R-ANCKG, R-EY4Z6), so they are pointed to a new Claude session, or to Replace with where
    the session has its own sandbox or container, which New cannot choose (R-WZERZ). Restart with and Replace with keep
    the session's folder, so for a conversation moved to another one the text points to a new Claude session there, and
    says that this is not possible in a session's own sandbox or container. It does not promise that Claude still has
    the conversation. It is posted whenever the old conversation stays cleared, also when Farhelm cannot tell whether
    the new run started, so it says that the old conversation was not resumed. A Restart that failed and kept the old
    conversation posts nothing. Accepted gap: when the supervisor crashes between clearing the conversation and saving
    the notification, or its database cannot be written then, only the supervisor's log names it (R-XJFA6, R-DCCV6)."
  - Why: "the fresh start clears the session's record of the conversation, so this is where the user finds its ID."
  - `enforced_by`: the new tests.
- R-JVJKA (`service/core/CONTRACT.md`). Summary now: "The Claude saved-transcript check assumes the supervisor sees
  Claude's filesystem; a home-remapping wrapper or Claude's own retention cleanup makes Restart start fresh (known gap;
  see R-KFY26)." Proposed: "The Claude saved-transcript check assumes the supervisor sees Claude's filesystem; a
  home-remapping wrapper or Claude's own retention cleanup makes Restart start fresh, with a notification (known gap;
  see R-KFY26)." The detail stays.
- R-XV9Y4 (`service/core/INTERNALS.md`). Detail now: "the old capture names a transcript that does not exist (never
  saved, or removed after real turns)". Proposed: "the old capture names a transcript that Farhelm cannot find".
- `spec-lore/HISTORY.md`, "Restart and resume": "2026-12-24 (R-KFY26, R-8DKG3, R-NWSAY, R-75ND8, R-JVJKA, R-XV9Y4 and
  the new rule's ID): the maintainer decided that a Restart that has to start fresh says so and names the conversation
  it dropped. This replaces the silent fresh start of 2026-11-26 and the 2026-12-08 reading that it tells the user
  nothing; source: triage outcomes `claude-moved-transcript-restarts-fresh.md`,
  `claude-restart-blank-behind-home-wrapper.md` and `claude-remapped-home-restart-starts-fresh.md`."

**PR 5**

- R-NQHRB (`crates/farhelm-proto/src/launch/CONTRACT.md`). Add to the detail: "The 64-word limit on a composed resume
  command, and on the command a named start runs, counts only the words after the prefix, which has its own limit."

**PR 6**

- R-Q5V18 (`CONTRACT/session-creation.md`). Summary now: "Selector values with a leading dash, reserved locator tokens,
  placeholders, spaces, quotes, backslashes or control characters, or oversized, are refused." Proposed: "Selector
  values with a leading dash, reserved locator tokens, placeholders, spaces, quotes, backslashes, control or non-ASCII
  characters, or over 128 bytes (4096 for a session file), are refused. The refusal names the rule that was broken: the
  length with its limit, a character that is not allowed (naming ASCII), or the other rule." Detail now: "These are the
  existing conversation-id checks." Proposed: "These are the conversation-id checks, except that a session file
  (R-2H1PS) has a path-sized length limit."
- R-5JQT6 (`crates/farhelm-helm/src/launches/INTERNALS.md`). Summary now: "The helm validates a named selector with the
  supervisor's ID and token checks and fills …". Proposed: "The helm validates a named selector with the same per-agent
  check as the supervisor (an ID, or a session file with its longer limit, R-Q5V18) and fills …", the rest unchanged.
  Detail now: "The named `conversation` is checked with the supervisor's existing ID and token checks, and the helm
  fills …". Proposed: "The named `conversation` is checked with `validate_launch_conversation`, which the supervisor
  applies too, and the helm fills …", the rest unchanged.
- R-MT5QX (`crates/SHARED/agent-relay.md`). Detail now: "a `--conversation` value to what `validate_named_conversation`
  accepts: a non-empty literal of at most 128 printable ASCII characters". Proposed: "a `--conversation` value to a
  non-empty literal of at most 4096 printable ASCII characters", then the rest of the sentence unchanged, then: "The
  helm applies the 128-byte limit to values that are not session files (R-Q5V18)."

**PR 7** (settled by the planning answer. Base texts are those PR 4 leaves. R-KFY26 defines "recorded finished turn",
and the other rules only use it.)

- R-KFY26. Summary, proposed: "When the session's Claude conversation has no recorded finished turn and its reported
  transcript file is missing after stop, Restart runs the start command, clears the capture (R-XV9Y4) and notifies,
  naming the dropped conversation — the only case Restart runs a fresh command (see R-X7AK4; named/plain-ID/pre-stop
  exceptions in detail)."
  - Detail now: "This covers Claude never having saved the conversation it reported (as before its first prompt) and a
    file missing after real turns alike: Restart runs the start command instead of failing to resume." Proposed: "This
    covers a conversation Claude never saved, as before its first prompt. A finished turn is recorded when Farhelm
    admits Claude's `Stop` for the conversation the session is in, and lasts until Farhelm admits a report of another
    conversation; older builds recorded none. With one, Restart resumes by ID whether or not Farhelm can see the file.
    If Claude cannot find it, Claude says so and exits; Farhelm starts nothing else and keeps the ID. Accepted gap: a
    conversation with real content still starts fresh, with the notification, when its file is missing and no finished
    turn is recorded: its first turn was interrupted, the report was lost or refused, the session left the conversation
    and came back, or an older build stored the capture, and no turn has finished since."
  - Exceptions now: "a capture an older build stored as a bare ID skip the check (R-D91AD)". Proposed: "a capture stored
    as a plain ID (the cases are R-D91AD's) skip the check".
  - Why, proposed: "Claude refuses to resume a conversation it never saved. A missing file alone does not show that: the
    folder may have changed or a wrapper may hide the file."
- R-8DKG3. Summary: "Claude's transcript check applies only without a recorded finished turn (R-KFY26), only tests
  whether the file exists and never refuses or withdraws; …", the rest as PR 4 leaves it.
- R-NWSAY. Detail: "without a recorded finished turn and without the reported file, Farhelm knows of no Resume …", the
  rest as PR 4 leaves it.
- R-75ND8. Detail: "A Claude session without a recorded finished turn whose reported transcript does not exist starts
  fresh and says so (R-KFY26)."
- R-JVJKA. Summary, proposed: "The Claude saved-transcript check assumes the supervisor sees Claude's filesystem; behind
  a home-remapping wrapper, Restart without a recorded finished turn starts fresh, with a notification (known gap; see
  R-KFY26)." In the detail's first sentence, "(a missing Claude transcript starts fresh)" becomes "(without a recorded
  finished turn, a missing Claude transcript starts fresh)". Replace the detail's last two sentences ("A wrapper that
  gives Claude a different view …" and "A transcript Claude's own retention cleanup removed …") with: "Behind a wrapper
  that gives Claude a different view of its home while keeping its process ancestry visible, a Restart without a
  recorded finished turn starts fresh and says so. With one the check is skipped (R-D91AD), so a transcript Claude's own
  retention cleanup removed gives Claude's error."
- R-R4BC1 (`CONTRACT/harness-claude.md`). The summary stays. Add to the detail after "under the same capture rules.":
  "An admitted `Stop` also records a finished turn for its conversation, which decides whether Restart checks the
  transcript file (R-KFY26)."
- R-JB9SF (`service/core/CONTRACT.md`). Detail now: "a Claude Restart whose reported transcript does not exist".
  Proposed: "a Claude Restart without a recorded finished turn whose reported transcript does not exist".
- R-D91AD (`service/core/INTERNALS.md`). Summary now: "Named restarts and bare-ID Claude captures skip the
  saved-transcript check." It stays. Add to the detail: "A Claude capture is a bare ID after a recorded finished turn
  (R-KFY26), when its report named no usable path (R-Q3FKG), or when an older build stored it."
- R-G0FD4 (`service/capture/CONTRACT.md`). Summary now: "Sessions launched before Stop was injected keep their old argv
  until relaunch: a Codex pending clear cannot be confirmed, and Claude's correction waits for another SessionStart
  (accepted)." Proposed: "Sessions launched before Stop was injected keep their old argv until relaunch: a Codex pending
  clear cannot be confirmed, Claude's correction waits for another SessionStart, and Claude's Restart keeps checking the
  transcript file (R-KFY26) (accepted)." This extends a gap the rule already accepts, and the user is now told.
- R-XT70F (`agent_kind/INTERNALS.md`). Summary now: "Admission may store Claude's reported `transcript_path` beside the
  ID as a `claude:` locator; the path comes only from the report, never from Claude's directory layout." Proposed:
  "Until a finished turn is recorded for a conversation (R-KFY26), admission may store the `transcript_path` Claude
  reported for it beside the ID …", the rest unchanged. Add to the detail: "`Stop` stores the bare ID, and later reports
  of the same ID keep it."
- R-MY1TD (same file). Summary now: "Bare Claude IDs stored by older builds stay resumable; a capture moving from bare
  ID to locator for the same conversation posts no notification." Proposed: "Bare Claude IDs (R-D91AD) stay resumable,
  and stay bare for later reports of the same conversation; a capture moving from locator to bare ID for the same
  conversation posts no notification."
- R-F3C0Y (`CONTRACT/harness-claude.md`). Summary now: "Farhelm keeps Claude's reported transcript path only to check at
  Restart, after the old agent stops, whether it exists; the file is never read or watched." Proposed: "Farhelm keeps
  the transcript path Claude reported for a conversation only until a finished turn is recorded for it (R-KFY26), and
  only to check at Restart, after the old agent stops, whether it exists; the file is never read or watched." Detail
  now: "Captures stored as bare IDs by older builds stay resumable unchecked." Proposed: "Captures stored as bare IDs
  (R-D91AD) are resumed unchecked."
- `spec-lore/HISTORY.md`, "Restart and resume": "2026-12-24 (R-KFY26, R-JVJKA, R-D91AD, R-8DKG3, R-NWSAY, R-75ND8,
  R-R4BC1, R-JB9SF, R-G0FD4, R-XT70F, R-MY1TD, R-F3C0Y): the maintainer decided that after a finished turn Restart
  resumes a Claude conversation by its ID without looking for its file, so a conversation that Claude has removed ends
  in Claude's error. This replaces, for that case, the 2026-11-26 decision to start fresh instead of failing to resume;
  source: triage outcomes `claude-restart-blank-behind-home-wrapper.md` and
  `claude-remapped-home-restart-starts-fresh.md`, and the maintainer's answer when this plan was made."

Update the `enforced_by` lists of the edited rules with the new and renamed tests.

### Concerns

- R-3BX7G (supervisor wire): yes. The same messages may now carry a longer session file, or a resume command with more
  wrapper words. No version bump (R-BHMV9, R-GHG95): no message, field or decoding changes, and an older supervisor of
  the same version refuses such a request before it starts or stops anything, as it does today.
- R-6D400 (terminal and agent host wire): no. Neither host's protocol is touched.
- R-RDJKN (release site and web): no. Nothing served or fetched changes.
- R-ZM4W8 (persisted state): yes. A Claude capture is stored as a plain ID after a finished turn, a form every build
  already reads. A new notification kind is stored as text. No schema change. Read the supervisor store's CONTRACT.
- R-QMPWJ (running sessions): yes. Sessions that run across the update keep their stored capture and hook commands. The
  next finished turn moves them to the new behavior, except Claude launches from before `Stop` was injected, which keep
  the file check until they are relaunched (R-37YHE, R-G0FD4). Nothing they hold changes.
- R-C5698 (installer and updater layout): no.
- What an older or newer component sees: yes, only as under R-ZM4W8.
- What survives a restart, or what a running session needs after an update: yes. The finished-turn state and the
  notification survive. The one-minute retry window is in memory and starts again, which only allows more retries.
- Installer, updater, Mac bundle or release site: no.
- The CLI agents are taught, or what an agent sees in its terminal: yes. `--conversation` accepts longer session files
  and its refusal text changes. No flag or output format changes.
- A new outbound connection, credential flow, trust decision or destructive action: no. The version check still runs
  with no session credentials.
- A per-harness branch outside the allowed places: no. Changes sit in the vendor files, the agent kind modules and
  existing capability methods (`named_conversation_is_file`).

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim 50cf69).
>
> ### What is done
>
> Restart could lose the conversation a session was in. Claude started over without a word when Farhelm didn't find its
> saved file. Claude, Codex and Grok could lose Restart, or fall back to an earlier conversation, because one read
> failed. Grok was refused on hosts with a slow login shell. Long wrappers and long session file paths were refused too.
> On 2026-12-24 you decided that Restart resumes a conversation it once saw, says so when it has to start fresh, and
> tries a failed read again.
>
> All of it is built, in seven draft pull requests: [#6185](https://github.com/scode/farhelm/pull/6185/changes),
> [#6188](https://github.com/scode/farhelm/pull/6188/changes),
> [#6202](https://github.com/scode/farhelm/pull/6202/changes),
> [#6204](https://github.com/scode/farhelm/pull/6204/changes),
> [#6220](https://github.com/scode/farhelm/pull/6220/changes),
> [#6221](https://github.com/scode/farhelm/pull/6221/changes) and
> [#6231](https://github.com/scode/farhelm/pull/6231/changes). The tests that cover it pass, and the code reviews and
> the spec-compliance reviews are finished. A draft of the report is in the plan's record
> (`plan/restart-finds-the-conversation`).
>
> ### What is missing
>
> A plan that changes text users see gets one last review of that wording. The repository's rules allow only one
> reviewer for it, Gemini Neon through the Antigravity command line tool, and forbid a substitute. That tool is signed
> out on the machine this plan ran on. So this wording has not had that review. Here is all the text for users that the
> plan adds or changes; the numbers are examples.
>
> - In the session's bell, when Restart started a new Claude conversation: "Restart did not resume this session's
>   previous Claude conversation, <conversation ID>, because Farhelm found no saved copy of it." Then one of two
>   endings, in which "Restart with" and "Replace with" are the names of actions in the session's menu.
>   - For a session started with the agent options: "If you had used it, try reopening it by that ID with Restart with.
>     If you moved it to another folder, try a new Claude session there instead. That isn't possible in a session's own
>     sandbox or container."
>   - For a session started from a command: "If you had used it, try opening it by that ID in a new Claude session in
>     this folder, or in the folder you moved it to, with the same wrapper if you use one. In a session's own sandbox or
>     container, use Replace with and choose Claude instead, which works only for this folder."
> - When Restart of a Grok session is refused because of time:
>   - "Farhelm couldn't check the Grok version because the login shell on this host took more than 10 seconds to start."
>   - "Farhelm couldn't check the Grok version because `grok --version` didn't answer within 5 seconds."
> - When a conversation ID or a session file path is refused that a user typed in the app or an agent passed with
>   `--conversation`. Each message starts with "conversation ID", "session file path" or "conversation ID or session
>   file path", followed by one of:
>   - "must not be empty"
>   - "must not start with a dash"
>   - "must not be a Farhelm placeholder"
>   - "must not start with pi:, which Farhelm reserves for itself" (or another reserved word)
>   - "may contain only printable ASCII characters, without spaces, quotes or backslashes"
>   - "is 4097 characters long, and the limit is 4096"
> - When a command is too long, not counting its wrapper:
>   - "resume command has 65 elements besides its wrapper, exceeding the 64-element limit". Only "besides its wrapper"
>     is new, and it is left out when there is no wrapper.
>   - "named conversation start has 65 elements besides its wrapper, exceeding the 64-element limit", when a new session
>     is started on a conversation named by its ID. This one is new as a whole.
>
> ### The question
>
> How should the wording review be settled?
>
> 1. **Run the review on a machine where Antigravity is signed in**, over the whole stack (commits
>    `973e8ebf7e26ed6b373fa7d24c8ebc22cebe0017..2850c938b897e68d013f6ac76a598f9a4195687b`), and put its findings in the
>    answer. The landing monitor did this for earlier plans on its own machine. The next agent to take this plan applies
>    the findings, reruns the tests that quote the messages, and delivers. If no machine is signed in, it costs you one
>    sign-in.
> 2. **Accept the wording as it is above, as an exception to that rule for this plan only.** The next agent delivers
>    without the review, and the report says so. The wording can be changed later. Until then the risk is mostly in the
>    bell's text: it tells people how to get back a conversation that Restart did not resume, so unclear advice there
>    could leave someone without it. The other messages only explain a refusal, and nothing is lost when one is clumsy.
>
> Recommendation: the first, even if it costs you a sign-in, because of the bell's text.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The answer is the first option. The wording review is done, so nobody has to sign in for this plan, and nothing is
waived.** The landing monitor's machine is signed in to Antigravity. The monitor ran the review there as
`.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed
(`973e8ebf..2850c938`, #6185 to #6231). Its findings follow in full. Treat them like the findings of a review you ran
yourself: take what is right, keep the meaning, and say in the report which ones you took and who ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- The bell's text tells people how to get a conversation back. Before you take the reviewer's version, check in the code
  that every step in it is true: that the ID goes under "More options", that the menu items and the "Agent" tab have
  those names, and that each step works for the kind of session that gets that ending. Correct the text where it isn't.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.
- Then rerun the tests that quote the messages and deliver.

### Findings

1.

- **Location**: `crates/farhelm-supervisor/src/service/notifications.rs:238-255` — Session bell notification (Claude
  session started with Agent options)
- **Before**:
  `Restart did not resume this session's previous Claude conversation, {conversation}, because Farhelm found no saved copy of it. If you had used it, try reopening it by that ID with Restart with. If you moved it to another folder, try a new Claude session there instead. That isn't possible in a session's own sandbox or container.`
- **After**:
  `Restart didn't resume this session's previous Claude conversation ({conversation}) because Farhelm couldn't find a saved copy of it. If you already sent a prompt in it, try Restart with… and enter that ID under More options. If you switched to another folder, try starting a new Claude session there with that ID instead. In a sandbox or container session, you can't start a new session in another folder.`
- **Why**: Fixes the `"with Restart with"` collision and missing ellipsis (`Restart with…`), tells the user where to
  enter the ID (`More options`), replaces vague `"had used it"` / `"moved it"` phrasing, removes the ambiguous `"That"`
  pronoun (which reads as if `Restart with…` also fails in a sandbox/container), and uses settled vocabulary
  (`sandbox or container session` rather than spec-derived `a session's own sandbox or container`) while preserving all
  `R-NEB0H` guarantees (`spec: R-NEB0H`).

2.

- **Location**: `crates/farhelm-supervisor/src/service/notifications.rs:245-255` — Session bell notification (Claude
  session started from a command or an older version of Farhelm)
- **Before**:
  `Restart did not resume this session's previous Claude conversation, {conversation}, because Farhelm found no saved copy of it. If you had used it, try opening it by that ID in a new Claude session in this folder, or in the folder you moved it to, with the same wrapper if you use one. In a session's own sandbox or container, use Replace with and choose Claude instead, which works only for this folder.`
- **After**:
  `Restart didn't resume this session's previous Claude conversation ({conversation}) because Farhelm couldn't find a saved copy of it. If you already sent a prompt in it, try starting a new Claude session in this folder (or the folder you switched to) and entering that ID under More options, with the same wrapper if you use one. In a sandbox or container session, use Replace with…, switch to the Agent tab, and choose Claude instead (Replace with… only works for the current folder).`
- **Why**: Uses settled vocabulary (`sandbox or container session` instead of `a session's own sandbox or container`),
  matches exact UI labels (`Replace with…`, `Agent` tab — necessary because `Replace with…` opens on `Command` for
  Command and Legacy sessions — and `More options`), fixes the dangling
  `"choose Claude instead, which works only for this folder"` clause, and replaces vague `"had used it"` / `"moved it"`
  phrasing while preserving all `R-NEB0H` guarantees (`spec: R-NEB0H`).

3.

- **Location**: `crates/farhelm-supervisor/src/launch.rs:2294-2299` — Restart failure line on the session row/header
  (`Restart: …`) and `farhelm agent restart` CLI error
- **Before**: ``Farhelm couldn't check the Grok version because \``grok --version\` didn't answer within {} seconds.`
- **After**: ``Farhelm couldn't check the Grok version because \``grok --version\` didn't finish within {} seconds.`
- **Why**: Removes awkward personification (`didn't answer` for a CLI command) and reflects the actual failure condition
  (the process did not exit within the limit, even if it already wrote output).

4.

- **Location**: `crates/farhelm-proto/src/conversation.rs:84-86` — Session launcher / Restart with… / Replace with…
  validation error under `More options`, and `farhelm agent create --conversation` / custom-agent report refusal
- **Before**: `{noun} must not start with {prefix}, which Farhelm reserves for itself`
- **After**: `{noun} must not start with '{prefix}' (reserved by Farhelm)`
- **Why**: Fixes the unquoted `:,` punctuation collision (e.g. `claude:,`, `pi:,`) and replaces the personified
  `"which Farhelm reserves for itself"` with plain phrasing matching existing `farhelm-proto` copy
  (`reserved by Farhelm`) (`spec: R-Q5V18`).

5.

- **Location**: `crates/farhelm-proto/src/session_launch.rs:403-411` — Session creation / Restart with… /
  `farhelm agent` launch validation refusal
- **Before**: `{what} has {elements} elements{besides}, exceeding the {cap}-element limit` (with
  `besides = " besides its wrapper"`)
- **After**: `{what} has {elements} words{excluding}, exceeding the {cap}-word limit` (with
  `excluding = " excluding its wrapper"`)
- **Why**: Replaces internal argv jargon (`elements`) with `words` (matching `wrapper prefix has more than 256 words`)
  and replaces stiff `"besides its wrapper"` with plain `"excluding its wrapper"`.

6.

- **Location**: `crates/farhelm-supervisor/src/service/core.rs:2020` — Named conversation start / Restart with… /
  `farhelm agent create --conversation` length refusal
- **Before**: `named conversation start` (composed into
  `named conversation start has {elements} elements{besides}, exceeding the {cap}-element limit`)
- **After**: `command to resume this conversation` (composed into
  `command to resume this conversation has {elements} words{excluding}, exceeding the {cap}-word limit`)
- **Why**: Removes internal code/spec jargon (`named conversation start` from `NamedConversationStart`) from a
  user-visible refusal.
