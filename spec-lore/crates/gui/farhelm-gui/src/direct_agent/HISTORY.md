# History: crates/gui/farhelm-gui/src/direct_agent

Read before changing or removing a cited rule; nothing here is a current rule.

## Manual compaction

- 2026-12-31 (R-51AQN, R-P8XKC, R-F20D9, R-DBDAA, R-CZFGC, R-A70GF) The maintainer chose to keep typing available while
  compaction pauses submission. Wait for acceptance before consuming the draft and aim Stop at the operation on screen.
  An exact command needs its own visible choice even after paste. Leave room for an estimate sign, and withdraw frozen
  counts when the old context is being replaced.

## Chat diagnostics

- 2026-12-29 (R-1S9PD, R-F20D9) Repeating the closed agent's status after a file drop looked like the same message shown
  twice and never mentioned the file. The refusal now says nothing was attached and why. This replaces the wording
  chosen on 2026-12-11. The 2026-12-13 decision to keep removable chips beside the status line stands. See
  `closed-session-file-refusal-unnamed` in the `chat-prompt-and-form-polish` plan.

- 2026-12-29 (R-P8XKC, R-51AQN) A submitted setting could look successful while the refusal was off screen. Keep the
  draft when a blocking form prevents the change. Show live refusals beside the editor while waiting for a setting. When
  the reader has scrolled up and the wait ends without confirmation, point to the latest messages. Clear both notes on
  reconnect. See plan `chat-supervisor-notices-copy`.

- 2026-12-29 (R-F20D9) "Lost connection" sounded like a temporary network drop. The agent link cannot recover, so the
  line now names Restart where available and Replace otherwise. The December 11 rule against promising a way back still
  applies when the agent ended or setup failed. See plan `chat-supervisor-notices-copy`.

- 2026-12-29 (R-9AFFA) The viewer can keep startup notices that a fresh snapshot loses after a long replay. The
  maintainer chose oldest-first trimming at the supervisor, leaving the attached viewer's limits unchanged.

## Decisions

- 2027-01-02 (R-5NGMH, R-F8PMQ, R-W4Y0S, R-A70GF) Another chat in the same session keeps the user's unsent work. The new
  agent has its own checkpoint, so the old transcript and form answers go and even an unsaved echo counts as delivered.
  Identical first messages on successive launches still need separate delivery evidence.

- 2026-12-29 (R-Q76YA, R-9AFFA, R-7Q1B1) A selection press pauses following without switching it off. Choosing rows in
  `reach` around the end during that pause could replace the selected text with blank space after a screenful of output.
  Use the reader's row for both scrolling and drawing. Marking the new lines seen would lose them from the count if the
  user scrolled up before releasing. With nothing new to count the same button says `↓ Latest` above the bottom. Keep
  the scrollbar's entire hit area inside `PANE_PADDING` so links, table controls and that button keep their rightmost
  pixels. See plan `chat-transcript-layout-and-copy`.

- 2026-12-29 (R-NZ6AQ) The maintainer chose to copy a waiting permission request's raw text through the tracked
  clipboard writer and warn on hover about hidden characters. This is an exception to copying what is drawn. See R-N40W8
  in the root history and `permission-copy-format` in the planning questions for `prompt-and-form-ergonomics`.

- 2026-12-28 (R-04EA0, R-1S9PD) The maintainer chose to keep recordings whose drafts moved to history. Viewing the entry
  still leaves it in history, while editing it brings the pending upload back to the active draft. See triage outcome
  `trailing-recording-delivered-history-loses-local.md`.

- 2026-12-28 (R-99F5K, R-NFHM0) The maintainer accepted the menu's own disclosure and chose to honor an early Enter on
  first presentation. Adding a command when a host answers could change what a sequence of arrow keys chooses. A menu
  opened while checking locality therefore stays copy-only. See the maintainer's answers in plan
  `direct-agent-web-labels`.

- 2026-12-28 (R-99F5K, R-NFHM0) The maintainer chose to open a qualifying Markdown web label after full disclosure and
  to cancel when the gesture changes route. An early click reveals only that occurrence. The source-text fold from
  2026-12-21 would expand identical lines too, so these reveals stay separate from it. The Mac loopback rules of
  2026-12-22 still apply. See the maintainer's answers in plan `direct-agent-web-labels`.

- 2026-12-26 (R-F8PMQ) The maintainer chose to warn before quitting with drafts or partial answers in any session.
  Looking only at open editors would miss drafts kept across session switches and answers on forms the user put away.
  See R-WP6AH in the root history.

- 2026-12-26 (R-F20D9, R-P8XKC, R-K1HWE, R-DBDAA) The permission request keeps priority on the activity line while the
  form keeps the user's input. With both visible the same Enter could mean submit or grant permission, so only the
  focused one gets the key and each needs its own presentation. See R-N40W8 in the root history.

- 2026-12-26 (R-P8XKC, R-K1HWE, R-7Q1B1) The first option can grant permission, so the editor and Tab must leave every
  option unselected. Only an arrow choice in the answers enables Enter. Leaving the answers ends that choice, including
  when a cover or reconnect interrupts the request. Keeping the highlight through those interruptions used to keep
  Reject from reverting to Allow. With no default, clearing it leaves Enter harmless. See R-N40W8 in the root history.

- 2026-12-27 (R-A70GF, R-P8XKC, R-DBDAA, R-51AQN, R-7Q1B1) From plan `direct-agent-codex`. Enter addresses the open
  Codex turn. Queue explicitly waits for another one. Codex can reject a start or steer after the host saved it, so the
  app keeps its copy until it learns the outcome. Several accepted messages can now name the same turn for a stop.
  Pending model and effort choices apply to the next turn and must stay distinct from the settings the user is steering
  with.

- 2026-12-26 (R-7Q1B1, R-K1HWE, R-DBDAA) The maintainer chose to separate typing from answering by focus. Tab from chat
  reaches the answers even on a Mac that normally skips buttons. Escape there gives the draft focus again. See R-N40W8
  in the root history.

- 2026-12-26 (R-A70GF, R-F20D9) The maintainer chose in-memory recovery after a host reboot. The host can lose even a
  saved queue, so the last observed messages have to outlive both the outbox entries and the chat view.

- 2026-12-26 (R-F20D9, R-F8PMQ) The maintainer chose to let the user copy an unsent draft even when the agent exits and
  Restart is unavailable. The draft stays in memory for the life of the UI session. Restart brings it back without
  sending it. See `unsent-draft-vanishes-when-agent-ends.md` in #6855.

- 2026-12-26 (R-A70GF, R-CZFGC, R-DBDAA, R-F8PMQ) The note about interrupted chat actions replaces settling a take-back
  silently. The maintainer chose to keep the note across session switches without keeping an attachment open for it. A
  switch alone doesn't count as a reconnect. From plan `chat-reconnect-and-reload-warnings`.

- 2026-12-26 (R-51AQN, R-P8XKC) On 2026-12-24 the maintainer chose the rebuild in `slash-menu-keeps-the-pick`. Changing
  the rows under a key or click could run a different command or send an unfinished prompt. Keeping the rows for one
  opening replaces asking the user to choose again when a default moves. An action still needs the row shown, with the
  early-key exception, and the agent still has to offer it. Without a highlight the hint offers only Escape.

- 2026-12-26 (R-51AQN, R-P8XKC, R-F8PMQ, R-A70GF, R-04EA0, R-67S0N, R-F20D9, R-7Q1B1) On 2026-12-24 the maintainer chose
  the rebuild in `slash-menu-keeps-the-pick`, superseding the same day's acceptance of
  `recalled-agent-clear-runs-farhelm-clear.md`. A draft carries its meaning into history. This replaces the 2026-12-22
  choice about which closes give up a pick. Only Escape gives up a highlight, and a command Tab wrote still survives it
  (2026-12-13). An automatic highlight never was a choice by the user. A returned `/model` offers choices again only
  once the user edits its first word. Keep the user's own joined emoji in the arguments as decided on 2026-12-14. Only
  the first slash word can change on return, so a recording after it moves once. An old command name can have hidden
  characters even after a space. The escaped copy gets its own scroll stop so the whole name stays readable without
  changing the arguments.

- 2026-12-26 (R-F20D9) An overtaken turn (`superseded`) draws no completion row, and its work group keeps its counts
  with no time and no `N unfinished`. The 2026-12-24 decision that `Turn complete` goes once a prompt follows still
  holds, and so does its effect on the count of new lines (R-Q76YA). From plan `chat-malformed-requests-and-transcript`.
- 2026-12-26 (R-K1HWE): the form and permission bar share a presentation guard so the time they accept an answer and the
  time they look ready can't drift apart. A cover before presentation also cancels the tab reveal.
- 2026-12-11 (R-Q76YA): sending `/clear` sets following, as sending a prompt does, so the cleared conversation opens at
  its bottom; the rule's list of what sets following had left it out; source: the whole-stack spec review of the
  `acp-slash-commands` plan
- 2026-12-11 (R-P8XKC, R-7Q1B1, R-51AQN): with the slash-command menu open, Up and Down move its highlight ahead of
  prompt history, Enter runs the highlighted row instead of sending the draft, and plain Tab completes the row instead
  of moving focus; with the menu closed, Enter on a built-in command typed in full runs it, and anything else starting
  with `/` is sent as a prompt; source: the `acp-slash-commands` plan's acceptance criteria, of which the menu being
  worked with Up, Down, Tab, Enter and Escape and an unrecognized `/command` going out as a prompt restate the
  maintainer-approved R-QHC43 wording, and plain Tab completing while the menu is open the maintainer-approved R-Y35VV
  wording.
- 2026-12-11 (R-51AQN): the menu opens only on a user edit of the draft, never on a restored draft or a history walk,
  and an Escape that closed it keeps it closed until the next edit; source: the `acp-slash-commands` plan's acceptance
  criteria (that Escape closes it without clearing the draft restates the maintainer-approved R-QHC43 wording).
- 2026-12-11 (R-51AQN): `/clear`, `/model <choice>` and `/effort <choice>` are not queued as prompts are (an agent's own
  command and any other `/` text are prompts and queue as prompts do): while the surface cannot send they are refused
  with a note under the editor and the draft is kept. The surface's queue holds prompts only, and the alternative of
  holding a command until the reconnect was not taken in this first slice; source: executor decision in the
  `acp-slash-commands` plan.
- 2026-12-11 (R-51AQN): the built-in `/model` and `/effort` rows are listed even when the agent advertises no such
  setting, and running one then gives a refusal note, so the built-ins stay the same three in every session; source:
  executor decision in the `acp-slash-commands` plan.
- 2026-12-11 (R-67S0N, R-51AQN): Tab puts an advertised command or choice in the editor in its escaped spelling, not
  raw, and sending reads that spelling back to the advertised value: a choice by its escaped ID, and a prompt starting
  with an advertised command's escaped name has the name put back raw. Rejected: completing raw (the editor would hide a
  direction override or a zero-width character the menu escaped) and refusing Tab on unsafe names (the user could not
  complete such a command at all); source: executor decision in the `acp-slash-commands` plan, answering an independent
  review's finding.
- 2026-12-11 (R-P8XKC, R-51AQN): with the menu closed, a built-in runs only from a one-line draft that starts with its
  slash, trailing spaces aside, and a typed choice is resolved by one precedence (exact ID, exact name, then each
  ignoring case) that the open menu's highlight shares, ahead of the active choice; source: executor decision in the
  `acp-slash-commands` plan, answering an independent review's findings.
- 2026-12-11 (R-51AQN): the menu's height is capped to the room above the ask bar and editor, and where not one row fits
  it draws nothing and the keys treat it as closed, rather than letting the layer manager's clamp move it over a waiting
  request; source: executor decision in the `acp-slash-commands` plan, answering an independent review's finding.
- 2026-12-11 (R-51AQN, R-P8XKC): the highlight is held by the row's identity rather than its index, and a menu with no
  highlighted row reads the draft as typed on Enter; a history walk closes the menu; any line-ending character (U+2028
  and U+2029 included) makes a draft text rather than a built-in; a choice's escaped ID outranks another choice's raw
  ID; history and put-back prompts show advertised command names escaped; source: executor decisions in the
  `acp-slash-commands` plan, answering an independent review's second round.
- 2026-12-11 (R-51AQN): Tab keeps a completed choice as the menu's pick until the user edits the draft or moves the
  highlight, so the agent withdrawing that choice cannot leave Enter on another one the completed text still matches
  (`pro-preview` after `/model pro`); source: executor decision in the `acp-slash-commands` plan, answering an
  independent review's third round.
- 2026-12-11 (R-67S0N): the menu's rows, their accessible names, the status line's model and effort, and a refusal that
  quotes a typed choice carry host text escaped like every other host string on the surface; source: the
  `acp-slash-commands` plan's acceptance criteria.
- 2026-12-11 (R-51AQN): an advertised command that shares a built-in's name is listed as the agent's own row after the
  built-ins, rather than left out, since R-QHC43 lists every command the agent advertises. Running that row sends it to
  the agent as a prompt, and Tab on it completes the name without a trailing space so the menu stays open with that row
  still picked; the name typed with the menu closed still runs the built-in, and typed exactly it highlights the
  built-in; source: the `acp-slash-commands` plan coordinator's decision (in its log), answering the stack's
  spec-compliance review.
- 2026-12-11 (R-51AQN): whether the menu is drawn for want of room is decided by the layer manager as it draws
  (R-JARBF), not by the menu re-measuring in a frame of its own, which had needed a lint exception outside the exception
  owners (R-6ZC3N). Where it is not drawn, Enter, Tab and the arrows treat it as closed and Escape still closes it. The
  rule's summary now carries the built-ins' never-queued rule, the kept chips and the identity-held highlight, and its
  mechanism moved to the code's docs; source: executor decision in the `acp-slash-commands` plan, answering the stack's
  spec-compliance review.
- 2026-12-11 (R-67S0N, R-51AQN): a prompt the editor gets back (a history walk, a put-back after a reattach) shows its
  leading `/word` escaped when it holds an invisible or direction-changing character, whether or not the agent still
  advertises the command, where it had been escaped only while advertised, so a withdrawn command's name never came back
  raw; R-67S0N's summary names the editor's escaped spelling, and R-51AQN's detail says a built-in waits only for a
  live, connected surface, not for the turn to end, as the code always did; source: the landing monitor's fixes for the
  `acp-slash-commands` plan's landing spec-compliance review.
- 2026-12-11 (R-F20D9, R-A70GF, R-89Q4W, R-Q76YA, R-40VYY): from the review of PR 3 of the `acp-agent-ready-cue` plan.
  The ready cue and the `● ready` header read a turn of the current run (a turn's start or end, or a prompt this viewer
  sent, queued or saw relayed while the agent was ready), not a prompt row, since a `session/load` replays earlier
  prompts as the agent starts; only a `UserPrompt` relayed while the agent is ready holds the queue for its turn. A
  Restart separator starts the run's lifecycle over (no exit, running turn or turn count carried), and a snapshot's plan
  and metadata stand over its replay. R-A70GF's summary now names every way the agent closes rather than "closes", and a
  prompt waiting to be put back when the agent closes before the next draw is the one named and dropped. Focus on a
  failed, lost or ended surface goes to the transcript's scroll stop, where it had rested on an editor no longer drawn.
  Startup notices hidden above a scrolled-up reader keep the reader's rows in place, as a trim's did.
- 2026-12-11 (R-F20D9, R-Q76YA, R-51AQN): from the round-2 review of PR 3 of the `acp-agent-ready-cue` plan. The ready
  cue reads the run's turn count, which a trim cannot undo, rather than the retained rows, which had brought the cue
  back once the transcript bound dropped the run's turns; decided as true behavior that a reattach whose retained
  transcript holds no turn of the run, and a `/clear`'s new conversation, show the cue again (the protocol version is
  fixed in this stack, so the snapshot gained no turn count). Keeping a scrolled-up reader's place over hidden notices
  compares row bounds with the viewport in the layout's own terms, which had missed a notice below a row that stays,
  keeps its record across tool-call updates that do not change a call's row count, and leaves trims alone to the
  count-based path. A `/model` or `/effort` value the agent's settings refuse gets the not-ready note while the agent
  starts, as it may not have advertised its settings yet.
- 2026-12-11 (R-89Q4W, R-Q76YA): from the round-3 review of PR 3 of the `acp-agent-ready-cue` plan. A launch prompt and
  its turn's start now come before the move to ready (R-ZE9PQ), so that turn holds the queue as any other does, where
  `Ready` arriving first had let the queue send a prompt into it. Prompts the supervisor held are no longer drawn once
  the run fails or loses its session, as on an exit. Decided as an accepted gap: a tool call below a scrolled-up reader
  that changes its row count in the very frame the move to ready hides the startup notices above them loses the record
  of what left, and the reader's rows move up by the notices' height.
- 2026-12-11 (R-89Q4W, R-1S9PD, R-51AQN, R-Q76YA): from the round-4 review of PR 3 of the `acp-agent-ready-cue` plan.
  While the agent starts, a `UserPrompt` settles a held prompt only once its `TurnStarted` follows, since a load's
  replayed prompt with the same text had taken a still-held prompt off the list and let the queue send early. A surface
  whose agent ended, failed or lost its session refuses an offered file before it uploads, where a drop had uploaded
  files to chips nobody could see. The still-starting refusal of a built-in goes once the agent is ready. Decided as an
  accepted gap: a reattach whose snapshot is the first to say ready moves a scrolled-up reader's rows by the height of
  the startup notices it hides, as a rebuild keeps no record of the last layout.
- 2026-12-11 (R-F20D9, R-1S9PD): R-F20D9 now carries the closed surface's wording duties, which had sat in the detail of
  the product rule R-0HQSX: the line that replaces a closed editor says whether the agent ended, failed to set up or
  lost its connection, without blame and without promising a way back. R-1S9PD's summary now names the closed surface's
  refusal of an offered file, in the closed line's words, which only its detail had said. Both as directed by the
  landing monitor's answer on the maintainer's behalf, 2026-12-11. The reviews that followed it in the
  `acp-agent-ready-cue` plan also had R-F20D9's summary name what its detail already carried (the thought preview's line
  count, the drawer's count of hidden lines, `sending…`, the gutter, which run's checkout notices hide), had its summary
  and detail spell out when `● ready` and the `Agent ready` row show (the row also needs a live attachment, a running
  agent and no prompt waiting, on its way or awaiting its turn, so neither shows when a launch prompt's turn starts
  first, and both can show again after a reattach whose snapshot holds no turn of the run, or a `/clear`), and had its
  detail say the header reads `connecting…` while an attachment catches up rather than until the first snapshot, then
  `ended` once the agent exits, and otherwise follows the phase, a ready agent's turns giving the turn's own header.
  R-1S9PD's summary and detail now say how the 32-attachment limit is kept: an offer to a full draft is refused before
  it uploads, but the check is once per offer, so an offer admitted with room queues all its files and one that finishes
  past the limit makes no chip, where the detail had said every file past the limit was refused before it uploads. They
  also record a known gap against R-EDBS2 that main already had: a refusal's note goes unseen while an unsent-prompt
  note holds the editor's one note line. No change of behavior.
- 2026-12-11 (R-F20D9, R-Q76YA): R-F20D9's summary now ties `● ready` to the conversation on screen having had no turn,
  with a `/clear` and a reattach pointed at the detail, where it had said the run, which after a `/clear` has had turns;
  R-Q76YA's summary now says its detail holds accepted gaps, two separately decided ones, where it had said one; the
  manifest now implements `sessions-restart`, since the surface reads the Restart separator and hides an earlier run's
  startup notices. No change of behavior; source: the landing spec-compliance review of the `acp-agent-ready-cue` plan,
  fixed by the landing monitor
- 2026-12-11 (R-XJGTX): the summary now also says the text size shortcut never reaches the prompt editor, an obligation
  only the detail had stated; no change of meaning; source: the landing spec-compliance review of the
  `acp-prompt-alignment` plan, fixed by the landing monitor
- 2026-12-11 (R-A70GF, R-F20D9, R-P8XKC, R-89Q4W, R-51AQN): dispatching the built-in `/clear` discards locally queued
  prompts before a turn ending can send them. The app reports that loss separately from upload warnings and uncertain
  sends. An outstanding send still waits for its echo or a snapshot. If missing on reattach it may itself have been
  discarded, so the app names it even beside an empty editor and leaves it out of the draft. A picked row can disappear
  while the draft says `/clear`. Running the built-in in place of another pick would now lose work. The app refuses that
  substitution and also refuses a missing agent `/clear` pick before completion, when Enter could send a partial command
  and its chips. The warning goes away if the row returns. Source is the `acp-clear-queue` plan and its review.
- 2026-12-11 (R-1S9PD, R-MQ6EB, R-EDBS2, R-A70GF): the maintainer chose to refuse the whole drop or paste before upload
  if it would take a prompt over 32 attachments. Uploading only the files that fit could leave the user thinking the
  whole drop succeeded. Waiting and running uploads count alongside chips. A separate refusal note stays visible with
  the unsent-prompt note, closing the gap against R-EDBS2. R-A70GF's summary now reflects its existing distinction
  between returning a prompt to an empty editor and naming it beside a draft. The `acp-attachment-limit` plan's tests in
  `tests.rs` (listed under R-1S9PD) check which uploads the desktop requests, which prompt carries the resulting paths
  and when a slot becomes free. They check both warnings together during upload, after completion and on a closed
  surface. Source: `acp-attachment-limit`.
- 2026-12-11 (R-7Q1B1): a long permission request can have little room when both warnings show. Its title and details
  scroll together at one named stop (R-A06TZ), keeping the answers in view. Shift+Tab reaches the transcript through any
  intervening stops even with the slash menu open, when plain Tab completes the highlighted row. The
  `acp-attachment-limit` spec review called out the distinction.
- 2026-12-12 (R-A70GF): the note naming a prompt that may not have gone now outlasts a `/model` or `/effort` change,
  whether the change is refused or goes through, and every refusal of the editor shows on its own line beside the editor
  instead of in the transcript, where the note had hidden it. Clearing the note on a successful change was rejected: a
  setting change sends no prompt and settles none, and the note is the only trace of the one that may be missing.
  Source: PR 4 of the `queued-prompt-delivery` plan (its acceptance criteria; keeping the note across a successful
  change is an executor decision from that PR's review).
- 2026-12-12 (R-DBDAA): each retraction, draft clear or interrupt now needs a fresh press, so a held Escape or Ctrl+C
  acts once rather than taking back every queued prompt and then cancelling the turn; copying a selection and the slash
  menu's Escape keep every repeat. The guard sits in the editor's two key hooks rather than in the actions module's
  once-per-press list, which would also have stopped the repeats of Kit's Escape and Copy in every other text field.
  Source: PR 5 of the `queued-prompt-delivery` plan, executing the triage decision on `trailing-held-escape-retracts.md`
  (require a fresh press for each removal or interruption, keep ordinary copying and typing unchanged); the R-DBDAA
  wording is the plan's and where the guard sits is an executor decision.
- 2026-12-13 (R-A70GF): recorded as an accepted gap that a prompt held on the supervisor waiting behind an unfinished
  `/clear` is dropped without a warning when Restart replaces the agent, aligning the rule with existing behavior;
  source: maintainer review of the `agent-run-cleanup` plan, 2026-12-13.
- 2026-12-12 (R-P8XKC, R-N40W8): Enter answers a waiting permission request only with neither draft text nor completed
  attachments; a completed attachment alone is a prompt for Enter. The plain answer keys, the arrows' pick and the ask
  bar's key hints read the draft the same way. Before, all four read the text alone, and Enter meant to send an attached
  file answered the request with its highlighted choice; source: plan permission-request-integrity, PR 3.
- 2026-12-12 (R-K1HWE, R-N40W8): only a fresh key press answers a waiting permission request; the surface's key listener
  lets an auto-repeat, Alt with a digit included, go on to the editor as ordinary typing. Before, the listener ignored
  the held flag, so a key held across a click that emptied the editor answered on its next repeat once the 400 ms guard
  had passed. A held Up or Down now leaves the highlighted answer where it is, read from the focus coordinator's record
  of the key-down because the arrows arrive as Kit's actions before any listener, and a plain letter or digit with no
  native key identity (a Wayland input method's commit, never marked held) types rather than answers. X11, which never
  marks a repeat, is not built (R-XQ4XS); source: plan permission-request-integrity, PR 4.
- 2026-12-13 (R-K1HWE, R-N40W8): keys and clicks answer only the request the ask bar presented, from the same
  connection, with the same action details and answers in the same order; the guard runs from that presentation (the
  prompt's `when_shown` signal) rather than from the first drawing. Before, the bar kept the option list and the guard
  start it first drew for a request ID, while the buttons drew whatever the request held now, so a reconnect that reused
  the ID for reordered or different answers left keys answering by the old order and the guard already spent. An ID two
  waiting requests or two answers share now answers nothing, and a second waiting request under a shown ID no longer
  replaces the record its resolution leaves. A reconnect that shows the identical request restarts the guard but keeps
  the highlighted choice, so it never moves a highlighted Reject back to an Allow listed first; source: plan
  permission-request-integrity, PR 5.
- 2026-12-13 (R-F20D9): a tool call's title lines after the first lead its open drawer's body and count toward the
  drawer's 12 lines and the count of the rest. Before, the header showed the title's first line and the drawer dropped
  the others, so a command over several lines (`make` then `rm -rf build`) showed only its first line anywhere in the
  transcript; source: plan permission-request-integrity, PR 6.
- 2026-12-13 (R-Q76YA): accepted, widening the gap for the move to ready: a call that folds as it finishes in that frame
  loses the record of what left the same way, so rows under a scrolled-up reader move up once. A `session/load` that
  finishes with a read, search, fetch or think the earlier run left running now reports it cancelled, folding it, in the
  step that moves the agent to ready when nothing is left to set up; source: plan permission-request-integrity, PR 9.
  Decided by the landing monitor's answer of 2026-12-13, on the maintainer's behalf, to that plan's question at landing
  (option 1).
- 2026-12-13 (R-W4Y0S, R-Q76YA, R-5B6V2): accepted that a drawer's fold choice can reset, or pass to another call, in
  the cases R-5B6V2 names where output the agent host's journal dropped gives a call a new `id` or two calls one;
  closing them would mean numbering calls by their position in the agent's output. The gap came with PR 1 of the
  `permission-request-integrity` plan; decided by the landing monitor's answer of 2026-12-13, on the maintainer's
  behalf, to that plan's question at landing (option 1).
- 2026-12-14 (R-89Q4W, R-A70GF): accepted that a launch prompt with the exact text of a prompt the supervisor holds
  while the agent starts takes that prompt off the shown held list early, since held prompts are matched by text alone;
  telling them apart needs the supervisor's held list on the wire. Every prompt is still delivered once and in order.
  Decided at triage of `trailing-launch-prompt-same-text.md` (fix spec); source: plan direct-agent-startup-and-replay.
- 2026-12-14 (R-Q76YA): accepted that a read, search, fetch or think call that a `session/load` replay finishes, and so
  folds, in the frame that moves the agent to ready, including one the replay appends in that same frame, loses the
  record of the startup notices hidden above a scrolled-up reader, so the rows under the reader move up once by their
  height; keeping the record would need tracking state for a one-frame glitch. Decided at triage of
  `trailing-ready-scroll-position.md` (fix spec); source: plan direct-agent-startup-and-replay.
- 2026-12-14 (R-9AFFA): the model's trim keeps the current run's startup notices while they show, bounded as the
  supervisor bounds those it keeps ahead of a long replay, because a viewer attached through a long `session/load`
  replay gets no new snapshot when the start then fails, and the trim was dropping the notices that say why. Accepted
  that the cut's marker then stands above the kept notices rather than at the gap. Decided in execution of
  `trailing-replay-startup-notices.md`; source: plan direct-agent-startup-and-replay.
- 2026-12-13 (R-P8XKC, R-51AQN, R-F8PMQ): an agent command Tab completed keeps its identity after the menu closes,
  Escape included, until its name is edited or another row is completed or chosen with the arrows. Enter sends it as a
  click on its row would, also after the view is made again, so an agent's `clear ` completed as `/clear  ` no longer
  runs Farhelm's `/clear`. A withdrawn one that reads as `/clear` is refused until it is advertised again, its name is
  edited or another row is chosen. A space or value typed after an agent's `model` or `effort` hands the draft to
  Farhelm's choices. Before, Tab-completing the agent's own `/clear` and pressing Escape left Enter running Farhelm's,
  as the 2026-12-11 entry's "the name typed with the menu closed still runs the built-in" recorded. Source: PR 1 of the
  `slash-command-selection` plan, executing the triage decision on `trailing-slash-tab-clear.md` (Tab then Enter does
  what a click does); the `model`/`effort` carve-out and keeping the record with the draft are executor decisions within
  that scope.
- 2026-12-13 (R-3K9DF, R-51AQN, R-P8XKC, R-F8PMQ): sending reads an agent command's escaped name back to the raw name
  only through the record of a name Farhelm wrote into the editor (Tab's completion, or a prompt a history walk or a
  reattach put back escaped), while that name is intact and the agent still advertises it; typed or pasted text in the
  same spelling goes out exactly as written, and the prompt history keeps a sent raw name and the user's literal
  notation for it apart even though they look the same. Before, any prompt whose first word matched an advertised
  command's escaped spelling was read back (the 2026-12-11 entry), so pasting the escape notation sent a hidden
  character the user never wrote. A choice is still matched by its escaped ID, since setting it sends no text. For a
  name the escaping changed, a paste that lands in the name or repeats its escaped spelling anywhere in the draft ends
  the record, because the editor reports only its active selection (a second cursor's paste is unseen); a plain name
  reads back to itself, so a paste never ends its record unless it edits the name, which keeps Farhelm's `/clear` from
  standing in for the agent's `clear `. Source: PR 2 of the `slash-command-selection` plan, executing the triage
  decision on `trailing-slash-pasted-command.md`; the paste rules are executor decisions within that scope.
- 2026-12-13 (R-P8XKC, R-51AQN): a submitted prompt (sent, on its way or queued) that comes back, through a history walk
  or put back after a reattach, stays a prompt until its leading name is edited (or, as after Tab, what is typed after
  it brings up Farhelm's `model` or `effort` choices; unlike Tab's pick, moving the menu's highlight with the arrows
  does not end it), even when its text is exactly `/clear` or names another built-in: Enter sends it to the agent again,
  with the raw name while the agent advertises that command and as shown once it does not. A draft cleared with Ctrl+C
  whose name the user typed still comes back as typed text, so a `/clear` the user typed still runs Farhelm's `/clear`.
  Before, both routes put the agent's own `/clear` back as plain text with the menu closed, and Enter ran Farhelm's
  `/clear`, discarding the prompts queued behind it where the user meant to send the agent's prompt again. Source: PR 3
  of the `slash-command-selection` plan, executing the triage decision on `trailing-slash-retry-clear.md` (keep a
  recovered message as a message until it is edited; still allow typing Farhelm's `/clear`); ending the intent on an
  edit of the leading name rather than on any edit, and sending a withdrawn command's prompt as shown, are executor
  decisions within that scope.
- 2026-12-14 (R-51AQN, R-P8XKC, R-F8PMQ): the slash-command menu closing on its own when the editor goes (the surface
  inert under the unavailable host's card, its pane not shown) is no dismissal by the user. The row it showed
  highlighted (an arrow pick, or the default) stays the user's pick until they edit the draft, and Enter refuses where
  reading the draft would stand in for it (the agent's `/clear`, or any row but Farhelm's own while the draft reads as
  Farhelm's `/clear`), keeping the draft, chips and queue. Before, every close the layer manager made counted as Escape,
  so the agent's `/clear` picked with the arrows, then a lost and regained link, left Enter running Farhelm's `/clear`
  and discarding the queue. Tab's pick already survived any close (the first 2026-12-13 entry), and a lost pick that is
  the command Tab completed (or a recalled prompt's own name) is still sent as before. Source: PR 4 of the
  `slash-command-selection` plan, executing the triage decision on `trailing-slash-inert-clear.md` (require a fresh
  choice if reconnecting lost the selection; keep the draft and attachments); telling the closes apart by whether the
  editor is still drawn, and keeping a lost pick with the draft so a view made again keeps it, are executor decisions
  within that scope.
- 2026-12-14 (R-51AQN): with the slash-command menu open, Up and Down move the highlight over the rows last shown for
  the draft (on screen, not merely drawn, R-TS3VJ; before any frame for the draft has gone up, the rows drawn now), not
  over the rows the agent advertises at the key. A row the agent added since is skipped until a frame shows it. A row it
  withdrew since is still stepped onto. An arrow's pick the agent withdraws before a shown frame has drawn it
  highlighted, whether gone when the arrow reached it or just after, is refused by Enter whatever the draft reads as,
  keeping the draft, chips and queue and asking the user to choose again. Before, the agent withdrawing the row below
  the highlight just before Down made Down step over the shortened list and wrap onto Farhelm's `/clear`, which a quick
  Enter ran, discarding the queued prompts. Source: PR 5 of the `slash-command-selection` plan, executing the triage
  decision on `trailing-slash-arrow-clear.md` (use the rows you saw; if your intended choice has gone away, leave the
  queue alone), whose completion criterion and planned rule text both say to refuse the pick. Refusing only an arrow's
  pick no shown frame drew highlighted, while a row the user saw highlighted and the agent withdrew later keeps the
  2026-12-11 rule (Enter reads the draft, with its two `/clear` refusals), is an executor decision within that scope:
  the user never saw the menu settle on the row they aimed at, so the typed filter was never what they chose to send. A
  close that loses such a pick (the editor going, and with it a view made again) leaves an ordinary lost pick
  (2026-12-14 above), which Enter refuses only in the cases it refuses a hidden pick: the agent's `/clear`, or Farhelm's
  `/clear` standing in for it.
- 2026-12-14 (R-51AQN, R-P8XKC): Enter runs the slash-command menu's automatic highlight (the default, which no arrow,
  Tab onto an agent command or a choice, or comeback of a submitted prompt chose) only while its row is wholly in view
  in the list's viewport, both in the frame last shown for the draft, which must also have drawn it highlighted, and in
  the one drawn for the key; otherwise it scrolls that row into view and leaves the draft, chips and queue alone. An
  arrow choice still runs out of view. Before, scrolling a long menu with the wheel left Farhelm's `/clear` highlighted
  off screen under a bare `/`, and Enter ran it, discarding the queued prompts. Source: PR 6 of the
  `slash-command-selection` plan, executing the triage decision on `trailing-slash-scrolled-clear.md` (require a visible
  default; keep Enter working for a choice highlighted with the arrow keys). Requiring the row wholly in view (R-P2EH0
  counts a row partly out of view as out of view), checking both the shown and the drawn frame, requiring the shown
  frame to have drawn the default highlighted (R-2TZ5M), counting Tab's pick of an agent command or a choice and a
  recalled prompt's own row as explicit (their name is in the editor), and scrolling the default into view on the
  refused Enter are executor decisions within that scope.
- 2026-12-14 (R-51AQN): a click on a slash-command menu row runs it only if the same menu stays open over an unchanged
  draft, with the pressed row still under the pointer, from press through release; closing the menu or editing the draft
  in between, Undo included, cancels the press. Before, a press on Farhelm's `/clear`, an Undo bringing back the draft
  the `/` had replaced, and a release a slight move kept on the row before the next frame ran `/clear`, discarding the
  queued prompts and clearing the draft Undo had just restored, because the window hands a release to the listeners of
  the frame last drawn. Source: PR 7 of the `slash-command-selection` plan, executing the triage decision on
  `trailing-slash-release-undo.md` (cancel the click if the menu closed or the draft changed before release). Recording
  each press on the menu with the draft it was made over and dropping it on any edit, open or close (so an edit undone
  before the release still cancels), recording nothing for a press that reaches a frame drawn for another draft (an edit
  the window had not yet drawn), and leaving the pressed row's identity to the window's own pairing of a press with the
  element it hit (row ids name the command or choice a row stands for, R-SAMRN), are executor decisions within that
  scope.
- 2026-12-14 (R-89Q4W): retired the desktop app's send gate for a directly integrated agent's queued prompts: the app no
  longer holds a queue, and prompts go straight to the single queue on the session's host, which decides when each goes
  (`CONTRACT/direct-agents.md`, R-ATSYP). What still held of it moved: the held list's reading into R-DBDAA, the
  pending-turn reasoning into the view's own documentation. Its accepted gap, the launch prompt's `UserPrompt` taking a
  held prompt with the same text off the displayed list early, went with it, as did R-A70GF's matching gap: the held
  list now follows the supervisor's queue updates, and no `UserPrompt` takes a prompt off it by text; source: PR 02 of
  the `acp-supervisor-prompt-queue` plan.
- 2026-12-14 (R-A70GF): retired the accepted gap that a prompt held waiting behind an unfinished `/clear` was dropped
  without a warning when Restart replaced the agent (recorded 2026-12-13): Restart now names each prompt the old run
  still held in a warning in the new run's transcript, whatever held it. Narrowed the refused-prompt gap: input on one
  attachment is handled in order, so a prompt still unsettled when a later one settles was refused and is handed back,
  and the gap now covers only a refused prompt with nothing sent after it, which also leaves Escape doing nothing until
  the next reattach while Ctrl+C still interrupts. Added accepted gaps for two prompts on their way with the same
  content, which the supervisor's answers cannot tell apart, and for another viewer's `/clear` during a reconnect making
  a cut-off retraction read as never sent. A cut-off retraction goes back to the editor only when the snapshot rules out
  that it was sent. A handed-back prompt comes back into the editor only when it holds no text, chips or upload under
  way; otherwise its text goes to the prompt history and the note says how many attached files to add again. Source: PR
  02 of the `acp-supervisor-prompt-queue` plan.
- 2026-12-14 (R-CZFGC, R-DBDAA): a note naming a prompt only the surface holds parks the set until the user's next send
  on a run that takes prompts, but only until the user has seen it on a run that takes none: no send can clear that
  note, so parking on every switch would hold the set for as long as the session lists. Chips or an upload under way
  hold Escape's retraction back but not its interrupt. A startup interrupt is dropped when held prompts, or one of the
  user's on its way, take the turn over at once, erring toward interrupting nothing. Source: PR 02 of the
  `acp-supervisor-prompt-queue` plan.
- 2026-12-14 (R-67S0N, R-51AQN, R-3K9DF): a prompt the editor gets back (a history walk, a put-back after a reattach or
  a retraction) shows its entire leading command name escaped, words after a space included. Before, only its first
  whitespace-delimited word was, so a direction override after a space in an agent command's name sat raw in the editor
  whether or not the agent still advertised the command. Where the name ends comes from the record the editor keeps,
  with the drafts for the UI session, of the command name each of a session's 64 most recent sent prompts went out
  under, or that it went out as typed; what follows the name, and a typed prompt as a whole, come back byte for byte.
  Older history without that record falls back to the advertised commands (the longest the prompt starts with, while
  nothing hidden follows it in what a name could fill: to the first tab or control line break, at most 256 bytes), then
  to the first-word reading when nothing there is hidden, and otherwise escapes that whole stretch, the user's own
  characters such as a joined emoji's U+200D included, sending it as shown; once an edit or a paste inside that stretch
  ends its record, the first-word reading of the text as shown takes over, so it stays a prompt while its first word
  stands (otherwise an old `/clear` followed by a joined emoji, its argument deleted, would run Farhelm's `/clear`).
  Source: PR 01 of the `prompt-history-drafts` plan, executing the triage decision on `trailing-slash-hidden-recall.md`.
  Reading every prompt by the advertised commands alone was rejected: it escapes and resends a user's own joined emoji
  or right-to-left mark after a plain command. Keeping the record of the view's own sends, its size, and the
  advertised-command and stretch fallback for older history are executor decisions within that scope.
- 2026-12-14 (R-67S0N, R-51AQN): the command name a prompt the editor gets back is read under (by the record of the
  view's sends, or by an advertised command) is escaped exactly as Tab writes it, a literal `<U+` included. Before, it
  was escaped only when it held an invisible or direction-changing character, so an agent command named in literal
  escape notation (`evil<U+202E>cmd`) came back looking exactly like the escaped name of one holding that character,
  though the menu and Tab tell the two apart. Escaping it once is safe because the history keeps prompts that went out,
  which are raw, apart from drafts cleared with Ctrl+C, which are already in the editor's spelling and are never escaped
  again. The first-word readings (a prompt sent as typed, and an older prompt whose name nothing proves and in which
  nothing is hidden) still escape nothing. Source: PR 02 of the `prompt-history-drafts` plan, executing the triage
  decision on `trailing-slash-literal-escape.md`; keeping raw prompts apart from cleared drafts came with PR 01.
- 2026-12-14 (R-51AQN): a slash-menu row's click also needs the transcript to still show the attachment the row was
  drawn over, from press through release, per the triage of `trailing-clear-stale-click` (R-G9KB0, R-DT3YT). A reconnect
  could bring a new attachment live in an update that drew nothing, so a `/clear` clicked on the old frame cleared the
  new connection's conversation before it was shown. Identifying what the transcript shows by the view's count of
  applied snapshots rather than by the stream's attachment number is an executor decision within that scope: the stream
  announces an attachment before its snapshot, so a frame drawn in between still shows the old transcript, and the
  stream a protocol fault restarts numbers its attachments from 1 again. The count is recorded at the press, as the
  draft is, so a press held through a reconnect cancels too.
- 2026-12-14 (R-51AQN): Enter on the slash-command menu's default highlight when the agent swapped it out before the
  next frame was presented (it replaced or reordered its commands, or moved a value command's current choice, so the
  frame on screen highlighted another row) shows the note asking the user to choose again, keeping the draft and chips,
  rather than being ignored silently; a default merely scrolled out of view is still brought back into view without a
  note. Before, both cases scrolled the default into view and said nothing, so a refused Enter read as a lost key.
  Source: the maintainer's planning answer of 2026-12-13, carried out in PR 01 of the `direct-agent-slash-menu-origin`
  plan.
- 2026-12-14 (R-51AQN): A pick in the open slash-command menu that Enter refused as no longer shown, and that the agent
  then lists again, stays refused, with its note, draft and chips, until a frame drawn after the refusal and presented
  on screen draws it highlighted, and Tab completes nothing meanwhile. The same wait applies when a menu hidden for want
  of room comes back over a pick Enter refused while it was hidden, and when a menu is drawn over a refused completed
  agent command the agent advertises again. Before, an earlier executor's gate-review choice let Enter run it as soon as
  the agent listed it, and the draw GPUI makes before dispatching a key retired the note on the live rows, so a
  relisting that landed just before Enter sent a command the screen had not shown back. Source: the maintainer's triage
  decision of 2026-12-12, carried out in PR 02 of the `direct-agent-slash-menu-origin` plan.
- 2026-12-14 (R-51AQN, R-9GM3R): R-51AQN now says that the pointer over a slash-command menu row only shades it for
  clicking and never moves the highlight Enter and Tab act on, which is how the menu already behaved. The maintainer
  narrowed the one-highlight menu rule to dropdown and context menus, so it no longer reads as covering this menu (root
  history, R-9GM3R). Source: the maintainer's triage decision of 2026-12-12, with the rule wording approved in the
  planning answers of 2026-12-13, carried out in PR 03 of the `direct-agent-slash-menu-origin` plan.
- 2026-12-14 (R-51AQN; product rule R-QHC43): the slash-command menu shows whose each command is. Farhelm's built-ins
  list first under a quiet "Farhelm" header and the agent's commands below under a header naming the harness; every
  command row leads with Farhelm's mark or the session's harness mark, carries a neutral pill naming its origin in a
  slot the cut of a long description never reaches, and has an accessible name that opens with the same name. The
  built-in's precedence on a shared name, which the menu already had, is now a rule: it lists first, is the default
  highlight, and runs on its typed name and Enter with the menu open or closed, while the agent's command of that name
  runs only when picked, completed or recalled. Before, an agent advertising `/clear` with Farhelm's own description
  gave two rows identical to the eye and to a screen reader, though one discards the queued prompts and the other sends
  a prompt with the editor's files. Source: the maintainer's triage decision of 2026-12-12 on
  `trailing-clear-identical-agent-row.md` and planning answers of 2026-12-13 (the approved mockup, a new single-color
  Farhelm mark in the app's icon set, and the approved R-QHC43 additions, fitted into main's current summary; see the
  root history), carried out in PR 04 of the `direct-agent-slash-menu-origin` plan. Plain-text section headers with the
  marks on the rows, the harness's product name ("Antigravity (ACP)") as the agent's name, a fixed slot for the pill,
  and no origin on a value command's choices, and a plain "Agent" with the Terminal mark until the session's row is
  listed, are executor decisions within that scope.
- 2026-12-14 (R-51AQN): a click on a slash-command menu row now brings focus back to the editor when it is elsewhere.
  Shift+Tab moves focus to the transcript and leaves the menu open, and a click on a row filled the draft but left focus
  on the transcript, so the arrows, typing and Enter that should drive the choices went to the transcript instead. The
  rule had said a click "leaves focus in the editor", assuming the never-focus popover meant focus was already there.
  Source: the maintainer's triage decision of 2026-12-12 on `trailing-slash-editor-focus.md`, carried out in PR 05 of
  the `direct-agent-slash-menu-origin` plan.
- 2026-12-14 (R-51AQN): a click on a slash-command menu row now makes that row the pick before it runs, as an arrow onto
  it would, so a click on another row ends a completed agent command's or a completed choice's pick. Before, a click the
  agent then refused (a `/model` with no models offered) left the highlight on the previous pick: after Enter refused a
  withdrawn pick, that kept the withdrawn row highlighted and its "Choose again" note up with nothing able to retire it.
  Dropping the highlight instead was ruled out, since on a bare `/` the default highlight is Farhelm's `/clear`. Source:
  the maintainer's triage decision of 2026-12-12 on `trailing-slash-stale-withdrawal.md`, carried out in PR 08 of the
  `direct-agent-slash-menu-origin` plan. That a click also ends a completed pick is an executor decision within that
  scope, matching what an arrow onto another row does.
- 2026-12-15 (R-51AQN, R-P8XKC): an agent command whose own name reads as one of Farhelm's choice queries (an agent's
  `model pro` beside a `pro` model) keeps the slash-command menu closed while the name Farhelm wrote stays intact and
  Enter sends the command by it, whether Tab completed it or a history walk or put-back brought it back, also after an
  edit such as Backspace over Tab's space or another space; Enter sends what a click on its row sends. Before, Tab left
  `/model pro ` with the menu open listing Farhelm's matching models and nothing highlighted, rows Enter would not run,
  and those edits brought the same menu back, so a menu reopened over the intact name no longer has that command's row
  picked for such a name. Once the agent withdraws a command Tab completed, Enter reads the draft as typed and sets
  Farhelm's choice, so the menu lists that choice again. Source: the maintainer's triage decision of 2026-12-12 on
  `trailing-slash-tab-setting.md`, carried out in PR 16 of the `direct-agent-slash-menu-origin` plan; keeping the menu
  closed after edits and over a recalled prompt, and opening it once Enter would run Farhelm's choice, are executor
  decisions within that scope.
- 2026-12-15 (R-A70GF): a reattach settles a cut-off prompt against the snapshot by its text and attachments together,
  not its text alone, narrowing the accepted gap that a lost prompt matching the last delivered one reads as delivered:
  a prompt of attachments alone has empty text, so any earlier such prompt made it vanish, files and all, with no note.
  A prompt this view sent comes back with its chips under the names they showed when sent, not its host files' names,
  which the host makes shell-safe and unique. The stricter settlement of a cut-off retraction compares text and
  attachments against the held queue, but its whole-transcript check still compares text alone, which can only name a
  prompt rather than put it back. Source: PR 05 of the `direct-agent-surface-and-composer` plan, executing the triage
  decision on `trailing-direct-agent-composer-attachments-and-refusals.md`.
- 2026-12-15 (R-7Q1B1, R-40VYY): the upload strip, a row of its own below the transcript capped at two lines' room, is a
  named scroll stop like the transcript and the permission details, a stop whenever drawn on a surface that is not
  inert, so a keyboard user reaches the failures past its slot (R-W4PPP, R-A06TZ); each line added scrolls it to its
  end, so a new failure never arrives out of view (R-EDBS2), and a thumb shows when it overflows. A stop only while the
  lines overflow was rejected: overflow is known after layout, so the stop would follow a frame behind and come and go
  with how the lines wrap. Keeping a reader's own scroll position when a line arrives was rejected too: the new line is
  a failure not yet seen.
- 2026-12-15 (R-1S9PD, R-40VYY, R-FSQB0, R-EDBS2): a surface whose agent ended, failed to set up or lost its session
  keeps the draft's removable chips drawn beside its closed line, while it is not inert, rather than hiding them with
  the editor. Before, an upload admitted while the agent started that finished after the setup failed joined the kept
  draft with nothing on screen, its strip gone as it finished: the file sat on the host and on the draft for a later
  run, invisibly. The maintainer chose, on 2026-12-13, to keep removable chips beside the closed line; the rejected
  alternative was a completion notice naming the host path and whether the file stays on the draft. New offers on a
  closed surface are still refused before upload in the closed line's words. Removing a chip there updates the kept
  draft, its buttons are Tab stops after the transcript's (removing a focused one sends focus home, and so back to the
  transcript's stop), and none is drawn while the surface is inert. `CONTRACT/attachments.md` R-FSQB0 ("the chip appears
  when it completes") stays as it was, now true on a closed surface too. Source: PR 12 of the
  `direct-agent-surface-and-composer` plan, executing the triage decision on `trailing-startup-completed-upload.md`.
- 2026-12-17 (R-A70GF): the note saying a prompt is back in the editor also retires when a dispatched `/model` or
  `/effort` leaves the editor with no text and no chips, and when a paste over an escaped command name ends a history
  walk with no chips, as an edit ending one already did. Before, both paths emptied the editor or dropped the set-aside
  put-back prompt and left the note claiming it was there. The rule now states when the note retires, which #5656
  changed without updating this rule, and its summary again says that setting changes leave every other note intact,
  which an earlier summary rewrite had dropped. A setting change that leaves chips keeps the note, since the chips are
  still that prompt and Enter sends them, and a refused one keeps it too. The maintainer chose, on 2026-12-17, to accept
  as a gap that replacing the whole put-back prompt with non-empty text in one edit or paste outside a walk never
  empties the editor and so keeps the note. Source: the `clear-put-back-banner-on-replace` plan, resolving
  `trailing-setting-command-leaves-put-back-note.md`, `trailing-composer-pasted-walk-leaves-put-back-note.md` and
  `trailing-r-a70gf-summary-dropped-setting-changes.md`.
- 2026-12-18 (R-F8PMQ, R-51AQN, R-P8XKC): leaving a history walk any way but stepping back out of it keeps a non-empty
  set-aside draft in the view's prompt history, as Ctrl+C keeps a draft it clears. Before, sending a recalled prompt,
  running a recalled built-in or Ctrl+C over a shown entry dropped the draft typed before Up for good. The maintainer
  chose, on 2026-12-17, to cover all five exits (send, a built-in that ran, Ctrl+C over a non-empty shown entry, an edit
  and a paste over a shown entry's escaped command name) and, for Ctrl+C, to keep the shown entry first and the
  set-aside draft after it, so Up brings back the draft before that entry. The history's fixed order stays: prompts the
  host holds or that are still on their way come after kept drafts, so with any of those the draft is a few Ups away
  rather than the next. The draft keeps its intact completed command record but not a lost slash-menu pick or the chips,
  and goes to the view's in-memory history only, never `drafts::PromptDrafts`. Source: the
  `save-draft-on-history-walk-exit` plan, from a TODO entry raised in the `prompt-history-drafts` review.

- 2026-12-21 (R-F20D9, R-W4Y0S): in the `antigravity-acp-turn-transcript` plan the maintainer chose to group only
  consecutive successful reads and searches, keep the group fold for surviving members across trims and snapshot cuts,
  and let every drawer expand beyond 12 lines and keep that choice through updates and reattachment. The maintainer
  chose to fold commands only on documented evidence of exit zero. The interface audit in
  `efforts/direct-agent-experience.md` found no such guarantee for Antigravity (ACP), so its commands stay open.
- 2026-12-21 (R-F20D9, R-7Q1B1, R-K1HWE): in the `antigravity-acp-turn-transcript` plan the maintainer chose to shrink
  permission details before scrolling answers so the draft stays visible. Only wholly visible, presented options can
  answer. A key aimed at a hidden option reveals it and a fresh press can then answer.

- 2026-12-21 (R-Q76YA): keeping the last layout's row positions per item lets the view track the reader's row through a
  live tool update or fold in the frame that hides startup notices. This closes the live ready-frame gaps recorded on
  December 11, 13 and 14. A snapshot rebuild still discards those positions.
- 2026-12-21 (R-F20D9, R-NZ6AQ, R-NFHM0, R-XJGTX): `direct-agent-turn-layout` keeps a folded row to one line. The
  maintainer chose to copy the entire escaped line and disable all its links while cut. Opening it shows the whole first
  title line above the existing preview. Turn starts still separate groups but cost no row. A normal completion without
  a duration costs none either. Secondary text follows R-Q52B9.
- 2026-12-21 (R-F20D9): `direct-agent-turn-layout` keeps the turn number in the running header's accessible name only.
  The idle header now reads `● Ready` even after a turn. Only the `Agent ready` row depends on whether the conversation
  has had a turn.
- 2026-12-21 (R-NFHM0, R-W4Y0S): `direct-agent-readable-replies` keys the fold of a reply line or attachment row by
  source text so the choice survives reattachment without numbering lines. Identical lines share it. Opening or closing
  a line can put a live link under the pointer, so that link waits for pointer movement before it can respond even to a
  second click.

- 2026-12-21 (R-F20D9): A sent recording starts folded. The single row for a prompt still on its way or queued gives
  priority to the user's own words.
- 2026-12-21 (R-W4Y0S): The uploaded path identifies a recording across reattachment. Prompts sharing it open together.
- 2026-12-21 (R-A70GF): A prompt handed back with its attachments keeps its recordings. Matching still uses only text
  and attachments.
- 2026-12-21 (R-F8PMQ): The draft keeps recordings across a history walk or a remount. Up still recalls text alone.
- 2026-12-21 (R-04EA0): Track where dictation inserted an instruction so matching text the user wrote never folds.
- 2026-12-21 (R-NFHM0): Only the full path inside a recording can link to it. The file name could point elsewhere.
- 2026-12-22 (R-F20D9): the maintainer chose to fold completed commands even when the exit status is unknown, and to say
  `exit unknown` on the row. This supersedes the 2026-12-21 decision to fold only on documented evidence of exit zero.
  Antigravity (ACP) supplies no exit code, so every completed command had stayed open and buried the replies. Failures,
  documented nonzero exits, refusals, cancellations and unfinished commands still start open.

- 2026-12-22 (R-F20D9): `direct-agent-pinned-spinner` removes the `Agent ready` row (R-0STE1), so nothing depends any
  more on whether the conversation has had a turn, as the 2026-12-21 entry on the running header said.
- 2026-12-22 (R-F20D9): Counts of running work stop with the stream. They used to go on until the view was replaced,
  long after the work could have ended. Reply ages go on because a finished reply only gets older.
- 2026-12-22 (R-F20D9, R-67S0N, R-51AQN): The maintainer moved the pinned header above the editor as one activity line,
  which stays there between turns (R-P2FZ3, R-0STE1). It is inside the slash menu's anchor, so the menu opens above it.
  Its own words now start with a capital. A tool's action keeps the word its drawer uses.
- 2026-12-22 (R-F20D9, R-A70GF): `Sending` covers the gap between a submit and its turn. A refusal reaches the app only
  as a warning that names no prompt, so any live warning or error notice ends it for the prompts sent before. Settling
  those prompts on the warning was rejected, because an unrelated warning would hand back a prompt the agent has. A
  timer was rejected too. It would be a guess about the host.
- 2026-12-22 (R-K1HWE): the maintainer chose that covering, deactivating or hiding the ask bar starts its guard and each
  option's presentation over (R-N40W8). Checking `is_live` and the inert flag only when the key arrived left the 400 ms
  to run out underneath; source: triage outcome `trailing-ask-bar-guard-arms-while-covered.md`
- 2026-12-22 (R-51AQN, R-P8XKC, R-F8PMQ): The maintainer chose that a press outside the slash menu keeps its pick, so
  only Escape or an edit gives the pick up. Such a press used to count as a dismissal. It also starts every click on
  another session or a shell tab, so a frame drawn before the release dropped the pick, and Enter on return ran
  Farhelm's `/clear` in place of the agent's.
- 2026-12-22 (R-51AQN): Tab on the slash-command menu's default highlight is held to what the screen shows, as Enter has
  been since 2026-12-14. Before, Tab completed the live default unseen, and an Enter in the same frame then ran it.
  Source: the maintainer's triage decision to fix all five slash-menu guards.
- 2026-12-22 (R-51AQN): a press on a slash-menu row counts only when the frame on screen has the same rows in the same
  places as the frame it hits. The maintainer chose this in triage of `trailing-slash-menu-click-on-unshown-frame.md`.
  The menu grows up from the editor and the window can draw a dirty frame for a key before showing it, so a withdrawn
  command could put `/clear` under a click aimed at another row, which discarded the queued prompts. Counting the menu's
  position too, which a request raising the ask bar changes, and every frame drawn since the one shown, so that rows
  moved and moved back or a menu hidden and back also wait, are executor decisions within that scope. Comparing only the
  last shown frame with the last drawn one was rejected, because the frame held as shown can be older than the one on
  screen.
- 2026-12-23 (R-2TX7X, R-W4Y0S): a form's fields are never paired by their names. Antigravity follows each choice with a
  text field for "something else", and only its prose says so. Both are shown, and when both hold an answer both go out,
  with a line that says so. A settled form's row folds by its request ID and the time it was settled, where the plan had
  only the ID; source: the `direct-agent-antigravity-questions` plan.
- 2026-12-23 (R-51AQN): a click on a slash-menu row after a reconnect waits until the new attachment's transcript is on
  screen, where since 2026-12-14 it had only to be drawn. The window can draw it for a key first, and a `/clear` clicked
  then discarded the reconnected session's queued prompts unseen. That had been left as early input R-5NHH8 accepts; the
  maintainer chose the strict check instead, in triage of `trailing-slash-click-reconnect-guard-unpresented.md`.
- 2026-12-23 (R-51AQN, R-P8XKC): A refused moved default waits for a frame drawn after the refusal, as a refused pick
  has since 2026-12-14. When the agent put the seen default back at once, the frame from before the refusal still
  matched it, so the note went and Enter sent while the screen could still show the other command. Source: the
  maintainer's triage decision to fix all five slash-menu guards. When the agent instead withdrew every matching row, no
  default was left to check, and Enter sent the typed fragment with its files. Making that wait for the same frame, and
  ending the note over a menu the user had seen empty once it is shown empty again, are executor decisions within that
  scope.
- 2026-12-22 (R-99F5K, R-NFHM0): a remote session's loopback address over 4096 bytes or on port 0 gets the same wait and
  hover as one a tunnel can carry, and its Cmd-click is refused. Before, it opened on this Mac with no hover; source:
  the maintainer's triage decision on outcome `trailing-non-strict-loopback-uri-bypasses-mac-refusal.md`.
- 2026-12-23 (R-A70GF, R-DBDAA, R-F20D9): the maintainer chose to give each prompt an ID that the supervisor's answers
  and history name, and the app settles by that ID alone. It used to match by text and attachments, which left four
  accepted gaps: a lost prompt with the words of an earlier one read as delivered, another window's prompt with the same
  words could settle one of ours, two alike could show the wrong way round, and a refused prompt stayed `sending…` until
  something else settled it. Matching by content where an ID is missing was rejected, since it would keep those faults;
  a cut-off take-back of a prompt saved before IDs is instead always named. The maintainer accepted that gap on
  2026-12-22, and approved the words of the note after a Restart, which now says the agent restarted before confirming
  the prompt, since a Restart can lose the row that would show the old run got it. This supersedes the 2026-12-22 entry
  on `Sending`, which rested on a refusal that names no prompt: an unrelated warning no longer ends it. Source: plan
  `direct-agent-prompt-ids`.
- 2026-12-23 (R-K1HWE): the maintainer chose that a waiting agent approval card covers the ask bar wherever the card is
  drawn, and that a standalone `Notice::LateAnswer` does not (R-N40W8, R-WSGMQ). The bar reads the pushed approvals
  rather than the approval region's bounds, which would have tied this view to the region's layout and still missed a
  key pressed before the card's first frame. Source: the planning questions page of the `approval-cards-cover-ask-bar`
  plan.
- 2026-12-23 (R-F20D9): with all work folded into one row, the maintainer chose to start running and completed drawers
  closed inside it, edits and calls of unknown kind included, and to open what went wrong: failures, cancelled commands
  and whatever the user refused, a rejected edit as much as a rejected command. This supersedes the 2026-12-22 defaults
  for running commands. Those had to be open in a transcript that showed every call. Source: plan
  `direct-agent-compact-work-groups`.
- 2026-12-23 (R-Q76YA): opening work suspends following, because the next output would otherwise scroll away what the
  user opened. A bare flag was rejected: the exact-bottom rule would set following again at once where the open work
  ends at the bottom or everything fits, so the model remembers which group is being read. Source: the same plan.
- 2026-12-23 (R-9AFFA, R-NZ6AQ): a selection survives a new summary on a work-group header above it. The header changes
  with every call, so the older rule, where any change above drops the selection, made copying an error out of running
  work nearly impossible. Source: executor decision after the code review in the same plan.
- 2026-12-23 (R-F20D9): with the turn's time beside the status, a pane too narrow for everything drops `Working` before
  the tool call's time, and that before it shrinks the text. The spinner and the time already say that the agent works,
  while the counts, the plan and the turn's time are what the user came to read. This supersedes the 2026-12-22 fit,
  which cut the action and then shrank the text. Keeping eight columns of the action rather than five is an executor
  decision, matching the shortest readable name of a work group. Source: `efforts/direct-agent-experience.md` ("Elapsed
  time beside the spinner"), plan `direct-agent-pinned-turn-time`.
- 2026-12-23 (R-K1HWE): the ask bar's look is drawn from `ask_ready`, the check every key and click passes. The bar used
  to have its own shorter list of reasons, so it looked ready through the guard, in an inactive window and behind a menu
  while it ignored every answer. Adding the missing reasons to that list was rejected, since the two would drift apart
  again. Only an approval card gets words, because the guard is too short to read anything in and the other covers
  explain themselves. Options that share an ID keep the ordinary look, since the request's other options still answer.
  Source: the maintainer's TODO entry and the plan `permission-request-blocked-reason`.

- 2026-12-23 (R-A70GF): a note that quotes a returned prompt gives the count of others before the quote. The note is cut
  to two lines, so a long prompt used to hide the count, and with it that other prompts had come back at all. The count
  also stopped giving the others' reasons where they differed from the quoted prompt's, a planning choice that keeps one
  sentence for every case. For the note left when the agent ends, the maintainer chose to say how many prompts were lost
  over leaving it to name the first alone. The view still keeps no copy of their text: the maintainer wants it kept on
  the host instead, since a copy in the view goes when the user switches sessions
  (`product-council/decisions/2026-12-23-unsent-messages-when-agent-exits.md`). Source: plan
  `returned-prompt-count-first`.
- 2026-12-24 (R-Q76YA): a short transcript stands at the bottom of its viewport (R-P2FZ3) by a growing spacer above the
  content. Aligning the content to the end was rejected, since the overflow then starts above scroll offset zero, where
  scrolling can't reach it, and so were blank rows, which selection, copying and the pill would have to leave out. Open
  work that the user reads doesn't switch the alignment off. Its header moves up while everything fits, and is held once
  the pane is full. Source: `efforts/direct-agent-experience.md` ("Bottom-aligned conversation and compact prompt"),
  plan `direct-agent-compact-prompt`.
- 2026-12-24 (R-NFHM0, R-Z6HX9): a gap that changes above a short transcript ends a press, as a table's reflow does, but
  doesn't hold back the link that arrives under the pointer. The hold exists for what the user's own click moved. New
  output moves a short transcript with every line, as following scrolls a long one, and the hover has always gone along
  with that. Opening any drawer now holds a link back, where thoughts, recordings and `… N more lines` didn't. In a
  short transcript a thought's heading always moves up and leaves the last line of what it shows under the pointer. In a
  full one that happened only while the transcript followed its newest rows. Source: the same plan.
- 2026-12-24 (R-F20D9): a ready, idle agent has no activity line, and the settings stand on the editor's top edge
  instead of under it. The accessible `Ready` stays in the tree with no height, since taking it out with the line would
  leave assistive technology with no status at all. The strip's shape follows the pane's width. The transcript's was
  ruled out, because it changes with the scrollbar, which the strip's height can bring or take away. The labels survive
  every width by the maintainer's decision, so ornament and spacing are given up first and values cut last. In a pane
  too short for the spacing beside a permission request, stacked values take the compact controls' size: at the largest
  text size two full lines pushed the smallest pane's warnings and answers over each other. Source: the same plan.
- 2026-12-24 (R-51AQN): a click on the slash-command menu waits 400 ms after the menu has moved as a whole. Until the
  activity line went away between turns, a turn that started or ended moved nothing, and only rarer things such as a
  permission request did. Now the end of a turn lets an open menu down by about a row, which can put `/clear` where
  `/model` was. Two ways to keep the menu still were rejected: holding the line's room while the menu is open leaves the
  empty slot that the design rules out, and hanging the menu from the strip covers the line while the agent works.
  Source: the same plan.
- 2026-12-24 (R-9AFFA): a table's columns are compared by counting lines over cached widths. The maintainer's brief
  rules out laying the table out once per candidate. The limits of 128 rows and 64 KiB for going through a table again
  while it arrives are the brief's starting values, not measured ones. Source: `efforts/direct-agent-experience.md`
  ("Adaptive table widths"), plan `direct-agent-adaptive-table-widths`.
- 2026-12-24 (R-K1HWE): the permission guard also starts again when the editor empties (R-N40W8). It is the same guard,
  not a second pause for some keys, so that the bar never looks ready while it isn't. The bar compares each draw with
  the last one instead of being told by every place that can empty the editor. Which options the user has seen is kept,
  unlike after a cover, since the bar never left the screen. Source: triage outcome
  `second-enter-after-send-approves-request.md`, plan `held-keys-stay-put`.
- 2026-12-25 (R-9AFFA): every row's height is kept from frame to frame, in whole pixels of the display, with an index of
  when the times beside the rows get wider. Each frame used to lay out every row to learn where one of them is, a
  quarter of a second for a 2,000-row table, and that could only be left out once the places were known without it.
  Whole display pixels are exact because GPUI rounds every length in a row to them before it lays the row out; the brief
  had asked for fractional places. Source: plan `direct-agent-viewport-rendering`.
- 2026-12-25 (R-NFHM0): only rows and cells with a link get a text probe, and links are kept by row index and identity.
  Whether the transcript is drawn at all used to be read off its rows' probes, which rows without links no longer have,
  so it is said on its own. Source: plan `direct-agent-viewport-rendering`.
- 2026-12-25 (R-9AFFA, R-Q76YA): table rows out of reach aren't drawn. Two ways to choose them after the layout were
  dropped, laying rows out inside the prepaint and a second frame: everything that moves the transcript is known before
  it is laid out, except for the pane's size, and for that enough rows are drawn at any size. Lighter rows for assistive
  technology were dropped too. They would have to give the same roles, names, indices, actions and focus as the drawn
  ones, and nothing but a second way of building every row could. Source: plan `direct-agent-viewport-rendering`.
- 2026-12-25 (R-9AFFA): rows of prose out of reach aren't drawn either, by the same rule as a table's. Nothing in one
  can take focus, so none has to stay for the Tab order, and a table's tools, heading and scrollbar stay as before.
  Source: plan `direct-agent-viewport-rendering`.
- 2026-12-25 (R-Q76YA): the reader's row stays in place when the pane's width or the text size changes, in every
  transcript. Until now only one with a table did that, and in others the text moved away under the reader. The rows to
  draw are chosen around the place that a frame holds still, so every frame needs one. Source: plan
  `direct-agent-viewport-rendering`.
- 2026-12-25 (R-F20D9): the four steps a second were chosen on 2026-12-22, when each step laid out and drew the whole
  transcript. Ten a second took another tenth of a CPU core even over a short transcript, and four took nothing
  measurable beyond the redraws of the sidebar's pulse. The cadence stays, now for the pulse it shares. Source: plan
  `direct-agent-viewport-rendering`.
- 2026-12-24 (R-51AQN): the maintainer decided that Farhelm's `/clear` runs only over a conversation that has been
  shown, for keys as for clicks. Enter used to be judged by the menu's rows alone, which a reconnect leaves where they
  are, so it could discard prompts nobody had seen. The finding had asked whether R-5NHH8's allowance for early input
  covers such a key press. It does not. Source: triage outcome `trailing-enter-clear-acts-on-unseen-reconnect.md`
  ("Ignore stray input everywhere"), plan `chat-answers-match-the-screen`.
- 2026-12-24 (R-51AQN): the maintainer decided that a conversation drawn under the reconnect card has not been seen, so
  a click on the slash menu waits, as `/clear` from the keyboard does, until the conversation has been on screen
  uncovered. The rule had only asked that the frame last shown was drawn over it, which a frame under the card met.
  Source: triage outcome `trailing-clear-click-admitted-under-reconnect-card.md` ("Ignore stray input everywhere"), plan
  `chat-answers-match-the-screen`.
- 2026-12-24 (R-F8PMQ, R-A70GF, R-1S9PD): the maintainer decided to leave messages that had only files out of the Up
  history. Such an entry looked like an empty editor, and the arrows walked the history there while a waiting permission
  request offered them for its answers. The alternative was to let the arrows reach the answers during a walk, which
  would have left Up stopping on entries with nothing to recall. Source: triage outcome
  `history-walk-blocks-permission-arrows.md` ("Ignore stray input everywhere"), plan `chat-answers-match-the-screen`.
- 2026-12-24 (R-K1HWE): the maintainer decided that an answer to a permission request must be inside the window before a
  key or click can give it, and that a key which finds it outside scrolls it into view. The rule had asked only that the
  answer was whole in its own list, and with a wide sidebar in a small window that list itself can be past the window's
  edge. Source: triage outcome `trailing-permission-option-off-window-counts-shown.md` ("Always show it or say so"),
  plan `chat-answers-match-the-screen`.
- 2026-12-24 (R-CZFGC): a mouse press still held on a shell tab's link or text selection does not carry on after a
  session switch. The rule listed only transfers, so it read as if a held press should finish too; source: the
  maintainer's triage decision on `trailing-session-switch-keeps-shell-tab-link-press.md`, carried by the
  `menus-act-on-what-you-chose` plan.
- 2026-12-25 (R-1S9PD): a dictated recording whose agent ended during the upload makes no chip on the kept draft. It
  waits at its session for a Restart and a new Send, like any other recording that didn't get through. This narrows the
  maintainer's choice of 2026-12-13, chips beside the closed line, for recordings only. That choice was made so that a
  finished file wouldn't go unseen, and the recording's bar shows this one. The maintainer's triage outcome of
  2026-12-24, `dictation-lost-when-agent-exits.md`, keeps the speech to send after a restart. Making no chip for it is
  the executor's design within that outcome, in the `keep-dictated-speech` plan.
- 2026-12-24 (R-48NJ4): the detail said that a catch-up which went quiet before its snapshot goes live once the snapshot
  comes. That never happened: the stream gives up an attempt that has brought no message. The detail now says so, with
  the longer wait a snapshot gets (`crates/farhelm-helm-client/CONTRACT.md`, R-FCWQN). Source: triage outcome
  `slow-link-never-opens-long-direct-transcript.md`, plan `direct-history-survives-restart`.
- 2026-12-24 (R-F20D9, R-9AFFA): the maintainer decided that later text continues the reply or thought that was arriving
  when the host refused this viewer's input, with the refusal below it. Moving it anywhere else was left out. A trim
  therefore also keeps the item above a refusal. Source: triage outcome `refused-input-splits-streaming-reply.md`, plan
  `direct-transcript-reads-right`.
- 2026-12-24 (R-W4Y0S): the maintainer decided that a rebuild drops the choices on thoughts whose number may have moved.
  Naming a thought by where its text begins would have kept them, and was not taken. A plain Restart loads the same
  conversation, but the desktop can't tell it from another one, so the choices go there too. That a `/clear` drops them
  as well was added while the plan was built, since it leaves the run and the phase as they are. Source: triage outcome
  `thought-fold-moves-after-reattach.md`, plan `direct-transcript-reads-right`.
- 2026-12-24 (R-F20D9, R-Q76YA): the maintainer decided that an empty turn has no `Turn complete` once a prompt comes
  right after it. The count of new lines used to take the row's arrival for output, against the rule's own words, and
  now leaves out both its coming and its going. Source: triage outcome `overtaken-prompt-shows-turn-complete.md`, plan
  `direct-transcript-reads-right`.
- 2026-12-24 (R-7Q1B1): the announcement of a new failure in the upload strip was credited to the strip's status role,
  which announces nothing. Each failure line now announces itself. Source: the triage outcome
  `danger-banner-and-alerts-not-announced.md` and the `screen-readers-hear-changes` plan.
- 2026-12-24 (R-DBDAA): Escape, Ctrl+C and Stop turn stop only what the frame on screen showed, and the host is told
  what that was (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, R-HCKBW). A stop pressed while a launch's
  first prompt starts used to be dropped when a queued prompt was about to take that turn over, since it would have
  ended the queued one. It now goes out by the number of its own turn, which makes that check needless. The maintainer
  also decided that what Escape would act on is tied to the current connection and forgotten when the view goes inert or
  loses its connection ("Go with the council's opinion."). Source: triage outcomes
  `ctrl-c-interrupts-next-queued-turn.md` and `trailing-escape-frame-reuse-across-reconnect-and-overlays.md`, plan
  `stop-first-then-clear`.
- 2026-12-24 (R-DBDAA, R-F20D9, R-A70GF, R-51AQN, R-K1HWE): Escape does the first thing the frame on screen offers
  instead of only taking back a prompt from an empty editor. A dropped refusal used to hold it back until a reattach.
  Such a prompt is now named once and then passed over, so it can't stand between the user and a stop. The activity line
  shows a stop from the press on, not from an answer, since a stop the agent never reads gets no answer. The new lines
  are announced, unlike the rest of the line, because they answer a press and name a way out that nothing else on screen
  does. Source: `efforts/direct-agent-slash-and-clear.md`, plan `stop-first-then-clear`.
- 2026-12-24 (R-51AQN, R-P8XKC, R-A70GF, R-F20D9): the app refuses `/clear` itself for whatever it can see in the way,
  in the host's words, so that the draft stays and the user never has to tell which of the two refused. A message that
  Escape already asked to stop doesn't count, because the refusal of a message can be lost (R-1RGP7), and only a
  reconnect would then let `/clear` through. Source: `efforts/direct-agent-slash-and-clear.md`, plan
  `stop-first-then-clear`.
- 2026-12-24 (R-F8PMQ, R-CZFGC): The maintainer decided that a draft set aside when sending an older message should
  still be under Up after switching sessions. This replaces the 2026-12-18 choice to keep that history in the view.
  Drafts cleared with Ctrl+C and prompts handed back live alongside it for the UI session. That also supersedes the
  2026-12-14 reason for parking a view that holds the only copy of a prompt. The view still parks for the note
  explaining what happened to it. See triage outcome `set-aside-draft-lost-on-session-switch.md` and plan
  `keep-typed-messages`.

- 2026-12-24 (R-DBDAA, R-A70GF): The message ID now names the same message on its way, in the queue and after a
  reconnect. That lets one Escape take it back even before the queue update arrives. Even a launch's first message has
  an ID now, so a stop can go out at once. A replay has none and can never arm a stop for the next turn. Source: plan
  `keep-typed-messages`. This replaces the 2026-12-23 exception for prompts saved before IDs. A cut-off take-back used
  to be named even when the prompt still waited. It also replaces the wait for the launch turn's number in the
  2026-12-24 stop-first-then-clear decision.

- 2026-12-24 (R-A70GF, R-CZFGC, R-F8PMQ, R-DBDAA, R-F20D9, R-48NJ4, R-51AQN): The maintainer chose to keep each prompt
  in the app until the host accounts for it by ID. A reconnect waits for the whole record. A later prompt's echo no
  longer counts as a refusal of an earlier one, superseding the 2026-12-14 inference. A take-back keeps its own copy
  until answered. A prompt held while `/clear` opens a conversation can be taken back locally. These copies outlive a
  view, and one note accounts for the prompts that came back, including those that may have been delivered. This
  supersedes the 2026-12-23 choice to keep no text in the app when a run ends. The maintainer accepted losing unsaved
  prompts on app close or UI reset and seeing a possibly delivered prompt twice under Up after a replay. See plan
  `keep-typed-messages` and triage outcomes `trailing-bind-run-clears-retracting-on-replacement.md`,
  `trailing-multiple-before-clear-in-flight-dropped.md`, `trailing-cutoff-prompt-note-claims-not-received.md`,
  `trailing-retracting-missing-before-clear.md` and `trailing-closed-run-cutoff-retraction-maybe-sent.md`.

- 2026-12-24 (R-A70GF, R-F8PMQ, R-F20D9, R-48NJ4): The maintainer chose on 2026-12-23 to make messages the agent never
  got available under Up even after closing the app. A warning alone didn't give the user the text to send again. The
  next day the maintainer included messages that might have arrived and chose to clear them with the conversation. Up
  takes them from the host, so it works even in a new view without the old transcript. The app can supply missing text
  only while the host still lists that ID. The host's warning counts even a message with only files, which still has no
  entry under Up. See plan `keep-typed-messages` and triage outcome
  `trailing-closed-run-discards-later-in-flight-prompts.md`.

- 2026-12-26 (R-A70GF): The maintainer chose a separate, unclamped reminder for every returned prompt with missing files
  so even a long quote in a narrow pane leaves it readable. An open form hides the Up hint but leaves the reminder below
  the form. Once the agent ends, only the file count stays. See plan `returned-prompt-missing-file-row`.

- 2026-12-26 (R-1S9PD): file uploads used to end with their chat view. See plan `background-file-uploads`.

- 2026-12-26 (R-F20D9, R-NZ6AQ, R-NFHM0): a shortened tool call shows its totals from before the cut and says that it is
  shortened. The counts used to cover only the lines that were left. In a narrow row the counts go before the number of
  missing parts, since a missing part is what the user can't otherwise notice. The app doesn't interpret the older
  `… [N parts not shown]` text itself, because an agent's output could contain it. Sources are the TODO entry "Improve
  shortened file edits in the chat view" and the `chat-shortened-file-edits` plan.

- 2026-12-27 (R-F20D9, R-W4Y0S, R-Q76YA, R-9AFFA, R-NZ6AQ, R-NFHM0): the direct-agent-codex plan gives both replies and
  thoughts stable item IDs. Interleaved updates can correct or withdraw an earlier preview. A thought's position in a
  turn could change after a snapshot cut, which used to cost it its fold choice. A command may now carry its exit code
  and an edit can supply a patch without whole-file contents.

- 2026-12-27 (R-P8XKC, R-F20D9, R-DBDAA, R-7Q1B1, R-K1HWE, R-2TX7X): the direct-agent-codex plan distinguishes requests
  that hold up the main agent from optional input and permissions a child needs. A child can still be at work after its
  parent turn ends. An answer can grant access, so review shows the scope and a second Enter cannot submit it. A
  write-in on a choice replaces that choice. Independent text fields keep their own answers.

retired: R-89Q4W

- 2026-12-27 (R-MVNCQ, R-F20D9) The maintainer removed the strip's `· exp` from the 2026-12-24 design because it looked
  like a metric. Only queued prompts now reserve room to the right of context. The Agent tab chip and first transcript
  notice remain. See “Remove the experimental mark from the prompt strip” in `efforts/direct-agent-experience.md`.
- 2026-12-27 (R-F20D9, R-51AQN) The maintainer chose to show the selection on the strip immediately. Presenting Model
  and Effort together avoids attributing an old effort to a new model. Keep the confirmed settings in the menu and
  explain there when an idle pick is lost. See plan `codex-model-confirm-and-notices`.
- 2026-12-27 (R-A70GF, R-F20D9, R-1S9PD, R-F8PMQ, R-04EA0) The maintainer asked to keep each prompt's own chips and
  recordings under Up. Leaving chips in place could send the draft's files with a different prompt. This supersedes
  text-only recall (2026-12-21) and skipping messages with only files (2026-12-24). A chip makes the recalled message
  visible even without text. Settling delivery no longer costs the prompt its chip names or recording details. The
  separate reminder still covers genuinely missing files, with only counts while closed. It shows every name where the
  pane has room. It scrolls where they don't fit. See plan `recall-prompt-attachments`.
- 2026-12-28 (R-P8XKC): the maintainer chose to hide the prompt strip's key hint while dictating. It named another use
  of Escape while Escape would discard the recording. What Escape does stays. Source: triage outcome
  `trailing-escape-hint-discards-dictation.md`.
- 2026-12-29 (R-A70GF): another installation can abandon the clear and finish a different one at the same conversation
  number. The maintainer chose to return waiting prompts on takeover and keep them through ordinary outages. See triage
  outcome `trailing-completed-replacement-clear-receive-held.md`.
- 2026-12-29 (R-F20D9) The end of a command's output usually shows its progress or the reason it failed. Preview the
  last 12 retained lines for running, unfinished, failed and cancelled commands. A refused command never ran. Keep the
  first 12 for it and for completed commands. See `failed-command-preview-shows-start` in the
  `chat-transcript-ergonomics` plan.
- 2026-12-29 (R-Q76YA) Opening a drawer or showing more lines could scroll the newly revealed text straight out of view.
  Extend the 2026-12-23 reading hold to openings inside the work group. Closing an inner drawer leaves the user reading
  the same group. When a command succeeds, the preview control can move to the other end of the output, so anchor on the
  adjacent body line instead of following the control. See `showing-more-lines-jumps-to-end` in the
  `chat-transcript-ergonomics` plan.
- 2026-12-29 (R-7Q1B1, R-9AFFA) Long conversations put one or two stops per table between the top bar and the prompt.
  The earlier rule included every table without a recorded reason. Keep the 2026-12-25 choice to draw the tools, heading
  and scrollbar even offscreen. Only controls on visible tables and the focused control stay in Tab order. See the
  `chat-transcript-ergonomics` plan.
- 2026-12-30 (R-NZ6AQ, R-F20D9, R-9AFFA, R-Q76YA, R-NFHM0) The maintainer's answers in `transcript-text-selection`
  replace whole-row selection with the highlighted text, including in a folded title. This supersedes the 2026-12-21 and
  2026-12-26 copy exceptions for clipped lines. A cut still disables links and the accessible name stays complete.
  Separate counts, status and times stay out of the paste. The outer work-group summary stays whole. A streaming reply
  can grow past the selection without changing what the user picked. A replacement can withdraw that text even if the
  new spelling happens to match, so the distinction matters through release and later Copy.
- 2026-12-31 (R-F20D9, R-A70GF) In plan `prompt-pickup-status` the maintainer chose to keep a message Codex accepted dim
  at the end of the conversation, without calling it queued, until Codex adds it.
- 2026-12-31 (R-F20D9) In the same plan the maintainer chose one line under a prompt that a Claude hook blocked, with
  the hook's reason cut after 300 characters and no way to see the rest. That line stands for the completion row.
- 2026-12-31 (R-F20D9, R-Q76YA, R-9AFFA) In the same plan the maintainer chose the words under a message, 3 seconds
  before most of them show and 10 before `Not picked up yet`, and `Waiting for Claude` in place of `Working`. Each goes
  with its wait and leaves nothing in the conversation.
