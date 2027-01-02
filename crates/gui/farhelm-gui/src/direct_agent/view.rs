//! The direct-agent surface: the owner of one directly integrated agent's stream, and the view that draws its
//! transcript, its ask bar and its prompt editor in the terminal's palette and face (R-P2FZ3).
//!
//! ## The stream
//!
//! The view owns one stream from the helm client, the same state machine an attached terminal owns over the other
//! codec, and handles its states as the terminal does: the reconnect card while the stream retries, the
//! red band where it waits for the user, the hold while the session's own Restart or Delete explains an outage, and
//! the six-rung restart after a protocol fault, all drawn by the shared [`chrome`]. Unlike a terminal it opens at once,
//! since a transcript has no size to fit first.
//!
//! The snapshot rebuilds the transcript. The prompt record and list that follow settle the outbox, even
//! if a slow link went quiet partway through it. A replay marker or live event before both are
//! complete is a protocol fault (R-48NJ4, R-6TMK4).
//!
//! ## Startup
//!
//! The stream says where the agent's protocol session stands (its phase: starting, ready, failed or lost), in every
//! snapshot and in a live change after it, and the transcript model keeps it. The surface shows the way from launch to
//! the first prompt in two places at once (R-0STE1): the activity line reads `Connecting…` until the attachment is
//! live, then an amber `◐ Starting…`, and is gone once the agent is ready with no turn running, no request waiting and
//! no prompt on its way to it (see "Motion"). At that moment the elbow that joins the editor to its strip, dim until
//! then, lights up green ([`prompt_strip`]). A run that opened its conversation by loading it gets the conversation's
//! earlier prompts replayed while it starts; they are history, not this run's, so the activity line reads none of them
//! as a turn. Output from preparing the session (a clone, the post-clone command, the shell's startup messages) shows
//! as notices while the agent starts and stays if the start fails, and the transcript model leaves it out once the
//! agent is ready, so a ready session opens on a clean transcript (R-20EX4).
//!
//! A stream that stopped on the red band has nothing current to show, so the activity line reads `Not connected` until
//! the user's Reconnect starts another attach. A stream the helm closed offers no Reconnect, so there the words stay.
//!
//! A run that failed (its start, or a `/clear` it could not set up) or whose protocol stream ended while the agent
//! still ran takes no more prompts, as an ended agent takes none: the activity line says so in red, a calm line
//! replaces the editor, and the outbox accounts for what was waiting ([`Closed`]). Only a lost connection gets a
//! next step here. For a failed setup, whether Restart can help depends on why it failed.
//!
//! ## Motion
//!
//! The activity line's dots move while a turn runs with nothing to answer, while a prompt is on its way to an idle
//! agent, when the line reads `Sending` ([`DirectAgentView::prompt_on_its_way`]), and while the agent is stopping. They
//! are there because the pane can otherwise look idle right after Enter and again during a quiet stretch, so motion
//! depends only on that state, never on how recently an event came. A waiting request stops it (`◆` stands still), as
//! does the end of the turn or of the live stream, whose loss means nothing here is known to be current. A turn that
//! runs on long after a stop, and a change the agent hasn't answered, stand still too: there the user has to act.
//!
//! The dots step with the shared running pulse ([`ticker::pulse`]), four times a second, instead of the ten a spinner
//! may take (R-YHQG8). Each step redraws the pane, and at four the steps fall together with the redraws the sidebar's
//! pulse already causes. That matters most while a screen reader has every row of the transcript drawn in each of them
//! ([`DirectAgentView::reach`]). The handle is held only while the dots are drawn moving. A step changes no row, no
//! scroll position and not the line's accessible name.
//!
//! The supervisor answers the send independently of the agent's output. Losing some of
//! that output cannot end the sending indication (R-F20D9).
//!
//! ## Prompts and the queue
//!
//! The view holds no prompt queue of its own. The supervisor keeps the session's one queue (R-ATSYP, R-ACCKR): the
//! view draws what it holds (`◌ … queued`) from the snapshot's list, replaced whole by each live queue update
//! ([`Transcript::held`]). Enter requires a live connection. A session's [`Outbox`] keeps the
//! original message until the host saves it or hands it back. A steering agent's starts and steers also need its
//! answer, since the host can save it before the agent refuses it. Only messages typed while a
//! new conversation opens wait here to go out later. That first send requires a snapshot
//! proving the clear opened a new conversation in the same run.
//!
//! For single-prompt turns the supervisor sends `TurnStarted` right after a `UserPrompt`, but the two can reach the
//! view in different deliveries. A steering agent echoes a prompt inside the turn it started or joined, once the
//! agent accepts it. A load's history has no ID.
//! That distinction feeds an early stop (R-DBDAA) and the guess at send time of whether the supervisor will send a
//! prompt at once or queue it, which only a stop and the full-queue check below read.
//!
//! The view refuses a prompt the supervisor's queue would refuse (more than [`DIRECT_AGENT_MAX_QUEUED_PROMPTS`]
//! waiting, or [`DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES`] of them) before it clears the editor, by the same measure, so
//! the draft is kept. It can only judge by the guess above, so the supervisor's refusal stays the authority.
//!
//! Nothing is ever resent (R-PXT0D). Only the last piece of the prompt record after a
//! snapshot settles submissions from the previous attachment. Missing IDs outside the
//! record's window go under Up as possibly delivered. The transcript may be truncated,
//! replaced or cleared and never decides delivery.
//!
//! A prompt handed back (taken back, refused, or cut off as above) goes into the editor only when editable and empty:
//! no text, no chips, no upload under way, and no history walk, since the editor then shows an entry, not the draft the
//! walk set aside. Otherwise Up recalls the returned message with its own files and recordings, even if it
//! had no text. A separate row reports files a truncated recovery record cannot restore.
//! The note counts the returned entries and checks who has the arrows at draw time (R-A70GF).
//! Another prompt can sit above the one named, so Up offers browsing. Counts and warnings about possible
//! delivery come before the quote since the note is cut to two lines ([`before_quote`]).
//!
//! The note over a prompt put back in the editor says it is back there, so it goes once that stops being true: when the
//! editor is left with no text and no chips (typing, Ctrl+C, removing chips, or dispatching `/model` or `/effort`),
//! when the user dispatches `/clear`, or when leaving a history walk moves the draft set aside to the
//! prompt history. The closed status line replacing the editor also retires the note, even though the draft survives.
//! While closed, keep the counts of other prompts and their files but omit the Up and re-attachment hints.
//!
//! Farhelm's `/clear` starts a new conversation or does nothing (R-QHC43). The view refuses it, keeping the draft, for
//! whatever it can see in the way ([`DirectAgentView::clear_obstacle`]). The supervisor refuses it for whatever changed
//! meanwhile, and the command then comes back ([`DirectAgentView::clear_back`]).
//!
//! A closed run keeps unresolved prompts as possibly delivered until Restart can settle them.
//!
//! Every note and row that names a prompt names it the same way ([`with_prompt`]): by the first line of its text that
//! is not blank, or, when its text has none (a prompt of attachments alone), by its attachment's name or count. So each
//! of those notes keeps the prompt's attachments or the name it needs from them.
//!
//! A reconnect also settles interrupted actions against the complete prompt record
//! (R-A70GF). Their note lives outside the rebuilt transcript, separately from the
//! activity line, which forgets a stop as soon as the stream ends.
//!
//! Enter submits and Shift+Enter breaks the line (the shared text input's composer).
//!
//! During Replace the live editor stays mounted so the user can select and copy the draft (R-DEXZZ).
//! Restore the draft and its selections if walking history, and keep the slash picks but close the menu.
//! The editor takes no edits or submissions, including Ctrl+C over a nonempty draft. An empty editor
//! still lets Ctrl+C stop the turn. While Replace waits for YOLO confirmation, the status line offers
//! Cancel even if the original question is on a row scrolled out of sight (R-1QBY8).
//!
//! Escape, pressed again and again, gets the agent idle from any state, and never touches the draft
//! ([`DirectAgentView::escape`], R-ATSYP). A user who can't clear a busy conversation needs one key that always leads
//! to an idle one. Each press does one thing: puts an open form away, takes back the newest prompt the supervisor
//! holds, or stops what runs or waits. A prompt taken back goes into the editor as above, or beside a draft into the
//! prompt history. Ctrl+C with nothing selected clears a draft first (kept in the prompt history, so a slip loses
//! nothing) and never takes back a prompt. In the empty editor it stops the turn unless a blocking question waits.
//!
//! Both act only on what the frame on screen showed ([`Stoppable`]), and a stop names it, so a press that finds its
//! target gone stops nothing else. That can be the turn of a prompt of ours still on its way, even before the view
//! hears it start. Escape takes it back if it waits by then. Even the launch prompt has an ID, so a stop never waits
//! for a turn number ([`DirectAgentView::stop_shown`], R-DBDAA). An Escape with nothing to stop is not the
//! editor's: it goes on to close a tooltip or put focus help away, as from any other text field (R-X7RG1, R-MJM9P).
//!
//! A stop can come to nothing: the agent may ignore it, or not be reading its input. The user then needs to hear that
//! it didn't work and what does, so the view remembers what was asked and when ([`DirectAgentView::stopping`]) and the
//! activity line says so ([`DirectAgentView::stop_line`]).
//!
//! Up on the editor's first displayed row steps back through the prompt history (including the host's undelivered
//! messages interleaved with the transcript by ID, then the drafts kept
//! there and the prompts handed back that found the editor taken, then what the supervisor holds and what is still on
//! its way, each with nonblank text or chips). Each step starts at the end of the recalled text. Both arrows keep
//! walking from there until the user moves the caret or selects text. Then Up needs the first displayed row again
//! and Down the last. Down past the newest entry restores the original draft and its selections. A walk
//! whose entries have all gone (a held prompt taken back by another viewer, or dropped by a failed run) ends on either
//! arrow, back to that draft. Replace also returns to it. Leaving a walk to use the entry (sending it, running a
//! built-in, Ctrl+C over it, typing or pasting) keeps the draft in history instead, as Ctrl+C keeps a draft it clears
//! (`DirectAgentView::end_history_walk`, R-F8PMQ).
//! A prompt that went out comes back as a prompt, which Enter sends again until its leading name is edited, even when
//! it reads as a built-in. A kept draft comes back with its own meaning (`slash::DraftKind`, R-51AQN). The draft,
//! its attachments and the local prompt history outlive the view until the UI session resets (`drafts::PromptDrafts`).
//! Each choice keeps its own recordings. Only intact instruction ranges in that choice's text can hide words
//! behind a recording chip (R-04EA0).
//! Adding or removing a chip edits the shown entry. An upload already under way follows the draft set aside (R-1S9PD).
//!
//! Editing a typed draft starting with `/` on one line opens the slash-command menu ([`slash`]), and
//! while it is open the menu takes some of these keys first: Up and Down move its highlight instead of walking the
//! history, Enter runs the highlighted row instead of submitting the draft, and plain Tab completes the row instead of
//! moving focus (R-51AQN). The menu never takes focus. Enter can reopen a menu over a fragment
//! if the user didn't dismiss it with Escape. A pick travels with the draft either way, except
//! that Escape drops a pick the user hasn't written into the draft with Tab.
//!
//! The interaction watcher and the post-dialog Escape guard are not this view's: the session pane's capture-phase
//! watcher sees every press here as it does in a terminal (R-8XZ82), and the focus module's guard swallows an Escape
//! that closed the last layer before it can reach the editor (R-REG31), so neither is repeated here.
//!
//! ## Answering by key
//!
//! While a permission request waits, the view's own key listener (never a keymap binding, R-AMSNJ) answers it: `y`
//! allows once, `a` allows always, `n` rejects, a digit picks that option, and Up, Down and Enter pick and answer.
//! Letters and digits answer only on the option buttons. Tab from chat or a form reaches them even on Mac.
//! Escape returns to the active field or the draft. Enter in chat never answers. On a button it needs an explicit
//! arrow choice since focus arrived (R-N40W8). Alt with a digit answers from chat even with a draft. The bar's hints
//! say which keys apply. Every key and every click on an answer waits out a short guard after the request is shown
//! ([`ASK_GUARD`]), so a key or click already on its way as it arrived lands on nothing rather than approving something
//! unread. Past the guard only a fresh press answers: a held key's auto-repeat, Alt with a digit included, goes on to
//! the editor as ordinary typing, a held Enter does nothing, and a held Up or Down leaves the highlighted answer where
//! it is (R-N40W8, R-K1HWE). The guard alone did not cover a key held across something else that empties the editor,
//! such as a click on a `/model` choice while the letter that filtered the menu is still down: the next repeat met an
//! empty editor past the guard and answered. A plain letter or digit a Wayland input method commits is never marked
//! held, so it never answers either and types instead (`DirectAgentView::key_down`).
//!
//! Keys and clicks answer only the request the bar shows, as it shows it. The bar keeps a record of the request it drew
//! (`RenderedAsk`) and draws its buttons and hints from that same request; the keys and clicks read the record, and an
//! answer goes only while the pending request has the same content and came over the same connection (R-N40W8,
//! R-K1HWE). The supervisor can reuse IDs for a different question or reordered answers after recovery. A change
//! in content or connection clears the choice and starts a new guard. An unchanged uncovered redraw keeps both.
//! The record goes as soon as an applied event leaves its request no longer waiting first, drawn or not, so a request
//! resolved and then asked again identically under the same ID is a new record with a new guard, even within one
//! delivery, and an answer given to the first no longer holds the second busy (R-K1HWE, R-9AFFA). A press from a
//! replaced drawing, or one naming an ID two waiting requests or two answers share, does nothing, since the
//! supervisor would take the first match, which need not be the one chosen.
//!
//! The guard is time to read, so it runs only while the user can see the bar and act on it: attached live, not inert,
//! under no dialog or menu, with no agent approval card waiting, in an active window, on the tab and session shown
//! (R-N40W8, R-K1HWE). A guard that ran out behind a dialog would let the key after the one that closed it approve
//! something unread. Losing any of these disarms the record ([`RenderedAsk::disarm`]), and the next uncovered frame to
//! be shown starts over, without a selection.
//!
//! Emptying the editor also restarts the guard against shortcuts and clicks already on their way.
//! The record remembers whether it was last drawn with a draft ([`RenderedAsk::drafted`]), which
//! covers a sent message, a slash command, Ctrl+C, deleted text and a removed attachment without any of them knowing
//! about the request. A click can arrive before that draw, so the check every answer passes looks for a vanished draft
//! as well.
//!
//! The bar looks answerable only while it is (R-N40W8, R-K1HWE). `DirectAgentView::ask_bar` draws from
//! `DirectAgentView::ask_ready`, the same check every key and click passes, so there is no second list of reasons to
//! fall out of step with it. The buttons are dimmed and the line of keys is blank whenever that check refuses. Only an
//! agent approval card also gets words ([`ASK_BLOCKED_TEXT`]): it can wait for long with the bar in plain sight, while
//! the guard is over before anyone could read a reason, and a dialog, a menu or another window speaks for itself.
//! The guard's end is the one change nothing else would redraw for, so it brings a ticker deadline ([`AskShown`]).
//!
//! One scrolling box holds the complete title and, when the request is about a tool call, that call's locations and
//! body. When even the answers need to scroll, a press can reveal a clipped answer, but only another press after
//! presentation can send it.
//!
//! ## A form the agent waits on
//!
//! A form takes the prompt editor's place while it is open and is a line above the editor while it isn't. When it opens
//! by itself, what the user has to do before a key is the form's, and how an answer is sent and settled are in
//! `question_dock`. This module only gives way: it draws no editor while the user is in a form, holds Enter's prompt
//! back only for a blocking question, and has Escape put the form away before anything else. Only a blocking
//! question keeps Ctrl+C from stopping the turn (R-ATSYP).
//!
//! ## Attachments
//!
//! Files and images pasted into the editor, files dropped on the surface and anything pasted via file upload (its
//! key or the Mac Edit menu item while the surface holds focus) use the terminal's upload queue and status strip
//! (R-PGWZB, R-E2PP7). A successful upload gives the editor a removable chip. Its host path goes in
//! `SendPrompt.attachments`. A disconnected or inert surface refuses files visibly (R-ZQQ17), as does one whose
//! agent takes no more prompts, even if the attachment stays live. Unless inert, that surface still draws the draft's
//! chips beside its closed line, removable, among them those of uploads that finish after it closed (R-1S9PD).
//! Replace also refuses new files and keeps the chips in view, but locks removal until editing resumes.
//!
//! Each chip and each outstanding upload occupies one of the prompt's 32 slots (R-1S9PD, R-MQ6EB). A drop or paste
//! that does not fit is refused whole, before any of its uploads start. Its warning stays beside the note about an
//! unsent prompt. Submitting takes only the chips, leaving unfinished uploads for the next draft.
//!
//! ## A paste that comes too late
//!
//! On Wayland a paste of another program's text waits for that program, twice: for the view's own read, which looks for
//! files and images first, and then for the editor's own paste, which reads the text again. The agent can close or
//! Replace can start while either read waits. Both make the editor read-only. The text stays out of the draft and
//! a note says that it was not added ([`LATE_PASTE_TEXT`], R-5W6NH). [`WaitingPaste`] tracks the paste for the note.
//! Even if editing resumes before the read answers, the editor gives it up ([`TextInputState::abandon_paste`]).
//!
//! A reconnect can skip the exit entirely. A changed run cuts off the same reads even if the editor never closed.
//! When a new view takes over, the old one leaves its note on the session's attachment strip. If the
//! clipboard hasn't answered yet, the UI session takes over the wait for that note. A reset cancels it.
//!
//! Only a paste that would still have landed when cut off gets the note. A paste the
//! user had already given up, by typing or moving the caret, is dropped silently as in an open editor, and so is one
//! whose read failed or found nothing (R-3FK26).
//!
//! ## Selection and copy
//!
//! Dragging between character boundaries copies that span on release (R-85GG7). Double-click selects a word,
//! triple-click a logical line or cell. The pointer and the tint use the same painted glyphs. The
//! platform copy key copies them again. On Linux that is Ctrl+Shift+C, read anywhere in the surface. On a Mac the Edit
//! menu's Copy copies the selection from anywhere in the surface, the transcript's stop and a closed surface included
//! (R-NZ6AQ, R-C65ZF), and so does Cmd+C, which GPUI Kit's window root binds to its Copy wherever focus is, so it
//! reaches the surface as Kit's Copy from the editor and the transcript's stop alike. Either copies the editor's own
//! selection instead while the editor is drawn, holds focus and has text selected. A selection Kit keeps
//! in an editor that lost focus, or that a closed or inert surface no longer draws, never takes precedence. A copy is
//! the selected portion of the displayed, escaped spelling. A folded title stops before the cut mark.
//! Only a work heading selects as a unit, with its full counts. Separate stats, clocks and gutters stay out so a
//! command gets no extra argument (R-NZ6AQ). A copy goes through the tracked clipboard write, so it supersedes a
//! file copy still pending (R-1JGRX). Switching to a shell tab cancels an unfinished drag without copying. A completed
//! selection survives the switch as long as its rows stay the same.
//!
//! Selection follows reading order through explicit cells, including panned columns. Only the endpoint cells
//! can be partial. Copy table independently uses every row's full spelling ([`RowSentence::shown_text`]).
//!
//! ## Tables
//!
//! A pipe table in a reply is drawn as a grid ([`super::grid`] has its layout and why it is no scrolling region of its
//! own). The view adds what a grid needs from the pane: the row of tools over it, wheel events, links, Tab stops and
//! focus. Tab order follows the visible part of the transcript, but the tools stay drawn
//! so scrolling a focused control away doesn't strand focus (R-7Q1B1, R-9AFFA).
//!
//! A heading that stays at the top of the view covers what would be there, and so does a scrollbar at the bottom. So
//! those rows don't count as read: a page is shorter where it has to be, and the reader's place is the first row below
//! the heading.
//!
//! Everything about a table's width is computed as the rows are made, before the pane itself is laid out, so it goes by
//! the width the transcript had in the last frame. When that turns out to be wrong, as after a resize, the frame asks
//! for another one.
//!
//! The scroller takes a wheel event while it bubbles up. The view gets it just before that, and keeps it from the
//! scroller only if it pans a table ([`super::pan`]). All others reach the scroller untouched. That is what makes going
//! down past a table the same as going down past prose.
//!
//! ## Keyboard scrolling
//!
//! Shift+PageUp and Shift+PageDown page the transcript from the editor, as they page a terminal's scrollback
//! (R-W4PPP). The transcript is also a scroll stop of its own, the component layer's one (R-A06TZ, R-KNSJK), and
//! while it holds focus the scroll keys scroll it. GPUI orders tab stops as they are drawn. Shift+Tab from the editor
//! reaches the transcript, passing any attachment buttons, Replace's Cancel while its YOLO question waits,
//! permission answers, Copy, the permission details' own stop, and the upload strip's buttons and stop while they show.
//! The stop is named by every line in the strip.
//! A draft with hidden characters adds a stop after the editor for the full escaped copy.
//! The view's own focus handle is no tab stop (see "Focus"). A press on the transcript still sends focus to the
//! editor, since the innermost focus target under a press wins and the transcript's own is the view's handle.
//! Group headings, drawer heads, body previews, label disclosures and shortened paths toggle by click only.
//! None adds a tab stop between the editor and transcript.
//!
//! A visible table has a Copy table stop when finished and a pan stop when wide. The pan stop uses the shared
//! split scroll handler (R-2ZY9Q). A focused stop stays in the order even if scrolled
//! out of view, until focus moves away. The table stops come before the transcript's stop,
//! so Shift+Tab from the editor goes to the transcript first however many tables there are. When the focused one goes
//! away, because the table fits now or its reply was trimmed, focus goes to the transcript.
//!
//! A pinned heading and scrollbar stand in place of rows, so no page key may go on by so much that a row passes behind
//! them unseen, whichever of these has focus (R-PW8TS).
//!
//! ## Links
//!
//! Printed web addresses, eligible Markdown web labels and file paths use the terminal's recognition rules
//! (R-Z6HX9). A web label stays compact through line folds. Only a reveal of that occurrence inserts its address
//! into the row's visible and copied spelling. Each row's sentence carries its links and, if
//! it has any, a probe of its drawn text. The row's pointer handlers ask the probe which link is under the pointer, and
//! the transcript draws the file display's anchor and the refusal or status line over its top. A press on a link still
//! can start a text selection; a click on a link in a drawer's head is the link's, not a fold.
//!
//! In a table each cell is matched and probed by itself. Panning can cut an address off so that the rest looks like a
//! different one, so a link there acts only while all of it is in view. Panning also moves links under a pointer that
//! never moved, so it drops any hover and press, and what is there now waits for the pointer to move.
//!
//! ## Layout
//!
//! The scrolling transcript sits below any red stream banner. It starts with the experimental notice, then the
//! model's rows, the prompts the supervisor holds and the prompts on their way. While all of that is shorter than the
//! pane it stands at the bottom, right above the prompt area, so that the answer and the draft are next to each other
//! (R-P2FZ3). The spare space above it is one blank element that grows and shrinks with the layout, not rows, so
//! nothing in it can be selected, copied or counted. Every new line moves the earlier ones up with no scrolling to show
//! for it, which matters to whoever keeps something under the pointer ([`Geometry::take_moved`]).
//!
//! A message that waits for something says so on a dim line of its own ([`super::waits`]). Under a prompt of the
//! conversation that line is part of the height of the prompt's last row but not of the row, so it is never selected or
//! copied and is no new output.
//!
//! The prompt area below it starts with the host's current subagents, when known. These can outlive a reply or
//! even a turn. Below them the activity line (R-P2FZ3) shows the agent's state with the open turn's
//! elapsed time right beside it, then the current operation and plan. A tool call that has been open for a while shows
//! its own time after its title. An idle agent with no questions or background work takes no line. The draft stays
//! put as the line comes and goes. Like the children, it stays in view while the user reads earlier output.
//! Nothing else in the pane shows the turn's status or clock.
//!
//! The upload strip has its own space above the activity line. The recording controls and ask bar (R-N40W8) have theirs
//! below it, so none of them covers the newest rows. The draft's chips are next, and then the prompt strip on the
//! editor's top edge. After any picked command come the agent, model, effort and permissions, with the queue's
//! count at the far end ([`prompt_strip`]). Once the agent takes no more prompts a calm line replaces the editor
//! beside any remaining chips, with the strip by itself below it.
//!
//! An unsent prompt, a refused submission or command, a refused attachment and a paste that came too late each get a
//! warning between the ask bar and editor (or the closed line), in that order, below the upload strip, and `/clear`'s
//! notes follow them there. None takes another's place, so a refusal never hides the only note naming a prompt that may
//! not have gone (R-A70GF). The activity line, voice controls, the ask bar, warnings, notes and editor share the slash
//! menu's anchor, so it opens above them all and closes when the editor goes.
//!
//! Each of these that is status text reaches assistive technology (R-R6TZG). The activity line is a label named by its
//! words, without its glyph or its ticking times, and between turns it still is, though nothing of it is drawn. Each
//! timing label can be read on demand without announcing every tick. The catch-up placeholder and the closed line are
//! statuses, announced as they appear, so a screen reader hears why the editor went.
//!
//! ## Following the newest rows
//!
//! Following keeps the newest row in view even as it wraps. Reaching the bottom by wheel, scrollbar or keyboard
//! resumes following, as do sending a prompt, pressing the jump button and a fold or resize clamping the reader to
//! the bottom. Any upward scroll pauses it. Above the bottom the button reads `↓ Latest` until it has new lines to count.
//!
//! A selection press suspends the motion without changing that preference. Keep the reader's row under the pointer
//! and leave arrivals unread until release, in case the reader scrolls up during the drag (R-Q76YA).
//!
//! Opening work or any drawer inside it pauses following for the whole group (R-Q76YA). Closing an inner drawer
//! can bring the bottom back into view without the reader asking to follow it. Until they close the group,
//! being at the bottom without having gone there says nothing about what they want
//! to see: the open work can end exactly there, or the whole transcript can fit. So only an act of theirs sets
//! `following` again ([`Transcript::inspecting`]). Rows that arrive in sight are still not new to them, and since only
//! the finished layout shows whether they are, the pill waits a frame for its answer in that one case ([`Tail`]).
//! While everything fits, not following holds nothing in place: the rows still stand on the prompt and move up as more
//! arrive. The reader is held from the first row that doesn't fit.
//!
//! The user's scrolling is told from the frame's own by comparing the scroll offset at each draw with where the last
//! frame left it (GPUI clamps the offset and applies a scroll to the bottom after the view renders, so a canvas drawn
//! after the transcript records it); a fold's clamp or a resize moves the offset within a frame, before that record, so
//! neither reads as the user scrolling. GPUI's wheel handler does not clamp, so the offset is clamped before the
//! comparison: an upward wheel over a transcript too short to scroll moves nothing and must not read as a scroll up.
//!
//! The pill counts appended rows, not the change in total rows, since the total also moves when nothing arrived. The
//! model trims its oldest items now and then (see the transcript model's "Bounds and the view's cache"), and a fold
//! adds or removes a drawer's body or a whole stretch of work (the user's, or a failure or a late refusal opening a
//! drawer), as a phase change does the startup notices it hides or shows again; the count adds back the rows trims
//! dropped and takes out the rows fold changes added. To keep a scrolled-up reader's place across folds and trims, the
//! model matches each item's old row range with its current one. The first surviving visible row anchors the scroll
//! offset using both frames' actual layouts, so a newly expanded body can wrap to any height, and so can a table whose
//! columns changed. A table's delimiter stops being a row once it is complete, so it doesn't count before that either.
//! A snapshot's rebuild replaces every row, and a reattach's snapshot can bring back rows a trim had dropped, so the
//! count is rebased as the snapshot is applied: the rows counted as new just before it are still counted after it,
//! whether or not a frame was drawn in between (the view goes on receiving output while a shell tab or another session
//! is in front). Rows that arrived while detached and come back in the snapshot cannot be told from the rest of it, so
//! they go uncounted.
//!
//! ## The row cache
//!
//! The rows, each row's sentence and its link targets are laid out once per row generation (a fold or an event other
//! than a metadata update) and kept between frames, so a frame that changes nothing there (a clock tick, a
//! hover, a scroll, which GPUI redraws the view for by itself) recognizes no links and lays out no markdown again. A
//! change still makes every row again from the whole model, but a row equal to the row at the same index before keeps
//! its sentence and link targets, so only the rows that differ (while a reply streams, the last one, and while the
//! agent works, the heading that counts it) have their sentences built and their links found again. The elements
//! themselves are still made every frame, for the rows that are drawn. Where that is all of them, the model's own bound
//! keeps their number in check. The cache holds timestamps and finished spans. Formatting them at draw time lets the
//! clock advance without changing which rows the reader selected.
//!
//! A table's columns are not in it. They depend on the pane and the text size too, and [`super::grid`] keeps what it
//! has measured by table instead, so neither a resize nor a pan rebuilds a row.
//!
//! How high the rows are and where that puts them isn't in it either, for the same reason. [`super::geometry`] keeps
//! that, and what makes it forget a height. It also says which rows a frame can leave out.
//!
//! Every string a host or agent wrote is drawn through the host-text module, escaped (R-07RYQ, R-TVR0D): rows,
//! answers, the ask's title and options, the mode name.
//!
//! ## Focus
//!
//! The view's own focus handle is what the session view makes home. Focus that lands on it goes on to the prompt editor
//! through the focus coordinator, so choosing the session puts the caret where the user types. Once the agent takes no
//! more prompts (it ended, or its run failed or lost its session) no editor is drawn, and that focus goes on to the
//! transcript's scroll stop instead, whose handle the view owns for this, so the scroll keys read the transcript at
//! once, as after Shift+Tab; the draft's chips drawn beside the closed line are Tab stops after it, and removing the
//! focused one sends focus home, and so back to that stop. The draft's read-only text and Copy button follow the
//! chips in Tab order. An inert surface draws none of these and holds none, as an inert terminal holds none.
//! The handle is no tab stop: it is only ever focused by code, and as a stop drawn before the editor it would take
//! Shift+Tab from the editor and hand it straight back, trapping the user there.

mod compact;
pub(crate) mod prompt_strip;
pub(crate) mod question_dock;
mod settings_menu;
mod subagents;
mod web_menu;

use super::action_notes::{Action, Actions, Chat, PromptLabel};
pub(crate) use super::outbox::HandedBack;
use super::outbox::{Outbox, TakeBack};
use farhelm_proto::direct_agent::{
    PromptEntry, Undelivered as UndeliveredPrompt, check_prompt_record,
};
use std::borrow::Cow;
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Range;
use std::rc::Rc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use farhelm_helm_client::terminal::{
    Attachment, AttachmentLease, DirectAgentAttach, DirectAgentEvent, DirectAgentEvents,
    DirectAgentHandle, ReconnectStatus, StreamEvent, StreamState,
};
use farhelm_input_mapping::Platform;
use farhelm_proto::approvals::PendingApproval;
use farhelm_proto::direct_agent::{
    ClearObstacle, ConfigCategory, DIRECT_AGENT_MAX_ATTACHMENTS,
    DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES, DIRECT_AGENT_MAX_QUEUED_PROMPTS, DirectAgentError,
    DirectAgentInput, DirectAgentOutput, DirectAgentPhase, IfWaiting, MidTurnBehavior, NoticeKind,
    PendingChange, PendingKind, PermissionOption, PermissionOptionKind, PermissionRequest,
    PromptIntent, PromptRecording, QueuedPrompt, StopReason, StopTarget, UnreadPrompt,
    clear_refused, diff_common_lines, queued_prompt_bytes_with_intent,
};
use farhelm_proto::host_appearance::HostColor;
use farhelm_proto::launch::LaunchHarness;
use farhelm_proto::text::blank_placeholder;
use farhelm_proto::ui_channel::SessionRow;
use farhelm_proto::{FailedRun, StreamKind};
use gpui::{
    AnyElement, AnyWindowHandle, App, AvailableSpace, Bounds, ClipboardItem, Context, ElementId,
    Entity, ExternalPaths, FocusHandle, Hsla, InteractiveElement, IntoElement, KeyDownEvent,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point,
    Render, ScrollHandle, SharedString, StatefulInteractiveElement, Styled, Subscription, Task,
    Window, canvas, div, point, prelude::FluentBuilder as _, px, size,
};

use super::columns::{PADDING, SLACK};
use super::geometry::{
    Cadence, Clocks, Geometry, Look, Moment, Piece, Reach, Room, RowIdentity, ends_prompt,
};
use super::grid::{Face, Grid, JumpButton, PINNED, RAIL, TableBlock, Tables};
use super::links::{self, LinkTarget, RowLinks, TranscriptLinks};
use super::pan::{TableId, Wheel};
use super::slash::{self, DraftKind, Entry, Run, Shown, Slash, Target};
use super::table::Align;
use super::tally::{self, Stage};
use super::transcript::{
    Block, Layout, Mark, Operation, RecallPrompt, Row, RowStat, RowText, Span, Summary, TableRows,
    Timing, Tone, Transcript, detail_rows, layout_lines, tool_word,
};
use super::waits::Wait;
use crate::actions::{self, THIS_PLATFORM};
use crate::assets::TERMINAL_FONT;
use crate::components::{
    Button, COPIED, CopyFeedback, HoverHelp, PasteTarget, Ring, Role, SCROLLBAR_WIDTH, Scrollbar,
    ScrollbarEvent, ScrollbarLines, Spinner, StatusMark, TextInput, TextInputEvent, TextInputState,
    Tier, Vertical, activate_on_click, scroll_from_controls, scroll_handle, scroll_page_beside,
    scroll_stop, scroll_stop_on, split_scroll_stop_on, with_hover_help, write_clipboard,
};
use crate::desktop::linux_title_bar;
use crate::drafts::{self, Kept, PromptDraft};
use crate::focus::{self, OnPress};
use crate::host_text::{Emphasis, HostSentence, HostText, TextProbe};
use crate::main_view::reveal_main_pane;
use crate::prompt::{ActionFrame, ShownAction};
use crate::session::{self, UiSession};
use crate::session_list::{
    age,
    replace::{self, ReplaceLock},
    replace_yolo,
};
use crate::terminal::attached::{BATCH, yield_now};
use crate::terminal::attachments::{
    self, Attachments, Offered, Paste, Unready, UploadTarget, Uploaded,
};
use crate::terminal::chrome::{self, Hold, NoticeHold, StatusLine};
use crate::terminal::disclosure::LineLook;
use crate::terminal::tunnels::{self, TunnelPill, Tunnels};
use crate::terminal::{CellMetrics, TextSize, text_size};
use crate::voice::files::{Stopped, Undelivered};
use crate::voice::overlay::Refusal;
use crate::voice::recordings::{self, RecordingId};
use crate::{local_time, render_count, theme, ticker};

// ---- Words and ids -------------------------------------------------------------------------------------------------

/// The experimental notice, the transcript's dim first line in an experimental integration's session (R-X7A0R). It
/// names no agent: this surface draws every experimental integration alike, so a name here would be wrong for the next
/// one (R-MVNCQ, R-48XTJ).
pub(crate) const EXPERIMENTAL_NOTICE: &str = "Experimental: Farhelm renders this session directly instead of \
     in a terminal. Behavior may still change.";

/// What the pane says before the first snapshot arrives, the terminal's placeholder in this surface's words.
pub(crate) const CONNECTING_TEXT: &str = "Connecting — catching up on this agent's transcript…";

/// The calm line in the editor's place once the agent ended (R-0HQSX: the transcript stays).
pub(crate) const ENDED_TEXT: &str = "The agent exited. You can still read the transcript above.";

/// The calm line in the editor's place once the run failed (`DirectAgentPhase::Failed`), its process still running.
/// True of a start that failed and of a `/clear` whose new conversation could not be set up, which reads the same; it
/// names no remedy, since whether Restart or Restart with can help depends on why it failed (R-0HQSX).
pub(crate) const FAILED_TEXT: &str =
    "The agent couldn't start taking prompts. The transcript above is still available.";

/// Distinguish agent loss from a viewer reconnecting to the helm without guessing the cause (R-0HQSX, R-F20D9, R-ZE9PQ).
pub(crate) const LOST_RESTART_TEXT: &str = "Farhelm lost contact with the agent and can't reconnect. \
    Use Restart to continue. The transcript above is still available.";

/// The fallback for Exit::Stop, when the row offers no Restart (R-F20D9).
pub(crate) const LOST_REPLACE_TEXT: &str = "Farhelm lost contact with the agent and can't reconnect. \
    Use Replace to start over. The transcript above is still available.";

/// One state of the activity line that is no turn (see [`DirectAgentView::activity_line`]): the glyph drawn before its
/// words, if any, and the words. Each glyph is paired with words, so the state never rests on its color or its glyph
/// alone (R-R6TZG). The glyph is display only: the line's accessible name is the words, since a screen reader would
/// read `◐` as "circle with left half black".
#[derive(Clone, Copy, Debug)]
pub(crate) struct ActivityState {
    pub(crate) glyph: Option<&'static str>,
    pub(crate) words: &'static str,
}

impl ActivityState {
    /// The state as the activity line draws it, the glyph, a space, then the words, for tests to find among what a
    /// frame painted.
    #[cfg(test)]
    pub(crate) fn shown(self) -> String {
        match self.glyph {
            Some(glyph) => format!("{glyph} {}", self.words),
            None => self.words.to_owned(),
        }
    }
}

pub(crate) const ACTIVITY_CONNECTING: ActivityState = ActivityState {
    glyph: None,
    words: "Connecting…",
};
pub(crate) const ACTIVITY_STARTING: ActivityState = ActivityState {
    glyph: Some("◐"),
    words: "Starting…",
};
/// Nothing to do and nothing to wait for. This one is never drawn: the prompt's lit elbow says it, and the line is
/// there only for assistive technology, with no height (R-0STE1, R-F20D9).
pub(crate) const ACTIVITY_READY: ActivityState = ActivityState {
    glyph: None,
    words: "Ready",
};
pub(crate) const ACTIVITY_FAILED: ActivityState = ActivityState {
    glyph: Some("✕"),
    words: "Setup failed",
};
pub(crate) const ACTIVITY_LOST: ActivityState = ActivityState {
    glyph: Some("✕"),
    words: "Agent connection lost",
};
pub(crate) const ACTIVITY_ENDED: ActivityState = ActivityState {
    glyph: None,
    words: "Ended",
};
/// A prompt is on its way to an idle agent ([`DirectAgentView::prompt_on_its_way`]). Its glyph is what reduced motion
/// draws for the moving dots.
pub(crate) const ACTIVITY_SENDING: ActivityState = ActivityState {
    glyph: Some(STILL_MARK),
    words: "Sending",
};
/// The stream stopped on the red band, which says why and offers Reconnect where the user can restart it. The activity
/// line only says that nothing here is current any more.
pub(crate) const ACTIVITY_NOT_CONNECTED: ActivityState = ActivityState {
    glyph: None,
    words: "Not connected",
};

/// What the activity line draws where its spinner would be under reduced motion (R-P2FZ3): work goes on, without the
/// motion that says so elsewhere.
const STILL_MARK: &str = "●";

/// The moving spinner, one glyph per step of the shared pulse ([`ticker::PULSE_STEPS`]). The usual run of Braille dots
/// has ten; the pulse has eight steps, so the last two are left out.
pub(crate) const DOTS: [&str; ticker::PULSE_STEPS as usize] =
    ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧"];

/// What the activity line says about the agent, before any time or action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActivityStatus {
    /// The words of an [`ActivityState`], which never has a time beside it.
    State(&'static str),
    /// The user asked to stop what the agent is doing, and it hasn't stopped yet.
    Stopping,
    /// It still hasn't after [`STOP_OVERDUE_AFTER`]. The line then names the way out ([`Exit`]).
    StillRunning(Exit),
    Working,
    /// The turn's prompt went to this agent, which would say that it read it and hasn't (R-F20D9). Work as far as
    /// motion and color go: it stands in for [`Self::Working`], which would claim more than is known.
    PickingUp(&'static str),
    /// A permission request is waiting, inside a turn or between turns (R-S4ME6), or a blocking form is minimized.
    Waiting,
    /// An open form that is one screen, one with several steps, and its review before it goes out.
    Question,
    Questions,
    Review,
    /// The agent hasn't answered a change of a setting (R-ATSYP).
    Unconfirmed,
    /// The agent hasn't opened or set up the conversation a `/clear` asked for. The way out is named once Escape can no
    /// longer give up on it and it is taking long, or the user pressed.
    Opening(Option<Exit>),
}

/// What ends an agent that a stop doesn't reach: Restart, or Stop where Restart isn't offered (R-3XDE5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Exit {
    Restart,
    Stop,
}

impl ActivityStatus {
    /// The status in full, which is also how assistive technology always hears it.
    fn words(self) -> Cow<'static, str> {
        Cow::Borrowed(match self {
            Self::PickingUp(agent) => return Cow::Owned(format!("Waiting for {agent}")),
            Self::State(words) => words,
            Self::Working => "Working",
            Self::Waiting => "Waiting for your answer",
            Self::Question => "Question",
            Self::Questions => "Questions",
            Self::Review => "Review answers",
            Self::Stopping => "Stopping",
            Self::StillRunning(Exit::Restart) => "Still running · Restart ends it",
            Self::StillRunning(Exit::Stop) => "Still running · Stop ends it",
            Self::Unconfirmed => "Waiting for the agent to confirm a setting",
            Self::Opening(None) => "Starting a new conversation",
            Self::Opening(Some(Exit::Restart)) => "Starting a new conversation · Restart if stuck",
            Self::Opening(Some(Exit::Stop)) => "Starting a new conversation · Stop if stuck",
        })
    }

    /// What is left of the words in a pane too narrow for all of them. The spinner and the turn's time say `Working` by
    /// themselves. Without the time they don't, so such a line is shortened only beside a time
    /// ([`Self::shortens_alone`]). A line that names the way out keeps that part.
    fn short_words(self) -> &'static str {
        match self {
            Self::State(words) => words,
            Self::Stopping => "Stopping",
            Self::StillRunning(Exit::Restart) => "Restart ends it",
            Self::StillRunning(Exit::Stop) => "Stop ends it",
            Self::Opening(Some(Exit::Restart)) => "Restart if stuck",
            Self::Opening(Some(Exit::Stop)) => "Stop if stuck",
            Self::Unconfirmed => "Setting unconfirmed",
            Self::Opening(None) => "New conversation…",
            Self::Working => "",
            Self::Waiting | Self::PickingUp(_) => "Waiting",
            Self::Question => "Question",
            Self::Questions => "Questions",
            Self::Review => "Review",
        }
    }

    /// Whether [`Self::short_words`] say enough with no time beside them.
    fn shortens_alone(self) -> bool {
        match self {
            Self::StillRunning(_) | Self::Unconfirmed | Self::Opening(_) => true,
            Self::State(_)
            | Self::Stopping
            | Self::Working
            | Self::PickingUp(_)
            | Self::Waiting
            | Self::Question
            | Self::Questions
            | Self::Review => false,
        }
    }

    /// Whether the agent needs an answer from the user, which the steady `◆` and its color say.
    fn asks(self) -> bool {
        match self {
            Self::Waiting | Self::Question | Self::Questions | Self::Review => true,
            Self::State(_)
            | Self::Stopping
            | Self::StillRunning(_)
            | Self::Working
            | Self::PickingUp(_)
            | Self::Unconfirmed
            | Self::Opening(_) => false,
        }
    }

    /// Whether the status is announced when it comes or changes, instead of only read on demand. These say what became
    /// of something the user just did, and some name a way out that nothing else on screen does (R-R6TZG). None comes
    /// with ordinary work, whose announcements would talk over the transcript.
    fn announced(self) -> bool {
        self.stops() || matches!(self, Self::Unconfirmed | Self::Opening(_))
    }

    /// Whether the line is about a stop, which withdraws everything the turn asks.
    fn stops(self) -> bool {
        matches!(self, Self::Stopping | Self::StillRunning(_))
    }
}

/// How long a turn may run on after the user asked to stop it before the activity line says that it hasn't stopped, and
/// how long a `/clear` that Escape can't give up on may take before the line names the way out (R-ATSYP).
const STOP_OVERDUE_AFTER: Duration = Duration::from_secs(10);

/// How long a change goes unanswered before the activity line shows it, and Escape can act on it. A responsive agent
/// answers sooner, so the line never flickers by (R-0STE1).
const UNANSWERED_AFTER: Duration = Duration::from_secs(1);
/// Fast returns go straight back to the editor without flashing a progress label.
const TAKE_BACK_AFTER: Duration = Duration::from_secs(1);

/// What the activity line shows now ([`DirectAgentView::activity_state`]), in the parts its drawing and its accessible
/// name take differently: the glyph and the two live times are drawn but left out of the name
/// ([`DirectAgentView::activity_line`]).
struct ActivityLine {
    /// The still glyph. A line that [`moves`](Self::moves) draws it only under reduced motion.
    glyph: Option<&'static str>,
    /// The agent is working or a prompt is on its way to it, so the spinner's dots stand in for the glyph
    /// ([`DirectAgentView::moving_glyph`]). Never set while a request waits: the steady `◆` is what tells the user the
    /// agent needs them.
    moves: bool,
    status: ActivityStatus,
    /// The agent's product name, beside a question's status: a question is read as somebody's.
    who: Option<&'static str>,
    /// The running turn keeps its number even when its start is unknown or a gap cost us the clock.
    /// Only the accessible name includes the number. `None` without a turn, a request waiting between turns included.
    turn: Option<u64>,
    /// How long the turn has been open. `None` when nothing dates it, and then the line shows no time for the turn.
    turn_duration: Option<Duration>,
    /// The current operation after `Working`. `None` when there is nothing more specific to say, and while waiting.
    action: Option<HostSentence>,
    /// How long the tool call named by [`action`](Self::action) has been open, also before the line shows it
    /// ([`TOOL_TIME_AFTER_SECS`]): nothing else may be asking for the seconds that bring it there.
    tool_duration: Option<Duration>,
    /// The count goes outside the part a long title can truncate.
    more: String,
    /// The running turn's plan progress, with its separator. Empty without a turn or a plan.
    plan: String,
    tone: Tone,
}

impl ActivityLine {
    /// A state that is no turn, which has no elapsed time.
    fn state(state: ActivityState, tone: Tone) -> Self {
        Self {
            glyph: state.glyph,
            moves: false,
            status: ActivityStatus::State(state.words),
            who: None,
            turn: None,
            turn_duration: None,
            action: None,
            tool_duration: None,
            more: String::new(),
            plan: String::new(),
            tone,
        }
    }

    /// The prompt's lit elbow says this without a line unless an optional question needs an Answer button.
    fn idle(&self) -> bool {
        self.status == ActivityStatus::State(ACTIVITY_READY.words)
    }

    /// Whether the line needs a frame every second. A tool call counts from its start, not from when its time shows:
    /// with the turn's own time unknown and the call's drawer hidden, nothing else would draw the frame that shows it.
    fn counts(&self) -> bool {
        self.turn_duration.is_some() || self.tool_duration.is_some()
    }
}

/// A tool call's time stays off the activity line until it exceeds this many whole seconds (R-3WY57). Beside a quick
/// call a time would only flicker by.
const TOOL_TIME_AFTER_SECS: u64 = 5;

/// The columns of the current action a narrow pane keeps readable, its `…` included, before the line gives up anything
/// else. `Thinking` fits whole.
const ACTIVITY_ACTION_CHARS: f32 = 8.;

/// What a waiting form's buttons leave of the activity line, in pixels, before they go on a row of their own.
const ACTIVITY_LEAST_WIDTH: f32 = 180.;

/// One live time on the activity line, with the text that ties it to what it measures.
#[derive(Clone, Copy)]
struct PinnedTime {
    before: &'static str,
    span: Duration,
    after: &'static str,
}

impl PinnedTime {
    /// A turn's time beside `status`. Next to a request or a question it needs its label, or it would read as how long
    /// that has waited. The ask bar shows that for a request.
    fn turn(status: ActivityStatus, span: Duration) -> Self {
        match status {
            ActivityStatus::Waiting
            | ActivityStatus::Question
            | ActivityStatus::Questions
            | ActivityStatus::Review => Self {
                before: " · turn ",
                span,
                after: "",
            },
            ActivityStatus::Stopping | ActivityStatus::StillRunning(_) => Self {
                before: ACTIVITY_DOT,
                span,
                after: "",
            },
            ActivityStatus::Working
            | ActivityStatus::PickingUp(_)
            | ActivityStatus::State(_)
            | ActivityStatus::Unconfirmed
            | ActivityStatus::Opening(_) => Self::beside(span),
        }
    }

    /// A time in parentheses after the words it measures.
    fn beside(span: Duration) -> Self {
        Self {
            before: " (",
            span,
            after: ")",
        }
    }

    fn with(&self, time: &str) -> String {
        format!("{}{time}{}", self.before, self.after)
    }

    /// The width to plan for, with the widest reading in the current units. Using the reading itself would let the
    /// line change its form back and forth as the digits tick.
    fn width(&self, size: Pixels, window: &Window) -> Pixels {
        let measure = |time: &str| {
            terminal_width(
                window,
                self.with(time).into(),
                size,
                gpui::FontWeight::NORMAL,
            )
        };
        measure(&pinned_elapsed(self.span)).max(measure(&pinned_budget_sample(self.span)))
    }

    /// The time as a label of its own, so it can be read on demand while the line's name stays put (R-R6TZG).
    fn draw(&self, id: &'static str, measures: &'static str) -> AnyElement {
        let time = pinned_elapsed(self.span);
        div()
            .id(id)
            .debug_selector(move || id.into())
            .flex_none()
            .whitespace_nowrap()
            .role(Role::Label)
            .aria_label(format!("{measures} elapsed {time}"))
            .child(self.with(&time))
            .into_any_element()
    }
}

/// The parts of one activity line in the order they are drawn, from the left edge without a gap.
struct ActivityParts {
    glyph: Option<&'static str>,
    status: ActivityStatus,
    /// The agent's name with its separator, or nothing.
    who: String,
    turn: Option<PinnedTime>,
    action: Option<HostSentence>,
    tool: Option<PinnedTime>,
    /// The other calls' count, the plan's progress and how many answers wait. They stay whole at every width.
    tail: String,
    tone: Tone,
}

/// How much of the line's optional text a pane has room for ([`ActivityParts::fit`]).
#[derive(Clone, Copy)]
struct ActivityForm {
    /// Draw [`ActivityStatus::short_words`].
    short: bool,
    /// Draw the agent's name.
    who: bool,
    /// Draw the tool call's time.
    tool: bool,
}

impl ActivityParts {
    fn status_text(&self, short: bool) -> String {
        let words = if short {
            Cow::Borrowed(self.status.short_words())
        } else {
            self.status.words()
        };
        match self.glyph {
            Some(glyph) if words.is_empty() => glyph.to_owned(),
            Some(glyph) => format!("{glyph} {words}"),
            None => words.into_owned(),
        }
    }

    /// The least width `form` needs at `size`: everything in it whole, except that a long action shrinks to its first
    /// few letters. Measured the way it is drawn, since the status and action are bolder than the rest.
    fn least_width(&self, form: ActivityForm, size: Pixels, window: &Window) -> Pixels {
        let measure = |text: String, weight| terminal_width(window, text.into(), size, weight);
        let strong = gpui::FontWeight::SEMIBOLD;
        let quiet = gpui::FontWeight::NORMAL;
        let mut width = measure(self.status_text(form.short), strong);
        if form.who && !self.who.is_empty() {
            width += measure(self.who.clone(), quiet);
        }
        if let Some(time) = &self.turn {
            width += time.width(size, window);
        }
        if let Some(action) = &self.action {
            let readable = measure("m".to_owned(), strong) * ACTIVITY_ACTION_CHARS;
            width += measure(ACTIVITY_DOT.to_owned(), quiet)
                + measure(action.shown_text(), strong).min(readable);
        }
        if let Some(time) = self.tool.as_ref().filter(|_| form.tool) {
            width += time.width(size, window);
        }
        if !self.tail.is_empty() {
            width += measure(self.tail.clone(), quiet);
        }
        width
    }

    /// The fullest form that fits `room`, giving up the agent's name first, then the status words and then the tool
    /// call's time. Only if even that is too wide does the text get smaller, down to [`TextSize::MIN`].
    ///
    /// The words of an ordinary status stay when the turn's time is unknown: `⠹ · run …` would lead with a stray
    /// separator, and the tool call's time would seem to be the turn's.
    fn fit(&self, room: Pixels, size: Pixels, window: &Window) -> (ActivityForm, Pixels) {
        let short = self.turn.is_some() || self.status.shortens_alone();
        let forms = [
            (false, true, true),
            (false, false, true),
            (short, false, true),
            (short, false, false),
        ]
        .map(|(short, who, tool)| ActivityForm { short, who, tool });
        if let Some(form) = forms
            .into_iter()
            .find(|&form| self.least_width(form, size, window) <= room)
        {
            return (form, size);
        }
        let [.., form] = forms;
        let least = px(f32::from(TextSize::MIN));
        let scale = f32::from(room) / f32::from(self.least_width(form, size, window));
        // Resizing through fractional sizes would keep a glyph atlas entry for each one (R-WNZFC).
        let mut fitted = (size * scale).floor().max(least);
        // Each part's width is rounded up, so the estimate can be a point too large.
        while fitted > least && self.least_width(form, fitted, window) > room {
            fitted -= px(1.);
        }
        (form, fitted)
    }

    fn draw(self, form: ActivityForm) -> gpui::Div {
        let quiet = |text: SharedString| div().flex_none().whitespace_nowrap().child(text);
        let strong = || {
            div()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(tone_color(self.tone))
        };
        div()
            .size_full()
            .flex()
            .flex_row()
            .overflow_hidden()
            .font_family(TERMINAL_FONT)
            .text_color(tone_color(Tone::Dim))
            .child(
                strong()
                    .flex_none()
                    .whitespace_nowrap()
                    .child(self.status_text(form.short)),
            )
            .when(form.who && !self.who.is_empty(), |line| {
                line.child(quiet(self.who.clone().into()))
            })
            .children(self.turn.map(|time| time.draw(TURN_TIME_ID, "Turn")))
            .when_some(self.action, |line, action| {
                line.child(quiet(ACTIVITY_DOT.into())).child(
                    strong()
                        .min_w_0()
                        .truncate()
                        .child(action.named_by_parent()),
                )
            })
            .children(
                self.tool
                    .filter(|_| form.tool)
                    .map(|time| time.draw(TOOL_TIME_ID, "Current tool")),
            )
            .when(!self.tail.is_empty(), |line| {
                line.child(quiet(self.tail.into()))
            })
    }
}

/// Fallback if the codec ever refuses a draft without giving its size.
pub(crate) const TOO_LONG_TEXT: &str = "This prompt is too long to send. Shorten it and try again.";

/// A disconnected view keeps the draft and its chips but queues no prompts or commands (R-ATSYP).
/// Both send paths use the same refusal so going live clears it. Some streams wait for a click on
/// Reconnect, while a closed stream offers no button.
pub(crate) const NOT_CONNECTED_TEXT: &str =
    "Not connected, so nothing was sent. Choose Reconnect if shown and retry.";

/// Escape can end the wait even when the agent applied the change. A reader
/// above the newest output needs to know where to look without losing their place.
pub(crate) const SETTING_UNCONFIRMED_TEXT: &str = "The setting change may not have gone through. Check the bottom of the conversation for details.";

/// A prompt refused because the supervisor already holds [`DIRECT_AGENT_MAX_QUEUED_PROMPTS`] for the agent, so it
/// would refuse this one too ([`DirectAgentView::queue_would_refuse`]). A new draft stays in the editor.
/// A prompt held for a clear comes back with this explanation beside its note.
pub(crate) const QUEUE_FULL_TEXT: &str =
    "Too many prompts are waiting. Try again when the agent picks some up.";

/// A prompt refused because the prompts the supervisor holds and this one would take more than
/// [`DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES`], so it would refuse it too. One escape-heavy prompt can do that alone, and
/// a prompt the agent takes at once never waits, hence the advice.
pub(crate) const QUEUE_TOO_LARGE_TEXT: &str =
    "This exceeds the size limit for waiting prompts. Try again when the agent is idle.";

/// Only a message known never to have been sent can go back into the editor automatically.
pub(crate) const UNSENT_TEXT: &str = "This prompt wasn't sent. It's back in the editor.";

/// The note left when the supervisor refused a prompt (the warning in the transcript says why) and the view put it
/// back in the editor ([`HandedBack::Refused`]).
pub(crate) const REFUSED_TEXT: &str = "The host rejected this prompt. It's back in the editor.";

/// The note left when a taken-back prompt went back in the editor and others handed back in the same delivery went
/// to the prompt history, which only the count that follows names. A lone taken-back prompt needs no note: the user
/// asked for it.
pub(crate) const RETRACTED_TEXT: &str = "Removed from the queue and restored to the editor.";

/// A note can outlive the menu or question that took the arrows.
/// Counts name history even without a shortcut. A quoted return needs
/// an explicit location when a competing control hides the shortcut.
/// Count eligible submissions, even if identical neighbors collapse
/// to one step under Up. An editor lead never counts toward history.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum HistoryHint {
    /// The editor can browse these returns now.
    Browse(usize),
    /// A menu or permission request takes priority over the shortcut.
    Location(usize),
    /// No eligible return, or a form or closed run replaces the editor.
    Hidden(usize),
}

/// Said after a put-back prompt's note when more prompts than it came back (`more`): what became of those
/// ([`came_back_text`]). `lead` is why the prompt put back came back, which its note says. When the others came back for
/// another reason the words say which. For mixed reasons, single out possible delivery since sending again risks
/// running the same prompt twice.
///
/// A note that quotes a prompt counts the others before the quote instead ([`before_quote`]).
pub(crate) fn more_unsent_text(lead: HandedBack, more: Counts, hint: HistoryHint) -> String {
    let reason = more.why.filter(|why| *why != lead);
    let words = came_back_text(&format!("{} more", more.count), reason, more, hint);
    format!(" {words}")
}

/// Why a full prompt can't take a recording.
pub(crate) fn slots_full() -> String {
    format!(
        "All {DIRECT_AGENT_MAX_ATTACHMENTS} attachment slots are in use. Remove an attachment first."
    )
}

/// Count the other prompts that came back once the lead prompt or the editor itself is gone.
/// Without the original notice, the count itself has to say why they came back.
/// A form may open or a run may restart while the count stays, so decide whether to offer Up at draw time.
fn others_unsent_text(more: Counts, closed: bool, hint: HistoryHint) -> String {
    let prompts = match more.count {
        1 => "1 prompt".to_owned(),
        count => format!("{count} prompts"),
    };
    let mut words = came_back_text(&prompts, more.why, more, hint);
    if closed && more.files > 0 {
        words.pop();
        words.push_str(&format!(" ({}).", files_text(more.files)));
    }
    words
}

/// Keep the delivery warning even when there is nothing to restore.
fn came_back_text(
    subject: &str,
    reason: Option<HandedBack>,
    more: Counts,
    hint: HistoryHint,
) -> String {
    let (eligible, up) = match hint {
        HistoryHint::Browse(n) => (n, " (Up)"),
        HistoryHint::Location(n) | HistoryHint::Hidden(n) => (n, ""),
    };
    let possible = if more.possible > 0 {
        format!(" ({} possibly delivered)", more.possible)
    } else {
        String::new()
    };
    // Only the delivery outcome applies to the entire group.
    if eligible < more.count {
        let outcome = match reason {
            Some(HandedBack::Possible) => format!("{subject} may have been delivered."),
            Some(why) => {
                let verb = if more.count == 1 { "was" } else { "were" };
                format!("{subject} {verb} {}.", handed_back_text(why))
            }
            None => format!("{subject}{possible} came back."),
        };
        if eligible == 0 {
            return outcome;
        }
        let verb = if eligible == 1 { "is" } else { "are" };
        return format!("{outcome} {eligible} {verb} in prompt history{up}.");
    }
    let reason = match reason {
        Some(why) => format!(", {},", handed_back_text(why)),
        None => possible,
    };
    let place = match (more.why, more.count) {
        (None, _) => "came back to",
        (_, 1) => "is in",
        _ => "are in",
    };
    format!("{subject}{reason} {place} the prompt history{up}.")
}

/// Why a prompt came back, in the words the notes counting prompts in the prompt history use.
fn handed_back_text(why: HandedBack) -> &'static str {
    match why {
        HandedBack::Retracted => "taken back from the queue",
        HandedBack::Refused => "rejected by the host",
        HandedBack::CutOff | HandedBack::SkippedConversation => "never sent",
        HandedBack::Possible => "possibly delivered",
    }
}

/// "1 file" or "N files".
fn files_text(files: usize) -> String {
    if files == 1 {
        "1 file".to_owned()
    } else {
        format!("{files} files")
    }
}

/// The start of the note naming a prompt the user took back from the queue while the editor already held a draft (text,
/// chips or an upload under way), which a restore must never overwrite or join (R-RBT5F): it went to the prompt
/// history instead.
pub(crate) const RETRACTED_NAMED_TEXT: &str = "Taken back from the queue";

/// The start of the note naming a prompt the supervisor refused while the editor already held a new draft: it
/// went to the prompt history instead.
pub(crate) const REFUSED_NAMED_TEXT: &str = "Rejected by the host";

/// Non-delivery is known, but another draft occupies the editor.
pub(crate) const UNSENT_NAMED_TEXT: &str = "This prompt wasn't sent";

/// A missing ID outside the host's record window could already have reached the agent.
pub(crate) const POSSIBLE_TEXT: &str = "This prompt may have reached the agent";

/// Everything a note says before it quotes `prompt`, which came back: the `lead`, how many others (`more`) came back,
/// and which ones Up can recall. Only the closed surface needs the file count here, since it has no reminder row.
///
/// The note is cut to two lines, so a count after the quote would be lost behind a long prompt, and with it that other
/// prompts came back at all (R-A70GF). If only the other prompts carry a risk of duplicate delivery, put that warning
/// first. Otherwise the quoted prompt's own warning can take up both lines in a narrow pane.
///
/// While `closed`, keep the file count but omit both actions until the editor returns.
fn before_quote(
    lead: HandedBack,
    steer: bool,
    prompt: &Handed,
    more: Counts,
    closed: bool,
    history: HistoryHint,
) -> String {
    let words = match lead {
        HandedBack::Retracted => RETRACTED_NAMED_TEXT,
        HandedBack::Refused if steer => "Couldn't join the current turn",
        HandedBack::Refused => REFUSED_NAMED_TEXT,
        HandedBack::CutOff | HandedBack::SkippedConversation => UNSENT_NAMED_TEXT,
        HandedBack::Possible => POSSIBLE_TEXT,
    };
    let others = more.count;
    let files = prompt.1.len() + more.files;
    let noun = if others == 1 { "prompt" } else { "prompts" };
    let opening = match (others, more.possible, lead) {
        (0, _, _) => words.to_owned(),
        (_, 0, _) => format!("{words}, and {others} other {noun} came back"),
        (_, n, HandedBack::Possible) if n == others => {
            format!("{words}, and {others} other {noun} may have too")
        }
        (_, n, HandedBack::Possible) => {
            format!("{words}, and {n} of the {others} other prompts may have too")
        }
        (_, n, _) if n == others => {
            format!("{others} other {noun} may have been delivered. {words}")
        }
        (_, n, _) => format!("{n} of {others} other prompts may have been delivered. {words}"),
    };
    let hint = if closed {
        match files {
            0 => String::new(),
            _ if others == 0 => format!(" ({})", files_text(files)),
            _ => format!(" ({} total)", files_text(files)),
        }
    } else {
        let total = others + 1;
        match history {
            HistoryHint::Hidden(_) => String::new(),
            HistoryHint::Browse(n) if n < total => {
                format!(" ({n} of {total} in history, Up to browse)")
            }
            HistoryHint::Location(n) if n < total => {
                format!(" ({n} of {total} in prompt history)")
            }
            HistoryHint::Browse(_) => " (Up browses history)".to_owned(),
            HistoryHint::Location(_) => " (in prompt history)".to_owned(),
        }
    };
    format!("{opening}{hint}: ")
}

/// Only the quote can be cut short. Keep the action on a line of its own even when there is no quote.
struct RecoveryNote {
    /// A clipped quote cannot reliably fit both the reason and the delivery warning.
    /// This line shares the note's lifetime, including when only the count remains.
    skipped: Option<HostSentence>,
    sentence: HostSentence,
    quoted: bool,
}

const PERMISSION_CHANGED: &str =
    "Permission choices changed. Select a choice again or edit the command.";

/// The missing command or setting can come back after a reconnect. Enter will check again.
pub(super) const PICK_WITHDRAWN_TEXT: &str = "The agent isn't offering that choice right now.";

/// The menu's own hint. The permission menu names its keys in its scrolling note instead (R-P8XKC).
pub(crate) const MENU_HINT_ID: &str = "direct-agent-slash-keys";

/// Only a highlighted row gives Enter and Tab these meanings (R-51AQN).
pub(super) const SLASH_KEYS_TEXT: &str = "Enter runs · Tab completes · Esc closes";

// Keep the reason specific to the attempted action. These notices
// expire with the command, independently of any delivery warning.
const PERMISSION_SEND_WAIT: &str = "Wait for the permission change before sending.";
const PERMISSION_PICK_WAIT: &str = "Wait for the previous permission change.";
const PERMISSION_COMMAND_WAIT: &str = "Wait for the permission change.";

/// Describe the last attempt. A resize can make room before the next key.
const CHOICES_ROOM_TEXT: &str =
    "There wasn't room to show the choices. Make the window taller and try again.";

/// A command refused while the agent is still starting: like a prompt it needs a ready agent, but unlike one it is not
/// queued (R-51AQN), since a setting or a new conversation asked for before the agent was up may no longer be wanted.
pub(crate) const NOT_READY_TEXT: &str =
    "Command not sent. Try again when the agent finishes starting.";

/// A `/clear` pressed before this connection's conversation was on screen ([`DirectAgentView::shown_connection`]). In the
/// past tense, because the conversation usually comes up with the very frame that shows this note, which then stays until
/// the user edits the draft or runs a command, or the agent is gone. Taking it away with that frame would leave nobody
/// able to read it.
pub(crate) const NOT_SHOWN_TEXT: &str =
    "Command not sent. The conversation was not on screen yet. Try again.";

/// A kept draft can predate the attachment limit. Name the count so the user knows shortening the text won't help.
pub(crate) fn too_many_files_text() -> String {
    format!("At most {DIRECT_AGENT_MAX_ATTACHMENTS} files per prompt. Remove extra files.")
}

/// A prompt or form answer can include text supplied by the agent. Check the same lines as the
/// copy draws so a line break or tab used for layout doesn't count as a hidden character.
pub(crate) fn needs_disclosure(text: &str) -> bool {
    layout_lines(text)
        .iter()
        .any(|line| farhelm_proto::text::needs_spelling_out(line))
}

/// A draft can include words supplied by the agent. Keep each line in its own bidi isolate,
/// with one layout element for the whole draft since an edit can split or move any line.
pub(crate) fn draft_body(id: impl Into<ElementId>, text: &str) -> HostSentence {
    let mut body = HostSentence::new(id);
    for (index, line) in layout_lines(text).into_iter().enumerate() {
        if index != 0 {
            body = body.text("\n");
        }
        body = body.host(&HostText::from_host(line));
    }
    body
}

/// The closed transcript and the recovery card both offer the draft the session kept.
/// The editor may have been showing a history entry when the agent exited, and on the
/// card there is no editor at all. Copy the original text, including tabs and hidden
/// characters. Only the read-only display and its accessible name use the escaped spelling.
pub(crate) fn ended_draft(session: &str, on_dark: bool, cx: &App) -> Option<AnyElement> {
    let text = drafts::prompt_text(session, cx)?;
    let body = draft_body("ended-draft-text", text);
    let hidden = needs_disclosure(text);
    let draft = crate::components::ScrollBox::new(
        "ended-draft",
        HostSentence::name_for_all("Unsent draft", &[body.accessible_name()]),
        HoverHelp::tooltip(if hidden {
            "Your unsent draft. Hidden characters are spelled out."
        } else {
            "Your unsent draft"
        }),
        Role::Region,
        body.named_by_parent(),
    )
    .on_dark(on_dark)
    .max_height(px(96.));
    let copy = crate::components::copy_button(
        "copy-ended-draft",
        "Copy draft",
        HoverHelp::tooltip(if hidden {
            "Copy the full draft text, including hidden characters"
        } else {
            "Copy the full draft text"
        }),
        text.to_owned(),
    )
    .on_dark(on_dark)
    .compact();
    Some(
        div()
            .flex()
            .flex_none()
            .items_center()
            .w_full()
            .gap(px(6.))
            .px(px(PANE_PADDING))
            .text_left()
            .child(div().flex_1().min_w_0().child(draft))
            .child(copy)
            .into_any_element(),
    )
}

/// The editor's refusal in the app's own words alone, as a host sentence with no host part.
fn refusal_sentence(words: impl Into<SharedString>) -> HostSentence {
    HostSentence::new(REFUSAL_ID).text(words)
}

/// An obstacle explains one attempt at `/clear` (R-QHC43). Readiness, reconnection and the list
/// of offered commands each retire their own static note. A host refusal of
/// `/clear` stays in the transcript and can reach the reconnect note (R-A70GF).
#[derive(PartialEq, Eq)]
enum ClearRefusal {
    Static(&'static str),
    Obstacle {
        obstacle: ClearObstacle,
        request: Option<String>,
    },
}

/// The moment between two turns, when nothing runs or waits although the agent never went idle. The host
/// ends one turn and starts the next in a single step but sends every event of that step on its own, so
/// a viewer can stop to look anywhere in between ([`DirectAgentView::follow_hand_over`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum HandOver {
    None,
    /// The host just listed a waiting message it could not deliver. If the queue empties next, that's
    /// the message being dropped. No turn follows.
    Lost,
    /// A message left for the agent, and the start of its turn is still on its way here.
    Due,
}

/// Why the editor refused the last submission or command, kept as its cause rather than as drawn text so that a later
/// change can tell which refusal it answers: the agent becoming ready (or its run ending) and the app reconnecting
/// retire the fixed notes that asked for exactly that, and a setting the agent advertises later retires the command
/// refusal that said it was missing ([`slash::Refusal::settled`]). The room warning belongs
/// to one draft. Reconnecting hands setting doubts over to the action note (R-A70GF).
/// Every other refusal stays until a prompt sent, a command run or another refusal replaces it.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ViewRefusal {
    /// A fixed sentence, e.g. a disconnected session or a full queue.
    Static(&'static str),
    /// Encoded bytes at submission. The user can keep editing under this refusal.
    TooLong {
        len: usize,
        max: usize,
    },
    /// A value command's refusal (`/model`, `/effort`), which can quote what the user typed.
    Slash(slash::Refusal),
    Permission(HostSentence),
    /// The stream never identifies the action it refused. Repeat its words
    /// while a setting could be involved, without naming a command (R-51AQN).
    Input(HostText),
}

/// An upload and a setting change can finish in either order. Advice
/// belongs to the draft (R-27FD6), independent of the host's answer.
#[derive(Clone, Copy)]
enum VoiceNote {
    Held,
    MissingPreamble,
}

impl VoiceNote {
    /// The next safe action depends on who owns Enter now.
    fn sentence(self, view: &DirectAgentView) -> HostSentence {
        let text = match self {
            Self::MissingPreamble => "Audio attached without a preamble. Finish typing.",
            Self::Held => {
                // An open form owns Enter and Down. A permission request
                // can hide Answer while the same draft stays put (R-YC4WY).
                if view.dock_open() {
                    if view.blocking_question() {
                        "Dictated prompt not sent. Answer the question first."
                    } else if view.transcript.ask().is_some() {
                        "Dictated prompt not sent. Check the permission request."
                    } else {
                        "Dictated prompt not sent. Minimize the question first."
                    }
                } else if view.history.is_some() {
                    "Dictated prompt not sent. Press Down to return to your draft."
                } else if view.blocking_question() && view.transcript.ask().is_some() {
                    "Not sent. Answer the permission request, then the question."
                } else if view.compacting() {
                    // An answer can unblock the agent while Enter still
                    // cannot send the draft, even for a minimized form.
                    if view.blocking_question() {
                        "Dictated prompt not sent. Answer the question first."
                    } else if view.transcript.ask().is_some() {
                        "Dictated prompt not sent. Check the permission request."
                    } else {
                        "Dictated prompt not sent. Wait for compaction to finish, then review your draft."
                    }
                } else if view.blocking_question() {
                    "Dictated prompt not sent. Answer the question, then press Enter."
                } else if view.transcript.ask().is_some() {
                    "Not sent (permission request). Press Enter in the prompt box."
                } else {
                    "Dictated prompt added, not sent. Press Enter to send it."
                }
            }
        };
        HostSentence::new(VOICE_NOTE_ID)
            .text(text)
            .announced(gpui::accesskit::Live::Polite)
    }
}

impl ViewRefusal {
    /// A permission reply can arrive after reconnect. Keep the host and ID
    /// isolated whether the refusal replaces a pending action or a doubt.
    fn permission(failure: crate::operations::SendFailure) -> Self {
        Self::Permission(match failure.duplicate_identity {
            Some(dup) => crate::host_text::duplicate_identity_sentence(REFUSAL_ID, &dup),
            None => HostSentence::new(REFUSAL_ID).host(&failure.words),
        })
    }

    /// Keep the original refusal for settlement. A missing setting can call
    /// for different advice depending on which agent owns the session.
    fn sentence(&self, agent: slash::AgentOrigin) -> HostSentence {
        match self {
            ViewRefusal::Static(words) => refusal_sentence(*words),
            ViewRefusal::TooLong { len, max } => {
                // Round up so even one byte over the limit reads as over it. The shortcut
                // uploads the clipboard, so the user first needs to cut text from the draft.
                let size = len.div_ceil(1024);
                let limit = max / 1024;
                let shortcut = actions::PASTE_VIA_FILE_UPLOAD_SHORTCUT_NAME;
                refusal_sentence(format!(
                    "Exceeded {limit} KiB (~{size} KiB). Cut and paste as a file ({shortcut})."
                ))
            }
            ViewRefusal::Permission(reason) => reason.clone(),
            ViewRefusal::Input(reason) => HostSentence::new(REFUSAL_ID).host(reason),
            ViewRefusal::Slash(
                slash::Refusal::NoOption(slash::Builtin::Model | slash::Builtin::Effort)
                | slash::Refusal::EmptyChoices(slash::Builtin::Model | slash::Builtin::Effort),
            ) if agent.restart_for_settings() => refusal_sentence(RESTART_FOR_SETTINGS),
            ViewRefusal::Slash(refusal) => refusal.sentence(REFUSAL_ID),
        }
    }
}

/// Where to change the model or effort of an agent that can't switch while running. A typed command and the
/// setting's own menu (R-QHC43) have to give the same advice.
pub(super) const RESTART_FOR_SETTINGS: &str =
    "You can't change the model or effort mid-session. Use Restart with… instead.";

/// What a prompt the supervisor holds for the agent says after its text. The supervisor's is the session's only
/// queue (R-ATSYP), so it needs no word saying whose queue it is.
pub(crate) const HELD_SUFFIX: &str = "  queued";

/// A drawer head's hover help (R-4J7VJ: every clickable control says what it does).
pub(crate) const DRAWER_HELP: &str = "Show or hide details";

/// Completion alone doesn't tell us whether a command succeeded (R-F20D9).
pub(crate) const EXIT_UNKNOWN_HELP: &str =
    "Show or hide details. The agent didn't report whether the command succeeded.";

/// The hover help of the row a stretch of work folds into.
pub(crate) const WORK_HELP: &str = "Show or hide thoughts and tool calls";

/// The transcript's scroll stop's accessible name.
pub(crate) const TRANSCRIPT_STOP_LABEL: &str = "Transcript";

/// The ids tests and the test bridge find the surface's parts by.
pub(crate) const VIEW_ID: &str = "direct-agent";
pub(crate) const TRANSCRIPT_ID: &str = "direct-agent-transcript";
pub(crate) const ROW_ID: &str = "direct-agent-row";
pub(crate) const DRAWER_ID: &str = "direct-agent-drawer";
pub(crate) const ACTIVITY_LINE_ID: &str = "direct-agent-activity";
const ACTIVITY_WORDS_ID: &str = "direct-agent-activity-words";
/// The undrawn copy of the activity line's status that a screen reader is told of ([`ActivityStatus::announced`]).
pub(crate) const ACTIVITY_SAID_ID: &str = "direct-agent-activity-said";
/// Between the status, with its time, and the current action.
const ACTIVITY_DOT: &str = " · ";
pub(crate) const TURN_TIME_ID: &str = "direct-agent-turn-time";
pub(crate) const TOOL_TIME_ID: &str = "direct-agent-tool-time";
pub(crate) const ASK_BAR_ID: &str = "direct-agent-ask";
pub(crate) const ASK_TITLE_ID: &str = "direct-agent-ask-title";
pub(crate) const ASK_OPTION_ID: &str = "direct-agent-ask-option";
pub(crate) const ASK_OPTIONS_ID: &str = "direct-agent-answers";
pub(crate) const COMPOSER_ID: &str = "direct-agent-composer";
pub(crate) const REPLACE_STATUS_ID: &str = "direct-agent-replace-status";
pub(crate) const REPLACE_CANCEL_ID: &str = "direct-agent-replace-cancel";
pub(crate) const SENDING_ID: &str = "direct-agent-sending";
pub(crate) const HELD_ID: &str = "direct-agent-held";
/// A steer the agent accepted, drawn where it waits but never as queued (R-F20D9).
pub(crate) const ACCEPTED_ID: &str = "direct-agent-accepted";
/// The line under a prompt of the conversation that says what it waits for. The ID of the prompt's row is appended, since
/// several prompts can have a line.
pub(crate) const PICKUP_ID: &str = "direct-agent-pickup";
pub(crate) const TRANSCRIPT_STOP_ID: &str = "direct-agent-transcript-stop";
pub(crate) const SKIPPED_ID: &str = "direct-agent-skipped-conversation";
pub(crate) const SKIPPED_ROW_ID: &str = "direct-agent-skipped-conversation-row";
pub(crate) const NOTE_ID: &str = "direct-agent-note";
pub(crate) const CLEAR_REFUSAL_ID: &str = "direct-agent-clear-refusal";
pub(crate) const NOTE_ROW_ID: &str = "direct-agent-note-row";
pub(crate) const ACTION_NOTE_ROW_ID: &str = "direct-agent-action-note-row";
pub(crate) const ACTION_NOTE_ID: &str = "direct-agent-action-note";
pub(crate) const MISSING_FILES_ROW_ID: &str = "direct-agent-missing-files-row";
pub(crate) const MISSING_FILES_ID: &str = "direct-agent-missing-files";
pub(crate) const REFUSAL_ID: &str = "direct-agent-refusal";
pub(crate) const REFUSAL_ROW_ID: &str = "direct-agent-refusal-row";
pub(crate) const VOICE_NOTE_ID: &str = "direct-agent-voice-note";
pub(crate) const VOICE_NOTE_ROW_ID: &str = "direct-agent-voice-note-row";
pub(crate) const ATTACHMENT_NOTE_ID: &str = "direct-agent-attachment-note";
pub(crate) const ATTACHMENT_NOTE_ROW_ID: &str = "direct-agent-attachment-note-row";
pub(crate) const LATE_PASTE_ID: &str = "direct-agent-late-paste";
pub(crate) const LATE_PASTE_ROW_ID: &str = "direct-agent-late-paste-row";
/// A lock or a change of run overtook a paste (R-5W6NH). The note doesn't say the
/// text is still on the clipboard, since the user may have copied something else meanwhile.
pub(crate) const LATE_PASTE_TEXT: &str = "The agent stopped or the prompt box became read-only before your paste finished. The text wasn't added.";
pub(crate) const STATUS_ID: &str = "direct-agent-status";
pub(crate) const NEW_LINES_ID: &str = "direct-agent-new-lines";
pub(crate) const ENDED_ID: &str = "direct-agent-ended";
pub(crate) const CONNECTING_ID: &str = "direct-agent-connecting";
pub(crate) const ASK_DETAILS_ID: &str = "direct-agent-ask-details";
pub(crate) const ASK_COPY_ID: &str = "direct-agent-ask-copy";
pub(crate) const ASK_KEYS_ID: &str = "direct-agent-ask-keys";
pub(crate) const ASK_BLOCKED_ID: &str = "direct-agent-ask-blocked";
pub(crate) const CHIP_ID: &str = "direct-agent-chip";
pub(crate) const CHIPS_ID: &str = "direct-agent-chips";
pub(crate) const SELECTION_ID: &str = "direct-agent-select";
/// The parts of a work group's heading, each with a suffix and its row.
pub(crate) const WORK_ID: &str = "direct-agent-work";

/// What stands between the parts of a work group's heading ([`Summary::text`]).
const WORK_DOT: &str = " · ";

/// The fewest characters a cut heading keeps of what the group is: enough to tell `Worked for …` from a count.
const WORK_NAME_CHARS: f32 = 8.;

/// A group heading shares its first member's occurrence. A preview toggle shares its drawer's.
/// Keep these controls distinct when a preceding fold moves them to new rows.
pub(super) fn control_id(
    component: &'static str,
    drawer: &super::transcript::DrawerHead,
) -> SharedString {
    use super::transcript::FoldKey;
    let kind = match drawer.key {
        FoldKey::Recording(_) => "recording",
        FoldKey::Group(_) => "group",
        FoldKey::WorkGroup(_) => "work-group",
        FoldKey::Line(_) => "line",
        FoldKey::Full(_) => "body",
        FoldKey::Tool(_) | FoldKey::Thought(_) | FoldKey::Question { .. } => "head",
    };
    match drawer.attachment {
        Some(slot) => format!("{component}-{kind}-{}-{slot}", drawer.occurrence).into(),
        None => format!("{component}-{kind}-{}", drawer.occurrence).into(),
    }
}

/// A line can move when another drawer opens. The preview toggle can move even within its own item.
fn row_id(component: &'static str, row: &Row) -> SharedString {
    match (&row.drawer, row.source) {
        (Some(drawer), _) => control_id(component, drawer),
        (None, Some((item, line))) => match row.attachment {
            Some(slot) => format!("{component}-attachment-{item}-{slot}-{line}").into(),
            None => format!("{component}-text-{item}-{line}").into(),
        },
        (None, None) => format!("{component}-cut").into(),
    }
}

/// How long a permission request must have been on screen before a key or a click answers it (see "Answering by key"
/// in the module docs): long enough that a key or click already on its way as the request arrived, or as it changed,
/// is not taken as an answer, short enough not to slow a user who read it. The request looks unanswerable until it is
/// over (R-N40W8), so a longer guard would also make every new request look slow to become ready.
pub(crate) const ASK_GUARD: Duration = Duration::from_millis(400);

/// The permission bar and form use the same words in the key hint, hover help and spoken names when an approval
/// card holds back an answer (R-N40W8, R-WSGMQ).
pub(crate) const ASK_BLOCKED_TEXT: &str = "Answer the approval above first";

/// How far, in pixels, a press must travel before it is a selection drag. Returning to the anchor cannot restore the click.
const DRAG_SLOP: f32 = 4.;

/// At most this many lines of a call fit above the permission buttons. Short panes can show fewer.
const ASK_DETAIL_LINES: f32 = 12.;

/// Rough height in pixels to leave for fixed-size controls with a request up. Allow ten compact
/// lines for both notes, the refusal previews, the file reminder and the attachment refusal,
/// 27 px for chips and 44 px for the upload strip and slash menu together ([`STRIP_ROOM`]). That
/// leaves about 143 px for the permission buttons, their key hint and the bar's spacing at the narrowest width. The note
/// about a late paste is not counted: it stands beside an open editor only when the text came after a restart, and goes
/// with the next edit, so counting it would cost every short pane rows for a rare moment.
const ASK_CONTROLS: f32 = 354.;

/// The spacing of the activity line and the editor. A short pane gives this space to approvals. The prompt strip gives
/// up its own as well, which its height accounts for ([`prompt_strip::StripFit::height`]).
const TURN_PADDING: f32 = 2. * 6. + prompt_strip::EDITOR_PADDING.0 + prompt_strip::EDITOR_PADDING.1;

/// The most height, in pixels, the upload strip takes below the transcript: about two of its lines, after which it
/// scrolls. It is the one slot the editor's budgets ([`ASK_CONTROLS`], `fit_composer`) keep for the strip and the
/// slash menu together: the menu opens over the strip, so with a request up the transcript and the strip share the
/// menu's least room (R-51AQN) rather than each taking its own. A strip allowed to grow past this slot would take its
/// height from the prompt area, squeezing the editor or the permission buttons out of the pane.
const STRIP_ROOM: f32 = slash::MENU_MIN_ROOM;

/// The surface's inner padding, the terminal pane's.
const PANE_PADDING: f32 = 8.;

pub(super) const SPELLING_ID: &str = "direct-agent-draft-spelling";
/// Two lines at the controls' fixed height, even at maximum terminal zoom.
const SPELLING_ROOM: f32 = 2. * 17.;

/// How far from the bottom a scroll down may stop and still count as reaching the bottom, in pixels: a rounding
/// allowance, not a feature. Following, once set, is cleared by any upward scroll, however small.
const FOLLOW_SLACK: f32 = 2.;

/// Match the terminal's brief indication of a scroll made without hovering over the pane.
const SCROLLBAR_HOLD: Duration = Duration::from_millis(800);

/// Use the same rounding allowance when drawing the jump button and checking the result of layout.
fn scrolled_up(scroll: &ScrollHandle) -> bool {
    let max = f32::from(scroll.max_offset().y);
    max > 0. && f32::from(scroll.offset().y) > -max + FOLLOW_SLACK
}

// ---- The owner -----------------------------------------------------------------------------------------------------

/// Which session's agent the view attaches to, and under which lease: the session view's, shared with its shell tabs'
/// streams.
#[derive(Debug, Clone)]
pub struct DirectAgentTarget {
    /// The session's served id, as the sessions collection keys it.
    pub session: String,
    pub lease: AttachmentLease,
}

/// Opens the view's stream: once as the view is made, and again for each restart after a protocol fault, the last
/// stream closed first. The UI session's [`UiSession::direct_agent_opener`] in the app; a fake in tests.
pub type OpenDirectAgent =
    Box<dyn FnMut(DirectAgentAttach) -> (DirectAgentHandle, DirectAgentEvents)>;

/// Share one lifetime in PromptDrafts. Keep the actions separate from the
/// prompt outbox, which the supervisor tests compile without the GUI transcript.
#[derive(Clone, Default)]
pub(crate) struct SessionOutbox {
    outbox: Rc<RefCell<Outbox<Message>>>,
    recall: Rc<RefCell<Recall>>,
    actions: Rc<RefCell<Actions>>,
}

/// The status travels with the exact text the unavailable card will copy.
/// A draft can have changed since a prompt was put back into the editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Delivery {
    Draft,
    NotSent,
    Uncertain,
}

/// One read-only row. The ID is local to the session. An empty string with
/// files gives the user a count but nothing to put on the clipboard.
pub(crate) struct UnavailableMessage {
    pub(crate) id: String,
    pub(crate) text: String,
    pub(crate) files: usize,
    pub(crate) delivery: Delivery,
    pub(crate) first: bool,
    /// An earlier agent's first message keeps its own delivery status,
    /// even if the current launch has a first message too.
    pub(crate) earlier: bool,
}

/// A put-back note can outlive an edit replacing every word. Only the
/// unchanged payload identifies the draft as that return (R-A70GF).
fn is_returned_draft(outbox: &Outbox<Message>, draft: &PromptDraft) -> bool {
    outbox.entries.iter().any(|entry| {
        entry.payload.place == Some(Place::Editor)
            && entry.known_not_sent()
            && &entry.payload.history_draft() == draft
    })
}

/// Read the same copies that survive a session switch, even if the editor is
/// parked or was never mounted. A launch copy has the user's original spelling.
/// An outbox entry can have a newer answer than the last queue listing.
/// Match those sources by prompt ID only. Two identical sends count twice.
pub(crate) fn unavailable_messages(
    key: &str,
    row: &SessionRow,
    cx: &App,
) -> Vec<UnavailableMessage> {
    let outbox = drafts::existing_outbox(key, cx).map(|session| session.outbox.borrow());
    let mut messages = Vec::new();
    let slot = drafts::last_queue(key, cx);
    let queue = slot.as_ref().map(|slot| slot.borrow());
    let initial_id = outbox.as_ref().map(|outbox| outbox.initial_id());
    let first = queue
        .as_ref()
        .and_then(|queue| queue.initial())
        .filter(|_| drafts::offers_first_message(row));
    if let Some(prompt) = drafts::prompt(key, cx).filter(|prompt| !prompt.is_empty()) {
        let returned = outbox
            .as_ref()
            .is_some_and(|outbox| is_returned_draft(outbox, &prompt));
        messages.push(UnavailableMessage {
            id: "draft".into(),
            text: prompt.draft.text,
            files: prompt.attachments.len(),
            delivery: if returned {
                Delivery::NotSent
            } else {
                Delivery::Draft
            },
            first: false,
            earlier: false,
        });
    }

    let mut seen = HashSet::new();
    if let Some((text, not_sent)) = first {
        if let Some(id) = initial_id.as_deref() {
            seen.insert(id);
        }
        messages.push(UnavailableMessage {
            id: "first".into(),
            text: text.to_owned(),
            files: 0,
            delivery: if not_sent {
                Delivery::NotSent
            } else {
                Delivery::Uncertain
            },
            first: true,
            earlier: false,
        });
    }
    if let Some(queue) = &queue {
        for (index, copy) in queue.earlier.iter().enumerate() {
            messages.push(UnavailableMessage {
                id: format!("earlier-{index}"),
                text: copy.text.clone(),
                files: 0,
                delivery: if copy.not_sent {
                    Delivery::NotSent
                } else {
                    Delivery::Uncertain
                },
                first: true,
                earlier: true,
            });
        }
    }
    if let Some(outbox) = &outbox {
        for entry in &outbox.entries {
            // Once a return lands in the editor, only its current draft belongs here.
            if !entry.needs_local_copy()
                || !seen.insert(entry.id.as_str())
                || entry.payload.place == Some(Place::Editor)
            {
                continue;
            }
            messages.push(UnavailableMessage {
                id: format!("prompt-{}", entry.id),
                text: entry.payload.text.clone(),
                files: entry.payload.attachments.len(),
                delivery: if entry.known_not_sent() {
                    Delivery::NotSent
                } else {
                    Delivery::Uncertain
                },
                first: false,
                earlier: false,
            });
        }
    }
    if drafts::offers_queue(row)
        && let Some(queue) = &queue
    {
        for prompt in &queue.messages {
            if seen.insert(prompt.prompt_id.as_str()) {
                messages.push(UnavailableMessage {
                    id: format!("prompt-{}", prompt.prompt_id),
                    text: prompt.text.clone(),
                    files: prompt.attachments.len(),
                    delivery: Delivery::Uncertain,
                    first: false,
                    earlier: false,
                });
            }
        }
    }
    messages
}

impl SessionOutbox {
    /// Detach all clones in the retiring view. Only the messages and their
    /// local chip names can survive into the new snapshot. The answers to
    /// interrupted actions belong to the old agent alone.
    pub(crate) fn replaced(&mut self) {
        let mut outbox = self.outbox.take();
        outbox.replaced();
        *self = Self {
            outbox: Rc::new(RefCell::new(outbox)),
            recall: Rc::new(RefCell::new(self.recall.take())),
            actions: Default::default(),
        };
    }

    /// Takeover can reach a session even while its editor is unmounted.
    pub(crate) fn return_held(&self) -> bool {
        self.outbox.borrow_mut().return_held()
    }

    /// A saved queue entry can leave the queue before the agent accepts it.
    /// Keep the name for a possible refusal without warning about a saved send.
    pub(crate) fn awaits_answer(&self) -> bool {
        self.outbox
            .borrow()
            .entries
            .iter()
            .any(|entry| entry.unsettled())
    }

    /// Seed a batch without mounting an editor after a filter hides this session.
    #[cfg(test)]
    pub(super) fn hold_without_view(&self) {
        let mut outbox = self.outbox.borrow_mut();
        outbox.observe_opening(5);
        assert!(!outbox.send(
            "local".into(),
            Message {
                synthetic: false,
                text: "local".into(),
                attachments: vec![],
                recordings: vec![],
                names: vec![],
                place: None,
            },
            PromptIntent::Default,
            None,
            MidTurnBehavior::Wait
        ));
    }

    /// Exit can race the first draw after a refusal. Leave the return without
    /// an editor or history slot so the desktop tests exercise that gap.
    #[cfg(test)]
    pub(crate) fn refuse_before_draw(&self) {
        let mut outbox = self.outbox.borrow_mut();
        outbox.send(
            "pending".into(),
            Message {
                synthetic: false,
                text: "private return".into(),
                attachments: vec![],
                recordings: vec![],
                names: vec![],
                place: None,
            },
            PromptIntent::Default,
            None,
            MidTurnBehavior::Wait,
        );
        outbox.refused("pending");
    }

    /// Match the launch copy with the same prompt in the queue or outbox,
    /// as the unavailable session's recovery card does.
    pub(crate) fn initial_id(&self) -> String {
        self.outbox.borrow().initial_id()
    }

    /// Count a return while its note names or counts it, even before the first
    /// draw can give it a place. A return put in the editor follows that draft
    /// instead. Retaining a copy for Up alone never protects it (R-WP6AH).
    pub(crate) fn has_recovery(&self, include_files: bool) -> bool {
        self.any_recovery(include_files, |_| true)
    }

    /// Match the same copies Quit and Replace protect, without borrowing their text
    /// beyond the check. Two failed submissions can have identical text.
    pub(crate) fn any_recovery(
        &self,
        include_files: bool,
        mut matches: impl FnMut(&str) -> bool,
    ) -> bool {
        self.outbox.borrow().entries.iter().any(|entry| {
            entry.payload.place != Some(Place::Editor)
                && entry.needs_local_copy()
                && (!entry.payload.text.trim().is_empty()
                    || (include_files && !entry.payload.attachments.is_empty()))
                && matches(&entry.id)
        })
    }

    /// Restart acknowledges the note at admission. The prompt outbox still
    /// needs the replacement's record before it can settle any submissions.
    pub(crate) fn restarting(&self) {
        self.actions.borrow_mut().dismiss();
    }
}

/// A returned message has no place until a draw can inspect the editor. The note
/// over the editor can retire independently of the other messages in history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Editor,
    History,
    Count,
}

/// What the user actually submitted, before the host drops display-only fields.
/// While a return awaits a draw, `place` stays unset and this is still the only copy.
#[derive(Clone)]
pub(crate) struct Message {
    /// Taking an agent's prompt back from the queue must preserve its source on recall.
    synthetic: bool,
    text: String,
    /// The host paths it was sent with, which go back into the editor as chips if it is handed back.
    attachments: Vec<String>,
    /// Ranges in the text sent.
    recordings: Vec<PromptRecording>,
    /// The name each of those chips showed, in the same order. The wire omits chip labels, and an upload's host
    /// name can differ from the file the user offered (the supervisor makes it shell-safe and picks a free name,
    /// R-YWXPG), so a chip handed back keeps the name the user saw only because the view kept it here.
    names: Vec<HostText>,
    place: Option<Place>,
}

impl Message {
    /// Restore a submitted message with its literal meaning. Escaping the first word
    /// can change byte offsets even when the instruction itself is untouched.
    fn history_draft(&self) -> PromptDraft {
        let (text, attachments) = self.handed();
        let draft = slash::message(&text);
        let mut recordings = self.recordings.clone();
        follow_instructions(&mut recordings, &text, &draft.text);
        PromptDraft {
            synthetic: self.synthetic,
            draft,
            attachments,
            recordings,
        }
    }

    /// Keep only the part of a message the action note will quote once the
    /// outbox releases the submission. Escape it at display time like any other host text.
    fn label(&self) -> PromptLabel {
        prompt_label(&self.text, self.names.iter().cloned())
    }

    /// Keep paths and chip labels together when quoting a message or restoring the editor.
    fn handed(&self) -> Handed {
        debug_assert_eq!(self.names.len(), self.attachments.len());
        (
            self.text.clone(),
            self.names
                .iter()
                .cloned()
                .zip(self.attachments.iter().cloned())
                .collect(),
        )
    }
}

/// Metadata for the current host history, independent of delivery. Keeping this beside
/// the outbox lets a remounted view recover chip names without keeping a send pending.
/// No entry here gives a prompt a place under Up. The host supplies that place.
#[derive(Default)]
struct Recall {
    copies: HashMap<String, Message>,
    /// A save can beat the first echo, and a dispatch removes the queue row
    /// before adding its echo. Only a complete catch-up can end either gap by absence.
    awaiting_echo: HashSet<String>,
    missing: HashSet<String>,
    dismissed: HashSet<String>,
}

impl Recall {
    /// Prefer the live submission while it exists. Without an ID a replay owns
    /// only its wire fields, even if all the text and paths happen to match.
    fn local<'a>(&'a self, id: &str, outbox: &'a Outbox<Message>) -> Option<&'a Message> {
        outbox
            .entries
            .iter()
            .find(|entry| entry.id == id)
            .map(|entry| &entry.payload)
            .or_else(|| self.copies.get(id))
    }

    /// The host's text and ordered paths win whenever present. Only a nonzero
    /// missing count permits substituting paths. Omitted text alone never means
    /// the user submitted a file-only message.
    fn message(&self, prompt: RecallPrompt<'_>, outbox: &Outbox<Message>) -> Option<Message> {
        let local = prompt.id.and_then(|id| self.local(id, outbox));
        let text = prompt
            .text
            .or_else(|| local.map(|copy| copy.text.as_str()))?;
        let attachments = if prompt.missing_files == 0 {
            prompt.attachments
        } else {
            &local
                .filter(|copy| copy.attachments.len() == usize::from(prompt.missing_files))?
                .attachments
        };
        let matching = local.filter(|copy| copy.attachments == attachments);
        let names = matching.map_or_else(
            || {
                attachments
                    .iter()
                    .map(|path| HostText::from_host(chip_name(path)))
                    .collect()
            },
            |copy| copy.names.clone(),
        );
        let mut recordings = prompt.recordings.to_vec();
        if recordings.is_empty()
            && let Some(copy) = matching
        {
            recordings.clone_from(&copy.recordings);
            if copy.text != text {
                forget_instructions(&mut recordings);
            }
        }
        Some(Message {
            synthetic: prompt.synthetic
                || (prompt.text.is_none() && local.is_some_and(|copy| copy.synthetic)),
            text: text.to_owned(),
            attachments: attachments.to_vec(),
            recordings,
            names,
            place: None,
        })
    }

    /// Preserve the bits the next representation can lack. The queue and echo
    /// carry recordings but no chip labels. The undelivered list carries neither.
    fn observe(&mut self, prompt: RecallPrompt<'_>, outbox: &Outbox<Message>, queued: bool) {
        let Some(id) = prompt.id else { return };
        if !queued {
            self.awaiting_echo.remove(id);
        }
        // A plain row from another viewer needs no second copy. Keep its
        // recording metadata when present, since the list doesn't carry it.
        if prompt.recordings.is_empty() && self.local(id, outbox).is_none() {
            return;
        }
        if let Some(message) = self.message(prompt, outbox) {
            self.copies.insert(id.to_owned(), message);
            if queued {
                self.awaiting_echo.insert(id.to_owned());
            }
        } else {
            self.copies.remove(id);
        }
    }

    /// A trim can expose a list entry previously hidden by an echo. Recompute
    /// omissions at the same boundaries that replace or shrink either source.
    fn reconcile(&mut self, transcript: &Transcript, outbox: &Outbox<Message>, snapshot: bool) {
        if snapshot {
            self.awaiting_echo.clear();
            for queued in transcript.listed() {
                self.observe(queued.into(), outbox, true);
            }
        }
        let mut present = HashSet::new();
        self.missing.clear();
        for prompt in transcript.recall_prompts() {
            let Some(id) = prompt.id else { continue };
            present.insert(id);
            self.observe(prompt, outbox, false);
            if prompt.text.is_none()
                && !self.copies.contains_key(id)
                && (prompt.missing_files != 0 || !prompt.attachments.is_empty())
            {
                self.missing.insert(id.to_owned());
            }
        }
        self.copies
            .retain(|id, _| present.contains(id.as_str()) || self.awaiting_echo.contains(id));
        self.dismissed.retain(|id| {
            transcript
                .undelivered()
                .iter()
                .any(|item| item.prompt_id == *id)
        });
    }

    /// A refusal or confirmed retraction hands control back to the ordinary
    /// outbox. Its copy, if any, follows the returned-message rules from here.
    fn forget(&mut self, id: &str) {
        self.copies.remove(id);
        self.awaiting_echo.remove(id);
    }
}

/// A prompt handed back to the user (R-A70GF, R-ATSYP): its text, and its attachments as the chips they would go back
/// into the editor as, each a name and a host path. A prompt this view sent keeps the names its chips showed
/// ([`Message::handed`]). Use the last path component only when the matching submission has no chip name (R-A70GF).
/// The original message carries its recordings separately from the quote.
type Handed = (String, Vec<(HostText, String)>);

/// The prompts handed back beside another one, which did not go into the editor, as the note counts them
/// ([`more_unsent_text`], [`before_quote`]). History keeps their files too.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Counts {
    /// How many there are.
    pub(crate) count: usize,
    /// Why they came back, when they all came back for the same reason; `None` for mixed reasons (or none at all).
    pub(crate) why: Option<HandedBack>,
    /// How many might have reached the agent. Mixed reasons leave `why` empty but still need a warning.
    pub(crate) possible: usize,
    /// Closed surfaces still count the original attachments.
    pub(crate) files: usize,
}

impl Counts {
    /// Count a returned prompt and its files, preserving the risk of duplicate delivery.
    fn add(&mut self, why: HandedBack, files: usize) {
        if self.count == 0 {
            self.why = Some(why);
        } else if self.why != Some(why) {
            self.why = None;
        }
        self.count += 1;
        self.possible += usize::from(why == HandedBack::Possible);
        self.files += files;
    }
}

/// Only the last message in a catch-up makes this record authoritative. Never
/// combine parts from different checkpoints or two attachments.
#[derive(Default)]
struct CatchUp {
    /// Keep the origin from the same snapshot as the record that settles held sends.
    unexpected_reset: bool,
    stamp: Option<(String, u64)>,
    record: Vec<PromptEntry>,
    undelivered: Vec<UndeliveredPrompt>,
}

/// Identify the clear whose prompts the app must hold. Only after the switch can
/// the host queue them for the new conversation, even if setup continues (R-BWGME).
fn opening(pending: Option<&PendingChange>) -> Option<u64> {
    pending
        .filter(|p| matches!(p.kind, PendingKind::Clear { named: false, .. }))
        .map(|p| p.id)
}

/// What one frame showed that Escape, Ctrl+C or Stop turn can act on. A press goes by the frame on screen, never by the
/// state it finds, so each names what it is aimed at and nothing newer is stopped in its place (R-HCKBW, R-TS3VJ).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Stoppable {
    /// A form open in the editor's place, which Escape puts away.
    form: bool,
    /// Even minimized, a blocking form rules out Ctrl+C. Its withdrawal must reach the screen
    /// before the same turn becomes a target again (R-DBDAA, R-TS3VJ).
    blocking_question: bool,
    /// The user's own newest prompt still on its way, by the ID it was sent with. It is newer than every held one.
    sending: Option<String>,
    /// The newest prompt the supervisor holds. This stop can only take it back.
    held: Option<String>,
    /// The prompt whose turn is still unconfirmed ([`DirectAgentView::starting`]).
    starting: Option<String>,
    /// The open turn's number.
    turn: Option<u64>,
    /// Compaction has no ordinary prompt or turn number.
    compact: Option<String>,
    /// The permission request shown with no turn open.
    request: Option<String>,
    /// The unanswered change the activity line named, by its [`PendingChange::id`].
    pending: Option<u64>,
}

impl Stoppable {
    /// Match the activity line. An overlapping turn doesn't make its
    /// number a valid way to stop the compaction the user is watching.
    fn running(&self) -> Option<StopTarget> {
        self.compact
            .as_ref()
            .map(|id| StopTarget::Compact {
                request_id: id.clone(),
            })
            .or_else(|| self.turn.map(|turn| StopTarget::Turn { turn }))
    }
}

/// What the keys meant just before a disconnect. Keep no IDs. A later
/// attachment can reuse them and this evidence is only for feedback.
#[derive(Default, PartialEq)]
struct OfflineStop {
    escape: bool,
    request_only: bool,
    interrupt: bool,
}

impl OfflineStop {
    /// Escape takes back the newest unconfirmed send first. Ctrl+C can still target its turn.
    /// A minimized blocking form instead suppresses Ctrl+C and leaves Escape's turn handling
    /// alone, even alongside a permission request (R-DBDAA).
    fn from_frame(shown: &Stoppable) -> Self {
        let turn = shown.turn.is_some() || shown.starting.is_some() || shown.compact.is_some();
        let interrupt = !shown.blocking_question && turn;
        Self {
            escape: shown.sending.is_none()
                && shown.held.is_none()
                && (turn || shown.request.is_some() || shown.pending.is_some()),
            request_only: !turn && shown.request.is_some(),
            interrupt,
        }
    }
}

#[cfg(test)]
mod offline_stop_tests {
    use super::{OfflineStop, Stoppable};

    /// Losing the connection must not suggest Ctrl+C would stop a blocked turn or demote
    /// Escape to a request-only warning just because Ctrl+C is unavailable.
    #[test]
    fn a_blocking_question_only_suppresses_interrupt() {
        for (turn, starting) in [(Some(1), None), (None, Some("prompt".into()))] {
            let keys = OfflineStop::from_frame(&Stoppable {
                turn,
                starting,
                blocking_question: true,
                request: Some("r1".into()),
                ..Stoppable::default()
            });
            assert!(!keys.interrupt);
            assert!(keys.escape);
            assert!(!keys.request_only);
        }
    }
}

/// Which key asks for a stop ([`DirectAgentView::stop_shown`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StopKey {
    Escape,
    CtrlC,
}

/// A change the supervisor says the agent hasn't answered ([`DirectAgentOutput::PendingChanged`]).
struct Unanswered {
    change: PendingChange,
    /// When this view first heard of it, on the executor's clock.
    since: Instant,
    /// Escape was pressed on a change it can't give up on, so the line names the way out at once.
    pressed: bool,
}

/// Why the agent will take no more prompts in this run, so the editor gives way to a calm line (R-0HQSX). Every place
/// that asks whether a prompt can still reach the agent asks [`DirectAgentView::closed`], so the three cases drop the
/// queue, settle a cut-off prompt, hide the editor and keep focus off it alike.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Closed {
    /// The agent process ended (or was stopped).
    Ended,
    /// The run failed: its start, or a `/clear` it could not set up (`DirectAgentPhase::Failed`).
    Failed,
    /// The protocol session was lost while the process still ran (`DirectAgentPhase::SessionLost`).
    Lost,
}

impl Closed {
    /// Read the current Restart offer when drawing the line or refusing input. The session row can change
    /// independently of the stream that told us the connection was lost.
    fn line(self, exit: Exit) -> &'static str {
        match self {
            Closed::Ended => ENDED_TEXT,
            Closed::Failed => FAILED_TEXT,
            Closed::Lost => match exit {
                Exit::Restart => LOST_RESTART_TEXT,
                Exit::Stop => LOST_REPLACE_TEXT,
            },
        }
    }

    /// The status line already says what happened to the agent. Answer the file offer
    /// separately so the user knows whether an upload started. Setup can fail on `/clear` too.
    fn attachment_refusal(self) -> &'static str {
        match self {
            Self::Ended => "Nothing attached. The agent is no longer running.",
            Self::Failed => "Nothing attached. The agent couldn't start taking prompts.",
            Self::Lost => "Nothing attached. Connection to the agent was lost.",
        }
    }
}

/// The transcript's rows as last laid out, with each row's sentence and link targets, valid while the model's
/// generation is `generation` (see "The row cache" in the module docs).
struct RowCache {
    /// Bound append tracking to the lifetime of items in this layout.
    /// A hidden tab can keep receiving new items without drawing again.
    next_occurrence: u64,
    /// Input still reaches the last frame while corrections update the cache.
    /// Remember their effect on selection until the new listeners take over.
    edits: SelectionEdits,
    /// Addresses the reader exposed with an early click. A view belongs to one session, and
    /// the transcript issues new row identities on replacement and replay. Within a row the
    /// target includes the original cell, span, label and address, even after a line fold.
    revealed: BTreeMap<RowIdentity, Vec<LinkTarget>>,
    /// The tables among `rows`.
    tables: Vec<TableRows>,
    /// The times beside `rows` and the wait lines under its prompts.
    clocks: Clocks,
    /// One row is a delimiter that may still go away ([`super::transcript::Layout::pending`]).
    pending: bool,
    generation: u64,
    rows: Vec<Row>,
    positions: super::transcript::SinceDraw,
    sentences: Vec<RowSentence>,
}

impl RowCache {
    /// A replacement above the menu can change the row number before another
    /// paint supplies fresh hit boxes. Only the same occurrence keeps its commands.
    fn has_menu_target(&self, menu: &WebMenu) -> bool {
        self.rows
            .iter()
            .zip(&self.sentences)
            .any(|(row, sentence)| {
                RowIdentity::of(row) == menu.row && sentence.targets.contains(&menu.target)
            })
    }
}

/// The last row of each prompt in `unread`, which is keyed by the prompt's occurrence, with what it waits for. Lines of
/// the prompt's text, its files and an open recording all carry that occurrence, so the wait goes under all of them.
fn wait_rows(rows: &[Row], unread: &HashMap<u64, &UnreadPrompt>) -> BTreeMap<usize, Wait> {
    let mut waits = BTreeMap::new();
    let mut seen = HashSet::new();
    for (index, row) in rows.iter().enumerate().rev() {
        if seen.len() == unread.len() {
            break;
        }
        if let Some((occurrence, _)) = row.source
            && let Some(prompt) = unread.get(&occurrence)
            && seen.insert(occurrence)
        {
            waits.insert(index, Wait::unread(prompt));
        }
    }
    waits
}

/// A menu belongs to a particular label in this session's live transcript. The row can move,
/// so keep its source identity rather than its old index or a pointer coordinate. Drop the
/// subject with the menu to avoid retaining an address in the view after dismissal.
struct WebMenu {
    window: AnyWindowHandle,
    layer: crate::layers::LayerId,
    row: RowIdentity,
    target: LinkTarget,
    destination: tunnels::Destination,
    _closed: Option<gpui::Subscription>,
}

/// What a row draws and copies, with its links found.
pub(super) struct RowSentence {
    /// Last visible byte measured with this folded title. Survives viewport culling.
    cut: Rc<Cell<Option<usize>>>,
    /// Adaptive column sizing always reads compact cells, even when a label has its own address showing.
    pub(super) has_reveal: bool,
    /// Its texts in reading order, each with how many of the links are in it. Only a table row has more than one.
    pub(super) texts: Vec<(HostSentence, usize)>,
    /// What each link does, numbered through all the texts.
    targets: Vec<LinkTarget>,
}

impl RowSentence {
    fn one((sentence, targets): (HostSentence, Vec<LinkTarget>)) -> Self {
        Self {
            cut: Rc::default(),
            has_reveal: false,
            texts: vec![(sentence, targets.len())],
            targets,
        }
    }

    /// The row as it reads on screen, for a copy. A tab goes between two cells, and nothing stands in for cells the
    /// agent left out. A tab inside a cell is spelled as an escape, so the ones here always separate cells.
    fn shown_text(&self) -> String {
        let texts: Vec<String> = self
            .texts
            .iter()
            .map(|(text, _)| text.shown_text())
            .collect();
        texts.join("\t")
    }
}

impl TableRows {
    /// An update may arrive between drawing the button and copying. Use
    /// the same spelling to check any still-visible confirmation.
    pub(super) fn clipboard_text(&self, sentences: &[RowSentence]) -> String {
        sentences[self.rows.clone()]
            .iter()
            .map(RowSentence::shown_text)
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// Changes since the last draw that an old row listener must respect (R-NZ6AQ).
/// A correction can shift every row after it. A work summary only invalidates
/// ranges that include the heading itself, so a single cutoff wouldn't suffice.
#[derive(Default)]
struct SelectionEdits {
    unchanged_until: usize,
    reworded: Vec<usize>,
}

impl SelectionEdits {
    /// Use the same test for the rows already selected and for the range
    /// a move on the old frame would select next.
    fn permits(&self, range: std::ops::RangeInclusive<usize>) -> bool {
        *range.end() < self.unchanged_until && !self.reworded.iter().any(|i| range.contains(i))
    }
}

/// Whether `before` and `after` are the heading of the same work, as open as it was. What it says changes with every
/// call while the agent works, and the user may be selecting something in that work.
fn only_reworded(before: &Row, after: &Row) -> bool {
    matches!(
        (&before.text, &after.text),
        (RowText::Work(_), RowText::Work(_))
    ) && before.drawer == after.drawer
}

/// What [`DirectAgentView::follow_tail`] decides for a frame.
struct Tail {
    /// Layout and row culling must agree about which end is in view during selection.
    tailing: bool,
    /// The pill's count.
    new_lines: usize,
    /// What to hold in place while reading back or selecting.
    anchor: Option<ReaderAnchor>,
    /// Rows arrived below work the user is reading, where the last frame still showed everything. This is how much had
    /// been appended with them. If they fit in this frame too, the reader has seen them, and if not, they are new.
    unsettled: Option<isize>,
}

/// The reader's first surviving row in the new layout, and its top in the last one.
struct ReaderAnchor {
    row: usize,
    top: Pixels,
    /// For a table's row, the heading's row in the new layout and how much of the view the pinned heading took in the
    /// last one. The row keeps its place under the heading, so one that gets taller moves it down, and so does one that
    /// was too tall to be pinned and now isn't. The other way round it moves up. Without that, a pane that is resized
    /// back and forth would drift by a heading each time.
    heading: Option<(usize, Pixels)>,
}

/// Which rows a frame draws. Only tests have a choice.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(not(test), expect(dead_code, reason = "the app always does the first"))]
pub(super) enum Rendering {
    /// Those in reach, but every one of them for as long as something other than the user's eyes may be reading: a
    /// screen reader, or a driver that looks at the frame's elements.
    #[default]
    InReach,
    /// Every row. What a frame with fewer has to look and act like.
    Whole,
    /// Those in reach for a driver too, which can then compare the two. A screen reader still gets all of them.
    InReachForDriver,
}

/// Reopening the editor invalidates a refusal about the agent's state. It says nothing about a refused batch.
enum AttachmentRefusal {
    Closed,
    Replacing,
    ReadOnlyPaste,
    Limit(String),
}

/// Where a read can still report after the editor is gone. The UI session
/// can reset while the other program is answering a clipboard request.
struct ReplacedPaste {
    owner: gpui::EntityId,
    session: String,
}

/// An ordinary paste whose text may still be on its way. Keep it so the user can be told when the editor turns
/// read-only meanwhile (the module docs, "A paste that comes too late"). Only the newest is kept. Pasting
/// again gives up the older paste's claim to a note. So when the agent closes with two pastes on their way and the newer
/// one brings no text, nothing says that the older one's text was dropped.
struct WaitingPaste {
    target: PasteTarget,
    /// A replacement can retire the view before the clipboard answers. Give
    /// the pending read its own route to the new view's strip then (R-5W6NH).
    replaced: Rc<Cell<Option<ReplacedPaste>>>,
    /// The view has handed the text back, and the editor's own read is the one still waiting. The task watches for that
    /// read's turn ([`DirectAgentView::editor_read_answered`]). `None` while the view's own read waits.
    with_editor: Option<Task<()>>,
    /// The editor turned read-only while the view's own read was waiting and the paste would still have landed,
    /// or the agent had closed already with its editor still on screen until the next frame. What that read brings is not
    /// known yet, so the note waits for it: text gets the note, even if the surface has opened again by then, while
    /// files and images from a read-only editor are refused even if it has reopened.
    cut_off: bool,
    /// The surface went inert after that, which ends every paste ([`DirectAgentView::set_inert`]). Files and images are
    /// then dropped, and the read goes on only to learn whether it was text, which still gets the note.
    text_only: bool,
}

/// Keep only instructions wholly in the unchanged prefix or suffix (R-04EA0). The diff
/// gives the prefix first dibs on repeated bytes. For "read" becoming "rread", it
/// could just as well have given the first 'r' to the suffix. Trust only the part
/// each side would keep under *either* reading. Byte ranges can then move by the
/// length delta without searching for matching words or reviving a lost range.
fn follow_instructions(recordings: &mut [PromptRecording], old: &str, new: &str) {
    if recordings.is_empty() || old == new {
        return;
    }
    let (mut prefix, suffix) = diff_common_lines(old.as_bytes(), new.as_bytes());
    if prefix + suffix == old.len().min(new.len()) {
        let shared = old
            .bytes()
            .rev()
            .zip(new.bytes().rev())
            .take_while(|(a, b)| a == b)
            .count();
        prefix = old.len().min(new.len()) - shared;
    }
    for recording in recordings {
        let Some(range) = &mut recording.instruction else {
            continue;
        };
        if range.end <= prefix {
            continue;
        }
        if range.start >= old.len() - suffix {
            *range = new.len() - (old.len() - range.start)..new.len() - (old.len() - range.end);
        } else {
            recording.instruction = None;
        }
    }
}

/// Append to the active draft, whether in the editor or set aside for a history walk.
/// Only the preamble itself can fold. The separating newline stays ordinary text.
fn append_instruction(draft: &mut Kept, preamble: &str, record: &mut PromptRecording) {
    let mut text = draft.text.clone();
    if !text.is_empty() {
        text.push('\n');
    }
    let start = text.len();
    text.push_str(preamble);
    record.instruction = (!preamble.is_empty()).then_some(start..text.len());
    // Even beside blank lines, a preamble can supply the first word.
    // A dictated /clear must never leave the conversation (R-27FD6).
    if draft.text.trim().is_empty() && !preamble.trim().is_empty() {
        draft.kind = DraftKind::Message;
    } else if text != draft.text {
        draft.kind.edit(&draft.text, &text, None);
    }
    draft.text = text;
    draft.reopen = false;
}

/// Wire indices count all chips. Removing a file shifts any recording after it.
fn remove_recording(recordings: &mut Vec<PromptRecording>, index: usize) {
    recordings.retain_mut(|record| {
        if record.attachment == index {
            return false;
        }
        if record.attachment > index {
            record.attachment -= 1;
        }
        true
    });
}

/// Replacing the draft can leave the chips in place. None of their text belongs to the replacement.
fn forget_instructions(recordings: &mut [PromptRecording]) {
    for recording in recordings {
        recording.instruction = None;
    }
}

/// A completed upload on the draft. Its button keeps the same identity when an earlier chip goes away, even if
/// two uploads came back with the same name and path. The kept draft omits the button id (R-F8PMQ).
struct Chip {
    id: usize,
    name: HostText,
    path: String,
}

/// The guard's start, together with the wake-up for its end. They share a cell so that every guard has a wake-up, and
/// one that is cut short takes its own with it. A guard left without one would leave actions dimmed until something else
/// redrew it (R-K1HWE).
struct AskShown {
    /// When the frame was shown, on the executor's clock, which the tests advance.
    at: Instant,
    /// Asks for a draw once [`ASK_GUARD`] has passed (R-2HHWP). Both the bar and the form check the clock at input,
    /// so a late wake-up only leaves the dimmed look up a little longer.
    _redraw: ticker::Deadline,
}

/// A permission or form must have been on screen long enough to answer (R-K1HWE).
/// The cell exists from draw until disarm, but only presentation fills it. A cover can arrive between the two.
#[derive(Default)]
struct AnswerGuard {
    cell: Option<Rc<OnceCell<AskShown>>>,
}

impl AnswerGuard {
    /// An unchanged draw keeps the original presentation and deadline.
    fn arm(&mut self, window: &Window, cx: &Context<DirectAgentView>) {
        self.arm_with(window, cx, |_, _| {});
    }

    /// Run the form's tab reveal only if this presentation still counts. The callback holds a weak reference so
    /// disarming before presentation cancels both the reveal and the pending start of the guard.
    fn arm_with(
        &mut self,
        window: &Window,
        cx: &Context<DirectAgentView>,
        on_shown: impl FnOnce(&DirectAgentView, &mut Window) + 'static,
    ) {
        if self.cell.is_some() {
            return;
        }
        let pending = Rc::downgrade(self.cell.insert(Rc::default()));
        let view = cx.weak_entity();
        crate::prompt::when_shown(window, move |window, cx| {
            let (Some(cell), Some(current)) = (pending.upgrade(), view.upgrade()) else {
                return;
            };
            // Read the clock first. Otherwise the deadline could redraw just before the guard expires and leave
            // the buttons dimmed until the next input.
            cell.get_or_init(|| AskShown {
                at: cx.background_executor().now(),
                _redraw: ticker::after(ASK_GUARD, cx, move |cx| {
                    let _ = view.update(cx, |_, cx| cx.notify());
                }),
            });
            on_shown(current.read(cx), window);
        });
    }

    /// Return whether a pending presentation or a running guard belonged to the old drawing.
    fn disarm(&mut self) -> bool {
        self.cell.take().is_some()
    }

    /// Escape can refuse a question as soon as it appears. Only an answer has to wait out the guard.
    fn shown(&self) -> Option<&AskShown> {
        self.cell.as_ref().and_then(|cell| cell.get())
    }

    /// Input checks the clock itself even if the redraw hasn't run yet.
    fn elapsed(&self, cx: &App) -> bool {
        self.shown().is_some_and(|shown| {
            cx.background_executor()
                .now()
                .saturating_duration_since(shown.at)
                >= ASK_GUARD
        })
    }
}

/// The action and ordered choices a key or click would answer. The guard starts over when these, the request ID or
/// the connection change (R-N40W8, R-K1HWE). Request time is display metadata. A reconnect can lose it without
/// changing the question. A new connection gets new buttons and no selection even in that case.
struct RenderedAsk {
    /// The view's [`DirectAgentView::connection`] this request came from. Request and option IDs are only unique
    /// within one connection's state: after a recovery the supervisor can give a different request the same IDs.
    connection: u64,
    /// Keys and clicks answer from this record. The bar draws the buttons and hints from the waiting request,
    /// so both must agree on the whole action and ordered options.
    request: PermissionRequest,
    /// This drawing's number, unique in the view, which each option button's click carries. A click handled after the
    /// bar was rebuilt names an older drawing and answers nothing, even when the new drawing has an option at the
    /// same place.
    drawing: u64,
    /// A new drawing starts at its own title, even when it replaces a scrolled request.
    details: ScrollHandle,
    /// Copy is a stop of its own, outside both lists (R-7Q1B1). Its text
    /// and warning stay fixed for this drawing, even as the wait ticks.
    copy: FocusHandle,
    copy_text: SharedString,
    copy_hidden: bool,
    /// The answers scroll independently of the details so they remain reachable on small screens.
    options: ScrollHandle,
    /// Only these buttons take plain answer keys. A replacement request must never inherit that focus.
    buttons: Vec<FocusHandle>,
    /// Each option has its own presentation gate. Scrolling a different option into view must not disable
    /// one that remained visible, and a redraw for a key can precede presentation (R-TS3VJ).
    visible: Rc<RefCell<Vec<ActionFrame<bool>>>>,
    /// The primary press that began on a fully shown, eligible button of this drawing. GPUI can
    /// retain its pending click while scrolling, including from a partly clipped button.
    pressed: Option<(usize, Point<Pixels>)>,
    /// Emptying the draft restarts this pause without forgetting which options were in view.
    guard: AnswerGuard,
    /// Clearing a draft restarts the answer guard while the question stays in sight. Keep its presentation
    /// for Escape across that reset, until a cover or a new question invalidates it.
    shown_before_clear: bool,
    /// Whether the editor held a draft ([`DirectAgentView::has_draft`]) when the bar was last drawn. A draw that finds
    /// the draft gone starts the guard again (R-N40W8). [`DirectAgentView::ask_ready`] also asks for it: a key-down draws
    /// a changed window before anything handles it, but a click does not, and one landing in between must wait as well.
    drafted: bool,
    /// Only an arrow can authorize Enter. GPUI reports blur on the next draw, before the next
    /// key-down. Returning with Tab then focuses the button without choosing it again.
    pick: Option<(usize, Subscription)>,
}

impl RenderedAsk {
    /// Direct shortcuts need button focus but no arrow selection.
    fn focused_button(&self, window: &Window) -> Option<usize> {
        self.buttons
            .iter()
            .position(|button| button.is_focused(window))
    }

    /// The user can no longer see the bar or act on it, or is only now getting it back. Forget everything that says
    /// they have seen it: the guard's start, each option's presentation and a press under way. Dropping the guard cell
    /// cancels any pending callback for that drawing. The next uncovered draw starts over
    /// ([`DirectAgentView::ask_bar`]).
    ///
    /// Preserve scroll positions so the user can continue reading, but require a new choice.
    fn disarm(&mut self) {
        self.pick = None;
        self.shown_before_clear = false;
        self.guard.disarm();
        for frame in self.visible.borrow_mut().iter_mut() {
            frame.clear();
        }
        self.pressed = None;
    }

    /// Whether the `index`th button is wholly visible: inside the options' viewport, and inside the part of the window
    /// that holds the app. In a window too narrow for the sidebar and the pane, the pane runs past the window's edge
    /// (R-3WZ1J), and the viewport with it, so an answer the user can't see would pass the first test alone (R-K1HWE).
    ///
    /// Each direct child is one button. GPUI reports unscrolled child bounds, including for a partly clipped row.
    /// Check the live offset too at activation, since a wheel or focus move can precede the redraw.
    fn whole(scroll: &ScrollHandle, index: usize, window: &Window) -> bool {
        let viewport = scroll.bounds();
        // Window::layout_bounds snaps the element offset before applying it. In particular, GPUI
        // rounds the maximum scroll to hundredths of a logical pixel, so on a fractional display
        // the raw offset can leave the last edge nominally outside even when every pixel is drawn.
        // Compare the snapped edges too, since adding logical coordinates can lose precision.
        let offset = window.pixel_snap_point(scroll.offset());
        let snap = |edge| window.pixel_snap(edge);
        let area = linux_title_bar::content_area(window);
        scroll.bounds_for_item(index).is_some_and(|bounds| {
            !bounds.is_empty()
                && [viewport, area].iter().all(|within| {
                    snap(bounds.top() + offset.y) >= snap(within.top())
                        && snap(bounds.bottom() + offset.y) <= snap(within.bottom())
                        && snap(bounds.left() + offset.x) >= snap(within.left())
                        && snap(bounds.right() + offset.x) <= snap(within.right())
                })
        })
    }

    /// Returning to the same offset after a frame clipped a button still requires a new presentation.
    /// The scroll handle holds the final, clamped layout by the time GPUI finishes prepainting the children.
    /// In a frame drawn covered (`uncovered` false) no option counts as seen, however well it fits the viewport.
    fn record_options(
        &self,
        uncovered: bool,
    ) -> impl Fn(Vec<gpui::Bounds<Pixels>>, &mut Window, &mut App) + 'static {
        let visible = self.visible.clone();
        let scroll = self.options.clone();
        move |_, window, _| {
            for (index, frame) in visible.borrow_mut().iter_mut().enumerate() {
                frame.capture(uncovered && Self::whole(&scroll, index, window), (), window);
            }
        }
    }

    /// All answer paths use this check. A reveal leaves the answer selection and the request's guard alone.
    fn presented(&self, index: usize, window: &Window) -> bool {
        Self::whole(&self.options, index, window)
            && self.visible.borrow()[index]
                .current()
                .as_ref()
                .and_then(ShownAction::shown)
                == Some(&true)
    }
}

/// A position in the filtered list can change under a walk. An upload may make a
/// blank draft visible, and a prompt can move from the queue to the transcript.
/// Replays without IDs have only their position to go by.
#[derive(Clone, PartialEq, Eq)]
enum HistorySource {
    Local(usize),
    Prompt(String),
}

/// Adjacent equal choices collapse to one. Keep the winning source with its
/// payload so an upload to a hidden duplicate never changes the editor.
struct HistoryEntry {
    source: Option<HistorySource>,
    payload: PromptDraft,
}

/// Byte ranges and their directions, active first, as the editor takes them back.
type PromptSelections = Vec<(Range<usize>, bool)>;

/// Recall and take-back start after the displayed spelling, which may be longer than the host's.
fn end_caret(text: &str) -> PromptSelections {
    vec![(text.len()..text.len(), false)]
}

/// A walk through the prompt history: the entry shown, and the draft to put back past the newest one.
///
/// While a walk is under way the editor shows an entry, not the user's draft, so the draft set aside here is what the
/// UI session keeps for the session ([`DirectAgentView::keep_draft`], R-F8PMQ). Its chips can still
/// be removed while closed, when the surface shows the kept draft rather than the editor.
///
/// A walk outlives its editor being hidden: an inert surface, and a run that ended, failed or lost its session
/// (R-0HQSX), stop drawing the editor without ending the walk, and nothing ends it while no key can reach the editor.
/// The kept draft stays separate even if an upload for the shown entry finishes in the meantime.
/// An editor drawn again on this view (the surface shown again, a Restart's run that takes prompts) finds the
/// walk where it stood, still showing its entry. That entry may be gone from the history by then (a failed run drops
/// what the host held), so the arrows must still be able to end the walk with no entry left to step to
/// ([`DirectAgentView::browse`]).
struct Browse {
    index: usize,
    shown: Option<HistorySource>,
    /// Keep what Enter means with the text, even when the walk shows identical text.
    draft: PromptDraft,
    /// Only this walk can put the original selections back. A draft saved to history is recalled like any other.
    selections: PromptSelections,
    /// Where the last history step left the caret, until the user moves it.
    recall_caret: Option<usize>,
    /// In attachment order. These ids belong to the view and never enter history.
    chip_ids: Vec<usize>,
}

impl Browse {
    /// Follow the shown entry when the list shifts. If it vanished or never had
    /// an ID, step from its old position. Either arrow on an empty list must
    /// miss so the user can get back to their draft.
    fn step(mut self, older: bool, entries: &[HistoryEntry]) -> Self {
        if self.shown.is_some()
            && let Some(index) = entries.iter().position(|entry| entry.source == self.shown)
        {
            self.index = index;
        }
        let newest = entries.len().saturating_sub(1);
        self.index = if older {
            self.index.min(newest).saturating_sub(1)
        } else {
            self.index + 1
        };
        self
    }

    /// On a miss restore the whole draft without adding it to history or retiring its note.
    fn show(mut self, entries: &[HistoryEntry]) -> (PromptDraft, PromptSelections, Option<Self>) {
        match entries.get(self.index) {
            Some(entry) => {
                self.shown = entry.source.clone();
                let text = &entry.payload.draft.text;
                self.recall_caret = Some(text.len());
                (entry.payload.clone(), end_caret(text), Some(self))
            }
            None => (self.draft, self.selections, None),
        }
    }
}

/// Actions that replace the draft, whether or not the editor was showing a history entry.
/// Only the arrows restore the draft instead (see [`Browse::show`]).
enum HistoryExit {
    /// Kit applied an edit, including Undo or pasting a selection over itself.
    Edit,
    /// Ctrl+C saves the shown entry as well as any set-aside draft.
    Interrupt(Box<PromptDraft>),
    /// The prompt went out, taking the current chips with it.
    Sent,
    /// A dispatched /clear leaves any chips for the next prompt.
    Clear,
    /// A setting or an accepted compaction consumes only the command.
    Setting,
}

impl HistoryExit {
    /// Take the walk once for the action that ended it. Ctrl+C saves the shown
    /// entry first so Up reaches the displaced draft first among kept entries.
    /// Reserve a stable history index even for a draft consisting only of pending uploads.
    /// Until one lands there's nothing for Up to show there (R-1S9PD).
    fn apply(
        self,
        history: &mut Option<Browse>,
        kept: &mut Vec<PromptDraft>,
        outbox: &mut Outbox<Message>,
        slash: &mut Slash,
        pending: bool,
        empty: bool,
    ) -> Option<usize> {
        let walked = history.is_some();
        let retire = match self {
            Self::Interrupt(shown) => {
                kept.push(*shown);
                slash.draft = Kept::default();
                empty || walked
            }
            Self::Sent => {
                slash.draft = Kept::default();
                // The next send retires the note. Returned messages in history must outlive it.
                outbox.entries.retain(|entry| {
                    if entry.returned().is_none() || entry.payload.place.is_none() {
                        return true;
                    }
                    if entry.payload.place != Some(Place::Editor) {
                        let draft = entry.payload.history_draft();
                        if draft.recallable() {
                            kept.push(draft);
                        }
                    }
                    false
                });
                false
            }
            // After /clear any chips belong to the next prompt. A setting keeps them on this one.
            Self::Clear | Self::Setting => {
                slash.draft = Kept::default();
                matches!(self, Self::Clear) || empty || walked
            }
            Self::Edit => empty || walked,
        };
        let mut displaced = None;
        if let Some(walk) = history.take()
            && (!walk.draft.is_empty() || pending)
        {
            displaced = Some(kept.len());
            kept.push(walk.draft);
        }
        if retire {
            put_back_gone(outbox);
        }
        displaced
    }
}

/// Retire only the claim about the editor. The count and lost files can be the only trace
/// of other prompts returned to history alongside this one (R-A70GF).
fn put_back_gone(outbox: &mut Outbox<Message>) {
    if outbox
        .entries
        .iter()
        .any(|entry| entry.payload.place == Some(Place::Editor))
    {
        outbox.entries.retain_mut(|entry| {
            if entry.payload.place == Some(Place::History) {
                entry.payload.place = Some(Place::Count)
            }
            entry.payload.place != Some(Place::Editor)
        });
    }
}

/// Offsets refer to the escaped spelling, never the extra directional marks
/// used for drawing. Logical order also spans unmounted rows and panned cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Boundary {
    row: usize,
    column: usize,
    byte: usize,
}

/// Preserve the original word or line as a unit when the drag reverses.
#[derive(Clone, Copy, Debug)]
struct Selection {
    anchor: Boundary,
    anchor_end: Boundary,
    head: Boundary,
    clicks: usize,
    dragging: bool,
    moved: bool,
}

impl Selection {
    /// A backwards drag still includes the entire word or line first pressed.
    fn ends(self) -> (Boundary, Boundary) {
        (self.anchor.min(self.head), self.anchor_end.max(self.head))
    }

    /// Even a row touched only at its edge must survive until release.
    fn rows(self) -> std::ops::RangeInclusive<usize> {
        let (start, end) = self.ends();
        start.row..=end.row
    }

    /// The same half-open interval drives both the tint and the clipboard.
    /// Intermediate cells include their entire explicit spelling, even offscreen.
    fn part(self, row: usize, column: usize) -> Option<Range<usize>> {
        let (start, end) = self.ends();
        let key = (row, column);
        let first = (start.row, start.column);
        let last = (end.row, end.column);
        if key < first || key > last {
            return None;
        }
        Some(
            (if first == key { start.byte } else { 0 })..if last == key {
                end.byte
            } else {
                usize::MAX
            },
        )
    }

    /// An append can close Markdown syntax or join a combining mark to the
    /// last selected character. Neither is a stable selection just because
    /// the wire operation added bytes. Compare only the affected final row.
    fn preserves_append(
        self,
        before: &Row,
        after: &Row,
        old: &RowSentence,
        new: &RowSentence,
    ) -> bool {
        let (start, end) = self.ends();
        // Plain prose acquires spans as soon as its first Markdown pair
        // closes. A switch to table cells, by contrast, changes the units.
        let prose = |text: &RowText| matches!(text, RowText::Host(_) | RowText::Markdown(_));
        if RowIdentity::of(before) != RowIdentity::of(after)
            || before.block != after.block
            || before.mark != after.mark
            || new.texts.len() <= end.column
            || before.drawer.as_ref().map(|d| d.open) != after.drawer.as_ref().map(|d| d.open)
            || (!(prose(&before.text) && prose(&after.text))
                && std::mem::discriminant(&before.text) != std::mem::discriminant(&after.text))
        {
            return false;
        }
        // Later Markdown can complete a link or add another cell. Only
        // spelling and boundaries through the selected end are relevant.
        let boundary = |s: &str, byte| {
            byte == 0
                || crate::host_text::selection_units(s)
                    .iter()
                    .any(|r| r.end == byte)
        };
        for column in 0..=end.column {
            let a = old.texts[column].0.shown_text();
            let b = new.texts[column].0.shown_text();
            if column < end.column && a != b {
                return false;
            }
            if column == end.column
                && (a.get(..end.byte).is_none()
                    || a.get(..end.byte) != b.get(..end.byte)
                    || !boundary(&b, end.byte))
            {
                return false;
            }
            if start.row == end.row && column == start.column && !boundary(&b, start.byte) {
                return false;
            }
        }
        true
    }

    /// A simple press can still open a disclosure. Even a drag has no
    /// highlight or clipboard effect when it returns to an empty range.
    fn active(self) -> bool {
        let (a, b) = self.ends();
        (self.moved || self.clicks > 1) && a != b
    }
}

/// Prepaint is the first point at which a title knows its exact width.
/// A shrinking cut must also retire selections that merely cross the row.
/// Defer the update until layout finishes and leave any newer gesture alone.
struct TitleSelection {
    view: gpui::WeakEntity<DirectAgentView>,
    cut: Rc<Cell<Option<usize>>>,
    required: usize,
    ends: (Boundary, Boundary),
}

impl TitleSelection {
    fn check(self, cx: &mut App) {
        if self.cut.get().is_some_and(|cut| cut < self.required) {
            cx.defer(move |cx| {
                let _ = self.view.update(cx, |view, cx| {
                    if view.selection.is_some_and(|s| s.ends() == self.ends) {
                        view.selection = None;
                        cx.notify();
                    }
                });
            });
        }
    }
}

/// A second press can select only where the previous press hit the same
/// painted sentence. A new sentence gets a fresh token even for identical text.
struct ClickSeries {
    token: std::rc::Weak<Cell<Option<usize>>>,
    column: usize,
    glyph: Option<std::ops::Range<usize>>,
    at: Point<Pixels>,
}

/// Expand the glyph under the pointer, not the insertion point beside it.
/// Escapes and graphemes are indivisible even when their spelling spans bytes.
fn selection_word(text: &str, units: &[Range<usize>], glyph: Range<usize>) -> Range<usize> {
    let word = |unit: &Range<usize>| {
        !text[unit.clone()]
            .chars()
            .any(|c| c.is_whitespace() || farhelm_grid_model::WORD_SEPARATORS.contains(c))
    };
    let mut range = glyph;
    if !word(&range) {
        return range;
    }
    let i = units.partition_point(|u| u.end <= range.start);
    for unit in units[..i].iter().rev().take_while(|u| word(u)) {
        range.start = unit.start;
    }
    for unit in units.iter().skip(i + 1).take_while(|u| word(u)) {
        range.end = unit.end;
    }
    range
}

/// The prompt editor keeps its Enter and edit subscriptions for as long as it holds the draft.
struct Composer {
    state: TextInputState,
    /// Replace can restore a history walk's draft from an operation notification with no window of its own.
    window: AnyWindowHandle,
    /// None until the first fit. Kit asks for a redraw even if told the same cap again.
    max_rows: Option<usize>,
    /// Whether there's room to keep the menu's minimum height above a permission request.
    room_for_menu: bool,
    /// Whether the draft can keep its position when an approval arrives.
    room_for_padding: bool,
    _events: Subscription,
}

/// A drawn transcript measures the space its shell tabs would get. The set can change between layout and
/// delivery while the transcript stays alive, so the measurement belongs to one uninterrupted showing.
pub(crate) struct PaneMeasured {
    pub(crate) pane: Bounds<Pixels>,
    pub(crate) scale: f32,
    showing: u64,
}

impl gpui::EventEmitter<PaneMeasured> for DirectAgentView {}

/// A directly integrated agent's main surface. See the module docs.
pub struct DirectAgentView {
    /// Fixed for the view's whole lifetime, including reconnects. A replacement gets a new view.
    agent_instance: Option<String>,
    target: DirectAgentTarget,
    hold: Option<NoticeHold>,
    metrics: CellMetrics,
    text_size: TextSize,
    /// Dropped when the session retires, so no stream opens after.
    opener: Option<OpenDirectAgent>,
    /// The current stream's handle; `None` before it opens, after a protocol fault closed it, and once retired.
    handle: Option<DirectAgentHandle>,
    /// The task delivering the current stream's events.
    pump: Option<Task<()>>,
    /// Protocol faults in the current recovery, which pick the restart's rung ([`chrome::fault_restart`]).
    faults: u32,
    /// The pending restart after a protocol fault.
    restart: Option<ticker::Deadline>,
    /// Forgets the fault count once a restart has stayed live for [`chrome::FAULTS_FORGOTTEN_AFTER`].
    forget_faults: Option<ticker::Deadline>,
    stream: StreamState,
    /// The stream's report during automatic recovery (the reconnect card's phase and reason lines).
    recovery: Option<chrome::Recovery>,
    /// The owner's hold covered the card as this recovery began (the terminal's rule: a Restart's own reattach).
    recovery_held: bool,
    /// The stream error once protocol faults ran past the restarts' bound.
    fault: Option<SharedString>,
    /// The current attachment, which input is stamped with.
    attachment: Option<Attachment>,
    /// The current attachment's snapshot has not arrived yet.
    awaiting_snapshot: bool,
    /// A partial record belongs to exactly one attachment.
    catch_up: Option<CatchUp>,
    run: Option<FailedRun>,
    conversation: u64,
    /// The current attachment's replay is over (its marker, or the idle bound).
    caught_up: bool,
    /// The current attachment is live: caught up, with its snapshot applied.
    live: bool,
    transcript: Transcript,
    /// The last complete queue survives a discarded view even after the outbox sees a save.
    waiting: drafts::Waiting,
    /// Shared with any later surface of this same session, even after a Restart.
    outbox: Rc<RefCell<Outbox<Message>>>,
    recall: Rc<RefCell<Recall>>,
    /// An action note outlives this surface but never asks the pane to park it.
    actions: Rc<RefCell<Actions>>,
    /// What each render drew for Escape, Ctrl+C and Stop turn to act on, once that frame is on screen, not merely drawn
    /// (R-TS3VJ, [`Stoppable`]). The same things drawn again keep their snapshot, so streaming output never makes a
    /// press wait for a frame.
    ///
    /// Offered per [`Self::connection`], since turn numbers start again with a Restart and an earlier run's turn 1
    /// would pass for the new one. Cleared whenever the conversation leaves the screen or is covered: out of view
    /// ([`DirectAgentView::tab_hidden`]), inert, cut off from its stream or under the reconnect card. The frame that
    /// uncovers it usually shows the same things, and would otherwise count as on screen before it is.
    escape_frame: ActionFrame<Stoppable, u64>,
    offline_stop: OfflineStop,
    /// A fast reconnect must leave the refusal readable. The next edit,
    /// submission or actual stop retires it independently of the action log.
    offline_warning: Option<StopKey>,
    /// Only the turn and connection affect where Enter goes. A second steer
    /// needn't wait for the first one's sending row to reach the screen.
    prompt_frame: ActionFrame<Option<u64>, u64>,
    queue_focus: FocusHandle,
    /// The question can close elsewhere while its Cancel button here still holds focus.
    replace_cancel_focus: FocusHandle,
    /// The prompt that a press last asked to stop and whose turn hasn't been seen to start, with when it was first
    /// asked. The next press goes on to what else is shown, since the supervisor may have refused the prompt without
    /// the view ever hearing of it (R-A70GF). Its turn takes the time over ([`Self::stopping`]).
    stopped_prompt: Option<(String, Instant)>,
    /// The first Stop for this operation. Its clock can't follow an
    /// overlapping turn or a later operation on the same conversation.
    stopped_compact: Option<(String, Instant)>,
    /// The open turn the user asked to stop, with when they first did (R-ATSYP). The press sets it, whatever the
    /// supervisor makes of the stop, since a stop the agent never gets is exactly what the user has to hear about. It
    /// ends with the turn, and with the attachment: a reattached view shows the turn as running.
    stopping: Option<(u64, Instant)>,
    /// What the supervisor waits for with no turn open, if anything.
    unanswered: Option<Unanswered>,
    /// What the activity line tells the user to press when Escape can't end something.
    exit: Exit,
    /// The executor's clock at this frame, for how long a stop or an unanswered change has lasted.
    drawn_instant: Option<Instant>,
    /// The prompt history walk under way, if any.
    history: Option<Browse>,
    /// The waiting request as the ask bar drew it, which the answer keys and the option buttons act on. Released as
    /// soon as an applied event leaves another request, or none, waiting first ([`Self::release_rendered_ask`]), so a
    /// resolved request's action outlives its resolution nowhere, drawn or not (R-9AFFA).
    rendered_ask: Option<RenderedAsk>,
    /// Resolution releases the request between draws, without a window to
    /// check focus in. Keep only the handle until the next draw (R-40VYY).
    left_ask_copy: Option<FocusHandle>,
    /// Whether an agent approval card was waiting when [`Self::follow_store`] last looked. It only tells a change from
    /// the store's other updates. Whether the bar can be answered is always read from the store
    /// ([`approval_card_open`]), since a key can arrive before this is brought up to date.
    approvals_open: bool,
    /// The authenticated command lane answers separately from the stream.
    /// A replacement snapshot retires the old viewer and its reply.
    permission_request: Option<[u8; 16]>,
    /// Only until the supervisor accepts or refuses this viewer's request.
    compact_request: Option<compact::Submission>,
    /// A viewer-only refusal or a lost answer. Shared outcomes come from the stream.
    compact_refusal: Option<HostText>,
    /// Counts the snapshots this view has applied: the identity of the connection whose state the transcript shows.
    /// An answer may only act on a request drawn from the current one ([`RenderedAsk::connection`]).
    connection: u64,
    /// The [`Self::connection`] whose conversation the latest drawn frame has uncovered, `None` when that frame covers it
    /// or the surface has been hidden since. Drawn is not shown, so this alone lets nothing run: it is what the
    /// shown-frame callback checks before it sets [`Self::shown_connection`] ([`Self::note_conversation`]).
    drawn_connection: Option<u64>,
    /// The last [`Self::connection`] whose conversation has been on screen uncovered, 0 before the first. Farhelm's
    /// `/clear` runs only while this is the current one, since it leaves that conversation for good (R-51AQN). A click
    /// on any row of the slash menu waits for it too ([`Self::conversation_shown`]). Nothing resets it. The count only
    /// goes up, so an older one never matches again.
    shown_connection: u64,
    /// The number the ask bar's next drawing gets ([`RenderedAsk::drawing`]).
    next_ask_drawing: u64,
    /// The uploads a paste or a drop starts, and their strip ([`attachments`]).
    attachments: Entity<Attachments>,
    /// The completed attachments the next prompt carries, in upload order.
    chips: Vec<Chip>,
    /// Indexed into the chips currently in the editor. A walk owns a separate set.
    recordings: Vec<PromptRecording>,
    /// Only an editor loaded with an agent prompt can undo back to one.
    /// Count clears on Kit's current branch. Zero still belongs to the agent.
    agent_clears: Option<usize>,
    /// Never reuse an id in this view. A click from an older frame must still name the upload the button showed.
    next_chip_id: usize,
    /// The newest paste waiting for its clipboard read, an ordinary paste into the editor or a paste via file upload;
    /// each waits for the one before it, as an attached terminal's do.
    paste: Option<Task<()>>,
    /// The newest ordinary paste whose text may still be on its way, to the view or to the editor's own paste.
    waiting_paste: Option<WaitingPaste>,
    /// The window of the newest ordinary paste since the last lock. An operation or agent update has no window, and
    /// only one can say whether the editor still holds focus, or give up what the editor is still reading. Kept apart
    /// from [`Self::waiting_paste`], because the editor can still wait for a paste the view no longer remembers.
    paste_window: Option<AnyWindowHandle>,
    /// The editor lost a pending paste to a lock or a change of run ([`LATE_PASTE_TEXT`]). Apart from
    /// [`Self::attachment_refusal`], because only a later offer or a submission may replace that one (R-1S9PD). Goes
    /// on Restart or the next edit, paste or prompt. Replace can fail before the user sees the note.
    late_paste: bool,
    /// Only the mounted texts keep a layout. Retired rows retain a byte cutoff, never a probe.
    painted_text: RefCell<BTreeMap<usize, Vec<TextProbe>>>,
    series: Option<ClickSeries>,
    /// Outlives a cancelled or empty span until GPUI dispatches the click.
    dragged_text: bool,
    // A changing summary can retire the range before the first move.
    text_press: Option<(Point<Pixels>, Point<Pixels>)>,
    /// Preserve the actual selected end of each crossed folded title. Widening
    /// the pane cannot extend a finished selection beyond what was visible.
    selected_cuts: BTreeMap<usize, usize>,
    /// A drag can reach another painted row after its append arrives but before
    /// the frame changes. Check the final endpoint when refreshing the cache.
    appended_to: HashSet<u64>,
    selection: Option<Selection>,
    /// The transcript's web addresses and file paths, and the hover, press, display and refusal they drive
    /// ([`links`]).
    pub(super) links: TranscriptLinks,
    web_menu: Option<WebMenu>,
    /// Why the view refused /clear or a withdrawn pick. A line of its own,
    /// because a refused command must leave an existing upload warning visible.
    clear_refusal: Option<ClearRefusal>,
    /// Whether the host has said it's starting the next message but not yet that the turn began.
    hand_over: HandOver,
    /// The supervisor refused a `/clear`, which had emptied the editor as it went out. The next draw of the editor
    /// gives the command back ([`Self::put_clear_back`]).
    clear_back: bool,
    /// Keep the draft's meaning locally so a refused `/clear` comes back with the same pick (R-MG4R6).
    clear_kind: DraftKind,
    /// The rows as last laid out, for the model's generation then.
    cache: Option<RowCache>,
    /// Where the rows were in the last frame that placed them, drawn or not. [`Self::follow_tail`] looks up rows here
    /// by the indexes of the positions [`Transcript::mark_drawn`] kept, so both have to be of the same frame.
    geometry: Geometry,
    rendering: Rendering,
    /// How the transcript's tables are laid out and panned.
    tables: Tables,
    /// Draws again once a table that was being panned, or whose pane was being resized, may move its columns.
    table_wake: Option<ticker::Deadline>,
    /// The transcript's width that the tables on screen were laid out for.
    table_room: Pixels,
    /// Where the pointer last was over the transcript, to tell a move from the events GPUI repeats in place.
    pointer: Option<Point<Pixels>>,
    /// The editor's refusal of the last submission or command, drawn in its own row beside the editor as a host
    /// sentence, since a command's refusal can quote what the user typed (R-67S0N). Independent of
    /// [`Self::recovery_note`]: a refusal never takes the place of the note about a prompt that may not have gone, and both
    /// show beside the editor (R-A70GF).
    refusal: Option<ViewRefusal>,
    voice_note: Option<VoiceNote>,
    /// A count refusal stays beside the unsent prompt until a later offer or successful submission supersedes it.
    /// An earlier upload can still be finishing.
    attachment_refusal: Option<AttachmentRefusal>,
    /// The slash-command menu's state besides the draft ([`slash`]).
    slash: Slash,
    settings_menu: settings_menu::Controls,
    /// The permission request this view answered and the supervisor has not resolved yet, by ID. Cleared by that
    /// request's resolution as it is applied, so a new request under the same ID in the same delivery starts
    /// answerable, and at the end of each delivery when the request waiting first has another ID.
    answering: Option<String>,
    /// The form the agent waits on, as this view shows it (`question_dock`).
    dock: Option<question_dock::Dock>,
    /// How many forms this view has shown. The count tells the controls of one from those of the next.
    docks: u64,
    /// The frame of a form that has just gone. If focus was in it, the next form counts as arriving where the user
    /// already was.
    left_dock: Option<FocusHandle>,
    /// When the user last did anything in the editor, which holds a form back that would take its place
    /// ([`question_dock::IDLE_AFTER`]).
    last_editor_activity: Option<Instant>,
    /// The pane's height without any voice status, as last laid out. It caps an open form.
    pane_height: Pixels,
    /// The pane's width as last laid out, which decides the shape of the prompt strip.
    pane_width: Pixels,
    /// The prompt strip's shape in the last frame drawn. The budgets of the editor and of an open form take its height
    /// from here.
    strip_fit: prompt_strip::StripFit,
    /// The pinned subagent rows that had hover help in the last frame, so the first frame without one can end it.
    helped_subagents: Vec<SharedString>,
    /// The request, open form or minimized form's Answer row, whichever is closest above the prompt strip.
    /// Strip help can use the space between them (e.g. attachment chips) but must leave the answers uncovered.
    context_clearance: Option<Rc<crate::components::HelpClearance>>,
    /// Made at the first draw, which has the window a text input needs.
    composer: Option<Composer>,
    /// Previous write access for paste cancellation. Read the live operation for every decision (R-DEXZZ).
    editor_was_locked: bool,
    scroll: ScrollHandle,
    /// The transcript follows its newest rows (see "Following the newest rows" in the module docs).
    following: bool,
    /// How many rows had been appended when the reader last saw the bottom (see [`DirectAgentView::appended`]), for
    /// the new-lines pill. A snapshot rebases it (see [`DirectAgentView::output`]), so it is only ever compared with
    /// the appended count of the same model. Signed, as the appended count is: a snapshot shorter than the rows counted
    /// as new before it (one that hides startup notices, or replaces history whose drawers the reader opened) rebases
    /// it below zero. Clamped there, it shrank the count carried across the snapshot (R-Q76YA).
    seen_end: isize,
    /// The transcript's scroll offset as the last frame left it, after GPUI's clamp and scroll to the bottom, recorded
    /// by a canvas drawn after the transcript: an offset that differs at the next draw is the user's scrolling.
    drawn_offset: Rc<Cell<Pixels>>,
    /// The scrollbar occupies the outer padding, beside the scrollable rows.
    pointer_over: bool,
    /// Replacing the deadline extends the hold through a run of wheel or key events.
    scrollbar_hold: Option<ticker::Deadline>,
    /// The user asked for the newest rows (sent a prompt, pressed the pill): the next draw follows them again, whatever
    /// scrolling it finds.
    jump: bool,
    retired: bool,
    focus: FocusHandle,
    /// The transcript's scroll stop's handle (see "Keyboard scrolling" and "Focus" in the module docs): where focus
    /// that lands on the view's own handle goes while no editor is drawn, so the scroll keys work there at once.
    transcript_stop: FocusHandle,
    /// Forwards focus from the view's handle to the editor, or to the transcript's stop once no editor is drawn.
    focus_in: Option<Subscription>,
    /// Disarms the ask bar when the window goes inactive and redraws it when the window is back. Made at the first
    /// draw, as `focus_in` is, because the constructor has no window.
    activation: Option<Subscription>,
    inert: bool,
    /// Held while the card draws a spinner in an active window. A lasting refusal has none.
    spinner: Option<Spinner>,
    /// The one redraw that can change Reconnect now while the stream is quiet (R-CSP8M).
    reconnect_busy: Option<ticker::Deadline>,
    /// The activity line's animation, held while its dots are drawn moving (see "Motion" in the module docs).
    dots: Option<ticker::Pulsing>,
    card_scroll: ScrollHandle,
    /// Where the missing-file reminder is scrolled to, for when a pane is too short for every name.
    missing_scroll: ScrollHandle,
    /// The most height that reminder may take with no request or form up, measured after each frame
    /// ([`Self::fit_names`]). Zero until the first measurement, which leaves it its one line.
    names_room: Pixels,
    frame: Option<HostColor>,
    /// The session's agent type is an experimental integration (`LaunchHarness::is_experimental`).
    experimental: bool,
    /// The last launch reported for this view's session, shared by the prompt strip and slash commands.
    agent: slash::AgentOrigin,
    /// The session's tunnels, which the terminal set hands its shell tabs, as the agent terminal's are.
    tunnels: Entity<Tunnels>,
    /// One subscription for every age and elapsed count on the surface.
    clock: Option<(Cadence, ticker::Clock)>,
    /// Copy must use the frame's clock even if the next tick falls between drawing and copying.
    drawn_at: SystemTime,
    /// Invalidates a deferred fit even if the same view is back on screen before the callback runs.
    showing: u64,
    _session: [Subscription; 5],
    _store: session::ObservingCurrent,
    _size_steps: Subscription,
    _tunnels: Subscription,
    /// Redraws the bar of a recording kept at this session.
    _kept: Option<Subscription>,
    _attachments: Subscription,
    /// Installed when the editor takes over the kept draft. A recording's instruction needs the window to edit it.
    upload_subscription: Option<Subscription>,
    /// Changes when a recording already sent may no longer submit itself: the view was lost, even for a moment (a
    /// parked set stays live), Replace started, or the user ran `/clear` (R-27FD6). A steer also loses permission when
    /// the target turn or draft changes during upload, even if the editor ends up empty again.
    voice_generation: u64,
    /// Nothing has drawn this view since [`Self::tab_hidden`]. A recording that lands now would go into a draft that the
    /// user can't see, so it waits at its session's bar instead (R-27FD6).
    hidden: bool,
}

impl DirectAgentView {
    /// The surface for `target`, made for `session`, at `metrics`, opening its stream through `open` at once. A view
    /// made for a session that is already retired starts retired and never opens one.
    pub fn new(
        session: &Entity<UiSession>,
        target: DirectAgentTarget,
        metrics: CellMetrics,
        open: OpenDirectAgent,
        cx: &mut Context<Self>,
    ) -> Self {
        let retired = session.read(cx).is_retired();
        let id = cx.entity_id();
        let operations = session.read(cx).operations().clone();
        // A retiring session notifies its observers. One dropped outright never does, hence both.
        let subscriptions = [
            cx.observe(session, |view, session, cx| {
                if session.read(cx).is_retired() {
                    view.retire(cx);
                }
            }),
            cx.observe_release(session, |view, _, cx| view.retire(cx)),
            // This view retires with its UI session. Its operation store outlives every visit to this chat.
            cx.observe(&operations, |view, _, cx| view.replace_changed(cx)),
            replace_yolo::observe(cx, Self::replace_changed),
            cx.on_release(move |view, cx| {
                view.links.owner_released(cx);
                view.attachments
                    .update(cx, |queue, cx| queue.detach_view(id, cx));
            }),
        ];
        let tunnels = Tunnels::for_session(&target.session, cx);
        let tunnel_watch = cx.observe(&tunnels, |_, _, cx| cx.notify());
        let kept_watch = crate::voice::recordings::watch(cx);
        let store = session::observe_current(cx, |view: &mut Self, cx| view.follow_store(cx));
        let size_steps =
            cx.observe_global::<text_size::State>(|view, cx| view.follow_text_size(cx));
        let transfers = session.read(cx).transfers().cloned();
        let links = TranscriptLinks::new(target.session.clone(), transfers, tunnels.clone(), cx);
        // Count uploads even before the editor exists. Only the set knows where to show carried lines once it
        // restores the tab choice, so leave those to `TerminalSet::take_carried` (R-1S9PD).
        let attachments = Attachments::for_target(
            session,
            UploadTarget {
                session: target.session.clone(),
                tab: None,
            },
            StreamKind::DirectAgent,
            false,
            cx,
        );
        // The text size shortcut steps while this surface is open, a session with no shell tab included.
        text_size::enroll(cx.weak_entity(), cx);
        let attachment_watch = cx.observe(&attachments, |_, _, cx| cx.notify());
        let SessionOutbox {
            outbox,
            recall,
            actions,
        } = drafts::outbox(&target.session, cx);
        actions.borrow_mut().remount();
        let mut view = DirectAgentView {
            agent_instance: session::listed_agent(&target.session, cx).flatten(),
            frame: chrome::frame_color(&target.session, cx),
            experimental: is_experimental(&target.session, cx),
            agent: agent_origin(&target.session, cx)
                .unwrap_or_else(|| slash::AgentOrigin::of(None)),
            waiting: drafts::waiting(&target.session, cx),
            outbox,
            recall,
            actions,
            target,
            hold: None,
            metrics,
            text_size: text_size::current(cx),
            opener: (!retired).then_some(open),
            handle: None,
            pump: None,
            faults: 0,
            restart: None,
            forget_faults: None,
            stream: StreamState::Attaching,
            recovery: None,
            recovery_held: false,
            fault: None,
            attachment: None,
            awaiting_snapshot: false,
            catch_up: None,
            conversation: 0,
            run: None,
            caught_up: false,
            live: false,
            transcript: Transcript::default(),
            escape_frame: ActionFrame::default(),
            offline_stop: OfflineStop::default(),
            offline_warning: None,
            prompt_frame: ActionFrame::default(),
            queue_focus: cx.focus_handle().tab_stop(true),
            replace_cancel_focus: cx.focus_handle().tab_stop(true),
            stopped_prompt: None,
            stopped_compact: None,
            stopping: None,
            unanswered: None,
            exit: Exit::Stop,
            drawn_instant: None,
            history: None,
            rendered_ask: None,
            left_ask_copy: None,
            approvals_open: approval_card_open(cx),
            permission_request: None,
            compact_request: None,
            compact_refusal: None,
            connection: 0,
            drawn_connection: None,
            shown_connection: 0,
            next_ask_drawing: 0,
            attachments,
            chips: Vec::new(),
            recordings: Vec::new(),
            agent_clears: None,
            next_chip_id: 0,
            paste: None,
            waiting_paste: None,
            paste_window: None,
            late_paste: false,
            selection: None,
            painted_text: RefCell::default(),
            series: None,
            dragged_text: false,
            text_press: None,
            selected_cuts: BTreeMap::new(),
            appended_to: HashSet::new(),
            web_menu: None,
            links,
            clear_refusal: None,
            hand_over: HandOver::None,
            clear_back: false,
            clear_kind: DraftKind::Typed,
            cache: None,
            geometry: Geometry::default(),
            rendering: Rendering::default(),
            tables: Tables::default(),
            table_wake: None,
            table_room: px(0.),
            pointer: None,
            refusal: None,
            voice_note: None,
            attachment_refusal: None,
            slash: Slash::default(),
            settings_menu: settings_menu::Controls::new(cx),
            answering: None,
            dock: None,
            docks: 0,
            left_dock: None,
            last_editor_activity: None,
            pane_height: px(0.),
            pane_width: px(0.),
            strip_fit: prompt_strip::StripFit::default(),
            helped_subagents: Vec::new(),
            context_clearance: None,
            composer: None,
            editor_was_locked: false,
            scroll: ScrollHandle::new(),
            following: true,
            seen_end: 0,
            drawn_offset: Rc::new(Cell::new(px(0.))),
            pointer_over: false,
            scrollbar_hold: None,
            jump: false,
            retired,
            // No tab stop: see "Focus" in the module docs.
            focus: cx.focus_handle(),
            transcript_stop: cx.focus_handle().tab_stop(true),
            focus_in: None,
            activation: None,
            inert: false,
            spinner: None,
            reconnect_busy: None,
            dots: None,
            card_scroll: ScrollHandle::new(),
            missing_scroll: ScrollHandle::new(),
            names_room: px(0.),
            tunnels,
            clock: None,
            drawn_at: UNIX_EPOCH,
            showing: 0,
            _session: subscriptions,
            _store: store,
            _size_steps: size_steps,
            _tunnels: tunnel_watch,
            _kept: kept_watch,
            _attachments: attachment_watch,
            upload_subscription: None,
            voice_generation: 0,
            hidden: false,
        };
        view.sync_editor_lock(cx);
        view.open(cx);
        view
    }

    // ---- What the session view and the set ask ---------------------------------------------------------------------

    /// Every snapshot must come from this agent, including the first snapshot on a reconnect.
    pub(crate) fn agent_instance(&self) -> Option<&str> {
        self.agent_instance.as_deref()
    }

    /// A replacement shares the session's draft and uploads. Detach this view from the queue before
    /// retiring it, so retirement can't interrupt work the session still owns.
    pub(crate) fn retire_replaced(&mut self, cx: &mut Context<Self>) {
        if !self.retired {
            self.agent_replaced(cx);
            self.retire(cx);
        }
    }

    /// The surface's focus handle, for the focus coordinator, as an attached terminal's is: the session view makes it
    /// home and passes it to [`focus::choose_terminal`]. Focus goes on to the editor, an engaged form or the
    /// transcript of a closed agent. Never focus it any other way.
    pub fn focus_handle(&self) -> &FocusHandle {
        &self.focus
    }

    /// The prompt editor's state while the surface draws the editor: once the first draw made it, and only while the
    /// surface is neither inert nor closed and no form has its place ([`Self::composer`]). `None` otherwise, though the
    /// state itself lives on, keeping the draft (and anything Kit left in it, such as a selection or an input method's
    /// marked text) for the next time the editor is drawn. So nothing read through here can let a hidden editor's
    /// leftovers act: the session shortcuts ask it whether an input method is composing (R-VDCN9), and the copy keys
    /// whether its selection comes first (R-NZ6AQ). Reading marked text takes the window mutably, so the shortcuts take
    /// the state rather than a borrow of this view.
    pub(crate) fn composer_state(&self) -> Option<TextInputState> {
        if self.inert || self.closed().is_some() || self.dock_engaged() {
            return None;
        }
        self.composer
            .as_ref()
            .map(|composer| composer.state.clone())
    }

    /// Hold back this surface's own notices as far as `hold` says, as an attached terminal does
    /// (`AttachedTerminal::hold_notices`): the session view holds them while its own Delete or Restart explains the
    /// outage. `hold` is asked while drawing, so whatever it reads must notify when its answer changes.
    pub fn hold_notices(&mut self, hold: NoticeHold) {
        self.hold = Some(hold);
    }

    /// How much of the notices is held back now.
    fn held(&self, cx: &App) -> Hold {
        self.hold.as_ref().map_or(Hold::Nothing, |hold| hold(cx))
    }

    /// Check again at event delivery. A switch can land after the deferred fit queued the event.
    pub(crate) fn still_shown(&self, measured: &PaneMeasured) -> bool {
        self.showing == measured.showing && !self.hidden && !self.retired
    }

    /// A tab or session switch hides the view until its next draw. The text size shortcut can't infer this
    /// from the stream, which stays live across both kinds of switch.
    pub(crate) fn is_hidden(&self) -> bool {
        self.hidden
    }

    /// The set chose a shell tab or the session pane kept this view across a switch. Withdraw the row probes
    /// until the next draw and disarm dictation. The agent and prompts on their way stay live in the background.
    ///
    /// Drop the clock and animations here, since only a draw settles what this view subscribes to and a hidden view isn't
    /// drawn. They would tick for as long as it stayed hidden. The next draw takes back whichever it needs.
    ///
    /// Disarm the ask bar for the same reason: nothing draws it while hidden, so no draw could notice it is gone, and
    /// its guard would run out off screen (R-K1HWE).
    ///
    /// Forget what Escape was shown too ([`Self::escape_frame`]). A conversation drawn but not shown yet never goes up
    /// either, so it must not count as seen.
    pub(crate) fn tab_hidden(&mut self, cx: &mut Context<Self>) {
        self.hidden = true;
        // The pointer can leave while another tab owns the window's hover events.
        self.pointer_over = false;
        self.update_upload_visibility(cx);
        self.showing = self.showing.wrapping_add(1);
        self.disarm_guards();
        self.drawn_connection = None;
        // Coming back to the tab is not typing in it, so a form found waiting then may open at once.
        self.last_editor_activity = None;
        self.escape_frame.clear();
        self.prompt_frame.clear();
        self.interrupt_voice(Stopped::Switched, cx);
        self.cancel_gesture(cx);
        self.tables.let_go();
        self.table_wake = None;
        self.slash.interrupt(cx);
        self.links.hidden(cx);
        self.painted_text.get_mut().clear();
        self.clock = None;
        self.spinner = None;
        self.reconnect_busy = None;
        self.dots = None;
    }

    /// Leaving via the sidebar hands failures to Downloads even if this chat stays mounted.
    pub(crate) fn leave_session(&mut self, cx: &mut Context<Self>) {
        self.links.leave_session(cx);
    }

    /// Draw the surface dimmed and inert, or stop, as an attached terminal does (`AttachedTerminal::set_inert`, the
    /// unavailable card's veil, R-WHJ9X): it keeps its stream and transcript and goes on drawing what arrives, under
    /// the scrim, but sends nothing, holds no focus and draws no editor, so focus it held goes home through the focus
    /// coordinator. Prompts the supervisor holds go on without it.
    ///
    /// Like an inert terminal, it draws no control under the veil (no `↓ N new lines` pill, so no Tab stop), sets no
    /// key context and hears no keys or actions, and going inert ends whatever the pointer had under way: a row
    /// selection, a link press, a drag of a table's scrollbar, a press on the slash menu, and the link hover with its
    /// destination display and file check (R-CZFGC, R-99F5K).
    pub fn set_inert(&mut self, inert: bool, cx: &mut Context<Self>) {
        if self.inert == inert {
            return;
        }
        self.inert = inert;
        self.update_upload_visibility(cx);
        // Both ways: the veil ends a press under way before the next draw, and lifting it must not leave a guard that
        // ran out underneath, or the first key would answer before the uncovered bar is shown (R-K1HWE).
        self.disarm_guards();
        if inert {
            self.interrupt_voice(Stopped::Disconnected, cx);
            self.escape_frame.clear();
            self.prompt_frame.clear();
            // An inert surface takes no paste, as an inert terminal takes none: a read still in flight goes nowhere.
            // One already with the editor is the editor's to land or drop. One that the closing agent cut off can no
            // longer put anything anywhere, but the user is still owed the note, so only its answer is waited for.
            match &mut self.waiting_paste {
                Some(waiting) if waiting.cut_off => waiting.text_only = true,
                waiting => {
                    self.paste = None;
                    waiting.take_if(|waiting| waiting.with_editor.is_none());
                }
            }
            // Nor keeps a selection, as an inert terminal keeps none: rows selected before the veil are not left
            // highlighted under it.
            self.selection = None;
            // Nor any link gesture, as a terminal drops its own. A press still pending goes because GPUI dispatches
            // input against the last frame drawn, so a release can land before the scrim is, and would open a page or
            // a tunnel. The hover goes so that the next draw closes its display, which would otherwise float above the
            // veil and the card, and withdraws its file check, as when the pointer leaves the link.
            if !self.hidden {
                self.links.covered(cx);
            }
            self.links.went_inert(cx);
            self.pointer_over = false;
            self.scrollbar_hold = None;
            // The scrollbar goes with its drag, so it never reports the release.
            self.tables.let_go();
            self.slash.interrupt(cx);
        } else if self.is_live() {
            self.dispatch_held();
            self.attachments
                .update(cx, |attachments, cx| attachments.live(cx));
        }
        cx.notify();
    }

    /// The identity of the connection whose state the transcript shows, which is the count of snapshots this view has
    /// applied: what a slash-menu frame records, so a click on it acts only on the conversation it was drawn over
    /// ([`Self::click_slash_entry`]).
    pub(super) fn connection(&self) -> u64 {
        self.connection
    }

    /// The missing-file reminder's scroll state, for tests that check what it shows.
    #[cfg(test)]
    pub(super) fn missing_scroll(&self) -> ScrollHandle {
        self.missing_scroll.clone()
    }

    /// The current attachment's stamp, for tests whose premise is that two attachments share one: a stream a protocol
    /// fault restarts numbers its attachments from 1 again ([`Self::connection`] is what tells them apart).
    #[cfg(test)]
    pub(super) fn attachment(&self) -> Option<Attachment> {
        self.attachment
    }

    /// Send a real stop without routing Escape through a slash menu. Layout
    /// fixtures need the refusal alongside the menu's draft and its warnings.
    #[cfg(test)]
    pub(super) fn stop_for_layout(&self) {
        let turn = self.transcript.turn().expect("the fixture has a turn");
        self.send_stop(StopTarget::Turn { turn: turn.turn });
    }

    /// Choose the rows to draw from the next frame on.
    #[cfg(test)]
    pub(super) fn set_rendering(&mut self, rendering: Rendering, cx: &mut Context<Self>) {
        self.rendering = rendering;
        cx.notify();
    }

    /// Where the last frame's rows are, for tests of what is kept from frame to frame.
    #[cfg(test)]
    pub(super) fn geometry(&self) -> &Geometry {
        &self.geometry
    }

    /// Whether the current attachment's snapshot has not arrived yet, for tests that draw a frame in that gap.
    #[cfg(test)]
    pub(super) fn awaiting_snapshot(&self) -> bool {
        self.awaiting_snapshot
    }

    /// Whether a press on the slash menu is on record for its release ([`slash::Slash::pressed`]), for tests whose
    /// premise is that a press survived until the release.
    #[cfg(test)]
    pub(super) fn slash_press_on_record(&self) -> bool {
        self.slash.pressed.is_some()
    }

    /// Whether the open menu's rows as last drawn are the ones on screen, for tests: with this true, a refused press
    /// was refused for what the menu was drawn over, not for rows still to be shown ([`slash::Slash::press`]).
    #[cfg(test)]
    pub(super) fn slash_rows_shown(&self) -> bool {
        self.slash.drawn_rows_shown()
    }

    /// Whether the surface is drawn dimmed under the unavailable card's veil ([`Self::set_inert`]). It then draws no
    /// file status line, so a save that finishes or fails meanwhile has to be reported somewhere else (R-9XT34).
    pub(super) fn is_inert(&self) -> bool {
        self.inert
    }

    /// Whether the surface shows its live attachment's transcript and can send.
    pub fn is_live(&self) -> bool {
        self.live && self.fault.is_none() && !self.retired
    }

    /// Whether the current connection's conversation has been on screen uncovered ([`Self::shown_connection`]). What
    /// Farhelm's `/clear` and every click on the slash menu wait for (R-51AQN).
    fn conversation_shown(&self) -> bool {
        self.shown_connection == self.connection
    }

    /// Whether a frame drawn now shows the live connection's conversation with neither the reconnect card nor the inert
    /// veil over it. Other covers don't count here. A dialog or an approval card belongs to something else on screen and
    /// says nothing about the conversation being a new one, unlike in [`Self::ask_uncovered`], which guards an answer.
    fn conversation_uncovered(&self) -> bool {
        self.is_live() && !self.inert && !self.reconnecting()
    }

    /// Called by every render: note which connection's conversation this frame draws uncovered, and once a frame showing
    /// it has been on screen, record it as seen ([`Self::shown_connection`]).
    ///
    /// The callback looks at the view again instead of trusting the frame it was made for. GPUI runs it before it
    /// redraws a changed window ([`crate::prompt::when_shown`]), so a frame drawn for a key can be replaced by one with
    /// the veil or another connection's transcript, or by another tab, without ever going up (R-TS3VJ). Then nothing is
    /// recorded, and the next uncovered render tries again.
    fn note_conversation(&mut self, keys: OfflineStop, window: &Window, cx: &mut Context<Self>) {
        self.drawn_connection = self.conversation_uncovered().then_some(self.connection);
        if self.drawn_connection.is_none()
            || (self.conversation_shown() && keys == self.offline_stop)
        {
            return;
        }
        let connection = self.connection;
        let view = cx.weak_entity();
        crate::prompt::when_shown(window, move |_, cx| {
            let _ = view.update(cx, |view, _| {
                if view.conversation_uncovered()
                    && view.connection == connection
                    && view.drawn_connection == Some(connection)
                {
                    view.shown_connection = view.connection;
                    // A turn can end after an early draw but before this callback.
                    // Only keep the key meanings if the redraw would agree.
                    let naming = matches!(
                        view.activity_state().status,
                        ActivityStatus::Unconfirmed | ActivityStatus::Opening(_)
                    );
                    if keys == OfflineStop::from_frame(&view.stoppable_drawn(naming)) {
                        view.offline_stop = keys;
                    }
                }
            });
        });
    }

    /// Keep the attachment while it can still settle a submission, even when a
    /// queue listing or an echo has already replaced its sending row. The draft
    /// itself survives on its own (R-CZFGC, R-F8PMQ).
    pub(crate) fn holds_submitted_work(&self) -> bool {
        self.outbox.borrow().entries.iter().any(|entry| {
            entry.unsettled() || (entry.returned().is_some() && entry.payload.place.is_none())
        }) || self.answer_on_its_way()
            || self.compact_request.is_some()
    }

    /// Keep the explanation next to the editor while the user can act on it.
    pub(crate) fn names_unsent_work(&self) -> bool {
        self.outbox
            .borrow()
            .entries
            .iter()
            .any(|entry| entry.returned().is_some() && entry.payload.place != Some(Place::Editor))
    }

    /// Whether a switch must keep the whole terminal set, even outside the recent conversations (R-CZFGC). It holds
    /// submitted work ([`Self::holds_submitted_work`]), or a note names or counts a prompt outside the editor
    /// ([`Self::names_unsent_work`]) and the run can still take prompts.
    ///
    /// The note's lifetime is what decides it. On a run that takes prompts the note stays until the user's next send,
    /// so that send ends the note's claim on the set. A run that cannot take prompts (ended, failed to set up, lost
    /// its protocol session) refuses every send. Its note protects an already parked set until the user returns.
    /// Parking for it on every switch would hold the set and all its streams for as long as the session lists.
    /// If the view itself goes, the outbox reconstructs the note on return. The separate
    /// note about interrupted actions never needs the connection kept alive.
    pub(crate) fn parks_on_switch(&self) -> bool {
        self.holds_submitted_work() || (self.names_unsent_work() && self.closed().is_none())
    }

    /// What the red band says now, if anything: the shared band's words ([`chrome::status_line`]).
    pub fn status_line(&self) -> Option<StatusLine> {
        if self.retired {
            return None;
        }
        chrome::status_line(&self.stream, self.fault.as_ref(), self.attachment.is_some())
    }

    /// Whether the stream is retrying or catching up after a drop or refusal.
    pub fn reconnecting(&self) -> bool {
        self.recovery.is_some() && self.fault.is_none() && !self.retired
    }

    /// Skip the wait on Reconnect now or when the host returns (R-58N4A). The button's busy
    /// state must never suppress the automatic retry.
    pub fn reconnect_now(&mut self, cx: &mut Context<Self>) {
        if !self.reconnecting() {
            return;
        }
        if self.restart.is_some() {
            self.restart_stream(cx);
        } else if let Some(handle) = &self.handle {
            handle.reconnect_now();
        }
    }

    /// The user's Reconnect on the red band, as `AttachedTerminal::reconnect` does: a fresh stream after the stream
    /// error, or take control after a detach or a refusal that waits for it. The fault count starts over either way.
    pub fn reconnect(&mut self, cx: &mut Context<Self>) {
        if self.fault.take().is_some() {
            self.faults = 0;
            self.open(cx);
            cx.notify();
            return;
        }
        let waiting = matches!(
            self.stream,
            StreamState::Detached { .. } | StreamState::Refused { .. }
        );
        if let (Some(handle), true) = (&self.handle, waiting) {
            self.faults = 0;
            self.forget_faults = None;
            handle.take_control();
            cx.notify();
        }
    }

    /// The session's tunnels, which the terminal set shares with its shell tabs.
    pub(crate) fn tunnels(&self) -> &Entity<Tunnels> {
        &self.tunnels
    }

    /// The surface's uploads and their strip, which the terminal set hands the session's carried upload lines to
    /// while this surface is what the pane shows (`TerminalSet::take_carried`).
    pub(crate) fn attachments(&self) -> &Entity<Attachments> {
        &self.attachments
    }

    /// The pill for this session's open tunnels, for the session's top row ([`tunnels::pill`]).
    pub(crate) fn tunnel_pill(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<TunnelPill> {
        tunnels::pill(&self.tunnels, window, cx)
    }

    /// Distinguish identical drafts that Enter should handle differently in gesture tests.
    #[cfg(test)]
    pub(super) fn draft_kind(&self) -> DraftKind {
        self.slash.draft.kind.clone()
    }

    /// The prompts on their way, oldest first, for tests.
    #[cfg(test)]
    pub(crate) fn in_flight(&self) -> Vec<String> {
        self.outbox
            .borrow()
            .entries
            .iter()
            .filter(|e| e.sending())
            .map(|e| e.payload.text.clone())
            .collect()
    }

    /// The IDs the prompts of [`Self::in_flight`] were sent with, in the same order, for tests: what the host's answers
    /// name them by.
    #[cfg(test)]
    pub(crate) fn in_flight_ids(&self) -> Vec<String> {
        self.outbox
            .borrow()
            .entries
            .iter()
            .filter(|e| e.sending())
            .map(|e| e.id.clone())
            .collect()
    }

    /// Current queue estimate, in sending order, for tests.
    #[cfg(test)]
    pub(crate) fn bound_for_queue(&self) -> Vec<bool> {
        self.outbox
            .borrow()
            .entries
            .iter()
            .filter(|e| e.sending())
            .enumerate()
            .map(|(i, e)| !self.takes_at(i, e.intent))
            .collect()
    }

    /// The most recent take-back waiting for confirmation after the queue listing, for tests.
    #[cfg(test)]
    pub(crate) fn retracting(&self) -> Option<String> {
        self.outbox
            .borrow()
            .entries
            .iter()
            .rfind(|e| e.requested() && !e.sending())
            .map(|e| e.id.clone())
    }

    /// What Escape would act on now, for tests: `None` while the latest drawn target is not on screen, otherwise
    /// whether the frame on screen showed a prompt waiting or on its way. Lets a stale-press test assert its premise
    /// that the frame showing the queue was presented, rather than passing through the not-presented case.
    #[cfg(test)]
    pub(crate) fn escape_shows_a_queued_prompt(&self) -> Option<bool> {
        let drawn = self.escape_frame.current();
        drawn
            .as_ref()
            .and_then(ShownAction::shown)
            .map(|shown| shown.held.is_some() || shown.sending.is_some())
    }

    /// The attachments' strip lines, for tests: what a refused or failed upload says.
    #[cfg(test)]
    pub(crate) fn attachment_lines(&self, cx: &App) -> Vec<SharedString> {
        self.attachments.read(cx).lines_shown()
    }

    /// The upload strip's scroll state, for tests: how far it is scrolled and how much it hides.
    #[cfg(test)]
    pub(crate) fn strip_scroll(&self, cx: &App) -> ScrollHandle {
        self.attachments.read(cx).strip_scroll()
    }

    /// The attachment chips' host paths, for tests.
    #[cfg(test)]
    pub(crate) fn chips(&self) -> Vec<String> {
        if self.closed().is_some()
            && let Some(walk) = &self.history
        {
            return walk
                .draft
                .attachments
                .iter()
                .map(|(_, path)| path.clone())
                .collect();
        }
        self.chips.iter().map(|chip| chip.path.clone()).collect()
    }

    /// The prompt history's entries as the editor would show them, oldest first, for tests: what a walk can reach,
    /// without walking it.
    #[cfg(test)]
    pub(crate) fn history(&self, cx: &App) -> Vec<String> {
        self.history_entries(cx)
            .into_iter()
            .map(|entry| entry.payload.draft.text)
            .collect()
    }

    /// The oldest prompt on its way, for tests.
    #[cfg(test)]
    pub(crate) fn sending(&self) -> Option<String> {
        self.outbox
            .borrow()
            .entries
            .iter()
            .find(|e| e.sending())
            .map(|e| e.payload.text.clone())
    }

    /// The prompt editor's text, for tests; `None` before the first draw.
    #[cfg(test)]
    pub(crate) fn draft(&self, cx: &App) -> Option<String> {
        self.composer
            .as_ref()
            .map(|composer| composer.state.text(cx).to_string())
    }

    /// The slash-command menu's pick by row id, for tests: unlike the drawn highlight, it still names a row the agent
    /// has withdrawn, which is what tells an arrow onto a withdrawn row from no pick at all.
    #[cfg(test)]
    pub(crate) fn slash_pick(&self) -> Option<SharedString> {
        self.slash.draft.kind.pick().map(slash::row_id)
    }

    /// Apply one agent output at once, for tests: unlike the fake stream, inside the caller's update, so a test can
    /// change the agent's state and run a frame request's callbacks before any draw, in the order GPUI's frame loop
    /// does.
    #[cfg(test)]
    pub(crate) fn output_now(&mut self, output: DirectAgentOutput, cx: &mut Context<Self>) {
        self.output(output, cx);
        cx.notify();
    }

    /// The row id the open menu's latest shown frame drew highlighted for `draft`, for tests: what tells a pick the
    /// user saw the menu settle on from one an arrow made since.
    #[cfg(test)]
    pub(crate) fn presented_highlight(&self, draft: &str) -> Option<SharedString> {
        self.slash.presented_highlight(draft)
    }

    /// The rows the open menu's latest shown frame for `draft` had wholly in view, for tests: what lets Enter run the
    /// default highlight ([`slash::Slash::target`]); `None` when no frame for that draft has gone up.
    #[cfg(test)]
    pub(crate) fn presented_in_view(&self, draft: &str) -> Option<Vec<SharedString>> {
        self.slash.visible_rows(draft, true)
    }

    /// The rows the open menu's latest drawn frame for `draft` had wholly in view, for tests: the frame a key sees
    /// ([`slash::Slash::target`]); `None` when no frame for that draft has been drawn.
    #[cfg(test)]
    pub(crate) fn drawn_in_view(&self, draft: &str) -> Option<Vec<SharedString>> {
        self.slash.visible_rows(draft, false)
    }

    /// The prompt editor's focus handle. `None` before the first draw.
    pub(crate) fn composer_focus(&self, cx: &App) -> Option<FocusHandle> {
        self.composer
            .as_ref()
            .map(|composer| composer.state.focus_handle(cx))
    }

    /// Whether the transcript follows its newest rows, for tests (see "Following the newest rows").
    #[cfg(test)]
    pub(crate) fn following(&self) -> bool {
        self.following
    }

    /// Whether the view holds an animation, its reconnect card's or its activity line's, for tests: a held one costs
    /// redraws even when nothing on screen would show it.
    #[cfg(test)]
    pub(crate) fn holds_spinner(&self) -> bool {
        self.spinner.is_some() || self.dots.is_some()
    }

    /// Tests distinguish a hidden card that cancelled its redraw from one still waking the view.
    #[cfg(test)]
    pub(super) fn holds_reconnect_deadline(&self) -> bool {
        self.reconnect_busy.is_some()
    }

    /// Whether the slash-command menu is open, for tests.
    #[cfg(test)]
    pub(crate) fn slash_open(&self, window: &Window, cx: &App) -> bool {
        self.slash.is_open(window, cx)
    }

    /// The transcript model, for tests.
    #[cfg(test)]
    pub(crate) fn transcript(&self) -> &Transcript {
        &self.transcript
    }

    /// Leave a read pending on this chat's actual file links, for the parked-chat test.
    #[cfg(test)]
    pub(crate) fn start_test_copy(&self, cx: &mut App) {
        self.links.start_test_copy(cx);
    }

    /// Exercise parking with the transcript's own file status, independent of pointer admission.
    #[cfg(test)]
    pub(crate) fn start_test_save(&self, window: gpui::AnyWindowHandle, cx: &mut App) {
        self.links.start_test_save(window, cx);
    }

    /// A point on the painted link for tests that switch tabs with the mouse button down.
    #[cfg(test)]
    pub(crate) fn link_point(&self, row: usize, link: usize) -> Option<Point<Pixels>> {
        self.links.link_point(row, link)
    }

    /// Whether a link press and a selection drag are pending, respectively. A drag can outlive the link press.
    #[cfg(test)]
    pub(crate) fn pending_gestures(&self) -> (bool, bool) {
        (
            self.links.pressing(),
            self.selection.is_some_and(|selection| selection.dragging),
        )
    }

    /// Tests distinguish keyboard focus (where Tab arrived) from the choice Enter can send.
    #[cfg(test)]
    pub(super) fn rendered_answer_pick(&self) -> Option<usize> {
        self.rendered_ask
            .as_ref()?
            .pick
            .as_ref()
            .map(|(index, _)| *index)
    }

    /// The request the ask bar's drawing holds, for tests: `None` before the bar has drawn one, and from the moment an
    /// applied event leaves another request, or none, waiting first (its own resolution, or a snapshot that omits it
    /// or puts another request first), until the bar draws again.
    #[cfg(test)]
    pub(crate) fn rendered_request(&self) -> Option<&PermissionRequest> {
        self.rendered_ask.as_ref().map(|rendered| &rendered.request)
    }

    /// Whether the waiting request's option at `index` counts as read, for tests: wholly in view, and shown so in an
    /// uncovered frame since the bar was last covered ([`RenderedAsk::presented`]). The guard refuses answers over the
    /// same frames, so no key or click can tell the two apart.
    #[cfg(test)]
    pub(crate) fn option_presented(&self, index: usize, window: &Window) -> bool {
        self.rendered_ask
            .as_ref()
            .is_some_and(|rendered| rendered.presented(index, window))
    }

    /// The transcript's scroll offset, for tests: zero at the top, negative further down.
    #[cfg(test)]
    pub(crate) fn scroll_offset(&self) -> Pixels {
        self.scroll.offset().y
    }

    /// The transcript's scroll extent, for tests: how far down it can scroll.
    #[cfg(test)]
    pub(crate) fn scroll_max(&self) -> Pixels {
        self.scroll.max_offset().y
    }

    /// The part of the window the transcript is seen through, for tests. An optimized build records no debug bounds.
    #[cfg(test)]
    pub(super) fn scroll_view(&self) -> gpui::Bounds<Pixels> {
        self.scroll.bounds()
    }

    /// Exercise the refusal row at large encoded sizes without shaping a multi-megabyte draft.
    #[cfg(test)]
    pub(super) fn show_size_refusal(&mut self, len: usize, max: usize, cx: &mut Context<Self>) {
        self.refusal = Some(ViewRefusal::TooLong { len, max });
        cx.notify();
    }

    /// The text size the surface draws at, for tests.
    #[cfg(test)]
    pub(crate) fn text_size(&self) -> TextSize {
        self.text_size
    }

    /// Dispatching a key in the test window can draw a fresh frame first.
    /// Exercise the same clipboard write while the previous frame is still on screen.
    #[cfg(test)]
    pub(super) fn copy_before_draw(&mut self, cx: &mut Context<Self>) {
        self.copy_selection(cx);
    }

    /// Key dispatch can redraw a dirty test window first. Reach the empty editor's Ctrl+C
    /// handler while it still has the snapshot from before a withdrawal.
    #[cfg(test)]
    pub(super) fn interrupt_before_draw(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.interrupt(window, cx);
    }

    /// Deliver `output` as one batch of the current stream, as the stream's pump does, for a test that must land it in
    /// the same frame as an input event: in the test harness each delivery through the fake stream draws a frame of
    /// its own before the next event can be dispatched.
    #[cfg(test)]
    pub(crate) fn deliver_now(&mut self, output: DirectAgentOutput, cx: &mut Context<Self>) {
        self.deliver_batch_now(vec![output], cx);
    }

    /// Deliver `outputs` as one batch of the current stream, for a test whose premise is that they arrive together:
    /// the batch-end settling then sees only what the whole batch left. The fake stream's pump would batch events
    /// queued before it runs too, but how it splits them is its own business, so a test cannot rest on it.
    #[cfg(test)]
    pub(crate) fn deliver_batch_now(
        &mut self,
        outputs: Vec<DirectAgentOutput>,
        cx: &mut Context<Self>,
    ) {
        self.deliver(outputs.into_iter().map(StreamEvent::Output).collect(), cx);
    }

    // ---- The stream ------------------------------------------------------------------------------------------------

    /// Open the stream through the opener, and deliver its events in bounded turns that yield between them, as an
    /// attached terminal's loop does (at most [`BATCH`] events a turn). Does nothing once retired.
    fn open(&mut self, cx: &mut Context<Self>) {
        let Some(open) = self.opener.as_mut() else {
            return;
        };
        let (handle, mut events) = open(DirectAgentAttach {
            agent_instance: self.agent_instance.clone(),
            session: self.target.session.clone(),
            lease: self.target.lease.clone(),
        });
        self.handle = Some(handle);
        self.pump = Some(cx.spawn(async move |view, cx| {
            while let Some(first) = events.recv().await {
                let mut batch = vec![first];
                while batch.len() < BATCH {
                    match events.try_recv() {
                        Some(event) => batch.push(event),
                        None => break,
                    }
                }
                let more = view
                    .update(cx, |view, cx| view.deliver(batch, cx))
                    .unwrap_or(false);
                if !more {
                    break;
                }
                yield_now().await;
            }
        }));
    }

    /// Apply one turn's events of the current stream, in order, and say whether delivery should go on: not once a
    /// protocol fault or retirement dropped the handle. As for the terminal, the handle tells this stream's events
    /// from a later one's, because a fault drops it only from inside this delivery.
    fn deliver(&mut self, batch: Vec<DirectAgentEvent>, cx: &mut Context<Self>) -> bool {
        // A late batch mustn't settle the successor's outbox or clear its draft.
        if self.retired {
            return false;
        }
        let warned = drafts::replacement_loss(&self.target.session, cx);
        for event in batch {
            if self.handle.is_none() {
                break;
            }
            match event {
                StreamEvent::Output(output) => {
                    self.follow_hand_over(&output);
                    self.output(output, cx);
                }
                StreamEvent::ReplayComplete => self.replay_ended(true, cx),
                StreamEvent::ReplayIdle => self.replay_ended(false, cx),
                StreamEvent::State(state) => self.stream_changed(state, cx),
                // A message the helm client could not decode: the stream has ended itself, and the view counts it as it
                // counts a breach of the catch-up's shape (R-48NJ4, R-6TMK4).
                StreamEvent::ProtocolFault => self.fail(chrome::UNDECODABLE, cx),
            }
            // An agent can also begin another turn by itself right after one ends, with nothing to
            // announce it. When both are here already, don't take the gap for the end of the work. Any
            // other obstacle can end and return in one batch, and the second occurrence never refused
            // a command.
            if !matches!(
                self.clear_refusal,
                Some(ClearRefusal::Obstacle {
                    obstacle: ClearObstacle::Working,
                    ..
                })
            ) {
                self.retire_clear_obstacle();
            }
        }
        self.retire_clear_obstacle();
        if self.closed().is_some() {
            let mut outbox = self.outbox.borrow_mut();
            put_back_gone(&mut outbox);
            if self.live {
                self.clear_back = false;
                outbox.close();
                for entry in &mut outbox.entries {
                    if entry.returned().is_some() && entry.payload.place.is_none() {
                        entry.payload.place = Some(Place::History);
                    }
                }
            }
        }
        self.settle_sending();
        if self.attachments.read(cx).draft_uploads() == 0 {
            drafts::settled_input(&self.target.session, &self.waiting, cx);
        }
        if self.hidden || self.inert {
            drafts::refresh_unavailable(&self.target.session, cx);
        }
        // The outbox and last queue change through shared references. A save can
        // retire the warning and a refusal can bring it back without an editor
        // ever writing the draft. Wake the global's observers on either change.
        if warned != drafts::replacement_loss(&self.target.session, cx) {
            cx.default_global::<drafts::PromptDrafts>();
        }
        cx.notify();
        self.handle.is_some()
    }

    /// Apply one output message, holding the catch-up to its shape: the snapshot first and only once per attachment.
    fn output(&mut self, output: DirectAgentOutput, cx: &mut Context<Self>) {
        // The stream announces every attachment before its output.
        if self.attachment.is_none() {
            return;
        }
        let snapshot = matches!(output, DirectAgentOutput::Snapshot(_));
        if snapshot != self.awaiting_snapshot {
            self.fail("unexpected protocol data from the agent stream", cx);
            return;
        }
        // Nothing live can overtake the record. A partial record dies with this attachment.
        if let DirectAgentOutput::Prompts {
            ledger,
            accepted,
            record,
            undelivered,
            last,
        } = output
        {
            if !self.prompt_record(ledger, accepted, record, undelivered, last, cx) {
                self.fail("unexpected protocol data from the agent stream", cx);
            }
            return;
        }
        if self.catch_up.is_some() {
            self.fail("unexpected protocol data from the agent stream", cx);
            return;
        }
        if let DirectAgentOutput::CompactRefused { request_id, text } = &output {
            self.compact_refused(request_id, text);
            return;
        }
        if self.live && matches!(output, DirectAgentOutput::Exited { .. }) {
            self.waiting.borrow_mut().initial_at_exit(cx);
        }
        // Allow the next turn to start in the same step before treating a
        // missing wait as an answer (R-ZE9PQ).
        let between_turns = matches!(
            output,
            DirectAgentOutput::TurnFinished { .. }
                | DirectAgentOutput::QueueUpdated { .. }
                | DirectAgentOutput::UserPrompt { .. }
        );
        if let DirectAgentOutput::Notice {
            kind: NoticeKind::InputRefused,
            text,
        } = &output
        {
            let taking_back = self
                .outbox
                .borrow()
                .entries
                .iter()
                .any(|entry| entry.take_back_kind().is_some());
            let show_input =
                self.actions
                    .borrow_mut()
                    .refused(text, taking_back, self.answering.is_some());
            if show_input && self.closed().is_none() {
                self.refusal = Some(ViewRefusal::Input(HostText::from_host(text.as_str())));
            }
        }
        self.actions
            .borrow_mut()
            .before(&output, self.transcript.starting());
        // The stop already went out by prompt ID. Its clock needs the turn number.
        let stopped = match (&output, &self.stopped_prompt) {
            (
                DirectAgentOutput::UserPrompt {
                    prompt_id: Some(prompt),
                    ..
                },
                Some((id, at)),
            ) if id == prompt => self.busy_steer().map(|turn| (turn, *at)),
            // An accepted steer has no echo until the agent's next step, but it already
            // belongs to the turn, and so does a stop that named it.
            (DirectAgentOutput::QueueUpdated { prompts, .. }, Some((id, at)))
                if prompts
                    .iter()
                    .any(|prompt| prompt.accepted() && prompt.prompt_id == *id) =>
            {
                self.busy_steer().map(|turn| (turn, *at))
            }
            (DirectAgentOutput::TurnStarted { turn, .. }, Some((id, at)))
                if self.transcript.starting() == Some(id.as_str()) =>
            {
                Some((*turn, *at))
            }
            _ => None,
        };
        let change = match &output {
            DirectAgentOutput::Snapshot(snapshot) => {
                // Another run numbers its changes anew, so nothing known of the last run's says anything about them.
                let same_run = self
                    .run
                    .is_none_or(|run| run.check(Some(snapshot.run)).is_ok());
                if !same_run {
                    // A reconnect can miss the exit and go straight from one
                    // writable prompt to another, with the same editor and caret.
                    self.cut_off_paste(cx);
                    self.offline_stop = OfflineStop::default();
                    self.offline_warning = None;
                    self.unanswered = None;
                    self.clear_back = false;
                    self.clear_refusal = None;
                }
                // A reconnect can still settle the command. A replacement
                // conversation can't, and doesn't inherit the old advice.
                if !same_run || self.conversation != snapshot.conversation {
                    self.compact_refusal = None;
                    if self.compact_request.take().is_some() {
                        self.compact_ended();
                    }
                }
                self.conversation = snapshot.conversation;
                self.catch_up = Some(CatchUp {
                    unexpected_reset: snapshot.unexpected_reset,
                    ..CatchUp::default()
                });
                Some(snapshot.pending.clone())
            }
            DirectAgentOutput::PendingChanged { pending } => {
                // A setting's answer can still be on its way when we dispatch /clear.
                // Only the end of an opening we actually saw can release that hold here.
                let was_opening = opening(self.unanswered.as_ref().map(|u| &u.change));
                let now_opening = opening(pending.as_ref());
                if was_opening != now_opening {
                    match now_opening {
                        Some(id) => self.outbox.borrow_mut().observe_opening(id),
                        None => self.outbox.borrow_mut().clearing(false),
                    }
                }
                Some(pending.clone())
            }
            _ => None,
        };
        if let Some(change) = change {
            self.follow_unanswered(change, cx);
        }
        match &output {
            DirectAgentOutput::UserPrompt {
                prompt_id: Some(id),
                synthetic,
                text,
                attachments,
                recordings,
            } => {
                let mut outbox = self.outbox.borrow_mut();
                self.recall.borrow_mut().observe(
                    RecallPrompt {
                        synthetic: *synthetic,
                        id: Some(id),
                        text: Some(text),
                        attachments,
                        recordings,
                        missing_files: 0,
                    },
                    &outbox,
                    false,
                );
                self.reached_agent(&mut outbox, id);
            }
            DirectAgentOutput::PromptRefused { prompt_id, .. } => {
                self.recall.borrow_mut().forget(prompt_id);
                self.outbox.borrow_mut().refused(prompt_id)
            }
            DirectAgentOutput::QueueUpdated { prompts, retracted } => {
                let mut outbox = self.outbox.borrow_mut();
                let mut recall = self.recall.borrow_mut();
                for prompt in prompts {
                    recall.observe(prompt.into(), &outbox, true);
                    if prompt.accepted() {
                        self.reached_agent(&mut outbox, &prompt.prompt_id);
                    } else {
                        outbox.queued(&prompt.prompt_id);
                    }
                }
                if let Some(id) = retracted {
                    if *id == outbox.initial_id() {
                        self.waiting.borrow_mut().initial_taken_back(cx);
                    }
                    recall.forget(id);
                    outbox.retracted(id);
                }
            }
            DirectAgentOutput::PromptsSaved {
                prompt_ids,
                accepted,
            } => {
                let mut outbox = self.outbox.borrow_mut();
                let mut recall = self.recall.borrow_mut();
                for entry in &outbox.entries {
                    if entry.awaiting_row() && prompt_ids.contains(&entry.id) {
                        recall.awaiting_echo.insert(entry.id.clone());
                        recall
                            .copies
                            .insert(entry.id.clone(), entry.payload.clone());
                    }
                }
                outbox.saved(prompt_ids, *accepted);
            }
            DirectAgentOutput::QuestionResponseRefused {
                request_id,
                submission_id,
                text,
            } => self.question_refused(request_id, submission_id, text, cx),
            DirectAgentOutput::SessionMetaUpdated(meta) => self.slash.add_commands(meta),
            DirectAgentOutput::ClearRefused { .. } => {
                self.clear_back = true;
                self.outbox.borrow_mut().clearing(false);
            }
            _ => {}
        }
        // A rebuild counts its rows afresh, and a reattach's snapshot can bring back rows a trim dropped, which the
        // trimmed count already holds; so the rows counted as new before it are carried across it, here rather than at
        // the next draw, which may be many deliveries away (see "Following the newest rows").
        let run = match &output {
            DirectAgentOutput::Snapshot(snapshot) => Some(snapshot.run),
            _ => None,
        };
        let pending = snapshot.then(|| self.unread(self.transcript.counted_rows()));
        // An answer this view gave is no longer on its way once the supervisor resolves its request, even when a new
        // request under the same ID arrives in the same delivery: the batch-end check in `settle_sending` compares IDs
        // alone and would leave that new request busy, unanswerable.
        if let DirectAgentOutput::PermissionResolved { request_id, .. } = &output
            && self.answering.as_ref() == Some(request_id)
        {
            self.answering = None;
        }
        match &output {
            // The queue is complete already (R-6A50T, R-F20D9). Save it in case the link
            // drops here. The transcript still holds the previous attachment's returns,
            // so filtering now could remove a message from the new queue.
            DirectAgentOutput::Snapshot(snapshot) => self
                .waiting
                .borrow_mut()
                .replace_messages(&snapshot.queued_prompts),
            // A live replacement can use this attachment's returns, even for an unknown run.
            DirectAgentOutput::QueueUpdated { prompts, .. } => self.remember_queue(prompts),
            _ => {}
        }
        let was_open = self.closed().is_none();
        // A handler on the outgoing frame can fire before the new rows are drawn.
        // A snapshot replaces every occurrence. A text correction retires only
        // the affected rows, leaving a press in a different answer alone.
        let replaced = matches!(
            &output,
            DirectAgentOutput::AssistantTextDelta { replace: true, .. }
                | DirectAgentOutput::ThoughtDelta { replace: true, .. }
        );
        if snapshot {
            self.cancel_gesture(cx);
            self.tables.let_go();
            self.table_wake = None;
            self.links.hidden(cx);
            self.painted_text.get_mut().clear();
            self.appended_to.clear();
        }
        // Even two transitions that cancel each other can leave a recording
        // addressing a different turn. Keep the chip for manual review.
        // An optional question leaves both the editor and its destination alone. So does a steer the agent accepted,
        // whenever the agent gets to it: it has left the queue, and its row joins the turn that is already open.
        let redirects = match &output {
            DirectAgentOutput::TurnStarted { .. }
            | DirectAgentOutput::TurnFinished { .. }
            | DirectAgentOutput::Snapshot(_)
            | DirectAgentOutput::PermissionRequested(_) => true,
            DirectAgentOutput::QueueUpdated { prompts, .. } => {
                let held = prompts.iter().filter(|prompt| !prompt.accepted());
                !held.map(|prompt| &prompt.prompt_id).eq(self
                    .transcript
                    .held()
                    .iter()
                    .map(|prompt| &prompt.prompt_id))
            }
            DirectAgentOutput::UserPrompt { .. } => self.transcript.turn().is_none(),
            DirectAgentOutput::QuestionRequested(form) => form.blocking,
            _ => false,
        };
        if redirects && self.steers() {
            self.voice_generation = self.voice_generation.wrapping_add(1);
        }
        let was_compacting = self.compacting();
        let trimmed = self.transcript.trimmed_rows();
        if let Some(occurrence) = self.transcript.apply(output)
            && self
                .cache
                .as_ref()
                .is_some_and(|cache| occurrence < cache.next_occurrence)
        {
            self.appended_to.insert(occurrence);
        }
        // A single batch can both start and finish compaction. Retire the old
        // hover here, before the final frame can show it with the new counts.
        if snapshot || self.transcript.meta().compacting() {
            self.strip_fit.withdraw_context_help();
        }
        self.follow_compact(snapshot, was_compacting, cx);
        if !snapshot && trimmed != self.transcript.trimmed_rows() {
            self.recall
                .borrow_mut()
                .reconcile(&self.transcript, &self.outbox.borrow(), false);
        }
        if replaced && self.links.has_frame() {
            let before = self.cache.as_ref().map(|cache| cache.rows.len());
            self.refresh_rows();
            // A replay still carries the replace flag. If every painted row
            // survived, leave all its listeners alone, including plain text.
            if let Some(cache) = &self.cache
                && (before != Some(cache.rows.len())
                    || cache.edits.unchanged_until < cache.rows.len()
                    || !cache.edits.reworded.is_empty())
            {
                self.links.retain_rows(
                    |index, identity| {
                        cache
                            .rows
                            .get(index)
                            .is_some_and(|row| RowIdentity::of(row) == identity)
                    },
                    cx,
                );
            }
        }
        // A Codex withdrawal must also remove the menu's copy before the
        // next draw. Replacing a different answer can leave this one intact.
        if (snapshot || replaced) && self.web_menu.is_some() {
            self.refresh_rows();
            if let Some(menu) = self.web_menu.take_if(|menu| {
                snapshot
                    || !self
                        .cache
                        .as_ref()
                        .is_some_and(|cache| cache.has_menu_target(menu))
            }) {
                crate::layers::close_later(menu.window, menu.layer, cx);
            }
        }
        // Settle every live event, even when the reason is already visible.
        // A warning at the bottom may be unrelated, so never quote it here.
        if !snapshot
            && self.actions.borrow_mut().settle(self.chat(), between_turns)
            && !self.following
            && self.closed().is_none()
            && self.refusal.is_none()
        {
            self.refusal = Some(ViewRefusal::Static(SETTING_UNCONFIRMED_TEXT));
        }
        // A fresh snapshot replaces the conversation the menu was drawn over.
        // Retire it before an input event can reach handlers on the old frame.
        if snapshot
            || (was_open && self.closed().is_some())
            || self.slash.obsolete_restore(self.transcript.meta())
        {
            self.slash.interrupt(cx);
            // A reconnect alone preserves an explicit Farhelm command
            // over an agent command with the same name. Only obsolete
            // restoration terms require another presentation.
            if self.slash.obsolete_restore(self.transcript.meta()) {
                self.slash.draft.kind = DraftKind::Typed;
                self.keep_current_ranges(cx);
            }
        } else if self.slash.obsolete_permissions(self.transcript.meta()) {
            self.slash.interrupt(cx);
            if self.permission_request.is_none() {
                self.refusal = Some(ViewRefusal::Static(PERMISSION_CHANGED));
            }
        }
        if was_open != self.closed().is_none() {
            if was_open {
                self.interrupt_voice(Stopped::AgentEnded, cx);
            } else {
                self.late_paste = false;
            }
            self.sync_editor_lock(cx);
        }
        self.release_rendered_ask();
        if let Some((turn, at)) = stopped {
            self.stopping = Some((turn, at));
        }
        self.settle_stops();
        // The still-starting refusal is stale once the agent is ready or the pane has closed (it exited, or its setup
        // failed or lost its session), by a live change or a reattach's snapshot: left up, it would contradict the
        // activity line and the failure line beside it.
        if self.ready() || self.closed().is_some() {
            if self.refusal == Some(ViewRefusal::Static(NOT_READY_TEXT)) {
                self.refusal = None;
            }
            if self.clear_refusal == Some(ClearRefusal::Static(NOT_READY_TEXT)) {
                self.clear_refusal = None;
            }
        }
        // Whatever kept `/clear` from running went with the agent, and so did the editor to follow the line's advice in
        // and to dismiss it with. The advice to make room for a setting's choices has no editor to try again in either.
        if self.closed().is_some() {
            self.clear_voice_note();
            if self.refusal == Some(ViewRefusal::Static(CHOICES_ROOM_TEXT)) {
                self.refusal = None;
            }
            self.offline_stop = OfflineStop::default();
            self.offline_warning = None;
            self.clear_refusal = None;
        }
        // Settings arrive by a snapshot or a live update, both of which come through here.
        self.retire_settled_refusal();
        if let Some(pending) = pending {
            self.seen_end = self.appended(self.transcript.counted_rows()) - pending.cast_signed();
        }
        if snapshot {
            self.awaiting_snapshot = false;
            self.run = run;
            // A new connection's state: whatever the ask bar drew from the last one no longer says what an answer
            // means, even when the snapshot carries the same request and option IDs (R-N40W8).
            self.connection += 1;
            self.finish_permission_wait();
            // A rebuild may lay the rows out differently, so a selection by row no longer names what was selected, and
            // the last layout no longer says where a reader's rows went.
            self.selection = None;
        }
        // Once the output is applied, so the form is judged against what waits now.
        self.follow_questions(snapshot, cx);
    }

    /// A saved notice can retire the outbox entry long before
    /// the host actually sends the message. A queue listing, including an empty one, supersedes the lot.
    fn remember_queue(&self, prompts: &[QueuedPrompt]) {
        let mut waiting = self.waiting.borrow_mut();
        waiting.replace_messages(prompts);
        self.forget_returned(&mut waiting);
    }

    /// A return retires that ID even though the host's return list can itself be lost on reboot.
    /// Identical text can be queued twice.
    fn forget_returned(&self, waiting: &mut drafts::LastQueue) {
        let returned = self.transcript.undelivered();
        waiting.messages.retain(|queued| {
            !returned
                .iter()
                .any(|prompt| prompt.prompt_id == queued.prompt_id)
        });
    }

    /// Note what the supervisor waits for now. A change keeps its time while it stays the same one.
    ///
    /// A `/clear` is one wait to the user. ACP keeps one ID until the switch, but a clear an older
    /// supervisor already switched can still have setup steps with IDs of their own (R-BWGME). Keep
    /// the elapsed time and any Escape press across reattachment and those steps so the advice for
    /// a stuck clear stays visible.
    fn follow_unanswered(&mut self, change: Option<PendingChange>, cx: &App) {
        let clears = |change: &PendingChange| matches!(change.kind, PendingKind::Clear { .. });
        self.unanswered = change.map(|change| match self.unanswered.take() {
            Some(known)
                if known.change.id == change.id || (clears(&known.change) && clears(&change)) =>
            {
                Unanswered { change, ..known }
            }
            _ => Unanswered {
                change,
                since: cx.background_executor().now(),
                pressed: false,
            },
        });
    }

    /// Drop the clocks for finished work and prompts that never started a turn.
    fn settle_stops(&mut self) {
        if self
            .stopped_compact
            .as_ref()
            .is_some_and(|(id, _)| self.compact_target() != Some(id.as_str()))
        {
            self.stopped_compact = None;
        }
        let open = self.transcript.turn().map(|turn| turn.turn);
        self.stopping.take_if(|(turn, _)| Some(*turn) != open);
        let outbox = self.outbox.borrow();
        self.stopped_prompt.take_if(|(id, _)| {
            !outbox.entries.iter().any(|e| e.sending() && e.id == *id)
                && self.transcript.starting() != Some(id.as_str())
        });
    }

    /// Forget the activity line's clocks when this attachment ends. The evidence
    /// for a note lives separately and never arms a stop on a later connection.
    ///
    /// The unanswered change stays until that snapshot replaces it ([`Self::follow_unanswered`]), so that a `/clear`
    /// keeps its time. Nothing shows it or acts on it before then.
    fn forget_stops(&mut self) {
        self.escape_frame.clear();
        self.stopped_prompt = None;
        self.stopped_compact = None;
        self.stopping = None;
    }

    /// The action check reads the same turn, permission and pending change the
    /// activity line draws, including when the surface is hidden.
    fn chat(&self) -> Chat<'_> {
        Chat {
            transcript: &self.transcript,
            pending: self.unanswered.as_ref().map(|u| &u.change),
            conversation: self.conversation,
            closed: self.closed().is_some(),
        }
    }

    /// A snapshot may need several messages to carry the prompt IDs and texts.
    /// Settle nothing on a prefix. A later live list addition stands on its own.
    /// Apply the list before the save so a message the host had no room to
    /// store in full still has its local text when Up reaches it.
    fn prompt_record(
        &mut self,
        ledger: String,
        accepted: u64,
        record: Vec<PromptEntry>,
        undelivered: Vec<UndeliveredPrompt>,
        last: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(mut parts) = self.catch_up.take() else {
            let loss = crate::drafts::LastQueue::initial_loss(&ledger, &undelivered);
            if !last || !record.is_empty() || !self.transcript.remember(undelivered) {
                return false;
            }
            self.recall
                .borrow_mut()
                .reconcile(&self.transcript, &self.outbox.borrow(), false);
            self.outbox
                .borrow_mut()
                .listed(self.transcript.undelivered(), accepted);
            self.waiting
                .borrow_mut()
                .observe_initial(&ledger, None, loss, cx);
            self.forget_returned(&mut self.waiting.borrow_mut());
            return true;
        };
        if parts
            .stamp
            .as_ref()
            .is_some_and(|(name, count)| name != &ledger || *count != accepted)
        {
            return false;
        }
        parts.record.extend(record);
        parts.undelivered.extend(undelivered);
        if check_prompt_record(&parts.record, &parts.undelivered).is_err() {
            return false;
        }
        if !last {
            parts.stamp = Some((ledger, accepted));
            self.catch_up = Some(parts);
            return true;
        }
        let loss = crate::drafts::LastQueue::initial_loss(&ledger, &parts.undelivered);
        let mut ids = std::collections::HashSet::new();
        if parts
            .record
            .iter()
            .any(|entry| !ids.insert(entry.prompt_id.as_str()))
            || !self.transcript.remember(parts.undelivered)
        {
            return false;
        }
        let Some(run) = self.run else { return false };
        self.waiting
            .borrow_mut()
            .observe_initial(&ledger, Some(&parts.record), loss, cx);
        // Only now can we remove returned IDs from the queue saved at the snapshot.
        self.forget_returned(&mut self.waiting.borrow_mut());
        self.recall
            .borrow_mut()
            .reconcile(&self.transcript, &self.outbox.borrow(), true);
        let clearing = opening(self.unanswered.as_ref().map(|u| &u.change));
        // The snapshot ends take-backs and can drop their only copy. First let
        // the note account for the ones the host still shows as queued or sent.
        {
            let outbox = self.outbox.borrow();
            let same_run = run.check(outbox.run).is_ok();
            let mut actions = self.actions.borrow_mut();
            // A replacement can still carry proof of delivery. The run
            // check in snapshot discards all other outcomes on replacement.
            for entry in &outbox.entries {
                if let Some(kind) = entry.take_back_kind()
                    && let Some(found) = parts.record.iter().find(|p| p.prompt_id == entry.id)
                {
                    actions.take_back(
                        kind,
                        found,
                        entry.payload.label(),
                        &parts.record,
                        self.chat(),
                    );
                }
            }
            actions.snapshot(self.chat(), same_run, &parts.record);
        }
        // Only the reconnect note knows which actions survived. Even identical
        // words from a permission reply belong to that separate command.
        if matches!(
            self.refusal,
            Some(ViewRefusal::Input(_) | ViewRefusal::Static(SETTING_UNCONFIRMED_TEXT))
        ) {
            self.refusal = None;
        }
        // A closed surface put even unknown messages into history. A record
        // can now prove that some of them belong back in the empty editor.
        for entry in &mut self.outbox.borrow_mut().entries {
            if entry.provisional() {
                entry.payload.place = None;
            }
        }
        if parts.unexpected_reset {
            self.outbox.borrow_mut().unexpected_reset(self.conversation);
        }
        self.outbox.borrow_mut().snapshot(
            run,
            self.conversation,
            clearing.is_some(),
            &ledger,
            accepted,
            &parts.record,
            self.transcript.undelivered(),
        );
        // The record calls an accepted steer unread, which alone would keep our copy. Only the
        // listing says that the agent has it, so the copy can go once it is saved (R-A70GF).
        for prompt in self.transcript.accepted() {
            self.outbox.borrow_mut().echo(&prompt.prompt_id);
        }
        if let Some(id) = clearing {
            self.outbox.borrow_mut().observe_opening(id);
        }
        // These need no editor decision. A hidden pane can account for them
        // immediately without parking the attachment for another draw.
        for entry in &mut self.outbox.borrow_mut().entries {
            if entry.returned() == Some(HandedBack::Possible) && entry.payload.place.is_none() {
                entry.payload.place = Some(Place::History);
            }
        }
        if self.caught_up {
            self.went_live(cx);
        }
        true
    }

    /// The agent has this prompt: its row arrived, or the host lists it as a steer the agent accepted (R-A70GF).
    /// Either ends a take-back under way, and a stop that named the prompt becomes a stop of the turn it joined. The
    /// host lists an accepted steer again with every change, so this has to be safe to repeat.
    fn reached_agent(&self, outbox: &mut Outbox<Message>, id: &str) {
        if let Some(entry) = outbox
            .entries
            .iter()
            .find(|entry| entry.id == id && entry.take_back_kind() == Some(TakeBack::Sending))
        {
            let label = entry.payload.label();
            self.actions.borrow_mut().echoed_escape(id, label);
        }
        outbox.echo(id);
        // The start event already happened for both starts and steers.
        if self.steers()
            && let Some(turn) = self.transcript.turn()
        {
            self.actions.borrow_mut().joined(id, turn.into());
        }
    }

    /// Replay can end under the veil, or the veil can lift during replay. Whichever comes
    /// last releases the prompts for this conversation. Recheck capacity against the queue
    /// as it stands now, counting earlier sends in the batch.
    fn dispatch_held(&mut self) {
        if !self.is_live() || self.inert {
            return;
        }
        let (Some(handle), Some(attachment)) = (&self.handle, self.attachment) else {
            return;
        };
        let ids = self.outbox.borrow_mut().release();
        for id in ids {
            let input = {
                let outbox = self.outbox.borrow();
                let Some(entry) = outbox.entries.iter().find(|e| e.id == id) else {
                    continue;
                };
                let message = &entry.payload;
                if self.closed().is_some() || self.compacting() {
                    None
                } else if let Some(reason) =
                    self.queue_would_refuse(message, &id, entry.intent, entry.steer_turn)
                {
                    // The host never sees this prompt, so there won't be a transcript warning to say why.
                    self.refusal = Some(ViewRefusal::Static(reason));
                    None
                } else {
                    Some(DirectAgentInput::SendPrompt {
                        intent: entry.intent,
                        steer_turn: entry.steer_turn,
                        synthetic: message.synthetic,
                        text: message.text.clone(),
                        attachments: message.attachments.clone(),
                        recordings: message.recordings.clone(),
                        prompt_id: id.clone(),
                    })
                }
            };
            if let Some(input) = input {
                handle.input(attachment, vec![input]);
            } else {
                self.outbox.borrow_mut().not_sent(&id);
            }
        }
    }

    /// Idle can precede even the first complete message on a slow link. Only an explicit
    /// marker before the end of the prompt record is a protocol fault.
    fn replay_ended(&mut self, marker: bool, cx: &mut Context<Self>) {
        if self.live || self.attachment.is_none() {
            return;
        }
        if marker && (self.awaiting_snapshot || self.catch_up.is_some()) {
            self.fail("unexpected protocol data from the agent stream", cx);
            return;
        }
        self.caught_up = true;
        if !self.awaiting_snapshot && self.catch_up.is_none() {
            self.went_live(cx);
        }
    }

    /// The attachment is live: the reconnect card goes, and a restart's fault count is forgotten once it stays live.
    fn went_live(&mut self, cx: &mut Context<Self>) {
        self.offline_stop = OfflineStop::default();
        self.live = true;
        self.dispatch_held();
        // The catch-up can draw this connection's request behind the reconnect card. Its guard starts once the card is
        // off it (R-K1HWE).
        self.disarm_guards();
        self.recovery = None;
        self.recovery_held = false;
        // The not-connected refusals asked for exactly this, so they go: the upload one, and the editor's. Left up, the
        // editor's would contradict the live surface beside the note a reattach may have just written.
        self.attachments
            .update(cx, |attachments, cx| attachments.live(cx));
        if self.refusal == Some(ViewRefusal::Static(NOT_CONNECTED_TEXT)) {
            self.refusal = None;
        }
        if self.clear_refusal == Some(ClearRefusal::Static(NOT_CONNECTED_TEXT)) {
            self.clear_refusal = None;
        }
        if self.faults > 0 {
            let view = cx.weak_entity();
            self.forget_faults = Some(ticker::after(
                chrome::FAULTS_FORGOTTEN_AFTER,
                cx,
                move |cx| {
                    let _ = view.update(cx, |view, _| {
                        view.faults = 0;
                        view.forget_faults = None;
                    });
                },
            ));
        }
    }

    /// Work can change while the chat is hidden or inert, with no live frame to record it. The frame that comes back
    /// offline shows that newer work, so judge the keys by it (R-DBDAA). Call this while the ending attachment still
    /// counts as live. A chat on screen keeps what its last presented frame meant.
    fn note_unseen_work(&mut self, cx: &App) {
        if self.is_live() && (self.hidden || self.inert) {
            // A hidden chat isn't drawn, which stops the clock its unanswered changes age by. The
            // frame that comes back would have named one that waited long enough meanwhile.
            self.drawn_instant = Some(cx.background_executor().now());
            let naming = matches!(
                self.activity_state().status,
                ActivityStatus::Unconfirmed | ActivityStatus::Opening(_)
            );
            self.offline_stop = OfflineStop::from_frame(&self.stoppable_drawn(naming));
        }
    }

    /// The stream moved to `state`. The recovery bookkeeping is the attached terminal's (`stream_changed` there).
    fn stream_changed(&mut self, state: StreamState, cx: &mut Context<Self>) {
        self.note_unseen_work(cx);
        // A snapshot can show a pending setting before ReplayComplete.
        // Losing that attachment interrupts it again, even during catch-up.
        self.actions.borrow_mut().interrupted();
        if self.live {
            self.interrupt_voice(Stopped::Disconnected, cx);
        }
        self.live = false;
        self.forget_stops();
        self.prompt_frame.clear();
        self.caught_up = false;
        self.catch_up = None;
        if let StreamState::Attached(attachment) = state {
            self.attachment = Some(attachment);
            self.awaiting_snapshot = true;
            // The snapshot's pending requests say what is still open.
            self.answering = None;
        }
        match &state {
            StreamState::Reconnecting {
                status,
                reason,
                origin,
                lasting_refusal,
                ..
            } => {
                let reattach_dropped =
                    self.recovery.is_some() && matches!(self.stream, StreamState::Attached(_));
                self.recovering(
                    *status,
                    chrome::RecoveryReason::from_report(
                        *origin,
                        reason.as_deref(),
                        *lasting_refusal,
                    ),
                    reattach_dropped,
                    cx,
                );
            }
            StreamState::Attached(_) => {
                if let Some(recovery) = &mut self.recovery {
                    recovery.reason = None;
                }
            }
            StreamState::Attaching if self.recovery.is_some() => {}
            StreamState::Attaching
            | StreamState::Detached { .. }
            | StreamState::Refused { .. }
            | StreamState::Closed => {
                self.recovery = None;
                self.recovery_held = false;
            }
        }
        self.stream = state;
    }

    /// Record where automatic recovery stands, including any refusal still in effect.
    fn recovering(
        &mut self,
        status: ReconnectStatus,
        reason: Option<chrome::RecoveryReason>,
        failed: bool,
        cx: &mut Context<Self>,
    ) {
        if self.recovery.is_none() {
            self.card_scroll = ScrollHandle::new();
            self.recovery_held = self.held(cx) == Hold::ReconnectCard;
        }
        if status.attempt > 1 || failed {
            self.recovery_held = false;
        }
        self.recovery = Some(chrome::Recovery::reported(
            status,
            reason,
            self.recovery.as_ref(),
            cx.background_executor().now(),
        ));
    }

    /// The catch-up broke its shape, or the helm client could not decode a message (`error` says which, in the app's
    /// words, never peer text): close the stream and restart it on the next rung, or past the last show the stream
    /// error with Reconnect, as the terminal does for a message its grid model refused (R-48NJ4). The transcript stays
    /// as it was until the restart's snapshot replaces it.
    fn fail(&mut self, error: &str, cx: &mut Context<Self>) {
        self.note_unseen_work(cx);
        self.actions.borrow_mut().interrupted();
        self.interrupt_voice(Stopped::Disconnected, cx);
        let failed = self.recovery.is_some();
        if let Some(handle) = self.handle.take() {
            handle.close();
        }
        self.live = false;
        self.forget_stops();
        self.caught_up = false;
        self.forget_faults = None;
        self.faults = self.faults.saturating_add(1);
        let restart = chrome::fault_restart(self.faults);
        tracing::warn!(
            error,
            fault = self.faults,
            restarting = restart.is_some(),
            "a direct-agent stream broke its format; closing it"
        );
        match restart {
            Some(status) => {
                self.recovering(status, None, failed, cx);
                let view = cx.weak_entity();
                let wait = status.next_attempt_in.unwrap_or_default();
                self.restart = Some(ticker::after(wait, cx, move |cx| {
                    let _ = view.update(cx, |view, cx| view.restart_stream(cx));
                }));
            }
            None => {
                self.fault = Some(format!("Agent stream error: {error}").into());
                self.recovery = None;
                self.recovery_held = false;
            }
        }
        cx.notify();
    }

    /// A restart's wait is over (or the user skipped it): open the next stream.
    fn restart_stream(&mut self, cx: &mut Context<Self>) {
        self.restart = None;
        if let Some(recovery) = &mut self.recovery {
            recovery.start_attempt(cx.background_executor().now());
        }
        self.open(cx);
        cx.notify();
    }

    /// Before retiring the view, leave ordinary files on the queue and recordings on
    /// their bar. Only the UI session can still need a pending clipboard read, to report dropped text.
    /// Neither this editor nor a queued Send belongs to the new agent.
    fn agent_replaced(&mut self, cx: &mut Context<Self>) {
        self.interrupt_voice(Stopped::AgentEnded, cx);
        let id = cx.entity_id();
        self.attachments
            .update(cx, |queue, cx| queue.detach_view(id, cx));
        let was_late = self.late_paste;
        self.close_editor(cx);
        let key = self.target.session.clone();
        if self.late_paste && !was_late {
            attachments::paste_cut_off(key, cx);
        } else if let Some(waiting) = self.waiting_paste.take().filter(|waiting| waiting.cut_off)
            && let Some(read) = self.paste.take()
            && let Some(owner) = session::current_ui_session(cx)
        {
            // A failed read gets no note. Wait only for the result, without
            // keeping the view alive or letting a retired editor accept input.
            waiting.replaced.set(Some(ReplacedPaste {
                owner,
                session: key,
            }));
            session::finish_replaced_paste(read, cx);
        }
    }

    /// The session retired or went away: close the stream and open no other. The transcript stays drawn.
    ///
    /// Everything the view runs on its own stops with the stream: a reset drops the UI's async owners (R-PFA82), but
    /// the pane can keep a retired view alive a while, with or without its set (R-CZFGC). A task or timer it held
    /// would go on working for a surface that will never send again. Dropping the paste task drops the clipboard read
    /// still in flight and the earlier ones it waits on, as retiring an attached terminal does, so a read that finishes
    /// later offers nothing and posts no refusal. The surface's clock and its animations go too, and the draw starts
    /// none of them again on a retired view.
    fn retire(&mut self, cx: &mut Context<Self>) {
        if self.retired {
            return;
        }
        self.retired = true;
        if !self.hidden && !self.inert {
            self.links.covered(cx);
        }
        self.links.retire_copy(cx);
        // A parked chat loses its status line on reset too. End the copy
        // first so clearing a failure cannot restore its progress.
        self.links.leave_session(cx);
        self.interrupt_voice(Stopped::Disconnected, cx);
        self.forget_stops();
        self.opener = None;
        if let Some(handle) = self.handle.take() {
            handle.close();
        }
        self.pump = None;
        self.restart = None;
        self.forget_faults = None;
        self.paste = None;
        self.waiting_paste = None;
        self.clock = None;
        self.spinner = None;
        self.reconnect_busy = None;
        self.dots = None;
        self.live = false;
        // The UI session ends its uploads on reset. A view can also outlive the UI session itself. In either
        // case only the view still attached to the queue can have anything left to hand over.
        let id = cx.entity_id();
        self.attachments.update(cx, |queue, cx| {
            if queue.is_attached(id) {
                queue.hand_over(cx);
            }
        });
        cx.notify();
    }

    // ---- Prompts ---------------------------------------------------------------------------------------------------

    /// Whether the agent's protocol session is ready for prompts, by the phase the stream last gave.
    fn ready(&self) -> bool {
        self.transcript.phase() == Some(DirectAgentPhase::Ready)
    }

    /// Why the agent will take no more prompts in this run, if it will not (see [`Closed`]). An exit wins over the
    /// phase: an agent that ended after it was ready keeps `Ready`, and a Stop during startup reads as ended, not as a
    /// failed start.
    pub(crate) fn closed(&self) -> Option<Closed> {
        if self.transcript.exited() {
            return Some(Closed::Ended);
        }
        match self.transcript.phase() {
            Some(DirectAgentPhase::Failed) => Some(Closed::Failed),
            Some(DirectAgentPhase::SessionLost) => Some(Closed::Lost),
            Some(DirectAgentPhase::Starting | DirectAgentPhase::Ready) | None => None,
        }
    }

    /// Replace belongs to the source session, including when a new view opens after the host reply bound.
    fn replace_lock(&self, cx: &App) -> Option<ReplaceLock> {
        replace::lock_state(&self.target.session, cx)
    }

    /// A closed chat already has its own status line and removable chips (R-1S9PD).
    fn replace_locked(&self, cx: &App) -> bool {
        self.closed().is_none() && self.replace_lock(cx).is_some()
    }

    /// Both transitions must cut off clipboard reads, even if the other one ends first.
    fn editor_locked(&self, cx: &App) -> bool {
        self.closed().is_some() || self.replace_locked(cx)
    }

    /// A timeout changes the explanation and a permanent answer freezes Cancel. Both need a
    /// redraw even though the editor stays read-only.
    fn replace_changed(&mut self, cx: &mut Context<Self>) {
        self.sync_editor_lock(cx);
        cx.notify();
    }

    /// Change Kit's write access once per transition. A Restart can bring back the editor while Replace
    /// still owns the session, and a failed Replace must never unlock a chat that ended in the meantime.
    fn sync_editor_lock(&mut self, cx: &mut Context<Self>) {
        let locked = self.editor_locked(cx);
        let replacing = locked && self.closed().is_none();
        if matches!(self.attachment_refusal, Some(AttachmentRefusal::Closed))
            && self.closed().is_none()
            || matches!(self.attachment_refusal, Some(AttachmentRefusal::Replacing)) && !replacing
        {
            self.attachment_refusal = None;
        }
        if locked != self.editor_was_locked {
            self.editor_was_locked = locked;
            if locked {
                self.close_editor(cx);
                if replacing {
                    self.slash.interrupt(cx);
                    // Only interrupt the microphone. An existing upload still belongs to this view.
                    // At completion it may join the draft if Replace failed, but never send itself.
                    self.voice_generation = self.voice_generation.wrapping_add(1);
                    crate::voice::controller::interrupt_target(
                        cx.entity_id(),
                        Stopped::Microphone(Stopped::REPLACING.into()),
                        cx,
                    );
                }
            } else {
                self.reopen_editor(cx);
            }
        }
        // Also handle a walk that survived an ended run. Restore after checking whether a pending paste
        // would have landed, since changing the selection first would silently cancel that paste.
        if replacing && let Some(walk) = self.history.take() {
            self.show_draft(walk.draft);
            if let Some(composer) = &self.composer {
                let _ = composer.window.update(cx, |_, window, cx| {
                    composer.state.replace_prompt(
                        self.slash.draft.text.clone(),
                        walk.selections,
                        window,
                        cx,
                    );
                });
            }
        }
    }

    /// Judge capacity from the queue shown and each submission's position among those
    /// still on their way. An echo or refusal can change that estimate for later sends.
    fn takes_at(&self, index: usize, intent: PromptIntent) -> bool {
        intent == PromptIntent::Default
            && self.ready()
            && !self.transcript.root_permission_waits()
            && !self
                .unanswered
                .as_ref()
                .is_some_and(|u| matches!(u.change.kind, PendingKind::Clear { .. }))
            && !self.outbox.borrow().opening()
            && match self.transcript.meta().mid_turn_behavior {
                MidTurnBehavior::Split => self.transcript.held().is_empty(),
                // A steer can pass queued starts. An earlier steer might still
                // be awaiting its answer, so budget room for the next one.
                MidTurnBehavior::Steer if self.transcript.turn().is_some() => index == 0,
                MidTurnBehavior::Wait | MidTurnBehavior::Steer => {
                    index == 0
                        && self.transcript.held().is_empty()
                        && self.transcript.starting().is_none()
                        && self.transcript.turn().is_none()
                }
            }
    }

    /// Only prompts expected to wait are subject to the host's queue bounds.
    fn takes_prompt_now(&self, intent: PromptIntent) -> bool {
        self.takes_at(
            self.outbox
                .borrow()
                .entries
                .iter()
                .filter(|e| e.sending())
                .filter(|e| e.intent != PromptIntent::Queue)
                .count(),
            intent,
        )
    }

    /// A locally held prompt has a sending row, but the activity line still belongs to
    /// the pending clear. Only an actual send or an echo can put the agent to work.
    fn prompt_on_its_way(&self) -> bool {
        self.is_live()
            && (self.transcript.starting().is_some()
                || (self.transcript.held().is_empty()
                    && self
                        .outbox
                        .borrow()
                        .entries
                        .iter()
                        .any(|e| e.sending() && !e.held())))
    }

    /// Why the supervisor's queue would refuse a prompt of `text` and `attachments` bound for it, if it would: it holds
    /// [`DIRECT_AGENT_MAX_QUEUED_PROMPTS`] already, or this one would take what it holds past
    /// [`DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES`], measured as the supervisor measures it ([`queued_prompt_bytes_with_intent`]).
    /// Steers count from the moment the host takes them until the agent adds them to the conversation, even ones that
    /// went straight out (R-ACCKR). So both the accepted ones listed and ours on their way count here, as do prompts
    /// of ours on their way to the queue.
    ///
    /// Check before emptying the editor for a prompt expected to wait ([`Self::takes_prompt_now`]) or steer, and again
    /// when releasing a prompt held for a clear. By then the user may have typed another draft, so give the
    /// held prompt back by the same rules as one the supervisor refused (R-A70GF).
    fn queue_would_refuse(
        &self,
        message: &Message,
        id: &str,
        intent: PromptIntent,
        steer_turn: Option<u64>,
    ) -> Option<&'static str> {
        let listed = self.transcript.listed();
        let outbox = self.outbox.borrow();
        // At release, later held prompts have yet to go out. Count only the earlier ones.
        let waiting = || {
            outbox
                .entries
                .iter()
                .take_while(|e| e.id != id)
                .filter(|e| e.sending())
                .enumerate()
                .filter_map(|(index, entry)| {
                    (entry.steer_turn.is_some() || !self.takes_at(index, entry.intent))
                        .then_some(entry)
                })
        };
        if listed.clone().count() + waiting().count() >= DIRECT_AGENT_MAX_QUEUED_PROMPTS {
            return Some(QUEUE_FULL_TEXT);
        }
        let bytes = listed
            .map(QueuedPrompt::checkpoint_bytes)
            .chain(waiting().map(|in_flight| {
                queued_prompt_bytes_with_intent(
                    &in_flight.payload.text,
                    &in_flight.payload.attachments,
                    &in_flight.payload.recordings,
                    Some(&in_flight.id),
                    in_flight.intent,
                    in_flight.steer_turn,
                    in_flight.payload.synthetic,
                )
            }))
            .fold(
                queued_prompt_bytes_with_intent(
                    &message.text,
                    &message.attachments,
                    &message.recordings,
                    Some(id),
                    intent,
                    steer_turn,
                    message.synthetic,
                ),
                usize::saturating_add,
            );
        (bytes > DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES).then_some(QUEUE_TOO_LARGE_TEXT)
    }

    /// Let go of the ask bar's drawing once the request it holds is no longer the one waiting first: the supervisor
    /// resolved it, or a snapshot no longer lists it there. Checked after every applied event, not at the next draw,
    /// for two reasons. A session in the background is not drawn, and its drawing would otherwise keep the resolved
    /// request's whole action for as long as it stays there (R-9AFFA). And a delivery that resolves a request and
    /// brings a new one equal to it, with no frame between, must still make a new drawing for the new request, with
    /// its own guard (R-N40W8, R-K1HWE); compared only at the draw, the two would look like one unchanged request.
    ///
    /// A request that stays first, a reattach's snapshot listing it again included, keeps its drawing: the bar's
    /// next draw checks the connection independently and renews the buttons if it changed.
    fn release_rendered_ask(&mut self) {
        if self.rendered_ask.as_ref().is_some_and(|rendered| {
            self.transcript
                .ask()
                .is_none_or(|pending| !rendered.request.same_ask_content(pending))
        }) {
            self.left_ask_copy = self.rendered_ask.take().map(|ask| ask.copy);
        }
    }

    /// Drop an answer the supervisor has resolved, so its request no longer reads as being answered.
    fn settle_sending(&mut self) {
        let open = self.transcript.ask().map(|ask| ask.request_id.as_str());
        if self.answering.as_deref() != open {
            self.answering = None;
        }
    }

    /// An explicit pick survives closing the menu. With none, a visible default can still
    /// run, but only with the presentation checks below. A message stays a message (R-51AQN).
    /// A second Enter after sending must never answer a waiting request, even after the guard.
    /// Only a focused answer can handle Enter as consent (R-P8XKC).
    ///
    /// While a form that opened by itself stands in the editor's place, Enter is the form's
    /// (`DirectAgentView::dock_enter`).
    pub(crate) fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.submit_as(PromptIntent::Default, window, cx);
    }

    /// Queue uses the same draft and slash-menu checks as Enter. It never
    /// answers a question or executes a built-in, even on an empty draft.
    fn submit_as(&mut self, intent: PromptIntent, window: &mut Window, cx: &mut Context<Self>) {
        if self.replace_locked(cx) {
            return;
        }
        if intent == PromptIntent::Queue {
            if self.refuse_while_compacting(cx) || self.busy_steer().is_none() || self.dock_open() {
                return;
            }
        } else if self.dock_enter(window, cx) || self.refuse_while_compacting(cx) {
            return;
        }
        let Some(composer) = &self.composer else {
            return;
        };
        let state = composer.state.clone();
        let Some(target) = self.slash_target(None, false, window, cx) else {
            return;
        };
        let draft = &self.slash.draft;
        let meta = self.transcript.meta();
        let run = if let Target::Row(entry) = target {
            // The highlight on a filtered list is only a suggestion.
            // Enter selects it by name only when the whole label is
            // unambiguous. Arrow and Tab picks retain their own identity.
            if matches!(
                &entry,
                Entry::Choice {
                    command: slash::Builtin::Permission,
                    ..
                }
            ) && !draft
                .kind
                .pick()
                .is_some_and(|pick| pick.same_action(&entry))
            {
                // Tab on the command word only opens the choices. It
                // cannot authorize a suggested row with an empty filter.
                let typed = slash::typed(&draft.text, meta);
                // The bare command already opened this list. Repeating the
                // fill would leave Enter silent over an apparent selection.
                let typed = if matches!(typed, Run::Fill(_)) {
                    if entry.permission_disabled() {
                        entry.run(meta)
                    } else {
                        Run::Refuse(slash::Refusal::NoChoice(
                            slash::Builtin::Permission,
                            String::new(),
                        ))
                    }
                } else {
                    typed
                };
                if matches!(typed, Run::Permission { .. }) && typed != entry.run(meta) {
                    self.refusal = Some(ViewRefusal::Static(PICK_WITHDRAWN_TEXT));
                    cx.notify();
                    return;
                }
                typed
            } else {
                entry.run(meta)
            }
        } else {
            let run = draft.kind.run(&draft.text, meta);
            if matches!(run, Run::Compact | Run::Permission { .. } | Run::Restore(_))
                || (matches!(run, Run::NewConversation)
                    && meta
                        .permissions
                        .as_ref()
                        .is_some_and(|o| o.restore_on_clear.is_some()))
            {
                if matches!(run, Run::Compact) && !meta.compact_supported {
                    self.refusal = Some(ViewRefusal::Static(PICK_WITHDRAWN_TEXT));
                    cx.notify();
                } else if self.blocking_question() {
                    self.refusal = Some(ViewRefusal::Static(question_dock::QUESTION_FIRST_TEXT));
                    cx.notify();
                } else if self.slash.lacks_room(window) {
                    self.refusal = Some(ViewRefusal::Static(CHOICES_ROOM_TEXT));
                    cx.notify();
                } else {
                    self.follow_slash(true, window, cx);
                }
                return;
            }
            // A menu can close with its pane. Sending the filter here would also
            // send its attachments, even though the user was aiming at a command.
            if draft.kind == DraftKind::Typed
                && draft.reopen
                && !self.slash.lacks_room(window)
                && slash::incomplete(&run, &draft.text, meta)
                && (self.slash.is_open(window, cx)
                    || slash::query(&draft.text)
                        .is_some_and(|query| self.agent.has_match(query, meta)))
            {
                if self.blocking_question() {
                    self.refusal = Some(ViewRefusal::Static(question_dock::QUESTION_FIRST_TEXT));
                } else if !self.slash.is_open(window, cx) {
                    self.follow_slash(true, window, cx);
                }
                cx.notify();
                return;
            }
            // Enter belongs to the draft even if the next frame will have
            // room again. Retire the hidden list before any refusal can
            // leave its old default waiting for the retry (R-51AQN).
            if intent == PromptIntent::Default && run.requests_choices(&draft.text) {
                self.slash.close(window, cx);
            }
            run
        };
        if intent == PromptIntent::Queue {
            if let Run::Prompt(text) = run {
                self.send_prompt(text, intent, &state, window, cx);
            } else {
                self.refusal = Some(ViewRefusal::Static(
                    "Only messages can be queued. Press Enter to run this command.",
                ));
                cx.notify();
            }
        } else {
            self.run_slash(run, &state, window, cx);
        }
    }

    /// Queue exists only while Enter would address a particular turn.
    fn busy_steer(&self) -> Option<u64> {
        self.transcript
            .turn()
            .filter(|_| self.steers() && !self.compacting())
            .map(|turn| turn.turn)
    }

    /// Only this policy gives a message sent during a turn a specific destination.
    fn steers(&self) -> bool {
        self.transcript.meta().mid_turn_behavior == MidTurnBehavior::Steer
    }

    /// Submit the complete draft. An unnamed clear holds it locally until a snapshot proves
    /// the new conversation opened. Unfinished uploads
    /// still count towards the next draft in `offer`. Enter with only whitespace and no chips does nothing. A prompt
    /// that cannot go now stays in the editor, chips included, with the reason: one for an agent that ended, one while
    /// the surface is not connected (nothing here holds it to go later), one while the agent waits for the answer to a
    /// question, one the stream or the supervisor's queue would refuse.
    fn send_prompt(
        &mut self,
        text: String,
        intent: PromptIntent,
        state: &TextInputState,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.refuse_while_compacting(cx) {
            return;
        }
        if self.permission_request.is_some()
            || self
                .transcript
                .meta()
                .permissions
                .as_ref()
                .is_some_and(|offer| {
                    offer.scope
                        == farhelm_proto::direct_agent::permissions::PermissionScope::Immediately
                        && offer.pending.is_some()
                })
        {
            self.refusal = Some(ViewRefusal::Static(PERMISSION_SEND_WAIT));
            cx.notify();
            return;
        }
        if !self.recordings.is_empty() {
            // Unmarking a composition can be the last edit before Enter. Keep its
            // text too, so retrying a refused send can't apply the shift twice.
            self.keep_draft(cx);
        }
        let attachments: Vec<String> = self.chips.iter().map(|chip| chip.path.clone()).collect();
        let names: Vec<HostText> = self.chips.iter().map(|chip| chip.name.clone()).collect();
        if text.trim().is_empty() && attachments.is_empty() {
            return;
        }
        if let Some(closed) = self.closed() {
            self.refusal = Some(ViewRefusal::Static(closed.line(self.exit)));
            cx.notify();
            return;
        }
        let (Some(_), Some(attachment), true) =
            (&self.handle, self.attachment, self.is_live() && !self.inert)
        else {
            self.refusal = Some(ViewRefusal::Static(NOT_CONNECTED_TEXT));
            cx.notify();
            return;
        };
        // The user may think they are answering a blocking question. A permission request goes through the
        // host's separate queue checks, since one from a subagent needn't hold a prompt to the main agent.
        if self.blocking_question() {
            self.refusal = Some(ViewRefusal::Static(question_dock::QUESTION_FIRST_TEXT));
            cx.notify();
            return;
        }
        // A dirty frame can be drawn for the key itself. Never turn Enter on
        // a finished turn into a fresh start or steer an unseen replacement.
        let turn = self.busy_steer();
        if self.steers() {
            let frame = self.prompt_frame.current();
            let reason = if frame.as_ref().and_then(ShownAction::shown) != Some(&turn) {
                Some("The conversation changed. Check it before sending again.")
            } else if intent == PromptIntent::Default
                && turn.is_some()
                && self.stopping.map(|(n, _)| n) == turn
            {
                Some("The turn is stopping. Queue your message or wait for it to finish.")
            } else if intent == PromptIntent::Default
                && !self.recordings.is_empty()
                && !self.transcript.meta().audio_supported
            {
                Some(
                    "Audio support isn't confirmed. Choose a model that accepts audio or remove the recording.",
                )
            } else {
                None
            };
            if let Some(reason) = reason {
                self.refusal = Some(ViewRefusal::Static(reason));
                cx.notify();
                return;
            }
        }
        let steer_turn = turn.filter(|_| intent == PromptIntent::Default);
        // A kept draft from before the check in `offer` may already have too many chips. Refuse it intact before
        // encoding, or the codec's failure would tell the user the prompt was too long. A refusal on that draft
        // already says to remove files. Keep its count of the files that never uploaded too.
        if attachments.len() > DIRECT_AGENT_MAX_ATTACHMENTS {
            if self.attachment_refusal.is_none() {
                self.refuse_attachment(AttachmentRefusal::Limit(too_many_files_text()), cx);
            }
            return;
        }
        // A picked command can replace the filter on send. Keep the draft's ranges in its own
        // spelling if the send fails.
        let mut recordings = self.recordings.clone();
        follow_instructions(&mut recordings, &state.text(cx), &text);
        // Random, so neither another window nor another app can pick the same one, and there is no counter to save.
        let id = uuid::Uuid::new_v4().to_string();
        let input = DirectAgentInput::SendPrompt {
            intent,
            steer_turn,
            synthetic: self.agent_draft(),
            text: text.clone(),
            attachments: attachments.clone(),
            recordings: recordings.clone(),
            prompt_id: id.clone(),
        };
        if let Err(error) = input.encode() {
            self.refusal = Some(match error {
                DirectAgentError::TooLarge { len, max } => ViewRefusal::TooLong { len, max },
                _ => ViewRefusal::Static(TOO_LONG_TEXT),
            });
            cx.notify();
            return;
        }
        let message = Message {
            synthetic: self.agent_draft(),
            text,
            attachments,
            recordings,
            names,
            place: None,
        };
        // A steer takes up room at the host even when it goes straight out.
        let counted = steer_turn.is_some() || !self.takes_prompt_now(intent);
        if let Some(reason) = counted
            .then(|| self.queue_would_refuse(&message, &id, intent, steer_turn))
            .flatten()
        {
            self.refusal = Some(ViewRefusal::Static(reason));
            cx.notify();
            return;
        }
        // Keep the only local copy before emptying the draft, including during an unnamed clear.
        if self.steers() {
            self.voice_generation = self.voice_generation.wrapping_add(1);
        }
        self.actions.borrow_mut().acted(self.chat());
        let dispatch = self.outbox.borrow_mut().send(
            id,
            message,
            intent,
            steer_turn,
            self.transcript.meta().mid_turn_behavior,
        );
        self.retire_missing_attachments();
        if dispatch && let Some(handle) = &self.handle {
            handle.input(attachment, vec![input]);
        }
        state.set_text("", window, cx);
        self.clear_answer_pick();
        self.chips.clear();
        self.recordings.clear();
        self.end_history_walk(HistoryExit::Sent, cx);
        self.follow_slash(false, window, cx);
        self.clear_voice_note();
        self.refusal = None;
        self.attachment_refusal = None;
        self.late_paste = false;
        self.clear_refusal = None;
        self.offline_warning = None;
        // Sending is the user looking at the newest rows: follow them again.
        self.jump = true;
        cx.notify();
    }

    /// Escape, in the editor or on the buttons beside a form's line: one press does the first of these that the frame
    /// on screen offered, whatever the editor holds, so that pressing again and again gets the agent idle (R-ATSYP,
    /// R-DBDAA, R-TS3VJ). The draft stays as it is throughout.
    ///
    /// 1. Put an open form away.
    /// 2. Stop the turn of the user's own prompt still on its way. That is their newest, so it comes before the held
    ///    ones. If the supervisor queued it, the same stop takes it back.
    /// 3. Take back the newest prompt the supervisor holds ([`Self::retract`]).
    /// 4. Stop what else is shown ([`Self::stop_shown`]).
    ///
    /// A press whose target is gone, or that something newer has overtaken, does nothing, never the next thing in its
    /// place. The case this guards: the supervisor sends the newest held prompt on the moment the turn ahead of it
    /// ends, which can be before any frame shows it gone, so a press meant to take that prompt back would otherwise
    /// find the queue empty and stop the turn it just started. The same holds for a prompt queued after the frame on
    /// screen and for a frame drawn but not yet presented. Further presses skip prompts
    /// already asked for on this attachment.
    ///
    /// GPUI draws a dirty window before it dispatches a key, so in practice a stale press lands in the "not on screen"
    /// arm. The comparisons against the live state guard a change that skipped a redraw.
    ///
    /// The answer says whether the press was the editor's, which keeps it from going on to close a tooltip or put focus
    /// help away (R-X7RG1, R-MJM9P): every press aimed at something the user was shown, or made while what they saw is
    /// unknown, is the editor's even when it does nothing. Only an idle press is not. With the conversation covered or
    /// cut off nothing can be stopped. Keep the press to put away a form, protect a waiting prompt or explain why the
    /// stop didn't go out. A held repeat is the editor's too and does nothing, since each press acts on
    /// what the last one left. An open command menu comes before all of this, repeats included: closing it is the layer
    /// manager's.
    pub(super) fn escape(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.slash.is_open(window, cx) {
            return false;
        }
        if focus::key_held(cx) {
            return true;
        }
        let taken = match self.stoppable() {
            Some(shown) => self.escape_shown(&shown, window, cx),
            // The latest frame is not on screen: what the user saw is unknown.
            None if self.conversation_uncovered() => true,
            None if self.dock_open() => {
                self.minimize(window, cx);
                true
            }
            None => {
                let waiting = self.outbox.borrow().entries.iter().any(|e| e.sending())
                    || !self.transcript.held().is_empty();
                // The queue still includes prompts already asked for. The
                // presented offer skipped those and can be a stop instead.
                self.warn_offline(StopKey::Escape, window, cx) || waiting
            }
        };
        cx.notify();
        taken
    }

    /// [`Self::escape`] over a frame that is on screen and showed `shown`.
    fn escape_shown(
        &mut self,
        shown: &Stoppable,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if shown.form || self.dock_open() {
            if shown.form && self.dock_open() {
                self.minimize(window, cx);
            }
            return true;
        }
        if let Some(id) = &shown.sending {
            // The frame still shows it sending. If it's gone or has been overtaken, this press
            // mustn't reach an older held prompt or a turn in its place.
            if !self.can_stop() {
                return true;
            }
            if self.sending_newest().as_ref() != Some(id) {
                return true;
            }
            let dispatch = self.outbox.borrow_mut().take_back_at(
                id,
                Some(cx.background_executor().now()),
                || unreachable!("checked sending ID"),
            );
            // Escape immediately takes this send out of the local clear check, before any host reply.
            self.retire_clear_obstacle();
            if dispatch {
                self.stop(
                    StopTarget::Prompt {
                        prompt_id: id.clone(),
                        if_waiting: Some(IfWaiting::TakeBack),
                    },
                    cx,
                );
            } else {
                // A locally held prompt needs no wire stop, but taking it back
                // is still a new action in this chat.
                self.actions.borrow_mut().acted(self.chat());
            }
            return true;
        }
        let newest = self.held_newest();
        let sent_since = self.sending_newest().is_some();
        if let Some(held) = &shown.held {
            if newest.as_ref() == Some(held) && !sent_since {
                self.retract(held, cx.background_executor().now());
            }
            return true;
        }
        // Queued or sent since that frame.
        if newest.is_some() || sent_since {
            return true;
        }
        self.stop_shown(shown, StopKey::Escape, cx)
    }

    /// The user's newest prompt still on its way on this attachment, by the ID it was sent with.
    fn sending_newest(&self) -> Option<String> {
        self.outbox
            .borrow()
            .entries
            .iter()
            .rfind(|e| e.sending() && !e.requested())
            .map(|e| e.id.clone())
    }

    /// A second press can reach an older prompt before the first confirmation.
    fn held_newest(&self) -> Option<String> {
        let outbox = self.outbox.borrow();
        self.transcript
            .held()
            .iter()
            .rfind(|p| {
                !outbox
                    .entries
                    .iter()
                    .any(|e| e.id == p.prompt_id && e.requested())
            })
            .map(|p| p.prompt_id.clone())
    }

    /// Whether a press has already asked to stop the prompt `id`. The next one then goes past it.
    fn asked_to_stop(&self, id: &str) -> bool {
        self.stopped_prompt
            .as_ref()
            .is_some_and(|(asked, _)| asked == id)
    }

    /// What the frame being drawn shows a press can stop or take back. `naming_unanswered` is whether its activity line
    /// names the change the agent hasn't answered: Escape gives up only on one the user can see.
    fn stoppable_drawn(&self, naming_unanswered: bool) -> Stoppable {
        let turn = self.transcript.turn().map(|turn| turn.turn);
        Stoppable {
            form: self.dock_open(),
            blocking_question: self.blocking_question(),
            sending: self.sending_newest(),
            held: self.held_newest(),
            starting: self.starting(),
            turn,
            compact: self.compact_target().map(str::to_owned),
            request: self
                .transcript
                .ask()
                .filter(|_| turn.is_none())
                .map(|ask| ask.request_id.clone()),
            pending: self
                .unanswered
                .as_ref()
                .filter(|_| naming_unanswered)
                .map(|unanswered| unanswered.change.id),
        }
    }

    /// The prompt whose turn is still unconfirmed, for a stop to name. A
    /// steer names the running turn only if the agent ends up accepting it.
    ///
    /// Ours is the newer, except that one bound for the queue will wait behind the turn of the other: an echoed one's,
    /// or that of an earlier one of ours that went straight to the agent.
    fn starting(&self) -> Option<String> {
        let outbox = self.outbox.borrow();
        let mut first = None;
        let mut newest = None;
        for (index, entry) in outbox
            .entries
            .iter()
            .filter(|e| e.sending() && !e.held())
            .enumerate()
        {
            if entry.requested() || entry.intent == PromptIntent::Queue {
                continue;
            }
            newest = Some(&entry.id);
            if self.takes_at(index, entry.intent) {
                first = Some(&entry.id);
            }
        }
        first
            .cloned()
            .or_else(|| self.transcript.starting().map(str::to_owned))
            .or_else(|| newest.cloned())
    }

    /// What the frame on screen showed a press can act on: `None` while the latest frame drawn is not on screen, or
    /// with the conversation covered.
    fn stoppable(&self) -> Option<Stoppable> {
        let drawn = self.escape_frame.current();
        drawn.as_ref().and_then(ShownAction::shown).cloned()
    }

    /// Ask the supervisor to take back held prompt `id`, keeping its text and attachments to put back in the editor
    /// once the supervisor confirms (R-ATSYP, R-HCKBW). One the supervisor has already sent on is a silent no-op there,
    /// and the echo ends the wait here. Nothing else is cancelled in its place.
    fn retract(&mut self, id: &str, now: Instant) {
        if !self.can_stop() {
            return;
        }
        let Some(prompt) = self
            .transcript
            .held()
            .iter()
            .find(|prompt| prompt.prompt_id == id)
        else {
            return;
        };
        let Some(message) = self
            .recall
            .borrow()
            .message(prompt.into(), &self.outbox.borrow())
        else {
            return;
        };
        let ask = self
            .outbox
            .borrow_mut()
            .take_back_at(id, Some(now), || message);
        if ask {
            self.offline_warning = None;
            self.send_stop(StopTarget::Queued {
                prompt_id: id.to_owned(),
            });
        }
    }

    /// With nothing selected Ctrl+C clears an editable draft. In an empty editor it asks [`Self::stop_shown`] to stop the turn,
    /// even before the turn shows up, leaving the queue alone (R-DBDAA). It doesn't while a blocking form waits:
    /// stopping would withdraw the question, which nobody means by the key that clears a draft (R-ATSYP). Escape gets
    /// there one visible step at a time.
    fn interrupt(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let draft = self
            .composer
            .as_ref()
            .filter(|composer| !composer.state.text(cx).is_empty())
            .map(|composer| composer.state.clone());
        match draft {
            // A locked draft still takes precedence over stopping the turn (R-ATSYP).
            Some(_) if self.replace_locked(cx) => return,
            Some(state) => {
                self.sync_draft(cx);
                // Ctrl+C ends composition, so history needs the visible suffix
                // even when the editor is showing a recalled entry.
                let shown = self.visible_draft(cx);
                self.invalidate_voice_steer();
                state.set_text("", window, cx);
                self.clear_voice_note();
                self.end_history_walk(HistoryExit::Interrupt(Box::new(shown)), cx);
                // set_text raises no edit. A menu left open here would take the next Escape
                // even though the cleared editor has no rows for it to show.
                self.follow_slash(false, window, cx);
            }
            // The field takes Ctrl+C with nothing selected either way (`TextInput::on_interrupt`), so whether a turn
            // was there to stop changes nothing here, unlike Escape's answer.
            None if self.blocking_question() => {}
            None => {
                if let Some(shown) = self.stoppable() {
                    // The live check catches a new question. This one catches a withdrawn
                    // question the user can still see.
                    if !shown.blocking_question {
                        self.stop_shown(&shown, StopKey::CtrlC, cx);
                    }
                } else {
                    self.warn_offline(StopKey::CtrlC, window, cx);
                }
            }
        }
        cx.notify();
    }

    /// A local refusal is all this press can do. In particular it mustn't
    /// settle an earlier stop whose outcome we still don't know.
    /// A cover can leave focus in the editor. Check it even when the key
    /// reached us, and include outages waiting for a manual reconnect.
    fn warn_offline(&mut self, key: StopKey, window: &Window, cx: &App) -> bool {
        let aimed = match key {
            StopKey::Escape => self.offline_stop.escape,
            StopKey::CtrlC => self.offline_stop.interrupt,
        };
        if aimed
            && !self.is_live()
            && !self.retired
            && !self.hidden
            && !self.inert
            && !crate::layers::focus_layer_open(window, cx)
            && self.closed().is_none()
            && ticker::is_active(window, cx)
        {
            // As in stop_shown, the card covers a permission request alone.
            // Consume that Escape without claiming it tried to stop a turn.
            if key == StopKey::Escape && self.offline_stop.request_only && approval_card_open(cx) {
                return true;
            }
            self.offline_warning = Some(key);
            return true;
        }
        false
    }

    /// Stop what the frame on screen showed (R-DBDAA, R-HCKBW): the turn of a prompt on its way, which is the newer, or
    /// else the turn shown. With no turn Escape also refuses the permission request shown, or gives up on the change
    /// the agent hasn't answered. Each is named, so one that is gone when the supervisor handles the stop costs nothing
    /// newer.
    ///
    /// A prompt of ours is named by its ID at once, without waiting for its echo or its turn's start: input on one
    /// attachment stays in order, so the stop follows it. The supervisor may queue it instead of starting a turn.
    /// Ctrl+C then means the turn shown, which that prompt waits behind. Escape already handled the user's
    /// newest send in escape_shown. A second press can still reach an older turn.
    ///
    /// Answers whether the frame showed anything to stop: `false` lets an idle Escape go on to the window
    /// ([`Self::escape`]).
    fn stop_shown(&mut self, shown: &Stoppable, key: StopKey, cx: &App) -> bool {
        if !self.can_stop() {
            return false;
        }
        let open = shown.running().or_else(|| {
            let request_id = shown.request.clone().filter(|_| key == StopKey::Escape)?;
            Some(StopTarget::Request { request_id })
        });
        // What a press after the one that named a prompt can go to instead, or it names the prompt again.
        let further = open.is_some() || (key == StopKey::Escape && shown.pending.is_some());
        let target = match (&shown.starting, open) {
            (Some(id), _) if !further || !self.asked_to_stop(id) => StopTarget::Prompt {
                prompt_id: id.clone(),
                if_waiting: shown
                    .turn
                    .filter(|_| key == StopKey::CtrlC)
                    .map(IfWaiting::Turn),
            },
            (_, Some(open)) => open,
            (_, None) => {
                return match shown.pending.filter(|_| key == StopKey::Escape) {
                    Some(id) => {
                        self.give_up(id, cx);
                        true
                    }
                    None => false,
                };
            }
        };
        // A card over the pane covers the request, wherever the card is drawn (R-WSGMQ), so nothing may refuse it on
        // its own. The stop of an open turn goes out all the same (R-ATSYP). The press held back here is still the
        // editor's, so it neither closes a tooltip nor goes on to focus help.
        // The card may already be gone while the last frame still shows it over the request.
        if let StopTarget::Request { request_id } = &target
            && (approval_card_open(cx)
                || !self.current_ask().is_some_and(|ask| {
                    ask.request.request_id == *request_id
                        && (ask.shown_before_clear || ask.guard.shown().is_some())
                }))
        {
            return true;
        }
        self.stop(target, cx);
        true
    }

    /// Stop the displayed change by ID. If Claude may already have read Clear, or an older supervisor
    /// already switched a Guarded ACP run (R-BWGME), Escape can't cancel it. Show the way out on the
    /// activity line as soon as the user tries.
    fn give_up(&mut self, id: u64, cx: &App) {
        let Some(unanswered) = self
            .unanswered
            .as_mut()
            .filter(|unanswered| unanswered.change.id == id)
        else {
            return;
        };
        match unanswered.change.kind {
            PendingKind::Clear {
                can_give_up: false, ..
            } => unanswered.pressed = true,
            PendingKind::Clear {
                can_give_up: true, ..
            }
            | PendingKind::Settings => {
                self.stop(StopTarget::Pending { id }, cx);
            }
        }
    }

    /// Stop the work named by the activity line when the button was pressed.
    /// A press that began over an earlier frame does nothing.
    fn stop_turn_shown(&mut self, cx: &mut Context<Self>) {
        let drawn = self.escape_frame.current();
        let target = drawn
            .as_ref()
            .and_then(|drawn| drawn.shown_before_press(cx))
            .and_then(Stoppable::running);
        if let Some(target) = target
            && self.can_stop()
        {
            self.stop(target, cx);
        }
        cx.notify();
    }

    /// Whether a stop can go out: this surface is live and usable and its agent still runs.
    fn can_stop(&self) -> bool {
        self.is_live() && !self.inert && self.closed().is_none()
    }

    /// Ask for a stop, and remember what was asked and when, for the activity line (R-ATSYP). Asking again for the same
    /// thing keeps the first time.
    fn stop(&mut self, target: StopTarget, cx: &App) {
        self.offline_warning = None;
        let now = cx.background_executor().now();
        let turn = match &target {
            StopTarget::Turn { turn } => Some(*turn),
            StopTarget::Prompt {
                prompt_id,
                if_waiting,
            } => {
                if !self.asked_to_stop(prompt_id) {
                    self.stopped_prompt = Some((prompt_id.clone(), now));
                }
                match if_waiting {
                    Some(IfWaiting::Turn(turn)) => Some(*turn),
                    Some(IfWaiting::TakeBack) | None => None,
                }
            }
            StopTarget::Compact { request_id } => {
                if self
                    .stopped_compact
                    .as_ref()
                    .is_none_or(|(id, _)| id != request_id)
                {
                    self.stopped_compact = Some((request_id.clone(), now));
                }
                None
            }
            StopTarget::Queued { .. } | StopTarget::Request { .. } | StopTarget::Pending { .. } => {
                None
            }
        };
        if let Some(turn) = turn
            && self.stopping.is_none_or(|(stopping, _)| stopping != turn)
        {
            self.stopping = Some((turn, now));
        }
        self.send_stop(target);
    }

    /// A queued prompt has no turn whose stop time to track. Only the attachment check is common
    /// to taking it back and stopping a turn.
    fn send_stop(&self, target: StopTarget) {
        if self.can_stop()
            && let (Some(handle), Some(attachment)) = (&self.handle, self.attachment)
        {
            self.actions.borrow_mut().stop(&target, self.chat());
            handle.input(attachment, vec![DirectAgentInput::Stop { target }]);
        }
    }

    /// Answer permission request `request_id` with the option the bar showed as `option_id` (R-N40W8: the rendered
    /// option, never a position). Once per request: the bar shows it answered until the supervisor resolves it.
    fn answer(&mut self, request_id: String, option_id: String, cx: &mut Context<Self>) {
        if !self.is_live() || self.inert || self.answering.is_some() {
            return;
        }
        if let (Some(handle), Some(attachment)) = (&self.handle, self.attachment) {
            handle.input(
                attachment,
                vec![DirectAgentInput::RespondPermission {
                    request_id: request_id.clone(),
                    option_id,
                }],
            );
            self.answering = Some(request_id);
        }
        cx.notify();
    }

    /// Capture eligibility before the button takes focus. A press on a clipped option, one begun
    /// inside the guard, or the second or later click of a double-click can't become an answer by
    /// holding it through a scroll or a redraw. Checking `click_count` here mirrors
    /// [`Button::first_click_only`], because this capture listener runs before the button's own
    /// bubble listener.
    fn option_pressed(
        &mut self,
        drawing: u64,
        index: usize,
        event: &MouseDownEvent,
        window: &Window,
        cx: &App,
    ) {
        let ready = self.ask_ready(window, cx);
        if let Some(ask) = &mut self.rendered_ask {
            ask.pressed = (ready
                && ask.drawing == drawing
                && event.button == MouseButton::Left
                && event.click_count <= 1
                && ask.presented(index, window))
            .then_some((index, event.position));
        }
    }

    /// GPUI pairs a click by element id. Require its original primary press on this drawing too,
    /// then repeat the live request and visibility checks at release. Space comes directly
    /// from the button's fresh key-down and needs no pointer press (R-N40W8).
    fn option_clicked(
        &mut self,
        drawing: u64,
        index: usize,
        event: &gpui::ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(ask) = self
            .rendered_ask
            .as_mut()
            .filter(|ask| ask.drawing == drawing)
        else {
            return;
        };
        let eligible = match event {
            gpui::ClickEvent::Keyboard(_) => true,
            gpui::ClickEvent::Mouse(click) => {
                ask.pressed.take() == Some((index, click.down.position))
                    && click.down.button == MouseButton::Left
                    && click.up.button == MouseButton::Left
            }
            // A tap alone carries no evidence that the option was presented at contact.
            gpui::ClickEvent::Touch(_) => false,
        };
        if eligible {
            self.answer_rendered(index, window, cx);
        }
    }

    /// Answer the request the ask bar drew with its `index`th option as drawn (see "Answering by key"), if the drawing
    /// may be answered now ([`Self::ask_ready`]). An option whose ID another option of the request shares is ambiguous:
    /// the supervisor would take the first with that ID, which may not be the one chosen, so it answers nothing.
    fn answer_rendered(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if !self.ask_ready(window, cx) {
            return;
        }
        let Some(ask) = &self.rendered_ask else {
            return;
        };
        let options = &ask.request.options;
        let Some(option) = options.get(index) else {
            return;
        };
        if options.iter().filter(|other| other.id == option.id).count() > 1 {
            return;
        }
        if !ask.presented(index, window) {
            // An option taller than all the available room can be inspected by scrolling but can only
            // be chosen once it fits (for example after widening the window). Never infer consent
            // from seeing different parts at different times.
            ask.options.scroll_to_item(index);
            // A narrow window can cut the whole pane off at its side, which the list's own scrolling can't undo.
            reveal_main_pane(window, cx);
            cx.notify();
            return;
        }
        self.answer(ask.request.request_id.clone(), option.id.clone(), cx);
        // Return on dispatch. Waiting for the acknowledgement could take focus back from a newer edit.
        if self.dock_engaged() && self.answering.is_some() {
            self.return_from_answers(window, cx);
        }
    }

    /// Whether the editor holds a draft as the answer keys see it: any text, even a space, or a completed attachment.
    /// A completed attachment alone is a prompt. An upload still in progress isn't (R-1S9PD).
    fn has_draft(&self, cx: &App) -> bool {
        !self.chips.is_empty()
            || self
                .composer
                .as_ref()
                .is_some_and(|composer| !composer.state.text(cx).is_empty())
    }

    /// Both refusal and answering need the same question. IDs can survive a change of choices or a reconnect.
    /// The caller still checks presentation, since drawing alone doesn't put the question on screen.
    fn current_ask(&self) -> Option<&RenderedAsk> {
        let ask = self.rendered_ask.as_ref()?;
        (ask.connection == self.connection && ask.request.same_ask_content(self.transcript.ask()?))
            .then_some(ask)
    }

    /// Keys and clicks can answer only the waiting request (R-N40W8, R-K1HWE). The drawing must show the
    /// same action and ordered choices on the current connection. The request ID must be unique since the supervisor
    /// takes the first matching request. The bar must be uncovered now ([`Self::ask_uncovered`]), not only when it was
    /// last drawn, since a click can arrive before the draw that notices a dialog. No answer may be in flight, and
    /// [`ASK_GUARD`] must have passed since presentation, or since the editor last emptied. A changed request must be
    /// drawn and presented again. Whether the editor holds a draft now ([`Self::has_draft`]) is the caller's to ask,
    /// since Alt with a digit and clicks answer past one. Only a draft gone since the last draw counts here, because the
    /// draw that starts its guard is still to come.
    ///
    /// The bar's look comes from here too ([`Self::ask_bar`]), so this must stay about the request as a whole. What
    /// refuses a single option (one partly out of view, or one whose ID another option shares) belongs in
    /// [`Self::answer_rendered`]: here it would dim and refuse the request's good options with it. The look is only as
    /// fresh as the last draw, so every handler still asks for itself.
    fn ask_ready(&self, window: &Window, cx: &App) -> bool {
        let Some(ask) = self.current_ask() else {
            return false;
        };
        self.transcript.ask_unique()
            && self.ask_uncovered(window, cx)
            && self.answering.is_none()
            && (!ask.drafted || self.has_draft(cx))
            && ask.guard.elapsed(cx)
    }

    /// Whether the user can see the ask bar and act on it now: the surface is live (so no reconnect card is over it)
    /// and not inert, no layer that takes focus is open, no agent approval card is waiting, and the window is active. The
    /// one test for arming the guard and for accepting an answer (R-N40W8, R-K1HWE). A surface behind another tab or
    /// session isn't drawn at all, which [`Self::tab_hidden`] handles.
    ///
    /// An approval card takes no focus, so the layer check misses it. It counts wherever it is drawn, even clear of the
    /// bar (R-WSGMQ). Whether the two overlap is only known once both are laid out, which is too late for a key pressed
    /// just as the card arrives ([`approval_card_open`]).
    ///
    /// The slash menu doesn't count. It never takes focus, and it draws clear of the bar or not at all (R-RWZ0K,
    /// R-51AQN). Ask the ticker rather than the window about activity, since headless Mutter calls every window
    /// inactive (R-ARD2Y, R-SF45Q).
    fn ask_uncovered(&self, window: &Window, cx: &App) -> bool {
        self.is_live()
            && !self.inert
            && !crate::layers::focus_layer_open(window, cx)
            && !approval_card_open(cx)
            && ticker::is_active(window, cx)
    }

    /// Something covered the surface or took it away, so whatever waits for an answer has to be seen again first: the
    /// permission request and the form alike. Every such event goes through here, so that neither can miss one.
    fn disarm_guards(&mut self) {
        self.disarm_ask();
        self.disarm_dock();
    }

    /// Make the waiting request, if one is drawn, wait for a new presentation and guard ([`RenderedAsk::disarm`]).
    fn disarm_ask(&mut self) {
        if let Some(ask) = &mut self.rendered_ask {
            ask.disarm();
        }
    }

    /// Tab from chat or the open question visits each answer even when the platform skips buttons.
    /// Resume the window's walk from the field after the last answer. Otherwise Tab would cycle
    /// from the last button to the field and back into the same request forever.
    fn tab_to_answer(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(ask) = &self.rendered_ask else {
            return false;
        };
        let next = match ask.focused_button(window) {
            Some(index) => index + 1,
            None if self.form_can_tab_to_answer(window, cx) && self.ask_uncovered(window, cx) => 0,
            None if self.editor_has_focus(window, cx)
                && self.ask_uncovered(window, cx)
                && self
                    .composer_state()
                    .is_some_and(|state| !state.is_composing(window, cx)) =>
            {
                0
            }
            None => return false,
        };
        if let Some(button) = ask.buttons.get(next).cloned() {
            self.remember_answer_field(window, cx);
            focus::focus_control(&button, &focus::Mark::take(cx), window, cx);
            cx.notify();
            return true;
        }
        if next != 0 {
            self.return_from_answers(window, cx);
        }
        false
    }

    /// Leaving the answers is navigation. Consume repeats too, so holding Escape cannot also
    /// take back a queued message or stop the agent.
    fn leave_answers(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self
            .rendered_ask
            .as_ref()
            .and_then(|ask| ask.focused_button(window))
            .is_none()
        {
            return false;
        }
        if !focus::key_held(cx) {
            self.return_from_answers(window, cx);
            cx.notify();
        }
        true
    }

    /// The focused button normally activates on Enter. Consume that key even without a pick,
    /// or a Tab meant only to inspect the first answer would authorize it (R-N40W8).
    /// Space and the direct shortcuts retain their own activation rules.
    fn answer_navigation(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = event.keystroke.key.as_str();
        if event.keystroke.modifiers.modified() || !matches!(key, "up" | "down" | "enter") {
            return false;
        }
        let Some(index) = self
            .rendered_ask
            .as_ref()
            .and_then(|ask| ask.focused_button(window))
        else {
            return false;
        };
        if event.is_held
            || !self.ask_ready(window, cx)
            || self
                .composer_state()
                .or_else(|| self.question_input_state())
                .is_some_and(|state| state.is_composing(window, cx))
        {
            return true;
        }
        let Some(ask) = &mut self.rendered_ask else {
            return true;
        };
        if key == "enter" {
            if ask
                .pick
                .as_ref()
                .is_some_and(|(picked, _)| *picked == index)
            {
                self.answer_rendered(index, window, cx);
            }
            return true;
        }

        // At an edge the arrow selects the focused button, including a request with just one option.
        let next = if key == "up" {
            index.saturating_sub(1)
        } else {
            (index + 1).min(ask.buttons.len() - 1)
        };
        let button = &ask.buttons[next];
        ask.pick = None;
        focus::focus_control(button, &focus::Mark::take(cx), window, cx);
        if button.is_focused(window) {
            let blur = cx.on_blur(button, window, |view, _, cx| {
                view.clear_answer_pick();
                cx.notify();
            });
            ask.pick = Some((next, blur));
            ask.options.scroll_to_item(next);
        }
        cx.notify();
        true
    }

    /// A draft can change without moving focus, for instance when an upload finishes.
    fn clear_answer_pick(&mut self) {
        if let Some(ask) = &mut self.rendered_ask {
            ask.pick = None;
        }
    }

    /// Alt with a digit works from chat. Plain letters and digits work only on an answer button.
    /// No shortcut works while an input method composes or
    /// before the guard. It reads the keystroke alone, so it cannot tell a repeat from a press: the caller
    /// ([`Self::key_down`]) asks only for fresh presses.
    fn ask_key(
        &self,
        keystroke: &gpui::Keystroke,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<usize> {
        if !self.ask_ready(window, cx) {
            return None;
        }
        let ask = self.rendered_ask.as_ref()?;
        let options = &ask.request.options;
        let composer = self.composer.as_ref()?;
        if ask.copy.is_focused(window)
            || (self.dock_engaged() && ask.focused_button(window).is_none())
            || composer.state.is_composing(window, cx)
        {
            return None;
        }
        let modifiers = keystroke.modifiers;
        let digit = keystroke
            .key
            .parse::<usize>()
            .ok()
            .filter(|digit| (1..=9).contains(digit))
            .map(|digit| digit - 1)
            .filter(|&index| index < options.len());
        if modifiers.alt
            && !(modifiers.control || modifiers.platform || modifiers.shift || modifiers.function)
        {
            return digit;
        }
        if modifiers.modified() || ask.focused_button(window).is_none() {
            return None;
        }
        let first_of = |kinds: &[PermissionOptionKind]| {
            kinds
                .iter()
                .find_map(|wanted| options.iter().position(|option| option.kind == *wanted))
        };
        match keystroke.key.as_str() {
            "y" => first_of(&[PermissionOptionKind::AllowOnce]),
            "a" => first_of(&[PermissionOptionKind::AllowAlways]),
            "n" => first_of(&[
                PermissionOptionKind::RejectOnce,
                PermissionOptionKind::RejectAlways,
            ]),
            _ => digit,
        }
    }

    /// The surface's own key listener, in the capture phase so a key it takes never types into the editor: the ask's
    /// answer keys, the transcript's paging keys, and Linux's copy chord for a transcript selection. Kit's text field
    /// binds none of these keys, so each reaches here; everything else goes on to the editor untouched.
    ///
    /// Only a fresh press answers the ask (R-N40W8, R-K1HWE). A held key's auto-repeat is left alone, not consumed, so
    /// it types into the editor as any held key does there. A plain key with no native key identity, which is how
    /// a Wayland input method's committed character arrives, never answers either. Alt with a digit still answers.
    /// The paging keys and the copy chord still act on repeats, as scrolling and copying are harmless to repeat.
    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        let modifiers = keystroke.modifiers;
        let only_shift = modifiers.shift
            && !(modifiers.control || modifiers.alt || modifiers.platform || modifiers.function);
        if only_shift && matches!(keystroke.key.as_str(), "pageup" | "pagedown") {
            cx.stop_propagation();
            self.page(keystroke.key == "pageup", cx);
            return;
        }
        let linux_copy = THIS_PLATFORM == Platform::Linux
            && modifiers.control
            && modifiers.shift
            && !(modifiers.alt || modifiers.platform || modifiers.function)
            && keystroke.key == "c";
        if linux_copy && self.selected_rows().is_some() {
            cx.stop_propagation();
            self.copy_selection(cx);
            return;
        }
        // Leave plain Enter repeats to the composer. Its capture listener
        // records the held bit for Submitted. Stopping the raw key here
        // would let a submission arrive without that evidence.
        // A Mac leaves Ctrl+Enter unbound. Linux can deliver it as Kit's
        // secondary Enter action instead (caught on the same root below).
        if (self.steers() || self.compacting())
            && modifiers.control
            && !(modifiers.alt || modifiers.shift || modifiers.platform || modifiers.function)
            && keystroke.key == "enter"
            && self.editor_has_focus(window, cx)
        {
            cx.stop_propagation();
            if !event.is_held {
                self.submit_as(PromptIntent::Queue, window, cx);
            }
            return;
        }
        if self.answer_navigation(event, window, cx) || self.dock_key(event, window, cx) {
            cx.stop_propagation();
            return;
        }
        if !self.dock_open() && self.editor_has_focus(window, cx) {
            self.editor_used(cx);
        }
        // A key held while focus moves onto an answer can outlast the guard. Only a fresh press
        // there can choose the option, even if the editor is empty.
        if event.is_held {
            return;
        }
        // Nor does a plain key with no physical key behind it. On Wayland a single ASCII character an input method
        // commits (GPUI notes IBus taking plain letters this way) arrives as an unmodified key-down with no native
        // identity and is never marked held, so a held key's repeats re-committed by the input method would each look
        // like a new press. Only such commits, replayed keystrokes and injected or simulated keys lack the identity
        // (`vendor/README.md`, "The patch layers", native-key); a key press from the keyboard carries its XKB name or
        // macOS keycode, so this costs typing nothing, and the committed letter types into the editor instead. A macOS input method's
        // text never reaches this listener (it goes straight to the editor), and Alt with a digit never comes from a
        // commit.
        if event.native_key.is_none() && !keystroke.modifiers.modified() {
            return;
        }
        if let Some(index) = self.ask_key(keystroke, window, cx) {
            cx.stop_propagation();
            self.answer_rendered(index, window, cx);
        }
    }

    /// Kit binds plain page keys on the composer before any key listener.
    /// Borrow them only while the editor owns an overflowing menu note.
    /// The transcript keeps its separate Shift chords.
    fn page_menu(&self, up: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.editor_has_focus(window, cx)
            && self.slash_shown_open(window, cx).is_some()
            && let Some(composer) = &self.composer
            && !composer.state.holds_marked_text(cx)
            && self.slash.page_note(up)
        {
            cx.stop_propagation();
            window.refresh();
        }
    }

    /// Page the transcript up or down by its visible height, as Shift+PageUp and Shift+PageDown page a terminal's
    /// scrollback. A table's pinned heading and scrollbar are in place of rows, which must not be skipped.
    fn page(&mut self, up: bool, cx: &mut Context<Self>) {
        let page = (self.scroll.bounds().size.height - self.tables.shown.off_page(up))
            .max(self.metrics.line_height());
        let max = self.scroll.max_offset().y;
        let offset = self.scroll.offset();
        let y = if up {
            (offset.y + page).min(px(0.))
        } else {
            (offset.y - page).max(-max)
        };
        self.scroll.set_offset(point(offset.x, y));
        cx.notify();
    }

    /// A key pressed with focus inside the transcript, before the control with focus gets it. The page keys of the
    /// transcript's stop and a table's have to leave out what is in place of rows too, as [`Self::page`] does. The
    /// component layer, which handles them, doesn't know about headings, so this takes them while there is one or a
    /// scrollbar, and leaves them to it otherwise.
    ///
    /// End is the component layer's too, but at the bottom it moves nothing, and then nobody could tell that the user
    /// asked for the newest rows. So it is noted here, where only a key meant for the transcript arrives. The editor's
    /// End never does.
    fn page_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let up = match event.keystroke.key.as_str() {
            "end" if !event.keystroke.modifiers.modified() => {
                self.jump = true;
                cx.notify();
                return;
            }
            "pageup" => true,
            "pagedown" => false,
            // On any other control in the transcript, Space presses it.
            "space"
                if self.transcript_stop.is_focused(window) || self.tables.stop_focused(window) =>
            {
                false
            }
            _ => return,
        };
        let covered = self.tables.shown.off_page(up);
        if covered > px(0.) {
            scroll_page_beside(event, &self.scroll, covered, window, cx);
        }
    }

    /// An empty editor beside a permission request swallows repeats, but
    /// a fresh Up can still start a walk. Don't advertise Up during that
    /// guard. The note draws before the answer bar, so its caller must
    /// check the current request rather than the previous frame's buttons.
    fn guards_history_repeats(&self, waiting: bool, cx: &App) -> bool {
        waiting && self.history.is_none() && !self.has_draft(cx)
    }

    /// The editor offered Up or Down: take up a form that opened over it, move the open slash-command menu's highlight,
    /// or walk prompt history. Only the buttons can take an arrow as a choice.
    fn vertical(
        &mut self,
        vertical: Vertical,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.dock_arrow(vertical, window, cx) {
            return true;
        }
        let Some(state) = self
            .composer
            .as_ref()
            .map(|composer| composer.state.clone())
        else {
            return false;
        };
        if state.holds_marked_text(cx) {
            return false;
        }
        // The open slash-command menu takes the arrows ahead of the prompt history, even on a wrapped row.
        if self.slash_shown_open(window, cx).is_some() {
            if let Some(row) = self.slash.step(vertical) {
                self.choose_row(row, true, cx);
            }
            return true;
        }
        // A repeat crossing from the slash menu into an empty editor must not recall an old prompt
        // while a permission request waits (R-7H6BW).
        if self.guards_history_repeats(self.rendered_ask.is_some(), cx)
            && crate::focus::key_held(cx)
        {
            return true;
        }
        let older = matches!(vertical, Vertical::Up);
        if !older && self.history.is_none() {
            return false;
        }
        if self
            .history
            .as_ref()
            .is_none_or(|walk| walk.recall_caret.is_none())
        {
            let (row, rows) = state.caret_visual_row(cx);
            if (older && row != 0) || (!older && row + 1 != rows) {
                return false;
            }
        }
        self.browse(older, &state, window, cx)
    }

    /// A selection change can end arrow recall. The same observer sees a composition
    /// end even when Kit has no further edit to report.
    fn composer_moved(&mut self, cx: &mut Context<Self>) {
        if let Some(walk) = &mut self.history
            && let Some(at) = walk.recall_caret
            && let Some(composer) = &self.composer
            && composer.state.selections(cx) != [(at..at, false)]
        {
            walk.recall_caret = None;
        }

        // An empty preedit can cancel a mark without an edit event, leaving
        // only the upload's saved copy out of date. A final
        // notification from a replaced editor must leave its successor's copy alone.
        if self.history.is_none()
            && let Some(composer) = &self.composer
            && !composer.state.holds_marked_text(cx)
            && self.attachments.read(cx).is_attached(cx.entity_id())
            && (composer.state.text(cx).as_ref() != self.slash.draft.text
                || !self.draft_is_current(cx))
        {
            self.keep_draft(cx);
        }
    }

    /// Compare the same fields as `shown_draft` in place, without cloning the
    /// draft on every caret movement. The store drops drafts with neither text
    /// nor chips.
    fn draft_is_current(&self, cx: &App) -> bool {
        let Some(saved) = drafts::prompt_ref(&self.target.session, cx) else {
            return self.slash.draft.text.is_empty() && self.chips.is_empty();
        };
        saved.synthetic == self.agent_draft()
            && saved.draft == self.slash.draft
            && saved.recordings == self.recordings
            && saved
                .attachments
                .iter()
                .map(|(name, path)| (name, path))
                .eq(self.chips.iter().map(|chip| (&chip.name, &chip.path)))
    }

    /// A missing reminder follows its undelivered ID. A matching echo or local
    /// fallback can already have provided everything the list itself omitted.
    fn missing_attachments(&self) -> impl Iterator<Item = &UndeliveredPrompt> {
        let recall = self.recall.borrow();
        self.transcript.undelivered().iter().filter(move |item| {
            recall.missing.contains(&item.prompt_id) && !recall.dismissed.contains(&item.prompt_id)
        })
    }

    /// Sending acknowledges just the reminders on this list. A later loss
    /// still deserves a warning, even when it carries an identical message.
    fn retire_missing_attachments(&self) {
        let mut recall = self.recall.borrow_mut();
        let Recall {
            dismissed, missing, ..
        } = &mut *recall;
        dismissed.extend(missing.iter().cloned());
    }

    /// The prompt history, oldest first. Start with the host's conversation and undelivered messages,
    /// then the drafts the user cleared or a history walk left
    /// behind and the prompts handed back that found the editor taken, then the prompts the supervisor holds and those
    /// on their way, with a repeat right after itself shown once. A file alone makes a visible choice (R-F8PMQ).
    /// Each entry carries its kind. A submitted message never borrows the command of a kept draft with identical text.
    fn history_entries(&self, cx: &App) -> Vec<HistoryEntry> {
        let outbox = self.outbox.borrow();
        let recall = self.recall.borrow();
        let submitted = |id: Option<&str>, message: &Message| HistoryEntry {
            source: id.map(|id| HistorySource::Prompt(id.to_owned())),
            payload: message.history_draft(),
        };
        let recalled = |prompt: RecallPrompt<'_>| {
            recall
                .message(prompt, &outbox)
                .map(|message| submitted(prompt.id, &message))
        };
        let mut entries: Vec<_> = self
            .transcript
            .recall_prompts()
            .filter_map(recalled)
            .collect();
        entries.extend(
            drafts::prompt_history(&self.target.session, cx)
                .iter()
                .enumerate()
                .map(|(index, draft)| HistoryEntry {
                    source: Some(HistorySource::Local(index)),
                    payload: draft.clone(),
                }),
        );
        // A snapshot can retain a local copy for an ID the host already shows.
        let local = outbox.entries.iter().filter(|entry| {
            entry.payload.place != Some(Place::Editor)
                && !entry.listed()
                && !self.transcript.has_prompt(&entry.id)
        });
        entries.extend(
            local
                .clone()
                .filter(|e| !e.sending())
                .map(|e| submitted(Some(&e.id), &e.payload)),
        );
        entries.extend(
            self.transcript
                .listed()
                .filter_map(|listed| recalled(listed.into())),
        );
        entries.extend(
            local
                .filter(|e| e.sending())
                .map(|e| submitted(Some(&e.id), &e.payload)),
        );
        // Blank entries go first, so that the same prompt on either side of one still shows once.
        entries.retain(|entry| entry.payload.recallable());
        // A different description or menu state alone doesn't add a recall choice.
        // Keep the latest label and whether Enter should reopen the menu.
        // dedup_by drops the first argument, which here is the newer draft.
        entries.dedup_by(|new, old| {
            let (newer, older) = (&new.payload, &old.payload);
            if newer.draft.text != older.draft.text
                || !newer.draft.kind.same_meaning(&older.draft.kind)
                || newer.attachments != older.attachments
                || newer.recordings != older.recordings
            {
                return false;
            }
            std::mem::swap(new, old);
            true
        });
        entries
    }

    /// Commit the replacement draft and its history and notice changes together (R-F8PMQ, R-A70GF).
    /// Call only after the editor and chips reflect the action. For edits the menu must also have followed
    /// the new text so the UI session keeps the right pick. Refusals and menu fills leave the walk alone.
    /// Call even outside a walk. The view still closes the menu after clearing the editor.
    fn end_history_walk(&mut self, exit: HistoryExit, cx: &mut Context<Self>) {
        let pending = self.attachments.read(cx).draft_uploads();
        self.replace_draft(exit, pending, cx);
    }

    /// A newly accepted drop may have just joined the queue. Only earlier uploads
    /// follow the draft the walk set aside.
    fn replace_draft(&mut self, exit: HistoryExit, pending: usize, cx: &mut Context<Self>) {
        self.forget_compact_draft();
        if !matches!(exit, HistoryExit::Edit) {
            self.agent_clears = None;
            forget_instructions(&mut self.recordings);
        }
        let empty = !self.has_draft(cx);
        // A recalled file alone has no text edit to mark its removal.
        if empty && self.agent_draft() {
            self.agent_clears = None;
        }
        // Each exit commits the shown choice. Even a command or Ctrl+C clears
        // only text, leaving that choice's chips and pending slots in the editor.
        let resume = self.history.as_ref().and_then(|walk| match walk.shown {
            Some(HistorySource::Local(index)) => Some(index),
            _ => None,
        });
        let displaced = exit.apply(
            &mut self.history,
            drafts::prompt_history_mut(&self.target.session, cx),
            &mut self.outbox.borrow_mut(),
            &mut self.slash,
            pending != 0,
            empty,
        );
        if let Some(index) = displaced
            && pending != 0
        {
            // A displaced recording can later follow its recalled owner back to an
            // empty editor. Its original permission to auto-submit cannot follow it.
            self.voice_generation = self.voice_generation.wrapping_add(1);
            self.attachments
                .update(cx, |queue, _| queue.displace(index, pending));
        }
        // Move the old draft's slots first. Otherwise they can claim the uploads
        // the recalled entry just brought back to the editor.
        if let Some(index) = resume {
            self.attachments
                .update(cx, |queue, _| queue.resume_uploads(index));
        }
        self.keep_draft(cx);
    }

    /// Step the history walk one entry `older` or newer, starting one from the draft. Past the newest entry the draft
    /// comes back and the walk ends. `false` when there is nothing to walk, so the arrow moves the caret instead.
    ///
    /// The history can empty under a walk: its only entry was a prompt the host held, and another viewer took it back
    /// or a failed run dropped it. The walk then has no entry to step to, and either arrow ends it, back to the draft
    /// it set aside. Treating that as nothing to walk would strand the draft: the editor would go on showing the gone
    /// entry, the arrows would only move the caret, and the next edit would keep the entry over the draft (R-F8PMQ).
    fn browse(
        &mut self,
        older: bool,
        state: &TextInputState,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.replace_locked(cx) {
            return false;
        }
        let entries = self.history_entries(cx);
        if entries.is_empty() && self.history.is_none() {
            return false;
        }
        // Reinstalling the oldest entry would put the caret back at the end on every Up.
        // With no ID, the walk follows the position, just as in Browse::step.
        if older
            && let Some(walk) = &self.history
            && let Some(first) = entries.first()
            && first.source == walk.shown
            && (walk.shown.is_some() || walk.index == 0)
        {
            return walk.recall_caret.is_some();
        }
        let walk = match self.history.take() {
            Some(walk) => walk.step(older, &entries),
            None if older => {
                self.keep_draft(cx);
                Browse {
                    index: entries.len() - 1,
                    shown: None,
                    draft: self.shown_draft(),
                    selections: state.selections(cx),
                    recall_caret: None,
                    chip_ids: self.chips.iter().map(|chip| chip.id).collect(),
                }
            }
            None => return false,
        };
        let (mut shown, selections, history) = walk.show(&entries);
        // A command set aside with Ctrl+C is also recallable. Recalling it
        // doesn't authorize a new compaction, even after the menu returns.
        if history.is_some()
            && matches!(
                shown.draft.kind,
                DraftKind::TypedCompact
                    | DraftKind::Picked {
                        row: Entry::Builtin(slash::Builtin::Compact),
                        ..
                    }
            )
        {
            shown.draft.kind = DraftKind::Message;
        }
        self.history = history;
        self.show_draft(shown);
        self.clear_voice_note();
        if self.refusal == Some(ViewRefusal::Static(CHOICES_ROOM_TEXT)) {
            self.refusal = None;
        }
        // Clear Undo across prompts. A completion would let Undo bring back another entry's text
        // without its chips or its command identity.
        state.replace_prompt(self.slash.draft.text.clone(), selections, window, cx);
        // A walk is not an edit, so it never opens the menu (R-51AQN); nor may a menu already registered but hidden
        // for lack of room (`slash::MENU_MIN_ROOM`) come back over the entry once there is room again.
        self.slash.close(window, cx);
        cx.notify();
        true
    }

    /// Install the same payload on remount and recall. Give every button a fresh
    /// identity so a late press can never remove another choice's chip.
    fn show_draft(&mut self, draft: PromptDraft) {
        self.forget_compact_draft();
        self.clear_answer_pick();
        self.slash.draft = draft.draft;
        self.agent_clears = draft.synthetic.then_some(0);
        self.recordings = draft.recordings;
        self.chips.clear();
        for (name, path) in draft.attachments {
            self.add_chip(name, path);
        }
    }

    /// The user edited the draft: a history walk ends where it stands, the edited entry becoming the draft and the
    /// draft the walk set aside going to the prompt history ([`Self::end_history_walk`], R-F8PMQ), the draft is kept
    /// for the UI session, and the slash-command menu follows the new text, opening if it now asks for one. Only a
    /// user's edit reaches here (`set_text` reports none), so a draft restored on remount or shown by a history walk
    /// never opens the menu (R-51AQN).
    fn composer_changed(
        &mut self,
        start: Option<usize>,
        mark: Option<usize>,
        undo: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.editor_used(cx);
        self.invalidate_voice_steer();
        // Restoring the original spelling can mean the user cancelled composition.
        // A changed document, unlike that cancellation, proves the mark committed.
        let start = start.or_else(|| {
            mark.filter(|_| {
                self.composer.as_ref().is_some_and(|composer| {
                    self.slash.draft.text != composer.state.text(cx).as_ref()
                })
            })
        });
        if start.is_some() {
            self.apply_draft_edit(start, undo, cx);
            self.clear_voice_note();
            self.offline_warning = None;
            self.clear_refusal = None;
            self.late_paste = false;
            self.follow_slash(true, window, cx);
            self.end_history_walk(HistoryExit::Edit, cx);
        } else {
            // An unchanged marked callback (such as a cancelled composition) must
            // still drop any provisional upload snapshot kept while composing
            // without ending an active prompt-history walk or reopening the slash menu.
            self.keep_draft(cx);
        }
        // The next draw restarts the permission guard if the edit emptied the draft.
        cx.notify();
    }

    /// The editor and its outgoing message agree on who supplied the draft,
    /// including after Undo restores a recalled prompt.
    pub(super) fn agent_draft(&self) -> bool {
        self.agent_clears == Some(0)
    }

    /// Keep the user's draft and chips for the UI session ([`drafts::keep_prompt`]), so a view made again for the
    /// session opens on them. Called after every change, the user's and the view's own (`set_text` reports none), and
    /// after every change to the pick. A walk always saves the complete set-aside draft.
    /// Even filling a recalled `/model` leaves that draft alone (R-F8PMQ).
    fn keep_draft(&mut self, cx: &mut App) {
        self.sync_draft(cx);
        self.keep_current_ranges(cx);
    }

    /// Save ranges already measured in the new text. Restoring a prompt and
    /// inserting a voice instruction both supply their own ranges.
    fn keep_current_ranges(&self, cx: &mut App) {
        // An editor notification can survive the frame that drew the old conversation.
        if self.retired {
            return;
        }
        let draft = self
            .history
            .as_ref()
            .map_or_else(|| self.visible_draft(cx), |walk| walk.draft.clone());
        drafts::keep_prompt(&self.target.session, draft, cx);
    }

    /// A new view or a history entry gets the visible text without the IME
    /// that could cancel it. Move ranges and interpret the word on that copy alone.
    fn visible_draft(&self, cx: &App) -> PromptDraft {
        let mut draft = self.shown_draft();
        if let Some(composer) = &self.composer
            && composer.state.holds_marked_text(cx)
        {
            let text = composer.state.text(cx);
            let before = &draft.draft.text;
            follow_instructions(&mut draft.recordings, before, &text);
            if before != text.as_ref() {
                draft.draft.kind.edit(before, &text, None);
                draft.draft.reopen = false;
                draft.draft.text = text.to_string();
            }
        }
        draft
    }

    /// Snapshot the committed draft for Up, leaving button ids on this view.
    fn shown_draft(&self) -> PromptDraft {
        PromptDraft {
            synthetic: self.agent_draft(),
            draft: self.slash.draft.clone(),
            recordings: self.recordings.clone(),
            attachments: self
                .chips
                .iter()
                .map(|chip| (chip.name.clone(), chip.path.clone()))
                .collect(),
        }
    }

    /// Only committed edits can change the live draft's meaning. An upload can
    /// finish while the user can still cancel a marked suffix on a returned
    /// `/clear`. Forgetting that it was a message would let Enter run the command.
    fn sync_draft(&mut self, cx: &App) {
        if self
            .composer
            .as_ref()
            .is_some_and(|composer| composer.state.holds_marked_text(cx))
        {
            return;
        }
        self.apply_draft_edit(None, false, cx);
    }

    /// A reported edit can replace the first word with itself. A read of the draft alone
    /// can tell us only that its bytes changed, as when an input method committed text.
    fn apply_draft_edit(&mut self, start: Option<usize>, undo: bool, cx: &App) {
        if let Some(composer) = &self.composer {
            let text = composer.state.text(cx);
            let draft = &mut self.slash.draft;
            if start.is_some() || draft.text != text.as_ref() {
                if let Some(ask) = &mut self.rendered_ask {
                    ask.pick = None;
                }
                // The kept copy may be a different prompt during a walk. Move ranges
                // while we still have the previous spelling of this exact entry.
                follow_instructions(&mut self.recordings, &draft.text, &text);
                draft.kind.edit(&draft.text, &text, start);
                // Typing the same words back after a clear is a human prompt.
                // Only undoing that clear can restore the previous source.
                if let Some(clears) = &mut self.agent_clears {
                    if !undo && !draft.text.is_empty() && text.is_empty() {
                        *clears += 1;
                    } else if undo && draft.text.is_empty() && !text.is_empty() {
                        *clears = clears.saturating_sub(1);
                    }
                }
                draft.text = text.to_string();
                draft.reopen = false;
            }
        }
    }

    // ---- The slash-command menu --------------------------------------------------------------------------------------

    /// Keep the last committed rows while an input method composes the filter.
    /// Until Kit reports the edit, leave them without a highlight. The strip
    /// mustn't offer to run or complete a row for different text.
    pub(super) fn slash_shown(&self, cx: &App) -> Option<Rc<Shown>> {
        let text = self.composer.as_ref()?.state.text(cx);
        let mut shown = self.slash.shown()?.clone();
        if shown.draft != text.as_ref() {
            Rc::make_mut(&mut shown).highlighted = None;
        }
        Some(shown)
    }

    /// A suggested row is not a choice. Advertise Enter only for a
    /// live pick or an exact unique name that resolves to this row.
    pub(super) fn permission_enter_selects(&self, entry: &Entry) -> bool {
        let meta = self.transcript.meta();
        let draft = &self.slash.draft;
        let run = entry.run(meta);
        matches!(run, Run::Permission { .. })
            && (draft
                .kind
                .pick()
                .is_some_and(|pick| pick.same_action(entry))
                || slash::typed(&draft.text, meta) == run)
    }

    /// Tab completes a permission choice only if it is the sole one listed or
    /// the user picked it. The default highlight is no choice (R-51AQN).
    pub(super) fn permission_tab_completes(&self, entry: &Entry, rows: usize) -> bool {
        rows == 1
            || self
                .slash
                .draft
                .kind
                .pick()
                .is_some_and(|pick| pick.same_action(entry))
    }

    /// The editor can occupy only one pane of a split window.
    pub(super) fn slash_width(&self) -> Option<Pixels> {
        self.slash.anchor_width()
    }

    /// The session's agent as the slash-command menu marks and names its commands ([`slash::AgentOrigin`]).
    pub(super) fn slash_agent(&self) -> slash::AgentOrigin {
        self.agent
    }

    /// The arrows and strip follow the last layout. Enter, Tab and clicks
    /// also check what was presented ([`Self::slash_target`]). Escape still
    /// closes the popover even if it has no room for a single row.
    fn slash_shown_open(&self, window: &Window, cx: &App) -> Option<Rc<Shown>> {
        if !self.slash.is_open(window, cx) || self.slash.lacks_room(window) {
            return None;
        }
        self.slash_shown(cx)
    }

    /// An edit, a request for setting choices or Enter over a fragment can open a menu.
    /// Remember whether it matched, so Enter knows what a later close meant.
    fn follow_slash(&mut self, may_open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.refusal == Some(ViewRefusal::Static(CHOICES_ROOM_TEXT)) {
            self.refusal = None;
        }
        if self.slash.draft.kind == DraftKind::Typed
            && self.slash.draft.text == "/compact"
            && self.transcript.meta().compact_supported
        {
            self.slash.draft.kind = DraftKind::TypedCompact;
        }
        self.slash.change(
            may_open,
            self.agent,
            &self.transcript,
            self.is_live(),
            window,
            cx,
        );
        self.slash.draft.reopen = self.slash.is_open(window, cx);
        cx.notify();
    }

    /// Escape gives up the highlight. A command already in the draft stays picked.
    pub(super) fn dismiss_slash(&mut self, cx: &mut Context<Self>) {
        self.slash.draft.reopen = false;
        if matches!(
            self.slash.draft.kind,
            DraftKind::Picked { written: false, .. }
        ) {
            self.slash.draft.kind = DraftKind::Typed;
        }
        self.keep_draft(cx);
        cx.notify();
    }

    /// A press on the open menu's frame drawn for `drawn_in`: note the draft and the connection it was made over, so
    /// that the release of a click on a row runs it only if neither changed in between. A press on rows the screen does
    /// not show there yet, or over a conversation that has not been on screen uncovered since the last reconnect, is not
    /// noted, so its click runs nothing ([`slash::Slash::press`]).
    pub(super) fn press_slash_menu(
        &mut self,
        drawn_in: &slash::DrawnIn,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let draft = self
            .composer_state()
            .map(|state| state.text(cx).to_string())
            .unwrap_or_default();
        let shown = self.conversation_shown();
        self.slash
            .press(drawn_in, &draft, self.connection, shown, window, cx);
    }

    /// A click that runs a row also brings focus back to the editor. The menu never takes focus (R-RWZ0K), but it stays
    /// open while Shift+Tab moves focus to the transcript (R-7Q1B1), so a click can arrive with focus elsewhere; without
    /// this, a row that fills the editor (`/model`, `/effort`) left the arrows, typing and Enter of the choice list that
    /// follows going to the transcript. The move goes through the focus coordinator (R-J71VR), so an open dialog
    /// keeps focus. The mark is taken at release, the click's end, so a focus move made while the button was held
    /// (Tab before letting go) does not outrank it: the row the user let go over runs, and focus follows it.
    pub(super) fn click_slash_entry(
        &mut self,
        entry: &Entry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The menu drawn before the scrim can still take a click, and an inert surface acts on none (R-CZFGC).
        // `composer_state` is `None` then too; this says so without relying on it.
        if self.inert {
            return;
        }
        let Some(state) = self.composer_state() else {
            return;
        };
        let Some(Target::Row(entry)) = self.slash_target(Some(entry), false, window, cx) else {
            return;
        };
        self.run_slash(entry.run(self.transcript.meta()), &state, window, cx);
    }

    /// Even a refused click chooses its row. Otherwise the next Enter could run
    /// the default instead. Staying on the same row keeps any completion by Tab,
    /// but only an arrow gives the highlight permission to run offscreen.
    fn choose_row(&mut self, row: Entry, by_arrow: bool, cx: &mut Context<Self>) {
        self.slash.highlight(&row, by_arrow);
        if self
            .slash
            .draft
            .kind
            .pick()
            .is_none_or(|pick| !row.same_action(pick))
        {
            self.slash.draft.kind = DraftKind::Picked {
                row,
                written: false,
            };
        }
        if self.refusal == Some(ViewRefusal::Static(PERMISSION_CHANGED)) {
            self.refusal = None;
        }
        if self.clear_refusal == Some(ClearRefusal::Static(PICK_WITHDRAWN_TEXT)) {
            self.clear_refusal = None;
        }
        self.keep_draft(cx);
        cx.notify();
    }

    /// The one check for Enter, Tab and clicks. First establish the target
    /// from the screen. The live list can refuse it but never replace it.
    fn slash_target(
        &mut self,
        click: Option<&Entry>,
        completing: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Target> {
        // The menu can still show the last committed rows during composition.
        // Even the same spelling under a mark belongs to the input method.
        if self.replace_locked(cx) || self.composer.as_ref()?.state.holds_marked_text(cx) {
            self.slash.pressed = None;
            return None;
        }
        self.sync_draft(cx);
        // The last metadata can still advertise Compact after a disconnect.
        // Neither reopening an empty menu nor revealing a same-named agent
        // command can explain why the action is missing.
        if click.is_none()
            && !completing
            && !self.is_live()
            && matches!(
                self.slash
                    .draft
                    .kind
                    .run(&self.slash.draft.text, self.transcript.meta()),
                Run::Compact
            )
        {
            self.refusal = Some(ViewRefusal::Static(NOT_CONNECTED_TEXT));
            cx.notify();
            return None;
        }
        let target = self.slash.target(click, completing, window, cx)?;
        if let Some(row) = click {
            let editor = self.composer_state()?.focus_handle(cx);
            if !editor.is_focused(window) {
                focus::focus_control(&editor, &focus::Mark::take(cx), window, cx);
            }
            self.choose_row(row.clone(), false, cx);
        }
        // A capability can arrive while the frozen catalog contains only
        // the agent command of this name. Require a new presentation before
        // the same Enter could acquire a different meaning.
        if click.is_none()
            && self.slash.draft.text == "/compact"
            && self.transcript.meta().compact_supported
            && matches!(
                self.slash.draft.kind,
                DraftKind::Typed | DraftKind::TypedCompact
            )
            && matches!(&target, Target::Row(Entry::Agent { .. }))
        {
            self.follow_slash(true, window, cx);
            return None;
        }
        let row = match &target {
            Target::Row(row) => Some(row),
            Target::Draft | Target::Unhighlighted => self.slash.draft.kind.pick(),
        };
        if click.is_none()
            && self.slash.draft.kind == DraftKind::TypedCompact
            && !self.transcript.meta().compact_supported
        {
            self.refusal = Some(ViewRefusal::Static(PICK_WITHDRAWN_TEXT));
            cx.notify();
            return None;
        }
        if row.is_some_and(|row| !row.offered(self.transcript.meta())) {
            if row.and_then(Entry::permission_offer).is_some() {
                // Keep the old identity. A fresh catalog opens with no highlight
                // even when a different choice now has the very same name.
                let available = self
                    .transcript
                    .meta()
                    .permissions
                    .as_ref()
                    .is_some_and(|o| !o.choices.is_empty());
                if available && matches!(target, Target::Draft) && !self.blocking_question() {
                    self.follow_slash(true, window, cx);
                }
                self.refusal = Some(ViewRefusal::Static(if available {
                    PERMISSION_CHANGED
                } else {
                    "The agent no longer offers permission choices."
                }));
                cx.notify();
                return None;
            }
            self.clear_refusal = Some(ClearRefusal::Static(PICK_WITHDRAWN_TEXT));
            cx.notify();
            return None;
        }
        // A relisted pick can still be absent from the frozen menu. Its
        // return clears the refusal but can't authorize an invisible row.
        (!matches!(target, Target::Unhighlighted)).then_some(target)
    }

    /// Drop a command refusal that what the agent advertises now answers ([`slash::Refusal::settled`]): left up, "This
    /// agent offers no effort setting" would stand beside a prompt strip naming its effort (R-0GZCQ). Only such a
    /// refusal goes; every other note beside the editor stays, since each still says what is wrong (R-F20D9, R-1S9PD).
    fn retire_settled_refusal(&mut self) {
        if let Some(ViewRefusal::Slash(refusal)) = &self.refusal
            && refusal.settled(self.transcript.meta())
        {
            self.refusal = None;
        }
    }

    /// Run a command that is not a prompt (see [`slash`]'s "What a command does"). A command reaches the agent only
    /// while the surface is live and connected (not ended, failed or lost, not inert) and the agent is ready, and a
    /// `/clear` only while nothing is in its way ([`Self::clear_obstacle`]). It is never queued as a prompt is. One
    /// that ran clears the draft but keeps the attachment chips, which belong to the next prompt; one refused keeps the
    /// draft and says why.
    ///
    /// A `/model` or `/effort` the agent's advertised settings refuse is refused for that reason only once the agent is
    /// ready and its run open: a starting agent may not have advertised its settings yet, so it gets the not-ready note
    /// a `/clear` gets, and the same draft can run once the agent is ready.
    ///
    /// Farhelm's `/clear` also waits until the user has seen the conversation it would leave
    /// ([`Self::shown_connection`], R-51AQN). The check is here because every way to run `/clear` ends here: Enter on the
    /// menu's row, a click on it, and the command typed in full with the menu closed. `/model` and `/effort` leave
    /// the conversation open, so they have no such check.
    fn run_slash(
        &mut self,
        run: Run,
        state: &TextInputState,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.refuse_while_compacting(cx) {
            return;
        }
        // A blocking form takes precedence even over a missing setting or an
        // unknown choice. Keep submitted values here too, so a host refusal
        // can't cost the user the draft or the pick (R-P8XKC).
        if self.blocking_question()
            && (matches!(
                run,
                Run::SetConfig { .. }
                    | Run::Refuse(
                        slash::Refusal::NoOption(_)
                            | slash::Refusal::EmptyChoices(_)
                            | slash::Refusal::NoChoice(..)
                    )
            ) || run.requests_choices(&self.slash.draft.text))
        {
            self.refusal = Some(ViewRefusal::Static(question_dock::QUESTION_FIRST_TEXT));
            cx.notify();
            return;
        }
        let input = match run {
            Run::Compact => return self.request_compact(window, cx),
            Run::Prompt(text) => {
                return self.send_prompt(text, PromptIntent::Default, state, window, cx);
            }
            // The refusal sits beside the note about a prompt that may not have gone rather than replacing it: that
            // note can be the only trace of the prompt (R-A70GF), and a command that ran nothing settles nothing.
            Run::Refuse(refusal) if self.closed().is_none() && self.ready() => {
                self.refusal = Some(ViewRefusal::Slash(refusal));
                cx.notify();
                return;
            }
            // Not ready, or closed: the checks below say why nothing can run now.
            Run::Refuse(_) => None,
            Run::Fill(text) => {
                // Leave even the exact trailing spaces alone on refusal.
                if self.history.is_none() && self.slash.lacks_room(window) {
                    self.refusal = Some(ViewRefusal::Static(CHOICES_ROOM_TEXT));
                    cx.notify();
                    return;
                }
                self.clear_voice_note();
                self.refusal = None;
                follow_instructions(&mut self.recordings, &self.slash.draft.text, &text);
                state.set_text_at_end(text.clone(), window, cx);
                self.slash.draft = Kept {
                    text,
                    ..Kept::default()
                };
                self.follow_slash(self.history.is_none(), window, cx);
                // Kept once the menu followed the new text, so the kept pick is not the row that filled it. A fill is
                // the view's change, not an edit, so a history walk goes on over it, and what is kept then is the draft
                // the walk set aside, not the filled entry (`keep_draft`, R-F8PMQ).
                self.keep_draft(cx);
                return;
            }
            Run::Permission { binding, id } => {
                self.change_permission(binding, Some(id), true, window, cx);
                return;
            }
            Run::Restore(binding) => {
                if let Some(obstacle) = self.clear_obstacle() {
                    self.clear_refusal = Some(ClearRefusal::Obstacle {
                        obstacle,
                        request: self.clear_request(obstacle).map(str::to_owned),
                    });
                    cx.notify();
                    return;
                }
                if let Some(binding) = binding {
                    self.change_permission(binding, None, true, window, cx);
                } else {
                    let reason = self
                        .transcript
                        .meta()
                        .permissions
                        .as_ref()
                        .and_then(|o| o.clear_unavailable.clone());
                    self.refusal = Some(ViewRefusal::Slash(slash::Refusal::PermissionUnavailable(
                        reason,
                    )));
                    cx.notify();
                }
                return;
            }
            Run::NewConversation => Some(DirectAgentInput::NewConversation),
            Run::SetConfig { option_id, value } => {
                Some(DirectAgentInput::SetConfigOption { option_id, value })
            }
        };
        let clear = input == Some(DirectAgentInput::NewConversation);
        if !self.dispatch_command(input, cx) {
            return;
        }
        self.clear_voice_note();
        if !clear {
            // Only a slash choice consumes the editor. A strip pick leaves even an
            // upload in progress and a partially recalled command alone.
            self.invalidate_voice_steer();
        }
        state.set_text("", window, cx);
        self.end_history_walk(
            if clear {
                HistoryExit::Clear
            } else {
                HistoryExit::Setting
            },
            cx,
        );
        self.follow_slash(false, window, cx);
        cx.notify();
    }

    /// Both menus authorize one exact live offer. An absent choice ID
    /// means the user chose the disclosed restoration on the clear
    /// row. Only that action can start a new conversation.
    /// Keep the editor intact
    /// until the helm acknowledges this request. Edits made while waiting
    /// belong to a new draft, even on the same attachment.
    fn change_permission(
        &mut self,
        binding: farhelm_proto::direct_agent::permissions::PermissionBinding,
        id: Option<String>,
        slash: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        use farhelm_helm_client::{ApiPath, Method};
        use farhelm_proto::direct_agent::permissions::{PermissionChange, PermissionTarget};
        let request = *uuid::Uuid::new_v4().as_bytes();
        let change = PermissionChange {
            request,
            binding,
            target: id
                .clone()
                .map_or(PermissionTarget::RestoreOnClear, PermissionTarget::Choose),
        };
        let refuse = |view: &mut Self, reason, cx: &mut Context<Self>| {
            view.refusal = Some(ViewRefusal::Static(reason));
            cx.notify();
            false
        };
        if self.permission_request.is_some() {
            return refuse(self, PERMISSION_PICK_WAIT, cx);
        }
        if !self.conversation_shown()
            || !self.conversation_uncovered()
            || self.inert
            || self.hidden
            || !self.is_live()
            || self.attachment.is_none()
            || self.handle.is_none()
            || self.closed().is_some()
            || !self.ready()
        {
            return refuse(self, NOT_SHOWN_TEXT, cx);
        }
        if self.dock_open()
            || self.blocking_question()
            || self.transcript.ask().is_some()
            || approval_card_open(cx)
        {
            return refuse(
                self,
                "Answer the waiting request before changing permissions.",
                cx,
            );
        }
        let live = self.transcript.meta().permissions.as_deref();
        if live.is_some_and(|offer| {
            offer.binding == Some(binding)
                && slash::permission_available(offer)
                && offer.pending.is_none()
                && id.is_some()
                && offer.current == id
        }) {
            return refuse(self, "This is already the current setting.", cx);
        }
        if !live.is_some_and(|offer| offer.permits(&change)) {
            return refuse(
                self,
                "This choice is unavailable. Check the current permissions.",
                cx,
            );
        }
        let (Ok(path), Ok(body)) = (
            ApiPath::api(&["sessions", &self.target.session, "permissions"]),
            serde_json::to_value(change),
        ) else {
            return refuse(self, NOT_CONNECTED_TEXT, cx);
        };
        let restore = id.is_none();
        let draft = slash.then(|| self.slash.draft.clone());
        let weak = cx.weak_entity();
        let win = window.window_handle();
        let sent = crate::operations::send_judged(
            Method::Post,
            path,
            Some(body),
            "POST /api/sessions/[session]/permissions",
            cx,
            move |result, cx| {
                let _ = win.update(cx, |_, window, cx| {
                    let _ = weak.update(cx, |view, cx| {
                        view.permission_reply(request, draft, restore, result, window, cx);
                    });
                });
            },
        );
        if !sent {
            return refuse(self, NOT_CONNECTED_TEXT, cx);
        }
        self.permission_request = Some(request);
        if let Some(id) = id {
            self.actions
                .borrow_mut()
                .permission(request, id, self.chat());
        } else {
            // Start the same hold as ordinary clear at dispatch. The
            // opening and even its refusal can precede the HTTP reply.
            self.clear_kind = self.slash.draft.kind.clone();
            self.actions.borrow_mut().clear(Some(request), self.chat());
            self.outbox.borrow_mut().clearing(true);
            self.jump = true;
        }
        if slash {
            self.clear_voice_note();
            self.voice_generation = self.voice_generation.wrapping_add(1);
        }
        self.refusal = None;
        cx.notify();
        true
    }

    /// A snapshot retires the original viewer just as a reply ends
    /// its wait. Neither can dismiss an unrelated refusal or the note
    /// about a change whose outcome is still unknown.
    fn finish_permission_wait(&mut self) {
        self.permission_request = None;
        if matches!(
            self.refusal,
            Some(ViewRefusal::Static(
                PERMISSION_SEND_WAIT | PERMISSION_PICK_WAIT | PERMISSION_COMMAND_WAIT
            ))
        ) {
            self.refusal = None;
        }
        if self.clear_refusal == Some(ClearRefusal::Static(PERMISSION_COMMAND_WAIT)) {
            self.clear_refusal = None;
        }
    }

    /// A successful HTTP status alone cannot retire a draft. The reply
    /// must identify the request still outstanding for this viewer.
    fn permission_reply(
        &mut self,
        request: [u8; 16],
        draft: Option<Kept>,
        restore: bool,
        result: Result<Option<serde_json::Value>, crate::operations::SendFailure>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let current = self.permission_request == Some(request);
        let recorded = matches!(&result, Ok(Some(answer)) if answer == &serde_json::json!(request));
        // On this route the helm and the supervisor answer 4xx or 503 only before they take the change. One they took
        // but can't confirm is a 500 or 504, and a lost command has no status.
        let refused =
            matches!(&result, Err(failure) if matches!(failure.status, Some(400..=499 | 503)));
        // Anything else leaves the action open for a reconnect to ask about. A recorded clear is the stream's to finish,
        // and a choice recorded for a viewer that has since reconnected may have expired with that viewer.
        if recorded && current && !restore {
            self.actions.borrow_mut().permission_recorded();
        }
        let was_open = refused && self.actions.borrow_mut().answered(request);
        if !current {
            // A new snapshot ended this wait first. A late refusal takes the place of the doubt left on screen,
            // and of any other refusal there. The draft and the hold now belong to what the user did since.
            if was_open && let Err(failure) = result {
                self.refusal = Some(ViewRefusal::permission(failure));
                cx.notify();
            }
            return;
        }
        self.finish_permission_wait();
        // A failed POST has no guaranteed stream event to end a
        // speculative hold. Leave a witnessed opening to the stream.
        if restore && !recorded && opening(self.unanswered.as_ref().map(|u| &u.change)).is_none() {
            self.outbox.borrow_mut().clearing(false);
        }
        match result {
            Ok(_) if recorded => {
                if let Some(draft) = draft
                    && draft == self.slash.draft
                    && let Some(state) = self.composer_state()
                    && state.text(cx).as_ref() == draft.text
                    && !state.holds_marked_text(cx)
                {
                    state.set_text("", window, cx);
                    self.end_history_walk(
                        if restore {
                            HistoryExit::Clear
                        } else {
                            HistoryExit::Setting
                        },
                        cx,
                    );
                    self.follow_slash(false, window, cx);
                }
            }
            Err(failure) => self.refusal = Some(ViewRefusal::permission(failure)),
            _ => {
                self.refusal = Some(ViewRefusal::Static(
                    "Couldn't confirm the permission change. Check Permissions before continuing.",
                ))
            }
        }
        cx.notify();
    }

    /// The strip and slash menu share readiness, refusal and reconnect accounting.
    /// Success means only that the attachment took the input. The host supplies
    /// every change to the displayed setting, including the first pending mark.
    fn dispatch_command(
        &mut self,
        input: Option<DirectAgentInput>,
        cx: &mut Context<Self>,
    ) -> bool {
        let clear = input == Some(DirectAgentInput::NewConversation);
        let refuse = |view: &mut Self, reason: &'static str, cx: &mut Context<Self>| {
            if clear {
                view.clear_refusal = Some(ClearRefusal::Static(reason));
            } else {
                view.refusal = Some(ViewRefusal::Static(reason));
            }
            cx.notify();
            false
        };
        if self.permission_request.is_some() {
            return refuse(self, PERMISSION_COMMAND_WAIT, cx);
        }
        if let Some(closed) = self.closed() {
            let line = closed.line(self.exit);
            return refuse(self, line, cx);
        }
        let (Some(handle), Some(attachment), true) =
            (&self.handle, self.attachment, self.is_live() && !self.inert)
        else {
            return refuse(self, NOT_CONNECTED_TEXT, cx);
        };
        // A built-in needs the agent's protocol session ready, and is never queued as a prompt is.
        if !self.ready() {
            return refuse(self, NOT_READY_TEXT, cx);
        }
        // A key can arrive between a reconnect and the frame that shows its conversation, or while the only frame shown
        // of it was under the reconnect card.
        if clear && !self.conversation_shown() {
            return refuse(self, NOT_SHOWN_TEXT, cx);
        }
        if clear && let Some(obstacle) = self.clear_obstacle() {
            self.clear_refusal = Some(ClearRefusal::Obstacle {
                obstacle,
                request: self.clear_request(obstacle).map(str::to_owned),
            });
            cx.notify();
            return false;
        }
        // A refusal on a ready, open agent was said above.
        let Some(input) = input else {
            return false;
        };
        if let DirectAgentInput::SetConfigOption { option_id, value } = &input {
            self.actions
                .borrow_mut()
                .setting(option_id, value, self.chat());
        }
        if clear {
            self.actions.borrow_mut().clear(None, self.chat());
            self.clear_kind = self.slash.draft.kind.clone();
            // Don't let the next Enter race PendingChanged into the old conversation.
            self.outbox.borrow_mut().clearing(true);
            // Retire refusals that belong to the old draft. The chips stay, and so does a warning about files that
            // didn't fit, which lives apart from these (R-1S9PD).
            self.refusal = None;
            // Follow on dispatch. An ordinary reattach still preserves the reader's place (R-Q76YA).
            self.jump = true;
            // A prompt dictated before this was meant for the old conversation, so it must not open the new one by
            // itself (R-27FD6). Only that permission goes: the user is still here, so an open recording goes on, which
            // `interrupt_voice` would end.
            self.voice_generation = self.voice_generation.wrapping_add(1);
        } else {
            // A setting change sends no prompt and settles none, so the notes naming a prompt that may not have gone
            // stay (R-A70GF): any of them can be the only trace of it. Only the last refusal, which this command
            // answers, goes. (The put-back note is the one exception, below: it names what the editor holds.)
            self.refusal = None;
        }
        self.clear_refusal = None;
        handle.input(attachment, vec![input]);
        cx.notify();
        true
    }

    /// Several requests can wait at once. The first one that blocks the command owns the
    /// explanation, even when answering it leaves another request with identical wording.
    fn clear_request(&self, obstacle: ClearObstacle) -> Option<&str> {
        match obstacle {
            ClearObstacle::Permission => self.transcript.ask().map(|q| q.request_id.as_str()),
            ClearObstacle::Question => self
                .transcript
                .questions()
                .iter()
                .find(|q| q.blocking)
                .map(|q| q.request_id.as_str()),
            _ => None,
        }
    }

    /// Note a message on its way from the queue to the agent, before `output` is applied. The queue empties
    /// just before the message's turn starts (R-6A50T), and a turn that a newer message replaces ends just
    /// before that one's. Some hosts send a remark about the message in between.
    ///
    /// The queue also empties when a message is taken back or dropped. Then the agent is idle and nothing
    /// may follow for a long time. A take-back names its message. A dropped one is listed as undelivered
    /// right before the queue changes, while it still waits there.
    fn follow_hand_over(&mut self, output: &DirectAgentOutput) {
        self.hand_over = match output {
            // A message the agent refused after taking it left the queue earlier. If the queue empties
            // next, the one behind it is on its way.
            DirectAgentOutput::Prompts { undelivered, .. }
                if self.catch_up.is_none()
                    && undelivered.iter().any(|lost| {
                        self.transcript
                            .listed()
                            .any(|listed| listed.prompt_id == lost.prompt_id)
                    }) =>
            {
                HandOver::Lost
            }
            DirectAgentOutput::QueueUpdated {
                prompts,
                retracted: None,
            } if prompts.is_empty() && self.hand_over != HandOver::Lost => HandOver::Due,
            DirectAgentOutput::TurnFinished {
                stop_reason: StopReason::Superseded,
                ..
            } => HandOver::Due,
            DirectAgentOutput::Notice {
                kind: NoticeKind::Info,
                ..
            } => return,
            _ => HandOver::None,
        };
    }

    /// Forget advice that no longer applies, even if a different obstacle would refuse a new attempt.
    /// During catch-up the snapshot can disagree with the still-unreconciled outbox. Only a live
    /// attachment can settle the old explanation. Nothing here retries the command (R-QHC43).
    ///
    /// Work goes on while the host hands over the next message, so wait for the event after it.
    fn retire_clear_obstacle(&mut self) {
        if let Some(ClearRefusal::Obstacle { obstacle, request }) = &self.clear_refusal
            && self.is_live()
            && !(*obstacle == ClearObstacle::Working && self.hand_over == HandOver::Due)
            && (self.clear_obstacle() != Some(*obstacle)
                || self.clear_request(*obstacle) != request.as_deref())
        {
            self.clear_refusal = None;
        }
    }

    /// What this view can see in the way of a `/clear`, in the supervisor's order and words, so that the user never has
    /// to tell which of the two refused (R-QHC43). It spares the user the moment without their draft. The supervisor
    /// stays the authority for whatever changed on the way.
    ///
    /// Once Escape has named a send the host decides whether it still blocks a clear.
    fn clear_obstacle(&self) -> Option<ClearObstacle> {
        let waiting = !self.transcript.held().is_empty();
        let change = self.unanswered.as_ref().map(|asked| asked.change.kind);
        if let Some(PendingKind::Clear { can_give_up, .. }) = change {
            return Some(if can_give_up {
                ClearObstacle::Clearing
            } else {
                ClearObstacle::SettingUp {
                    restart: self.exit == Exit::Restart,
                    waiting,
                }
            });
        }
        // A refusal names no particular clear. Sending a second one before the first PendingChanged
        // would let its refusal give back messages still waiting for the first clear.
        if self.outbox.borrow().opening() {
            return Some(ClearObstacle::Clearing);
        }
        let sending = self.sending_newest().is_some();
        if self.transcript.ask().is_some() {
            Some(ClearObstacle::Permission)
        } else if self.blocking_question() {
            Some(ClearObstacle::Question)
        } else if self.transcript.turn().is_some()
            || self.transcript.starting().is_some()
            || sending
        {
            Some(ClearObstacle::Working)
        } else if change.is_some() {
            Some(ClearObstacle::Setting)
        } else {
            waiting.then_some(ClearObstacle::Working)
        }
    }

    /// A refused /clear comes back as the same command, even when an occupied or locked
    /// editor sends it to history. It can land beside chips since it never takes them.
    fn put_clear_back(
        &mut self,
        state: &TextInputState,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let command = Kept {
            text: format!("/{}", slash::Builtin::Clear.name()),
            kind: std::mem::take(&mut self.clear_kind),
            reopen: false,
        };
        if self.replace_locked(cx) || self.history.is_some() || !state.text(cx).is_empty() {
            drafts::prompt_history_mut(&self.target.session, cx).push(command.into());
            return;
        }
        // The chips stay, and with them which of them are recordings.
        forget_instructions(&mut self.recordings);
        state.replace_prompt(command.text.clone(), end_caret(&command.text), window, cx);
        self.clear_answer_pick();
        self.slash.draft = command;
        self.keep_current_ranges(cx);
    }

    /// Hand back the oldest known unsent prompt. A possibly delivered prompt
    /// always stays in history, even if the editor is empty.
    ///
    /// It goes into the editor, attachments as chips, only when editable and empty. No text, no chips, no upload
    /// under way and no history walk, since the editor then shows an entry, not the draft the walk set aside. Text
    /// landing beside files added meanwhile would go out with them on the next Enter, as one prompt the user never
    /// wrote, and anything the user started is theirs (R-RBT5F). Otherwise the editor is left as the user
    /// has it. The outbox holds the entire choice for Up until the next submission moves it into local history.
    ///
    /// A prompt comes back as a message, even one that reads as a command.
    /// Put its text into the editor without raising a change that would open the menu.
    fn put_back(&mut self, state: &TextInputState, window: &mut Window, cx: &mut Context<Self>) {
        // A walk counts as an occupied editor: it shows an entry, not the draft it set aside, so what the editor reads
        // says nothing about that draft.
        let empty = !self.replace_locked(cx)
            && self.history.is_none()
            && state.text(cx).is_empty()
            && self.chips.is_empty()
            && self.attachments.read(cx).draft_uploads() == 0;
        let mut editor = None;
        for entry in &mut self.outbox.borrow_mut().entries {
            let Some(why) = entry.returned() else {
                continue;
            };
            let message = &mut entry.payload;
            if message.place.is_some() {
                continue;
            }
            if empty
                && editor.is_none()
                && why != HandedBack::Possible
                && message.attachments.len() <= DIRECT_AGENT_MAX_ATTACHMENTS
            {
                message.place = Some(Place::Editor);
                editor = Some(message.history_draft());
            } else {
                message.place = Some(Place::History);
            }
        }
        if let Some(PromptDraft {
            synthetic,
            draft,
            attachments,
            recordings,
        }) = editor
        {
            self.recordings = recordings;
            self.agent_clears = synthetic.then_some(0);
            state.replace_prompt(draft.text.clone(), end_caret(&draft.text), window, cx);
            // Restoring a message bypasses the editor's change notification.
            self.clear_answer_pick();
            self.slash.draft = draft;
            for (name, path) in attachments {
                self.add_chip(name, path);
            }
            self.keep_current_ranges(cx);
        }
    }

    /// Plain Tab in the editor while the menu is open: put the highlighted row's completion in the editor (R-Y35VV's
    /// exception for the menu). `false` with the menu closed, or with focus elsewhere in the surface (the transcript's
    /// stop, which the menu does not follow), so Tab moves focus as usual. Shift+Tab never comes here.
    fn complete_slash(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(state) = self.composer_state() else {
            return false;
        };
        if !state.focus_handle(cx).is_focused(window) {
            return false;
        }
        if !self.slash.is_open(window, cx) || self.slash.lacks_room(window) {
            return false;
        }
        let entry = match self.slash_target(None, true, window, cx) {
            Some(Target::Row(row)) => row,
            Some(Target::Draft) => return false,
            Some(Target::Unhighlighted) | None => return true,
        };
        if matches!(
            &entry,
            Entry::Choice {
                command: slash::Builtin::Permission,
                ..
            }
        ) && self
            .slash
            .shown()
            .is_some_and(|s| !self.permission_tab_completes(&entry, s.entries.len()))
        {
            return true;
        }
        let mut text = entry.completion();
        if matches!(&entry, Entry::Agent { name, .. } if name.raw() == "compact")
            && !self.transcript.meta().compact_supported
        {
            // Without the built-in there is no collision to disclose.
            text.push(' ');
        }
        follow_instructions(&mut self.recordings, &self.slash.draft.text, &text);
        state.set_text_at_end(text.clone(), window, cx);
        self.slash.draft = Kept {
            text,
            kind: DraftKind::Picked {
                row: entry,
                written: true,
            },
            reopen: false,
        };
        self.clear_refusal = None;
        self.follow_slash(false, window, cx);
        self.keep_draft(cx);
        true
    }

    // ---- Attachments -----------------------------------------------------------------------------------------------

    /// Hidden and dimmed chats still take chips. Failures need a window notice while nobody sees the strip.
    fn update_upload_visibility(&self, cx: &mut Context<Self>) {
        let id = cx.entity_id();
        self.attachments.update(cx, |queue, _| {
            queue.set_shown(id, !self.hidden && !self.inert && !self.retired);
        });
    }

    /// The attachment warning has its own sentence so it can show alongside an unsent prompt's explanation.
    fn refuse_attachment(&mut self, refusal: AttachmentRefusal, cx: &mut Context<Self>) {
        self.attachment_refusal = Some(refusal);
        cx.notify();
    }

    /// Losing the surface stops recording immediately and keeps what was said, with the reason `why`. A recording
    /// already in the upload queue still lands. Only a return to this same editor before the upload finishes
    /// can put it in the draft, and the user sends it themselves.
    pub(crate) fn interrupt_voice(&mut self, why: Stopped, cx: &mut Context<Self>) {
        self.voice_generation = self.voice_generation.wrapping_add(1);
        let left = Undelivered::after_leaving(&why);
        let id = cx.entity_id();
        self.attachments.update(cx, |queue, _| {
            if queue.is_attached(id) {
                queue.leave(left);
            }
        });
        crate::voice::controller::interrupt_target(cx.entity_id(), why, cx);
    }

    /// Only the editor takes the trigger. The session pane checks composition before routing it here.
    /// A form open over the editor takes no dictation, and a recording begun there would be hidden under it.
    pub(crate) fn voice_focused(&self, window: &Window, cx: &App) -> bool {
        !self.dock_open()
            && self
                .composer_state()
                .is_some_and(|state| state.focus_handle(cx).is_focused(window))
    }

    /// Check before opening the mic so the user doesn't dictate a prompt we already know won't fit.
    /// This reserves nothing. A paste during recording can take the last slot, so `offer` checks again.
    pub(crate) fn voice_ready(&self, _window: &Window, cx: &App) -> Result<(), String> {
        if self.replace_locked(cx) {
            return Err(Refusal::Replacing.help());
        }
        if let Some(closed) = self.closed() {
            return Err(closed.line(self.exit).into());
        }
        if !self.is_live() || self.inert || self.composer.is_none() {
            return Err("Not connected to the agent. Try again once it reconnects.".into());
        }
        self.voice_model_ready()?;
        self.voice_slot(cx).map_err(Refusal::help)
    }

    /// A model change can withdraw audio support between recording and
    /// Continue. Keep the existing WAV available for the draft, but check
    /// again before opening a microphone, including from the device picker.
    pub(crate) fn voice_model_ready(&self) -> Result<(), String> {
        if self.compacting() {
            return Err(compact::WAIT.into());
        }
        if self.steers() && !self.transcript.meta().audio_supported {
            return Err("Audio support isn't confirmed. Choose a model that accepts audio before recording.".into());
        }
        Ok(())
    }

    /// An empty editor after an edit is not permission to send a pending
    /// recording into a live turn. Clearing text and removing a chip can
    /// both bypass the editor's ordinary change callback.
    fn invalidate_voice_steer(&mut self) {
        if self.steers() {
            self.voice_generation = self.voice_generation.wrapping_add(1);
        }
    }

    /// Check the destination and attachment limit for both new and kept audio.
    /// A free slot alone only tells us we could attach a file.
    fn voice_slot(&self, cx: &App) -> Result<(), Refusal> {
        let store = session::current_store(cx).ok_or(Refusal::Disconnected)?;
        let row = store
            .read(cx)
            .collections()
            .get::<SessionRow>(&self.target.session)
            .ok_or(Refusal::Disconnected)?;
        Refusal::check_agent(row.info.agent_kind)?;
        if self.free_attachment_slots(true, cx) == 0 {
            return Err(Refusal::Full);
        }
        Ok(())
    }

    /// Whether a kept recording can be attached. Continue also checks the model.
    pub(crate) fn voice_accepts_kept(&self, cx: &App) -> Result<(), Refusal> {
        if self.replace_locked(cx) {
            return Err(Refusal::Replacing);
        }
        if self.closed().is_some() {
            return Err(Refusal::AgentEnded);
        }
        if !self.is_live() || self.inert || self.composer.is_none() {
            return Err(Refusal::Disconnected);
        }
        self.voice_slot(cx)
    }

    /// Start watching for a clear, compaction or lost view, after which the prompt must not send itself. Call this as soon as
    /// the user sends, since they can already do either while the recorder delivers its last buffer.
    pub(crate) fn voice_guard(&self) -> attachments::SubmitGuard {
        attachments::SubmitGuard::Direct(self.voice_generation)
    }

    /// Queue a recording for upload once [`Self::voice_accepts_kept`] has agreed to it, which rules out every refusal
    /// `offer` has for a paste. Pass the `guard` taken at Send. Without a snapshot, start watching here.
    pub(crate) fn voice_attach(
        &mut self,
        id: RecordingId,
        guard: Option<attachments::SubmitGuard>,
        cx: &mut Context<Self>,
    ) {
        let guard = guard.unwrap_or_else(|| self.voice_guard());
        self.offer(vec![Offered::Recording(id, guard)], cx);
    }

    /// Count each file once, from admission through chip removal or submission.
    fn free_attachment_slots(&self, voice: bool, cx: &App) -> usize {
        if let Some(walk) = &self.history
            && !voice
        {
            let pending = match walk.shown {
                Some(HistorySource::Local(index)) => {
                    self.attachments.read(cx).uploads_for(Some(index))
                }
                _ => 0,
            };
            return DIRECT_AGENT_MAX_ATTACHMENTS.saturating_sub(self.chips.len() + pending);
        }
        let chips = self
            .history
            .as_ref()
            .map_or(self.chips.len(), |walk| walk.draft.attachments.len());
        DIRECT_AGENT_MAX_ATTACHMENTS
            .saturating_sub(chips)
            .saturating_sub(self.attachments.read(cx).draft_uploads())
    }

    /// Take over the slot `offer` counted for this upload, even if the surface cannot send right now: an agent that
    /// closed since the offer still gets the chip, drawn beside its closed line ([`Self::closed_chips`]). Keep this
    /// synchronous with the `Uploaded` event (see `Attachments::finished`). The bound here is defensive. By now the
    /// file is on the host, so a refusal must say that it was uploaded.
    ///
    /// Only the active draft can take delivery of a recording (R-27FD6, R-3J7J9), and not while Replace holds the
    /// editor read-only (R-DEXZZ). Browsing history sets that draft aside, so it can still take the audio. Even a
    /// visible history entry is outside the retained draft (R-WP6AH). Its recording waits on the bar instead.
    /// Ordinary files still follow their draft into history or a parked editor (R-1S9PD).
    fn uploaded(&mut self, uploaded: &Uploaded, window: &mut Window, cx: &mut Context<Self>) {
        // The last frame can still hold a subscriber for the same queue after another editor took over.
        if !self.attachments.read(cx).is_attached(cx.entity_id()) {
            return;
        }
        if let Some(id) = uploaded.recording() {
            // Both keep the recording on its bar. Replace goes first because its reason also says why Send
            // is unavailable there for now.
            if self.replace_locked(cx) {
                recordings::not_sent_stopped(id, Refusal::Replacing.stopped(), cx);
                return;
            }
            if uploaded.history.is_some() {
                recordings::not_sent(id, Undelivered::DraftMoved, cx);
                return;
            }
            if self.closed().is_some() || self.composer.is_none() {
                recordings::not_sent(id, Undelivered::AgentEnded, cx);
                return;
            }
            // The unavailable card covers the draft just as well.
            if self.inert {
                recordings::not_sent(id, Undelivered::Disconnected, cx);
                return;
            }
            if self.hidden {
                recordings::not_sent(id, Undelivered::Switched, cx);
                return;
            }
        }
        if uploaded.history.is_none() && (self.hidden || self.inert) {
            drafts::refresh_unavailable(&self.target.session, cx);
        }
        if uploaded.history.is_some() || self.history.is_some() {
            let shown = uploaded.history.is_some_and(|index| {
                self.history
                    .as_ref()
                    .is_some_and(|walk| walk.shown == Some(HistorySource::Local(index)))
            });
            let Some(draft) = drafts::append_attachment(
                &self.target.session,
                uploaded,
                self.history.as_mut().map(|walk| &mut walk.draft),
                cx,
            ) else {
                self.upload_full(uploaded, cx);
                return;
            };
            // Only the active draft set aside for the walk can receive dictation here.
            if let (Some(preamble), Some(duration_ms)) =
                (uploaded.voice_preamble(), uploaded.voice_duration_ms())
            {
                let mut record = PromptRecording {
                    attachment: draft.attachments.len() - 1,
                    duration_ms,
                    instruction: None,
                };
                append_instruction(&mut draft.draft, preamble, &mut record);
                draft.recordings.push(record);
                self.voice_note = Some(VoiceNote::Held);
            }
            // A recalled entry is a copy. Add its file chip without disturbing the caret.
            if shown {
                self.add_chip(uploaded.name().clone(), uploaded.path().to_owned());
            } else if uploaded.history.is_none()
                && let Some(walk) = &mut self.history
            {
                walk.chip_ids.push(self.next_chip_id);
                self.next_chip_id += 1;
                self.keep_current_ranges(cx);
            }
            if let Some(id) = uploaded.recording() {
                recordings::delivered(id, cx);
            }
            cx.notify();
            return;
        }
        if self.chips.len() >= DIRECT_AGENT_MAX_ATTACHMENTS {
            self.upload_full(uploaded, cx);
            return;
        }
        self.add_chip(uploaded.name().clone(), uploaded.path().to_owned());
        if let Some(id) = uploaded.recording() {
            recordings::delivered(id, cx);
        }
        // Only the existing instructions need to follow edits. The new one
        // already has its offset in the draft after the append.
        self.sync_draft(cx);
        if let (Some(preamble), Some(duration_ms)) =
            (uploaded.voice_preamble(), uploaded.voice_duration_ms())
        {
            self.voice_prompt(
                preamble,
                duration_ms,
                uploaded.direct_guard() == Some(self.voice_generation),
                window,
                cx,
            );
        }
        self.keep_current_ranges(cx);
        cx.notify();
    }

    /// The upload succeeded but its reserved slot is gone. A recording still has
    /// its bar to retry from. An ordinary file needs an explicit warning.
    fn upload_full(&mut self, uploaded: &Uploaded, cx: &mut Context<Self>) {
        if let Some(id) = uploaded.recording() {
            recordings::not_sent(id, Undelivered::Full, cx);
        } else {
            self.refuse_attachment(
                AttachmentRefusal::Limit(format!(
                    "File uploaded but not attached. Limit {DIRECT_AGENT_MAX_ATTACHMENTS} per prompt."
                )),
                cx,
            );
        }
    }

    /// A voice prompt is literal prompt text, even when the user configured "/clear". Go straight to
    /// `send_prompt` for its normal queue and wire limits. Prepare the draft first so any refusal leaves the
    /// preamble and chip together, with the same protection against built-ins as a recalled prompt.
    fn voice_prompt(
        &mut self,
        preamble: &str,
        duration_ms: u64,
        same_surface: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A recording belongs to the chip even if composition prevents inserting its
        // preamble. Record only the preamble itself, excluding the separating newline.
        self.recordings.push(PromptRecording {
            attachment: self.chips.len() - 1,
            duration_ms,
            instruction: None,
        });
        let Some(record) = self.recordings.last_mut() else {
            return;
        };
        let Some(state) = self
            .composer
            .as_ref()
            .map(|composer| composer.state.clone())
        else {
            return;
        };
        if state.holds_marked_text(cx) {
            // Replacing Kit's text now would discard the input method's uncommitted edit.
            self.voice_note = Some(VoiceNote::MissingPreamble);
            return;
        }
        let empty = self.slash.draft.text.is_empty();
        append_instruction(&mut self.slash.draft, preamble, record);
        let send = same_surface
            && !self.compacting()
            && (!self.steers()
                || (self.voice_focused(window, cx)
                    && window.is_window_active()
                    && self.ready()
                    && self.transcript.held().is_empty()
                    && !self
                        .outbox
                        .borrow()
                        .entries
                        .iter()
                        .any(|entry| entry.sending())))
            && self.is_live()
            && !self.inert
            && self.closed().is_none()
            && !crate::layers::focus_layer_open(window, cx)
            && empty
            && self.chips.len() == 1
            && self.attachments.read(cx).outstanding() == 0
            && self.transcript.ask().is_none()
            && !self.blocking_question();
        state.append_to_prompt(self.slash.draft.text.clone(), window, cx);
        self.follow_slash(false, window, cx);
        if send {
            self.keep_current_ranges(cx);
            self.send_prompt(
                preamble.to_owned(),
                PromptIntent::Default,
                &state,
                window,
                cx,
            );
        } else {
            self.voice_note = Some(VoiceNote::Held);
        }
    }

    /// Editing retires dictation advice without answering a setting change.
    fn clear_voice_note(&mut self) {
        self.voice_note = None;
    }

    /// Admit a whole drop, paste or recording at once (R-1S9PD). Uploading only what fits could leave the user thinking
    /// all the files went with the prompt. Check the path limit (R-MQ6EB) against the draft and queue as they stand
    /// when the files are known, since a clipboard read can take time.
    ///
    /// An agent that ended, failed or lost its session takes no prompt, though its attachment can stay live, so a new
    /// offer is refused before upload with its own explanation. What the draft already holds is a different matter:
    /// its chips, and those of uploads admitted while the agent could still take the prompt that finish after it
    /// closed, stay drawn beside the closed line, where the user can see and remove them ([`Self::closed_chips`],
    /// R-1S9PD). A starting agent still takes attachments, since the editor is there and the prompt waits for it.
    fn offer(&mut self, offered: Vec<Offered>, cx: &mut Context<Self>) {
        if self.replace_locked(cx) {
            self.refuse_attachment(AttachmentRefusal::Replacing, cx);
            return;
        }
        if self.closed().is_some() {
            self.refuse_attachment(AttachmentRefusal::Closed, cx);
            return;
        }
        self.attachment_refusal = None;
        self.editor_used(cx);
        if !self.is_live() || self.inert {
            let why = if self.inert {
                Unready::Inert
            } else {
                Unready::Detached
            };
            // The strip clears this refusal when the surface can send again (R-ZQQ17).
            self.attachments
                .update(cx, |attachments, cx| attachments.refuse(why, cx));
            return;
        }
        let voice = matches!(&offered[..], [Offered::Recording(..)]);
        let available = self.free_attachment_slots(voice, cx);
        let count = offered.len();
        if count > available {
            let files = if count == 1 { "file" } else { "files" };
            // At 320 px this shares the space above the editor with the missing-file
            // reminder. Another line can push the permission shortcuts into the note.
            let mut words = format!(
                "{count} {files} not attached. {available}/{DIRECT_AGENT_MAX_ATTACHMENTS} slots free."
            );
            if self.chips.len() > DIRECT_AGENT_MAX_ATTACHMENTS {
                words.push_str(" Remove extra files.");
            }
            self.refuse_attachment(AttachmentRefusal::Limit(words), cx);
            return;
        }
        let pending = self.attachments.read(cx).draft_uploads();
        self.attachments
            .update(cx, |attachments, cx| attachments.attach(offered, cx));
        // A batch refused in full (e.g. unsupported paths) edits nothing.
        if !voice && self.history.is_some() && self.attachments.read(cx).draft_uploads() > pending {
            // Enter now belongs to the recalled prompt. The recording
            // follows the displaced draft into history.
            self.clear_voice_note();
            self.clear_answer_pick();
            self.replace_draft(HistoryExit::Edit, pending, cx);
            cx.notify();
        }
    }

    /// The editor's ordinary paste (its key or the Edit menu's Paste), which the editor hands over whole
    /// ([`TextInput::on_paste`]): read the clipboard and hand what it holds to [`Self::composer_pasted`] once it
    /// arrives, behind every paste still waiting.
    ///
    /// The read is the payload read an attached terminal's paste makes (`AttachedTerminal::start_paste`), not a text
    /// field's: on Wayland only an asynchronous read sees another program's clipboard, and on macOS only the payload
    /// read prefers a file or an image to the text label that comes with it, so files and images are offered before
    /// the editor takes text (R-ZT4FW, R-6KW0W, R-1S9PD). It shares Paste via file upload's queue, so the two are
    /// handled in the order asked and their uploads serialize. While both still wait on this read, the text a later
    /// ordinary paste leaves wins over an earlier one's, which is dropped ([`PasteTarget`]). A paste via file upload
    /// deliberately does not supersede a text paste still waiting: it never touches the editor's text, so that text
    /// can still land after it.
    ///
    /// NOTE: Once an earlier paste has been handed back to the editor's own paste and that waits on another program's
    /// clipboard (Wayland), a later paste no longer supersedes it: whichever of the editor's reads answers first lands,
    /// normally the earlier, and the other is dropped, one text landing, never both ([`PasteTarget::paste_via_kit`];
    /// accepted, R-5W6NH).
    ///
    /// A retired or inert view starts no read, as [`Self::paste_via_file_upload`] starts none. An inert one draws no
    /// editor and drops its queue (R-CZFGC). A retired one may still draw its editor, and typing there still works,
    /// but its stream is closed for good ([`Self::retire`]), so no prompt will ever carry what a paste would attach,
    /// and it starts no new work on the queue it is meant to wind down.
    fn composer_paste(&mut self, target: PasteTarget, window: &mut Window, cx: &mut Context<Self>) {
        if self.retired || self.inert {
            return;
        }
        self.editor_used(cx);
        // The closed editor's hook stays until the next frame is drawn, so a Paste can still arrive here. Its text is
        // too late from the start. During Replace the user can see the lock. Read for files and images, but
        // drop text quietly without clearing a note an earlier paste earned.
        let cut_off = self.closed().is_some();
        if !self.editor_locked(cx) {
            self.late_paste = false;
        }
        self.paste_window = Some(window.window_handle());
        let replaced = Rc::new(Cell::new(None));
        self.waiting_paste = Some(WaitingPaste {
            target: target.clone(),
            replaced: replaced.clone(),
            with_editor: None,
            cut_off,
            text_only: false,
        });
        let read = cx.read_from_clipboard_payload_async();
        let earlier = self.paste.take();
        self.paste = Some(cx.spawn_in(window, async move |view, cx| {
            if let Some(earlier) = earlier {
                earlier.await;
            }
            let item = read.await;
            if let Some(report) = replaced.take() {
                if let Ok(Some(item)) = item
                    && matches!(attachments::classify(&item), Paste::Text(_))
                {
                    let _ = cx.update(|_, cx| {
                        if session::current_ui_session(cx) == Some(report.owner) {
                            attachments::paste_cut_off(report.session, cx);
                        }
                    });
                }
                return;
            }
            let _ = view.update_in(cx, |view, window, cx| match item {
                Ok(Some(item)) => view.composer_pasted(&target, &item, window, cx),
                // A failed read is silent, as every clipboard failure is (R-3FK26).
                Ok(None) | Err(_) => {
                    view.take_waiting_paste(&target);
                }
            });
        }));
    }

    /// The remembered paste, if it is still the one made at `target`, no longer remembered from here on.
    fn take_waiting_paste(&mut self, target: &PasteTarget) -> Option<WaitingPaste> {
        self.waiting_paste
            .take_if(|waiting| waiting.target.same_paste(target))
    }

    /// The read that stands in for the editor's own has answered, and `found` says whether it brought text. The editor
    /// has normally had its turn by then, and what it did with the text shows: a paste that landed no longer holds at
    /// `target`, and neither does one the user gave up. Wayland does not promise that order, so a paste that still holds
    /// although there is text is taken to be on its way and stays remembered. A read that found nothing ends it
    /// silently (R-3FK26).
    fn editor_read_answered(
        &mut self,
        target: &PasteTarget,
        found: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !found || !target.holds(window, cx) {
            self.take_waiting_paste(target);
        }
    }

    /// Answer the stand-in read before the editor's own, as Wayland may. The test clipboard answers all reads at once,
    /// in the order they were made.
    #[cfg(test)]
    pub(crate) fn stand_in_answers_first_for_test(
        &mut self,
        found: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let waiting = self
            .waiting_paste
            .as_ref()
            .filter(|waiting| waiting.with_editor.is_some());
        let target = waiting
            .expect("the premise: the editor reads")
            .target
            .clone();
        self.editor_read_answered(&target, found, window, cx);
    }

    /// Lock the editor when the agent closes or Replace starts. Judge whether a pending paste would have
    /// landed before making the editor read-only. Afterwards Kit refuses all text pastes. Also give up the
    /// editor's own read for good. Kit could still take the text if Restart or a failed Replace makes the
    /// editor editable before the clipboard answers. Read-only ends Undo in the kept draft.
    ///
    /// A paste an earlier lock has already cut off keeps waiting for its text, and so for its note.
    fn close_editor(&mut self, cx: &mut Context<Self>) {
        self.cut_off_paste(cx);
        if let Some(composer) = &self.composer {
            composer.state.set_read_only(true, cx);
        }
    }

    /// Abandon both stages even if a fresh snapshot keeps the editor open.
    /// The first read may still have to tell us whether to show a note. The
    /// second can edit the field on its own, so invalidate it in Kit too.
    fn cut_off_paste(&mut self, cx: &mut Context<Self>) {
        if let Some(window) = self.paste_window.take()
            && let Some(composer) = &self.composer
        {
            let state = composer.state.clone();
            let waiting = self.waiting_paste.take_if(|waiting| !waiting.cut_off);
            let landing = window
                .update(cx, |_, window, cx| {
                    let landing = waiting.filter(|waiting| waiting.target.holds(window, cx));
                    state.abandon_paste(window, cx);
                    landing
                })
                .unwrap_or(None);
            if let Some(mut waiting) = landing {
                if waiting.with_editor.is_some() {
                    self.late_paste = true;
                } else {
                    waiting.cut_off = true;
                    self.waiting_paste = Some(waiting);
                }
            }
        }
    }

    /// Apply `output` and then hand over `text` as what the waiting paste's read brought, with no draw in between. The
    /// test platform draws after every update, which takes focus from the closed editor and hides whether anything else
    /// keeps the text out; a real window draws up to a frame later. Afterwards the editor gets a Paste of its own, as
    /// its waiting read would make: both must leave the draft alone (R-5W6NH).
    ///
    /// Call it in an app update outside the window's, as output arrives: the view then enters the window by itself.
    #[cfg(test)]
    pub(crate) fn close_and_paste_undrawn_for_test(
        view: &Entity<Self>,
        output: DirectAgentOutput,
        text: &str,
        cx: &mut App,
    ) {
        let waiting = view.read(cx).waiting_paste.as_ref();
        let waiting = waiting.expect("the premise: a paste waits for its read");
        let target = waiting.target.clone();
        let window = view.read(cx).paste_window.expect("a paste was made");
        view.update(cx, |view, cx| view.output(output, cx));
        window
            .update(cx, |_, window, cx| {
                assert!(
                    target.is_focused(window, cx),
                    "the premise: nothing was drawn, so the closed editor still has focus"
                );
                let item = ClipboardItem::new_string(text.into());
                view.update(cx, |view, cx| {
                    view.composer_pasted(&target, &item, window, cx)
                });
                target.paste_past_the_owner_for_test(window, cx);
            })
            .expect("the window is open and not being updated");
    }

    /// Apply `output`, which closes the agent while a paste waits, and press Paste once more before anything is drawn,
    /// while the closed editor still has focus and its paste hook (`close_and_paste_undrawn_for_test` has the reason
    /// for the helper, and how to call it).
    #[cfg(test)]
    pub(crate) fn close_and_press_paste_undrawn_for_test(
        view: &Entity<Self>,
        output: DirectAgentOutput,
        cx: &mut App,
    ) {
        let waiting = view.read(cx).waiting_paste.as_ref();
        let waiting = waiting.expect("the premise: a paste waits for its read");
        let target = waiting.target.clone();
        let window = view.read(cx).paste_window.expect("a paste was made");
        view.update(cx, |view, cx| view.output(output, cx));
        window
            .update(cx, |_, window, cx| target.press_paste_for_test(window, cx))
            .expect("the window is open and not being updated");
        let newest = view.read(cx).waiting_paste.as_ref();
        assert!(
            newest.is_some_and(|newest| !newest.target.same_paste(&target)),
            "the premise: the second Paste reached the view"
        );
    }

    /// Whether the view remembers a paste whose text may still be on its way.
    #[cfg(test)]
    pub(crate) fn paste_waits(&self) -> bool {
        self.waiting_paste.is_some()
    }

    /// Restore editing once neither Replace nor the agent's exit holds the lock.
    fn reopen_editor(&mut self, cx: &mut Context<Self>) {
        if let Some(composer) = &self.composer {
            composer.state.set_read_only(false, cx);
        }
    }

    /// The paste hook: `item`, read for an ordinary paste into the editor at `target`. Files or an image are offered
    /// as a drop's are ([`Self::offer`]), whatever the user did meanwhile, since they never touch the text; text goes
    /// back to the editor's own paste only if `target` still holds, and is dropped otherwise (R-DMFXM, R-5W6NH). The
    /// attachments' rule decides which ([`attachments::classify`]). The editor's own paste is what puts one line at
    /// each cursor when the user pasted with several ([`PasteTarget::paste_via_kit`]).
    ///
    /// Only an edit Kit actually applies changes the draft's meaning or ends a history walk.
    /// On Wayland the user can still move the caret and cancel this paste while Kit reads.
    /// [`Self::composer_changed`] sees even a word pasted over itself (R-51AQN, R-A70GF).
    ///
    /// Text that finds the editor locked, or that was on its way when the lock began, goes nowhere. Tell the user
    /// if the paste would otherwise have landed (the module docs, "A paste that comes too late").
    fn composer_pasted(
        &mut self,
        target: &PasteTarget,
        item: &ClipboardItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.retired {
            return;
        }
        let waiting = self.take_waiting_paste(target);
        let text_only = waiting.as_ref().is_some_and(|waiting| waiting.text_only);
        match attachments::classify(item) {
            Paste::Attach(_) if text_only => return,
            Paste::Attach(offered) => return self.offer_paste(offered, target.was_read_only(), cx),
            Paste::Nothing => return,
            Paste::Text(_) => {}
        }
        let cut_off = waiting.as_ref().is_some_and(|waiting| waiting.cut_off);
        if cut_off || self.editor_locked(cx) {
            if cut_off {
                self.late_paste = true;
                cx.notify();
            }
            return;
        }
        // Kit's Paste handler runs during this update. The interceptor must let it through
        // without calling back into the view.
        if !target.paste_via_kit(window, cx) {
            return;
        }
        // Where the clipboard answers at once, the editor's paste has read it by now. Where it doesn't, the editor waits
        // for a read of its own and tells nobody how that ends, so a read started right behind it stands in
        // (`editor_read_answered`).
        if let Some(mut waiting) = waiting
            && cx.read_from_clipboard().is_none()
        {
            let read = cx.read_from_clipboard_async();
            let target = target.clone();
            waiting.with_editor = Some(cx.spawn_in(window, async move |view, cx| {
                let item = read.await.ok().flatten();
                let text = item.and_then(|item| item.text());
                let found = text.is_some_and(|text| !text.is_empty());
                let _ = view.update_in(cx, |view, window, cx| {
                    view.editor_read_answered(&target, found, window, cx)
                });
            }));
            self.waiting_paste = Some(waiting);
        }
    }

    /// A clipboard read started on a read-only editor can't add files after Replace fails.
    /// The live refusal would now be misleading, so explain what happened to this particular paste.
    fn offer_paste(&mut self, offered: Vec<Offered>, read_only: bool, cx: &mut Context<Self>) {
        if self.retired {
            return;
        }
        if read_only && !self.editor_locked(cx) {
            self.refuse_attachment(AttachmentRefusal::ReadOnlyPaste, cx);
        } else {
            self.offer(offered, cx);
        }
    }

    /// Paste via file upload (its key or the Mac Edit menu item): files and an image upload as a paste's do, and text
    /// is uploaded as a file rather than typed (R-E2PP7). The clipboard is read asynchronously, as the terminal's paste
    /// reads it (R-4YZ96), and each waits for the one before it, ordinary pastes included ([`Self::composer_paste`]).
    fn paste_via_file_upload(&mut self, cx: &mut Context<Self>) {
        if self.retired || self.inert {
            return;
        }
        let read_only = self.editor_locked(cx);
        let read = cx.read_from_clipboard_payload_async();
        let earlier = self.paste.take();
        self.paste = Some(cx.spawn(async move |view, cx| {
            if let Some(earlier) = earlier {
                earlier.await;
            }
            // A failed read is silent, as every clipboard failure is (R-3FK26).
            let Ok(Some(item)) = read.await else {
                return;
            };
            let _ = view.update(cx, |view, cx| match attachments::classify(&item) {
                Paste::Text(text) => view.offer_paste(vec![Offered::Text(text)], read_only, cx),
                Paste::Attach(offered) => view.offer_paste(offered, read_only, cx),
                Paste::Nothing => {}
            });
        }));
    }

    /// Files dropped anywhere on the surface, its reconnect card included, are offered as a paste's are.
    fn dropped(&mut self, paths: &ExternalPaths, cx: &mut Context<Self>) {
        let offered: Vec<Offered> = paths.paths().iter().cloned().map(Offered::File).collect();
        if !offered.is_empty() {
            self.offer(offered, cx);
        }
    }

    /// Give an upload its identity for as long as this view draws it, whether it just finished or came from a kept
    /// draft. Restoring a draft takes every chip, even if it predates the limit.
    fn add_chip(&mut self, name: HostText, path: String) {
        let id = self.next_chip_id;
        self.next_chip_id += 1;
        self.clear_answer_pick();
        self.chips.push(Chip { id, name, path });
    }

    /// Remove just the chip the user saw, if still there. The upload stays on the host (R-1S9PD).
    fn remove_chip(&mut self, id: usize, cx: &mut Context<Self>) {
        if self.replace_locked(cx) {
            return;
        }
        if self.closed().is_some()
            && let Some(walk) = &mut self.history
        {
            // The closed line shows the kept draft. Restart can bring the editor
            // back on its recalled entry, with this change waiting behind Down.
            if let Some(index) = walk.chip_ids.iter().position(|&chip| chip == id) {
                walk.chip_ids.remove(index);
                walk.draft.attachments.remove(index);
                remove_recording(&mut walk.draft.recordings, index);
                if walk.draft.is_empty() {
                    walk.draft.synthetic = false;
                }
                self.keep_current_ranges(cx);
                cx.notify();
            }
            return;
        }
        if let Some(index) = self.chips.iter().position(|chip| chip.id == id) {
            self.clear_voice_note();
            self.invalidate_voice_steer();
            self.clear_answer_pick();
            self.chips.remove(index);
            remove_recording(&mut self.recordings, index);
            self.end_history_walk(HistoryExit::Edit, cx);
            cx.notify();
        }
    }

    /// A frame was painted with the pointer at `pointer`: let the links follow what now lies under it
    /// ([`TranscriptLinks::repainted`]), unless a selection drag owns the pointer.
    ///
    /// Rows that moved to make room for a pinned heading count as a table that moved: a link that arrives this way does
    /// nothing until the pointer moves. A change of the pane's height is enough for that, with every column where it
    /// was, so [`Self::table_grids`] can't tell.
    ///
    /// Rows that moved because the space above a short transcript changed end the gesture too, but hold nothing back
    /// ([`TranscriptLinks::rows_moved`]).
    pub(super) fn transcript_painted(
        &mut self,
        pointer: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A surviving row can lose the label itself, for example when a table pans past it.
        // Only the new paint knows which glyphs still fit.
        if let Some(menu) = &self.web_menu
            && !self.web_menu_current(menu, cx)
        {
            crate::layers::close_auto(menu.layer, window, cx);
        }
        let shifted = self.tables.shown.take_shifted();
        let moved = self.geometry.take_moved();
        // Under the veil the scrim covers the transcript, so a repaint under a still pointer must not find a link again
        // (`set_inert` dropped the hover). GPUI's own idea of whether the transcript is hovered is left alone: it
        // reports a change only when its hit test changes, so clearing it here could leave it stuck off if the veil
        // comes and goes with no frame in between.
        if self.inert {
            return;
        }
        if shifted {
            self.links.table_moved(pointer, true, cx);
        }
        if moved {
            self.links.rows_moved(pointer, cx);
        }
        let dragging = self.selection.is_some_and(|selection| selection.dragging);
        if self.web_menu.is_none() {
            self.links.repainted(pointer, dragging, cx);
        }
        // Text that moves takes a press away without an event of its own.
        if !self.holds_on() && self.tables.dragged.is_none() {
            self.redraw_held_tables(cx);
        }
    }

    /// Whether the user has pressed a row or a link and not let go yet.
    fn holds_on(&self) -> bool {
        self.links.pressing() || self.selection.is_some_and(|selection| selection.dragging)
    }

    /// Draw again if a table's columns have waited for the user to let go ([`Tables::lay_out`]).
    pub(super) fn redraw_held_tables(&mut self, cx: &mut Context<Self>) {
        if self.tables.waits_for_hand() {
            cx.notify();
        }
    }

    // ---- Selection -------------------------------------------------------------------------------------------------

    /// A press can still become either a link click or a row selection. Cancel both without copying anything.
    /// Rows selected by a completed drag stay selected for Copy.
    pub(super) fn cancel_gesture(&mut self, cx: &mut Context<Self>) {
        self.text_press = None;
        let pressed = self.links.dropped();
        let drag = self.selection.take_if(|selection| selection.dragging);
        if pressed || drag.is_some() {
            cx.notify();
        }
    }

    /// Test pointers use the very layout that received the press, including pan and wrap.
    #[cfg(test)]
    pub(super) fn selection_point(
        &self,
        row: usize,
        column: usize,
        byte: usize,
    ) -> Option<Point<Pixels>> {
        self.painted_text
            .borrow()
            .get(&row)?
            .get(column)?
            .selection_point(byte)
    }

    #[cfg(test)]
    /// Confirm a multi-click test really crosses a caret boundary within one glyph.
    pub(super) fn caret_at(&self, row: usize, at: Point<Pixels>) -> Option<usize> {
        self.hit_text(row, at, 1, true).map(|(lo, _)| lo.byte)
    }

    #[cfg(test)]
    pub(super) fn visible_end(&self, row: usize) -> Option<usize> {
        let s = self.cache.as_ref()?.sentences.get(row)?;
        Some(
            s.cut
                .get()
                .unwrap_or_else(|| s.texts[0].0.shown_text().len()),
        )
    }

    /// Only measured, currently mounted text can supply a pointer position.
    /// Column padding and missing cells clamp to the nearest explicit text.
    fn hit_text(
        &self,
        row: usize,
        at: Point<Pixels>,
        clicks: usize,
        pressing: bool,
    ) -> Option<(Boundary, Boundary)> {
        let cache = self.cache.as_ref()?;
        let sentence = cache.sentences.get(row)?;
        let boundary = |column, byte| Boundary { row, column, byte };
        if matches!(cache.rows[row].text, RowText::Work(_)) {
            return Some((boundary(0, 0), boundary(0, sentence.shown_text().len())));
        }
        let painted = self.painted_text.borrow();
        let cells = painted.get(&row)?;
        let next = cells.partition_point(|p| p.text_bounds().is_some_and(|b| b.right() < at.x));
        let column = match (
            next.checked_sub(1).and_then(|i| cells[i].text_bounds()),
            cells.get(next).and_then(TextProbe::text_bounds),
        ) {
            (Some(left), Some(right)) if at.x - left.right() < right.left() - at.x => next - 1,
            (Some(_), None) => next - 1,
            _ => next,
        };
        let probe = cells.get(column)?;
        // A missing column has no probe. Its neighbor may wrap, but the
        // whole cell precedes the missing value, even on its first line.
        if next == cells.len()
            && matches!(cache.rows[row].text, RowText::Cells { .. })
            && at.x >= probe.text_bounds()?.right() + self.metrics.char_width() * PADDING
            && cache
                .tables
                .iter()
                .any(|t| t.rows.contains(&row) && t.columns.len() > cells.len())
        {
            let end = boundary(column, sentence.texts[column].0.shown_text().len());
            return (!pressing || clicks < 2).then_some((end, end));
        }
        let (byte, glyph) = probe.selection_hit(at)?;
        let end = sentence.cut.get().unwrap_or(usize::MAX);
        let byte = byte.min(end);
        let caret = boundary(column, byte);
        if clicks < 2 {
            return Some((caret, caret));
        }
        let Some(glyph) = glyph.filter(|g| g.end <= end) else {
            return (!pressing).then_some((caret, caret));
        };
        probe.with_units(|text, units| {
            let range = if clicks >= 3 {
                0..text.len()
            } else if text.get(glyph.clone())?.trim().is_empty() {
                return (!pressing).then_some((caret, caret));
            } else {
                selection_word(text, units, glyph)
            };
            Some((boundary(column, range.start), boundary(column, range.end)))
        })?
    }

    /// Links and disclosure controls own their click series. Plain text may
    /// promote a click to a word or line only on the same painted content.
    fn select_start(&mut self, index: usize, event: &MouseDownEvent, cx: &mut Context<Self>) {
        if self.links.context_press(event) {
            return;
        }
        self.selected_cuts.clear();
        let previous = self.series.take();
        self.selection = None;
        cx.notify();
        if event.first_mouse {
            return;
        }
        let at = event.position;
        self.text_press = Some((at, at));
        let on_link = self.links.on_link(index, at);
        let clicks = event.click_count;
        let Some((caret, _)) = self.hit_text(index, at, 1, true) else {
            return;
        };
        let Some(sentence) = self.cache.as_ref().and_then(|c| c.sentences.get(index)) else {
            return;
        };
        let token = Rc::downgrade(&sentence.cut);
        // The two halves of one glyph give different insertion points.
        // Count clicks on its ink together, not clicks across its edge.
        let glyph = self
            .painted_text
            .borrow()
            .get(&index)
            .and_then(|cells| cells.get(caret.column))
            .and_then(|probe| probe.selection_hit(at))
            .and_then(|(_, glyph)| glyph);
        if clicks > 1
            && (on_link
                || self.links.disturbed()
                || !previous.is_some_and(|p| {
                    let delta = at - p.at;
                    p.token.ptr_eq(&token)
                        && p.column == caret.column
                        && p.glyph == glyph
                        && f32::from(delta.x).abs() <= DRAG_SLOP
                        && f32::from(delta.y).abs() <= DRAG_SLOP
                }))
        {
            return;
        }
        // Whitespace has no word, but the third press still selects a line.
        if !on_link && !self.links.disturbed() {
            self.series = Some(ClickSeries {
                token,
                column: caret.column,
                glyph,
                at,
            });
        }
        let Some((anchor, anchor_end)) = self.hit_text(index, at, clicks, true) else {
            return;
        };
        self.selection = Some(Selection {
            anchor,
            anchor_end,
            head: anchor,
            clicks,
            dragging: true,
            moved: false,
        });
    }

    /// A pinned heading is adjacent on screen to rows far below it in
    /// reading order. Crossing onto it must not select the intervening rows.
    fn select_over(&mut self, index: usize, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(selection) = self.selection.filter(|s| s.dragging) else {
            return;
        };
        if !self.crossed_slop(at) {
            return;
        }
        let readable = self.tables.shown.readable_from();
        let y = at.y - self.scroll.bounds().top();
        let first = self.geometry.first_below(readable - self.scroll.offset().y);
        let head = if y < readable
            && index != selection.anchor.row
            && self.geometry.top(first).is_some()
        {
            Boundary {
                row: first,
                column: 0,
                byte: 0,
            }
        } else if let Some((lo, hi)) = self.hit_text(index, at, selection.clicks, false) {
            if lo < selection.anchor { lo } else { hi }
        } else {
            // A replaced row has already lost its probe. Its old listener
            // can still receive this move before the next frame draws.
            if !self
                .cache
                .as_ref()
                .is_some_and(|c| c.edits.permits(index..=index))
            {
                self.cancel_gesture(cx);
            }
            return;
        };
        self.extend_selection(selection, head, cx);
    }

    /// Both row hits and drags outside the transcript must reject stale geometry.
    fn extend_selection(&mut self, selection: Selection, head: Boundary, cx: &mut Context<Self>) {
        let proposed = Selection {
            head,
            moved: true,
            ..selection
        };
        let Some(cache) = self
            .cache
            .as_ref()
            .filter(|cache| cache.edits.permits(proposed.rows()))
        else {
            self.cancel_gesture(cx);
            return;
        };
        if !selection.moved || selection.head != head {
            // Freeze a title's visible end as soon as the drag crosses it.
            // Only newly crossed rows need a lookup, even on a long drag.
            let (start, end) = proposed.ends();
            let (old_start, old_end) = selection.ends();
            self.selected_cuts
                .retain(|i, _| (start.row..end.row).contains(i));
            for i in
                (start.row..old_start.row.min(end.row)).chain(old_end.row.max(start.row)..end.row)
            {
                if let Some(cut) = cache.sentences[i].cut.get() {
                    self.selected_cuts.insert(i, cut);
                }
            }
            self.selection = Some(proposed);
            cx.notify();
        }
    }

    /// Crossing the slop outside a row still vetoes its click when the
    /// pointer returns, even if an intervening update retired the range.
    fn crossed_slop(&mut self, at: Point<Pixels>) -> bool {
        let Some((origin, last)) = &mut self.text_press else {
            return false;
        };
        *last = at;
        let delta = at - *origin;
        if !self.dragged_text
            && (f32::from(delta.x).abs() > DRAG_SLOP || f32::from(delta.y).abs() > DRAG_SLOP)
        {
            self.links.dropped();
            self.series = None;
            self.dragged_text = true;
        }
        self.dragged_text
    }

    /// A single move can cross the spacer above a short conversation or
    /// land in the editor below it without hitting another transcript row.
    pub(super) fn follow_selection(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        if !self.crossed_slop(at) {
            return;
        }
        let Some(s) = self.selection.filter(|s| s.dragging) else {
            return;
        };
        let Some(cache) = &self.cache else { return };
        let Some(last) = cache.sentences.last() else {
            return;
        };
        let row = cache.sentences.len() - 1;
        let y = at.y - self.scroll.bounds().top() - self.scroll.offset().y;
        let head = if self.geometry.top(0).is_some_and(|top| y < top) {
            Boundary {
                row: 0,
                column: 0,
                byte: 0,
            }
        } else if self
            .geometry
            .top(row)
            .zip(self.geometry.height(row))
            .is_some_and(|(top, height)| y >= top + height)
        {
            let Some((text, _)) = last.texts.last() else {
                return;
            };
            Boundary {
                row,
                column: last.texts.len() - 1,
                byte: last.cut.get().unwrap_or_else(|| text.shown_text().len()),
            }
        } else {
            if !s.moved {
                self.selection = Some(Selection { moved: true, ..s });
                cx.notify();
            }
            // A sideways jump can miss every row listener. Resolve it now,
            // while the geometry still describes the text under the drag.
            let local = at.y - self.scroll.bounds().top();
            let index = self
                .tables
                .shown
                .heading_at(local)
                .unwrap_or_else(|| self.geometry.first_below(y));
            if self.geometry.top(index).is_some() {
                self.select_over(index, at, cx);
            }
            return;
        };
        self.extend_selection(s, head, cx);
    }

    /// A release may be the first event at this position. Resolve its travel
    /// before a row can act on the click. A stationary release after reflow
    /// must keep the same text, even if a different line is under the pointer.
    pub(super) fn release_position(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        if self.text_press.is_some_and(|(_, last)| at != last) {
            self.follow_selection(at, cx);
        }
    }

    /// Both release paths can run. Only the first consumes the held gesture.
    fn select_end(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        // The outside listener can run before the window capture listener.
        self.release_position(at, cx);
        self.text_press = None;
        let Some(selection) = &mut self.selection else {
            return;
        };
        if !std::mem::replace(&mut selection.dragging, false) {
            return;
        }
        if selection.active() {
            self.links.drag_ended();
            self.copy_selection(cx);
        } else {
            self.selection = None;
        }
        cx.notify();
    }

    /// Whether a copy belongs to the prompt editor's own selection rather than to the selected rows: the editor is drawn,
    /// holds focus and has text selected. Kit keeps a selection through blur, and the editor's state outlives its
    /// drawing ([`Self::composer_state`]), so a selection left in an editor the user has tabbed away from, or one that
    /// a failed setup or ended run took off the screen, would otherwise keep the copy keys from copying the rows the
    /// user selected after it (R-NZ6AQ).
    ///
    /// The text box of a waiting form counts the same way.
    fn editor_selects(&self, window: &Window, cx: &App) -> bool {
        [self.composer_state(), self.question_input_state()]
            .into_iter()
            .flatten()
            .any(|state| state.focus_handle(cx).is_focused(window) && !state.selection_empty(cx))
    }

    /// The rows a finished drag selected, if any.
    pub(super) fn selected_rows(&self) -> Option<std::ops::RangeInclusive<usize>> {
        self.selection
            .filter(|selection| selection.active())
            .map(|selection| selection.rows())
    }

    /// Copy the selected rows as they read on screen (see "Selection and copy" in the module docs) through the tracked
    /// clipboard write (R-1JGRX).
    fn copy_selection(&mut self, cx: &mut Context<Self>) {
        // Rows changed since the last frame drop a selection they invalidate, so the rows are brought up to date before
        // the selection is read.
        self.refresh_rows();
        let Some(selection) = self.selection.filter(|s| s.active()) else {
            return;
        };
        let Some(cache) = &self.cache else {
            return;
        };
        let mut lines = Vec::new();
        for index in selection.rows() {
            let sentence = &cache.sentences[index];
            let mut cells = Vec::new();
            for (column, (text, _)) in sentence.texts.iter().enumerate() {
                let Some(part) = selection.part(index, column) else {
                    continue;
                };
                let shown = text.shown_text();
                let limit = sentence.cut.get().unwrap_or(shown.len());
                let end = if part.end == usize::MAX {
                    if sentence.cut.get().is_some() {
                        *self.selected_cuts.entry(index).or_insert(limit)
                    } else {
                        limit
                    }
                } else {
                    part.end
                };
                // A drag can start exactly at a title's old cut. No bytes
                // from that title need to remain visible in a narrower pane.
                if part.start == end && !shown.is_empty() {
                    continue;
                }
                if end > limit || part.start > limit {
                    self.selection = None;
                    return;
                }
                let Some(value) = shown.get(part.start..end) else {
                    return;
                };
                cells.push(value.to_owned());
            }
            if !cells.is_empty() {
                lines.push(cells.join("\t"));
            }
        }
        let text = lines.join("\n");
        if !text.is_empty() {
            write_clipboard(ClipboardItem::new_string(text), cx);
        }
    }

    /// Link detection shares this text layout but keeps its own sparse registry.
    /// Selection geometry is retired at the next render, even for unchanged rows.
    fn selectable(
        &self,
        index: usize,
        column: usize,
        text: HostSentence,
    ) -> (HostSentence, TextProbe) {
        let probe = TextProbe::default();
        self.painted_text
            .borrow_mut()
            .entry(index)
            .or_default()
            .push(probe.clone());
        let text = if let Some(range) = self
            .selection
            .filter(|s| s.active())
            .and_then(|s| s.part(index, column))
        {
            let end = self.selected_cuts.get(&index).copied().unwrap_or(range.end);
            text.selected(
                range.start..end,
                theme::color(theme::TERMINAL.ansi[4]).opacity(0.35),
            )
        } else {
            text
        };
        (text, probe)
    }

    /// Lay the transcript's rows out again if the model changed since they were (see "The row cache" in the module
    /// docs). Selection needs stable row indices. A growing final row can keep its selected prefix. Any change
    /// above it is taken to have moved them (a fold, a dropped oldest item), except that a work group's heading can say
    /// something else without moving anything ([`only_reworded`]).
    ///
    /// A row equal to the row at the same index before keeps its sentence and link targets. The links
    /// refer to that index even when the control itself has a stable id. A trim shifts every index and
    /// rebuilds all, which the model's slack keeps rare.
    fn refresh_rows(&mut self) {
        let generation = self.transcript.generation();
        if self
            .cache
            .as_ref()
            .is_some_and(|cache| cache.generation == generation)
        {
            return;
        }
        let Layout {
            rows,
            positions,
            tables,
            pending,
        } = self.transcript.layout();
        // Later lines of a reply can update the first row's age without changing its text. Ignore that difference
        // for selection and sentence reuse by normalizing the outgoing cache below. Any other time belongs to
        // something that ended or changed, and then the row is another one to them. Rows below a fold are at other
        // indexes than before, and the row at one of them now has nothing to say about the row that was there.
        if let Some(old) = &mut self.cache {
            for (before, after) in old.rows.iter_mut().zip(&rows) {
                if before.source == after.source
                    && before.mark == Mark::Reply
                    && after.mark == Mark::Reply
                {
                    before.timing = after.timing;
                }
            }
        }
        let (old_rows, old_sentences, mut previous, mut frame) =
            self.cache.take().map_or_else(Default::default, |cache| {
                (cache.rows, cache.sentences, cache.revealed, cache.edits)
            });
        // The existing span was checked at the previous refresh. Listeners
        // on the painted frame still need every edit since the last draw.
        let mut edits = SelectionEdits {
            unchanged_until: rows.len(),
            reworded: Vec::new(),
        };
        // Move only surviving occurrences across. A trim can move an unchanged line to a new
        // index, and a streaming edit can leave its source in place but change the target.
        let mut revealed = BTreeMap::new();
        let waits = wait_rows(&rows, &self.transcript.unread_occurrences());
        let clocks = Clocks::new(&rows, waits, self.moment());
        let unchanged = self.geometry.follow(&old_rows, &rows, &clocks);
        let mut old_sentences = old_sentences.into_iter().map(Some).collect::<Vec<_>>();
        let sentences: Vec<RowSentence> = rows
            .iter()
            .enumerate()
            .map(|(index, row)| {
                let same = index < unchanged || {
                    tally::count(Stage::RowsCompared, 1);
                    old_rows.get(index) == Some(row)
                };
                if !same && index < edits.unchanged_until {
                    if old_rows
                        .get(index)
                        .is_some_and(|before| only_reworded(before, row))
                    {
                        edits.reworded.push(index);
                    } else {
                        edits.unchanged_until = index;
                    }
                }
                if !same {
                    self.painted_text.get_mut().remove(&index);
                }
                let kept = same
                    .then(|| old_sentences.get_mut(index).and_then(Option::take))
                    .flatten();
                let identity = RowIdentity::of(row);
                let mut shown = previous.remove(&identity).unwrap_or_default();
                let sentence = kept.unwrap_or_else(|| {
                    tally::count(Stage::SentencesMade, 1);
                    row_sentence_revealed(index, row, &shown)
                });
                shown.retain(|target| sentence.targets.contains(target));
                if !shown.is_empty() {
                    revealed.insert(identity, shown);
                }
                sentence
            })
            .collect();
        let append = std::mem::take(&mut self.appended_to);
        self.selection = self.selection.filter(|s| {
            let end = s.ends().1.row;
            edits.permits(s.rows())
                || (end == edits.unchanged_until
                    && !append.is_empty()
                    && !edits.reworded.iter().any(|i| s.rows().contains(i))
                    && old_rows
                        .get(end)
                        .is_some_and(|r| r.source.is_some_and(|(id, _)| append.contains(&id)))
                    && rows.get(end).is_some_and(|row| {
                        old_sentences[end].as_ref().is_some_and(|old| {
                            s.preserves_append(&old_rows[end], row, old, &sentences[end])
                        })
                    }))
        });
        self.painted_text
            .get_mut()
            .retain(|index, _| *index < rows.len());
        frame.unchanged_until = frame.unchanged_until.min(edits.unchanged_until);
        frame.reworded.extend(edits.reworded);
        self.cache = Some(RowCache {
            next_occurrence: self.transcript.next_occurrence(),
            edits: frame,
            revealed,
            generation,
            rows,
            positions,
            tables,
            pending,
            clocks,
            sentences,
        });
    }

    // ---- Focus and the pushed state --------------------------------------------------------------------------------

    /// Hand home focus on through the coordinator so a dialog holding the keyboard keeps it.
    /// An automatically opened form leaves home in the editor until the user takes it up.
    /// Only a closed agent makes the transcript stop home.
    fn forward_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let target = if self.inert {
            None
        } else if self.dock_engaged() {
            self.dock_focus_target(cx)
        } else if self.closed().is_some() {
            Some(self.transcript_stop.clone())
        } else {
            self.composer_focus(cx)
        };
        if let Some(target) = target {
            focus::focus_control(&target, &focus::Mark::take(cx), window, cx);
        }
    }

    /// What the surface takes from the pushed state: the frame's color, whether the agent is experimental, the agent
    /// the strip and slash-command menu name, the text size, and the tunnel reads that are due (as the terminal's
    /// `follow_store`). Disarm the bar and any open form when the first approval card arrives or the last one goes.
    fn follow_store(&mut self, cx: &mut Context<Self>) {
        let remote = tunnels::session_is_remote(&self.target.session, cx);
        if self.tunnels.read(cx).stale(remote, cx) {
            let tunnels = self.tunnels.clone();
            cx.defer(move |cx| {
                tunnels.update(cx, |tunnels, cx| {
                    if tunnels.stale(remote, cx) {
                        tunnels.refresh(cx);
                    }
                })
            });
        }
        self.follow_text_size(cx);
        let frame = chrome::frame_color(&self.target.session, cx);
        let experimental = is_experimental(&self.target.session, cx);
        // A reconnect or a filtered list can temporarily omit the row. The view belongs to one
        // full session key, so keep its launch until that key reports a replacement.
        let agent = agent_origin(&self.target.session, cx).unwrap_or(self.agent);
        let exit = exit_offered(&self.target.session, cx);
        if frame != self.frame
            || experimental != self.experimental
            || agent != self.agent
            || exit != self.exit
        {
            self.frame = frame;
            self.experimental = experimental;
            self.agent = agent;
            self.exit = exit;
            // Guarded setup advice depends on whether Restart is available.
            self.retire_clear_obstacle();
            cx.notify();
        }
        let approvals_open = approval_card_open(cx);
        if approvals_open != self.approvals_open {
            self.approvals_open = approvals_open;
            // Don't leave this to the next draw. A card can come and go before one, and that draw would find the bar or form
            // uncovered with its old guard spent. A press begun before the card must not answer after it either.
            self.disarm_guards();
            // Only a draw starts the guard again (R-K1HWE). GPUI redraws a window whose last frame read the store, as
            // the ask bar does, but the guard shouldn't depend on what that frame happened to read.
            if self.rendered_ask.is_some()
                || self.transcript.ask().is_some()
                || self.question_waits()
            {
                cx.notify();
            }
        }
    }

    /// Draw at the current text size when it changed, as every open terminal does, so the two surfaces step together.
    fn follow_text_size(&mut self, cx: &mut Context<Self>) {
        let size = text_size::current(cx);
        if size == self.text_size {
            return;
        }
        let Some(metrics) = CellMetrics::measure(size, cx) else {
            tracing::warn!(
                points = size.points(),
                "could not measure the terminal font at its new size"
            );
            return;
        };
        self.text_size = size;
        self.metrics = metrics;
        cx.notify();
    }
}

/// Whether any agent approval card is waiting for the user, which covers the ask bar (R-N40W8, R-WSGMQ). Read from the
/// store at each decision, never from a copy: the card is there as soon as the helm has pushed it, before any frame
/// shows it, and a key pressed in between must already be refused.
///
/// The notice that an answer came too late (`Notice::LateAnswer`) can stand in the cards' place with no request
/// waiting. It asks nothing, so it does not count.
fn approval_card_open(cx: &App) -> bool {
    session::current_store(cx).is_some_and(|store| {
        !store
            .read(cx)
            .collections()
            .ordered::<PendingApproval>()
            .is_empty()
    })
}

/// Whether session `session`'s agent type is an experimental integration, from the pushed row; false for a row not
/// listed yet. The one source is `LaunchHarness::is_experimental` (R-X7A0R), never a harness's name, and this is the
/// GUI's one lookup of it by session: the surface's first-line notice and the main tab's `exp` chip
/// (`terminal::set`) both ask here, so the two cannot disagree about a session.
pub(crate) fn is_experimental(session: &str, cx: &App) -> bool {
    session::current_store(cx).is_some_and(|store| {
        store
            .read(cx)
            .collections()
            .get::<SessionRow>(session)
            .and_then(|row| row.info.launch.agent_type())
            .is_some_and(LaunchHarness::is_experimental)
    })
}

/// What ends session `session`'s agent when a stop doesn't: Restart where the session offers it, by the same test its
/// Restart button goes by, and otherwise Stop, which every session has.
fn exit_offered(session: &str, cx: &App) -> Exit {
    let offered = session::current_store(cx).is_some_and(|store| {
        store
            .read(cx)
            .collections()
            .get::<SessionRow>(session)
            .is_some_and(crate::session_list::restart::offered)
    });
    if offered { Exit::Restart } else { Exit::Stop }
}

/// Distinguish a missing row from a present launch without a known agent. Only the latter
/// establishes that the strip should forget an earlier name.
fn agent_origin(session: &str, cx: &App) -> Option<slash::AgentOrigin> {
    let store = session::current_store(cx)?;
    let row = store.read(cx).collections().get::<SessionRow>(session)?;
    Some(slash::AgentOrigin::of(Some(&row.info.launch)))
}

/// Live elapsed time compares clocks on two machines. A host ahead of the viewer reads `0:00` until
/// the viewer catches up. A missing start or a viewer clock at or before the epoch gives no reading.
/// A finished span has both endpoints on the host, so this skew allowance doesn't apply to it.
pub(crate) fn elapsed(started_at_ms: u64, now: SystemTime) -> Option<String> {
    elapsed_duration(started_at_ms, now).map(crate::components::elapsed_clock)
}

/// The span behind [`elapsed`], with its rules for clocks that disagree or say nothing. The pinned activity line spells
/// the same span its own way ([`pinned_elapsed`]) and compares it with a threshold.
pub(super) fn elapsed_duration(started_at_ms: u64, now: SystemTime) -> Option<Duration> {
    let now = now.duration_since(UNIX_EPOCH).ok()?;
    if started_at_ms == 0 || now.is_zero() {
        return None;
    }
    Some(now.saturating_sub(Duration::from_millis(started_at_ms)))
}

/// A live time as the pinned activity line spells it, in whole seconds rounded down: `59s`, `1m 5s`, `1h 0m 5s`,
/// `25h 0m 0s` (R-3WY57). Nothing is padded and the smaller units stay, so a reading never loses its seconds.
///
/// This is for that one line and for how long a message waits ([`super::waits`]), which can stand right above it
/// counting the same turn. Drawers and approval waits keep [`crate::components::elapsed_clock`], and settled work
/// keeps its padded compact spans.
pub(super) fn pinned_elapsed(span: Duration) -> String {
    let seconds = span.as_secs();
    let (hours, minutes, rest) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}h {minutes}m {rest}s")
    } else if minutes > 0 {
        format!("{minutes}m {rest}s")
    } else {
        format!("{rest}s")
    }
}

/// The widest reading [`pinned_elapsed`] can reach before `span` gains a unit or another digit of hours. The activity
/// line plans its width with this, so its form changes at most when that happens or when a tool call's time first shows.
fn pinned_budget_sample(span: Duration) -> String {
    let seconds = span.as_secs();
    match seconds / 3600 {
        0 if seconds < 60 => "59s".to_owned(),
        0 => "59m 59s".to_owned(),
        hours => format!("{}h 59m 59s", "9".repeat(hours.to_string().len())),
    }
}

impl Timing {
    /// The suffix the reader sees and copies. Only an age or an unfinished call depends on the
    /// viewer's clock. A finished span has both endpoints on the host.
    ///
    /// An unfinished call has a time only while the stream is `live`. Its end reaches us through the stream, so without
    /// one the count could run on long after the work finished. A reply dates text already received, so its age goes on.
    pub(super) fn shown(self, now: SystemTime, live: bool) -> Option<String> {
        use crate::components::elapsed_clock as clock;
        // Unix milliseconds divided by 1000 fit in i64 even for u64::MAX.
        Some(match self {
            Self::Reply(ms) | Self::Settled(ms) if ms < 1000 => return None,
            Self::Reply(ms) | Self::Settled(ms) => {
                age::relative(age::seconds(now)? - (ms / 1000) as i64)
            }
            Self::ToolStarted(ms) => return elapsed(ms, now).filter(|_| live),
            Self::Tool(span) | Self::Turn(span) => clock(span),
            Self::Waited(span) => format!("waited {}", clock(span)),
        })
    }

    /// The first time after `now` at which [`Self::shown`] can have another number of characters. A clock that can't be
    /// right shows nothing, and is asked again once it moves.
    pub(super) fn next_change(self, now: SystemTime) -> Option<SystemTime> {
        let due = match self {
            Self::Reply(ms) | Self::Settled(ms) if ms < 1000 => return None,
            Self::Reply(ms) | Self::Settled(ms) => {
                let stamp = (ms / 1000) as i64;
                let due = age::seconds(now).map_or(1, |now| stamp + age::next_change(now - stamp));
                Duration::from_secs(due.unsigned_abs())
            }
            Self::ToolStarted(0) => return None,
            Self::ToolStarted(ms) => elapsed_duration(ms, now)
                .map_or(Duration::from_nanos(1), |span| {
                    Duration::from_millis(ms) + crate::components::clock_next_change(span)
                }),
            Self::Tool(_) | Self::Turn(_) | Self::Waited(_) => return None,
        };
        UNIX_EPOCH.checked_add(due)
    }

    /// The age alone gets a tooltip. Its exact time belongs in the accessible name too, since
    /// reading the row doesn't require pointing at it. None of these labels is a live region.
    fn label(
        self,
        row: &Row,
        text: String,
        zone: local_time::Zone,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let id = row_id("direct-agent-time", row);
        // A long approval wait can break between the word and the duration at maximum zoom.
        let label = div()
            .id(id.clone())
            .role(Role::Label)
            .when(!matches!(self, Self::Waited(_)), |label| {
                label.whitespace_nowrap()
            });
        let name = match self {
            Self::Reply(ms) | Self::Settled(ms) => {
                let stamp = local_time::stamp((ms / 1000) as i64, zone);
                let (what, over) = match self {
                    Self::Settled(_) => ("Question", "Question closed"),
                    _ => ("Reply", "Replied"),
                };
                return with_hover_help(
                    label
                        .aria_label(format!("{what} age {text} · {stamp}"))
                        .child(text),
                    &id,
                    &HoverHelp::tooltip(format!("{over} {stamp}")),
                    false,
                    None,
                    window,
                    cx,
                )
                .into_any_element();
            }
            Self::ToolStarted(_) => format!("Tool elapsed {text}"),
            Self::Tool(_) => format!("Tool duration {text}"),
            Self::Turn(_) => format!("Turn duration {text}"),
            Self::Waited(_) => format!("Approval {text}"),
        };
        label.aria_label(name).child(text).into_any_element()
    }
}

/// `sentence`, reporting where the pointer is in it if it has links.
fn probed(sentence: HostSentence, probe: Option<TextProbe>) -> HostSentence {
    match probe {
        Some(probe) => sentence.probe(probe),
        None => sentence,
    }
}

/// The space above a row. The largest starts an exchange. Continuation lines stay on the terminal grid.
fn row_gap(row: &Row) -> Pixels {
    // A heading can start halfway through a reply. Give it its own space before
    // the continuation rule removes it, without changing the terminal font size.
    if let Block::Heading(level) = row.block {
        return px(match level {
            1 => 10.,
            2 => 6.,
            3 => 4.,
            _ => 2.,
        });
    }
    px(match row.mark {
        Mark::Prompt => 14.,
        _ if row.block == Block::Prompt => 0.,
        Mark::Reply => 9.,
        Mark::None if row.source.is_some_and(|(_, n)| n > 0) => 0.,
        Mark::None if row.indented => 0.,
        _ => 5.,
    })
}

/// A row's stat under its own label, as the time beside it has. A folded row paints the stat in a canvas and may cut it,
/// and an open row draws it outside the title's sentence, so without a name of its own `failed` or `exit unknown`
/// would never reach assistive technology (R-R6TZG). The name is always the whole stat.
fn stat_label(row: &Row, stat: &RowStat) -> gpui::Stateful<gpui::Div> {
    div()
        .id(row_id("direct-agent-stat", row))
        .role(Role::Label)
        .aria_label(stat.text())
}

/// A row tone's color in the terminal's palette: the ANSI semantic slots the design names.
fn tone_color(tone: Tone) -> Hsla {
    let palette = &theme::TERMINAL;
    theme::color(match tone {
        Tone::Plain => palette.foreground,
        // Bright black disappears against the terminal background at small sizes.
        Tone::Dim => return theme::color(palette.ansi[7]).opacity(0.8),
        Tone::Prompt => palette.ansi[14],
        Tone::Tool => palette.ansi[12],
        Tone::Added => palette.ansi[2],
        Tone::Removed => palette.ansi[1],
        Tone::Warning => palette.ansi[3],
        Tone::Error => palette.ansi[9],
        Tone::Heading => palette.ansi[13],
    })
}

/// What the prompt strip names an advertised mode or setting value by: its `name`, unless that would draw as nothing
/// (empty, or only ordinary blanks), in which case its `id`. The protocol bounds a name's length but not its content,
/// so an agent can name a choice `""`, and the strip would then have a label with nothing after it. The test
/// is on the escaped spelling ([`blank_placeholder`]), so a name made of invisible or control characters, which draw
/// as their escapes, still shows as itself (R-67S0N).
fn shown_name<'a>(name: &'a str, id: &'a str) -> &'a str {
    if blank_placeholder(name).is_some() {
        id
    } else {
        name
    }
}

/// The color a markdown code span is drawn in: the palette's bright yellow, apart from both the prose and the tones.
const CODE_SPAN: theme::Token = theme::TERMINAL.ansi[11];

/// Everything transcript row `index` says ([`sentence`]), cell by cell for a table row.
pub(super) fn row_sentence(index: usize, row: &Row) -> RowSentence {
    row_sentence_revealed(index, row, &[])
}

/// Only addresses revealed on this row may join its visible (and copied) text. Match the complete label,
/// destination and source position before inserting one. Two links with the same text can be in one cell.
pub(super) fn row_sentence_revealed(
    index: usize,
    row: &Row,
    revealed: &[LinkTarget],
) -> RowSentence {
    let id = row_id(ROW_ID, row);
    let has_reveal = |targets: &[LinkTarget]| {
        targets.iter().any(|target| {
            matches!(target, LinkTarget::Labelled { .. }) && revealed.contains(target)
        })
    };
    let RowText::Cells { cells, links } = &row.text else {
        let mut result =
            RowSentence::one(sentence_revealed(ElementId::Name(id), index, row, revealed));
        result.has_reveal = has_reveal(&result.targets);
        return result;
    };
    let open = row.line.as_ref().is_some_and(|(_, open)| *open);
    let heading = row.block == Block::TableHead;
    let limit = (row.line.is_some() && !open).then_some(WRAPPING);
    let mut texts = Vec::with_capacity(cells.len());
    let mut targets = Vec::new();
    let mut at = 0;
    for (column, spans) in cells.iter().enumerate() {
        let cell = HostSentence::new(ElementId::Name(format!("{id}-{column}").into()));
        let (cell, parts) =
            markdown_sentence(cell, spans, heading, open, Some((column, *links)), revealed);
        let place = links::InCell { at };
        let (cell, found) = links::linked(
            cell,
            index,
            Some(place),
            Some(&parts),
            limit,
            links::Source::Ordinary,
        );
        at += cell.shown_text().len() + 1;
        texts.push((cell, found.len()));
        targets.extend(found);
    }
    RowSentence {
        cut: Rc::default(),
        has_reveal: has_reveal(&targets),
        texts,
        targets,
    }
}

/// How long a path may be, in characters, before a row that wraps shortens it. Most repository paths stay whole. It
/// doesn't depend on the pane's width, so resizing leaves copied text alone.
const WRAPPING: usize = 38;

/// A row's sentence, `id` its element id, with its links as transcript row `index`'s: the app's prefix and suffix
/// around the row's host text, a Markdown row's spans each with its emphasis, and every
/// host value escaped by the host-text element. What the row draws and what a copy of it holds
/// ([`HostSentence::shown_text`]) are both the sentence.
///
/// Names include full paths and expanded destinations even when the drawn and copied line only shows labels.
/// In either form, contiguous Markdown runs share escaping and link recognition across style boundaries.
fn sentence(id: ElementId, index: usize, row: &Row) -> (HostSentence, Vec<LinkTarget>) {
    sentence_revealed(id, index, row, &[])
}

/// A view's transient web reveals never change the line fold shared by identical source lines.
fn sentence_revealed(
    id: ElementId,
    index: usize,
    row: &Row,
    revealed: &[LinkTarget],
) -> (HostSentence, Vec<LinkTarget>) {
    let mut sentence = HostSentence::new(id);
    if !row.prefix.is_empty() {
        sentence = sentence.text(row.prefix);
    }
    let mut markdown = None;
    let open = row.line.as_ref().is_some_and(|(_, open)| *open);
    sentence = match &row.text {
        RowText::App(words) => sentence.text(words.clone()),
        RowText::Work(summary) => sentence.text(summary.text()),
        // The basename by itself could resolve to an unrelated file in the session's directory,
        // so the header never goes through link recognition (R-NFHM0).
        RowText::Recording { path, duration_ms } => {
            return (recording_label(sentence, path, *duration_ms), Vec::new());
        }
        RowText::Host(text) | RowText::Path(text) => {
            sentence.host(&HostText::from_host(text.as_str()))
        }
        RowText::Markdown(spans) => {
            // Lower levels retain explicit emphasis without making the entire line bold.
            let heading = matches!(row.block, Block::Heading(1..=3));
            let (drawn, parts) = markdown_sentence(sentence, spans, heading, open, None, revealed);
            markdown = Some(parts);
            drawn
        }
        // A table row is several sentences (`row_sentence`).
        RowText::Cells { .. } => sentence,
    };
    if let Some((words, suffix)) = &row.suffix {
        sentence = sentence.text(*words);
        if let Some(suffix) = suffix {
            sentence = sentence.host(&HostText::from_host(suffix.as_str()));
        }
    }
    let attachment = matches!(row.text, RowText::Path(_));
    if attachment {
        // The upload supplies a single path, so even spaces and parentheses
        // belong to the filename. Only a full spelling gets to link detection.
        let path = sentence
            .host_parts()
            .next()
            .map(|p| (p.index, p.value.raw().len(), p.value.is_escaped()));
        let Some((part, len, false)) = path else {
            return (sentence, Vec::new());
        };
        // Without a line of its own to open, as in an opened recording, the path stays exact.
        if row.line.is_some()
            && !open
            && let Some(short) = sentence.shorten_path(part, 0..len, WRAPPING)
        {
            return (sentence.link(part, short), vec![LinkTarget::Label]);
        }
    }
    let limit =
        if row.drawer.as_ref().is_some_and(|head| {
            !head.open && matches!(head.key, super::transcript::FoldKey::Tool(_))
        }) {
            // This title has to fit beside the action, stat and time at minimum width.
            Some(17)
        } else if row.line.is_some() && !open && !attachment {
            Some(WRAPPING)
        } else {
            None
        };
    links::linked(
        sentence,
        index,
        None,
        markdown.as_ref(),
        limit,
        if attachment {
            links::Source::Attachment
        } else if row.excerpt {
            links::Source::Excerpt
        } else {
            links::Source::Ordinary
        },
    )
}

/// The fully expanded spelling serves two purposes independent of the view's folds. It names every target
/// exactly once for assistive technology and charges each destination once against the recognizer's budget,
/// including those that stay hidden. A cell must also fit the budget shared by its original table line.
fn markdown_sentence<'a>(
    mut sentence: HostSentence,
    spans: &'a [Span],
    heading: bool,
    open: bool,
    cell: Option<(usize, bool)>,
    revealed: &[LinkTarget],
) -> (HostSentence, links::Markdown<'a>) {
    let mut line = links::Markdown {
        over_limit: cell.is_some_and(|(_, links)| !links),
        ..Default::default()
    };
    if !super::transcript::hides_target(spans) {
        let (compact, parts) = markdown_line(sentence, spans, heading, |_| false);
        line.parts = parts;
        return (compact, line);
    }
    let (expanded, _) = markdown_line(sentence.clone(), spans, heading, |_| true);
    line.over_limit |= !farhelm_grid_model::within_link_limit(&expanded.shown_text());
    sentence = sentence.named_by_expansion(&expanded);
    let (compact, parts) = markdown_line(sentence.clone(), spans, heading, |_| false);
    if !line.over_limit {
        line.web = links::web_labels(&compact, spans, cell.map(|(column, _)| column), WRAPPING);
    }
    let show = |i| line.web.get(&i).map_or(open, |hit| revealed.contains(hit));
    let (drawn, parts) = if spans
        .iter()
        .enumerate()
        .any(|(i, span)| span.target.is_some() && show(i))
    {
        markdown_line(sentence, spans, heading, show)
    } else {
        (compact, parts)
    };
    line.parts = parts;
    (drawn, line)
}

/// Only app punctuation separates host values. For each visible destination a prose part ends with a
/// label and the next part is its complete destination, so even RTL text stays within the
/// parentheses. Keep one style entry per span for the hit regions in `links::linked`.
fn markdown_line(
    mut sentence: HostSentence,
    spans: &[Span],
    heading: bool,
    show: impl Fn(usize) -> bool,
) -> (HostSentence, Vec<links::MarkdownPart<'_>>) {
    let dim = theme::TERMINAL.ansi[7];
    let mut parts = Vec::new();
    let mut first = 0;
    let mut line = String::new();
    let mut styles = Vec::new();
    for (i, span) in spans.iter().enumerate() {
        let style = Emphasis {
            strong: span.strong || (heading && !span.code),
            italic: span.italic,
            tint: if span.target.is_some() {
                Some(theme::TERMINAL.ansi[12])
            } else {
                span.code.then_some(CODE_SPAN)
            },
        };
        line.push_str(&span.text);
        styles.push((span.text.chars().count(), Some(style)));
        if let Some(target) = &span.target
            && show(i)
        {
            parts.push(links::MarkdownPart::Prose(first, &spans[first..=i]));
            parts.push(links::MarkdownPart::Destination);
            first = i + 1;
            sentence = sentence
                .emphasized(
                    &HostText::from_host(std::mem::take(&mut line)),
                    std::mem::take(&mut styles),
                )
                .tinted_text(" (", dim)
                .host(&HostText::from_host(target.as_str()))
                .tinted_text(")", dim);
        }
    }
    if !line.is_empty() {
        parts.push(links::MarkdownPart::Prose(first, &spans[first..]));
        sentence = sentence.emphasized(&HostText::from_host(line), styles);
    }
    (sentence, parts)
}

/// Secondary text follows zoom in whole points, on the same baselines as the transcript.
fn secondary_size(metrics: CellMetrics) -> Pixels {
    (metrics.font_size() - px(1.)).max(px(f32::from(TextSize::MIN)))
}

/// Measure escaped text once at the compact button's size. Repeated sizing probes on an entire list of
/// buttons otherwise shape the same text over and over (R-44AXK).
fn compact_width(window: &Window, text: SharedString) -> Pixels {
    terminal_width(
        window,
        text,
        theme::metrics::TEXT_SM,
        gpui::FontWeight::MEDIUM,
    )
}

/// Controls and transcript annotations share a face but use different weights and sizes.
fn terminal_width(
    window: &Window,
    text: SharedString,
    size: Pixels,
    weight: gpui::FontWeight,
) -> Pixels {
    text_width(window, TERMINAL_FONT, text, size, weight)
}

/// How wide `text` is drawn on one line in the face `family`, in whole pixels, so that a box of this width never cuts
/// it.
fn text_width(
    window: &Window,
    family: &'static str,
    text: SharedString,
    size: Pixels,
    weight: gpui::FontWeight,
) -> Pixels {
    let run = gpui::TextStyle {
        font_family: family.into(),
        font_weight: weight,
        ..Default::default()
    }
    .to_run(text.len());
    window
        .text_system()
        .shape_line(text, size, &[run], None)
        .width
        .ceil()
}

/// The Alt-digit chord's spelling in the ask bar's hints, in the platform's own terms: `digit` is a digit or a range
/// of them (`1–3`).
fn alt_digit(digit: impl std::fmt::Display) -> String {
    match THIS_PLATFORM {
        Platform::Mac => format!("⌥{digit}"),
        Platform::Linux => format!("Alt+{digit}"),
    }
}

/// The ask bar's line of the keys that answer `options` now (see "Answering by key"): only the letters whose kind of
/// option the request offers, and the digits it has options for (`1` or `1–N`, at most 9), so no hint names a key
/// the request has no answer for. It knows nothing of whether they answer yet: the bar keeps the line's room but
/// hides it while the request takes no answer (`DirectAgentView::ask_bar`). The editor and
/// the answers have different shortcuts, and the open slash menu already uses Tab.
fn ask_hint(options: &[PermissionOption], focused: bool, menu: bool) -> String {
    let count = options.len().min(9);
    let digits = match count {
        0 => None,
        1 => Some("1".to_owned()),
        n => Some(format!("1–{n}")),
    };
    if !focused {
        let Some(digits) = digits else {
            return String::new();
        };
        if menu {
            return format!("{} to answer", alt_digit(digits));
        }
        return format!("Tab to answers · {}", alt_digit(digits));
    }
    let offers =
        |kinds: &[PermissionOptionKind]| options.iter().any(|option| kinds.contains(&option.kind));
    let mut parts = Vec::new();
    if offers(&[PermissionOptionKind::AllowOnce]) {
        parts.push("y allow".to_owned());
    }
    if offers(&[PermissionOptionKind::AllowAlways]) {
        parts.push("a always".to_owned());
    }
    if offers(&[
        PermissionOptionKind::RejectOnce,
        PermissionOptionKind::RejectAlways,
    ]) {
        parts.push("n reject".to_owned());
    }
    if let Some(digits) = digits {
        parts.push(digits);
        // With the slash menu open a recording and a file reminder can leave just
        // one line at maximum zoom. Keep all the offered shortcuts on that line.
        if menu {
            return parts.join(", ");
        }
        parts.push("↑↓ then Enter".to_owned());
        parts.push("Esc back".to_owned());
    }
    parts.join(" · ")
}

// ---- Drawing -------------------------------------------------------------------------------------------------------

impl DirectAgentView {
    /// The 2-cell gutter's width, in the current face.
    fn gutter(&self) -> gpui::Pixels {
        self.metrics.char_width() * 2.
    }

    fn secondary_size(&self) -> Pixels {
        secondary_size(self.metrics)
    }

    /// Fit both fields in the space between the gutter and clock. Cutting either field
    /// disables every link on the row, even if the link itself fits. `stat` holds the pieces to
    /// measure and the element that draws them, which the caller names for assistive technology
    /// where the row's own name leaves it out ([`stat_label`]). A stat that ends with how the call went
    /// takes more than its usual share when those words need it, as they do beside a long duration
    /// in a narrow pane (R-F20D9).
    fn folded_title(
        &self,
        sentence: HostSentence,
        color: Hsla,
        stat: Option<(RowStat, gpui::Stateful<gpui::Div>)>,
        probe: Option<TextProbe>,
        underline: Option<usize>,
        selected: Option<TitleSelection>,
    ) -> AnyElement {
        let metrics = self.metrics;
        let secondary = self.secondary_size();
        canvas(
            move |bounds, window, cx| {
                let measure = |text: String| {
                    terminal_width(window, text.into(), secondary, gpui::FontWeight::NORMAL)
                };
                let mut stat = stat;
                let mut shown = stat
                    .as_ref()
                    .map(|(stat, _)| stat.text())
                    .unwrap_or_default();
                let wanted = if stat.is_some() {
                    measure(shown.clone())
                } else {
                    px(0.)
                };
                // The cut comes from the start, so what must survive it is an ellipsis and the
                // words after the count. The title gives up the difference, but enlarged text
                // must not squeeze it out of the row.
                let status = stat
                    .as_ref()
                    .filter(|(stat, _)| {
                        !stat.status.is_empty() && (!stat.counts.is_empty() || stat.cue.is_some())
                    })
                    .map_or(px(0.), |(stat, _)| measure(format!("… {}", stat.status)));
                let gap = if stat.is_some() {
                    metrics.char_width()
                } else {
                    px(0.)
                };
                let share = |part: f32| (bounds.size.width * part).floor();
                let mut width = wanted.min(share(0.45).max(status.min(share(0.6))));
                // Never ellipsize a shortened call's counts. Drop them whole, then the number of parts,
                // then the cue only if there's still a status to show. Only the last piece can be cut.
                // Work on the copy for this frame so the label, selection and next resize keep everything.
                if width < wanted
                    && let Some((stat, _)) = &mut stat
                    && stat.cue.is_some()
                {
                    stat.counts.clear();
                    shown = stat.text();
                    if measure(shown.clone()) > width {
                        stat.omitted_parts = 0;
                        shown = stat.text();
                    }
                    if !stat.status.is_empty() && measure(shown.clone()) > width {
                        shown = stat.status.clone();
                    }
                    width = width.min(measure(shown.clone()));
                }
                let title = (bounds.size.width - gap - width).max(px(0.));
                let sentence = if width < wanted {
                    probed(sentence.without_links(), probe)
                } else {
                    probed(sentence, probe).underline_link(underline)
                };
                let label = sentence.folded_title(title, metrics.font_size(), window);
                if let Some(selected) = selected {
                    selected.check(cx);
                }
                let mut line = div()
                    .flex()
                    .size_full()
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .font_family(TERMINAL_FONT)
                    .text_color(color)
                    .text_size(metrics.font_size())
                    .line_height(metrics.line_height())
                    .child(div().flex_none().w(title).child(label))
                    .when_some(stat, |line, (_, label)| {
                        line.child(
                            label
                                .child(shown)
                                .flex_none()
                                .ml(gap)
                                .w(width)
                                .text_size(secondary)
                                .text_color(if color == tone_color(Tone::Error) {
                                    color
                                } else {
                                    tone_color(Tone::Dim)
                                })
                                .overflow_hidden()
                                .text_ellipsis_start(),
                        )
                    })
                    .into_any_element();
                line.layout_as_root(
                    size(
                        AvailableSpace::Definite(bounds.size.width),
                        AvailableSpace::Definite(bounds.size.height),
                    ),
                    window,
                    cx,
                );
                line.prepaint_at(bounds.origin, window, cx);
                line
            },
            |_, mut line, window, cx| line.paint(window, cx),
        )
        .w_full()
        .h(metrics.line_height())
        .into_any_element()
    }

    /// A work group's heading, on one line open or closed, so that opening it never changes its own height.
    ///
    /// The failures have to stay readable in the narrowest pane at the largest text, so everything else gives way to
    /// them: several counts become one, then the name of the group is cut, then the failures say only how many. What
    /// comes after them goes last of all. The row's accessible name and a copy of it always say everything.
    fn work_title(&self, index: usize, summary: &Summary) -> AnyElement {
        let metrics = self.metrics;
        let label = [summary.label(), summary.short_label()];
        let failure = summary.failure().zip(summary.short_failure());
        let trail = summary.trail();
        canvas(
            move |bounds, window, cx| {
                let room = bounds.size.width;
                let measure = |text: &str| {
                    terminal_width(
                        window,
                        text.to_owned().into(),
                        metrics.font_size(),
                        gpui::FontWeight::NORMAL,
                    )
                };
                let dot = measure(WORK_DOT);
                let after = |text: Option<&String>| text.map_or(px(0.), |text| dot + measure(text));
                let trail_width = after(trail.as_ref());
                let [long, short] = &label;
                let fits = |label: &str, failed: Option<&String>| {
                    measure(label) + after(failed) + trail_width <= room
                };
                let whole = failure.as_ref().map(|(whole, _)| whole);
                let label = if fits(long, whole) { long } else { short }.clone();
                // Below this much of its name nobody could tell what the group is, so the failures give way first.
                let least = measure(&label).min(metrics.char_width() * WORK_NAME_CHARS);
                let failed = failure.as_ref().map(|(whole, brief)| {
                    if least + after(Some(whole)) + trail_width <= room {
                        whole.clone()
                    } else {
                        brief.clone()
                    }
                });
                let failed_width = after(failed.as_ref());
                let trail_width = trail_width.min((room - failed_width - least).max(px(0.)));
                let name_width = measure(&label)
                    .min(room - failed_width - trail_width)
                    .max(px(0.));
                let part = |text: String, width: Pixels| {
                    div()
                        .flex_none()
                        .w(width)
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(text)
                };
                let mut line = div()
                    .flex()
                    .size_full()
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .font_family(TERMINAL_FONT)
                    .text_color(tone_color(Tone::Dim))
                    .text_size(metrics.font_size())
                    .line_height(metrics.line_height())
                    .child(
                        part(label, name_width)
                            .debug_selector(move || format!("{WORK_ID}-name-{index}")),
                    )
                    .when_some(failed, |line, failed| {
                        line.child(div().flex_none().child(WORK_DOT)).child(
                            div()
                                .flex_none()
                                .debug_selector(move || format!("{WORK_ID}-failed-{index}"))
                                .text_color(tone_color(Tone::Warning))
                                .child(failed),
                        )
                    })
                    .when_some(trail.filter(|_| trail_width > dot), |line, trail| {
                        line.child(
                            part(format!("{WORK_DOT}{trail}"), trail_width)
                                .debug_selector(move || format!("{WORK_ID}-trail-{index}")),
                        )
                    })
                    .into_any_element();
                line.layout_as_root(
                    size(
                        AvailableSpace::Definite(bounds.size.width),
                        AvailableSpace::Definite(bounds.size.height),
                    ),
                    window,
                    cx,
                );
                line.prepaint_at(bounds.origin, window, cx);
                line
            },
            |_, mut line, window, cx| line.paint(window, cx),
        )
        .w_full()
        .h(metrics.line_height())
        .into_any_element()
    }

    /// Go to the newest rows and follow them again, also from work the user is reading. That work stays open.
    pub(super) fn show_newest(&mut self, cx: &mut Context<Self>) {
        self.jump = true;
        cx.notify();
    }

    /// A click carries the state the reader saw. Output can arrive before the next frame and move that row.
    pub(super) fn toggle_drawer(
        &mut self,
        drawer: &super::transcript::DrawerHead,
        cx: &mut Context<Self>,
    ) {
        if self.transcript.toggle_drawer(drawer) {
            self.selection = None;
            self.following = false;
        }
        cx.notify();
    }

    /// Reflow can put a different link under the same pointer, even on another row.
    /// The opening click must never authorize that link (R-Z6HX9).
    pub(super) fn toggle_line(
        &mut self,
        key: &super::transcript::FoldKey,
        open: bool,
        at: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.selection = None;
        self.links.line_toggled(at, cx);
        self.transcript.toggle(key, open);
        cx.notify();
    }

    /// Only the painted label can authorize an action. Output may have trimmed or rewritten its
    /// row since paint, even when the old hit is still under the pointer. Recheck the source
    /// and original spelling without cancelling a press for output elsewhere in the chat.
    fn current_label(&mut self, index: usize, identity: RowIdentity, target: &LinkTarget) -> bool {
        self.refresh_rows();
        self.cache.as_ref().is_some_and(|cache| {
            cache
                .rows
                .get(index)
                .is_some_and(|row| RowIdentity::of(row) == identity)
                && cache.sentences[index].targets.contains(target)
        })
    }

    /// Reveal a single address without changing the source-based fold shared by duplicate
    /// lines. The sentence is also the copy source. Replacing it here keeps copy and painting
    /// together and lets normal layout anchor the reader using the previous frame's positions.
    fn reveal_address(
        &mut self,
        index: usize,
        identity: RowIdentity,
        target: LinkTarget,
        at: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let Some(cache) = &mut self.cache else { return };
        let shown = cache.revealed.entry(identity).or_default();
        if !shown.contains(&target) {
            shown.push(target);
            cache.sentences[index] = row_sentence_revealed(index, &cache.rows[index], shown);
            // A second drag can still reach the compact row before the
            // expanded sentence is visible. It must not copy the hidden URL.
            cache.edits.unchanged_until = cache.edits.unchanged_until.min(index);
            self.geometry.reflow(index);
        }
        self.selection = None;
        self.links.line_toggled(at, cx);
        cx.notify();
    }

    /// Unknown locality freezes a menu at Copy, even if the answer arrives while it is
    /// open. An offered route, in contrast, depends on exactly the hint the reader saw.
    fn web_menu_current(&self, menu: &WebMenu, cx: &App) -> bool {
        if self.inert
            || self.hidden
            || self.retired
            || (menu.destination != tunnels::Destination::Unknown
                && self.links.destination(&menu.target, cx) != menu.destination)
        {
            return false;
        }
        // The open menu already passed the last paint's visibility check.
        // A replacement prunes index-bound probes before the next paint.
        // During that gap both delivery and activation check the live target.
        !self.links.is_drawn() || self.links.menu_hit(menu.row, &menu.target).is_some()
    }

    /// The menu supplies its own disclosure. A secondary press needs a live label,
    /// but needn't have moved the pointer or shown a hover beforehand.
    fn open_web_menu(
        &mut self,
        index: usize,
        at: Point<Pixels>,
        anchor: crate::layers::Anchor,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((row, target)) = self.links.labelled_at(index, at) else {
            return;
        };
        if !self.links.take_menu_press(at, cx)
            || self.inert
            || self.hidden
            || self.retired
            || !self.current_label(index, row, &target)
        {
            return;
        }
        let LinkTarget::Labelled { label, raw, .. } = &target else {
            return;
        };
        let Some(disclosure) = farhelm_grid_model::LinkDisclosure::labelled(label, raw) else {
            return;
        };
        let destination = self.links.destination(&target, cx);
        if destination == tunnels::Destination::Unknown {
            self.tunnels.update(cx, |tunnels, cx| tunnels.request(cx));
        }
        let owner = cx.weak_entity();
        let Some(layer) = web_menu::open(
            anchor.at_point(at).consuming_outside_press(),
            &disclosure,
            &destination,
            focus::Mark::take(cx),
            move |layer, choice, window, cx| {
                let _ = owner.update(cx, |view, cx| {
                    view.choose_web_action(layer, choice, window, cx)
                });
            },
            window,
            cx,
        ) else {
            return;
        };
        let owner = cx.weak_entity();
        let closed = crate::layers::when_closed(layer, window, cx, move |_, cx| {
            let _ = owner.update(cx, |view, cx| {
                if view.web_menu.take_if(|menu| menu.layer == layer).is_some() {
                    cx.notify();
                }
            });
        });
        self.web_menu = Some(WebMenu {
            window: window.window_handle(),
            layer,
            row,
            target,
            destination,
            _closed: closed,
        });
        cx.notify();
    }

    /// The menu checked presentation. Check the subject against both the paint and any
    /// newer output, including on Copy. Closing first lets consent take a fresh return mark.
    fn choose_web_action(
        &mut self,
        layer: crate::layers::LayerId,
        choice: web_menu::Choice,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use web_menu::Choice;
        if !crate::layers::is_open(layer, window, cx) {
            return;
        }
        let Some(menu) = self.web_menu.take_if(|menu| menu.layer == layer) else {
            return;
        };
        cx.notify();
        self.refresh_rows();
        if !self.web_menu_current(&menu, cx)
            || !self
                .cache
                .as_ref()
                .is_some_and(|cache| cache.has_menu_target(&menu))
        {
            crate::layers::close_auto(layer, window, cx);
            return;
        }
        let current = self.links.destination(&menu.target, cx);
        crate::layers::close(layer, window, cx);
        let LinkTarget::Labelled { raw, .. } = menu.target else {
            return;
        };
        let route = match choice {
            Choice::Copy => {
                if let Some(url) = farhelm_grid_model::web_target(&raw, true) {
                    write_clipboard(ClipboardItem::new_string(url.to_string()), cx);
                }
                return;
            }
            Choice::Local => tunnels::Route::Browser,
            Choice::Tunnel => tunnels::Route::Tunnel,
        };
        if let Ok(route) = menu.destination.admit_route(current, Ok(()), route) {
            self.links.open_web(raw, route, window, cx);
        }
    }

    /// Only rows with web labels need a menu anchor. Key it like the row so it survives
    /// movement. The menu additionally checks the individual cell and span after painting.
    fn with_web_menu(
        &self,
        index: usize,
        row: &Row,
        targets: &[LinkTarget],
        line: gpui::Stateful<gpui::Div>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        if !targets
            .iter()
            .any(|hit| matches!(hit, LinkTarget::Labelled { .. }))
        {
            return line;
        }
        let anchor = crate::layers::Anchor::for_element(row_id("web-menu-anchor", row), window, cx);
        line.relative()
            .child(anchor.track())
            .on_any_mouse_down(
                cx.listener(move |view, event: &MouseDownEvent, window, cx| {
                    if view.links.context_press(event)
                        && view.links.labelled_at(index, event.position).is_some()
                    {
                        window.prevent_default();
                        cx.stop_propagation();
                        if !event.first_mouse {
                            view.open_web_menu(index, event.position, anchor.clone(), window, cx);
                        }
                    }
                }),
            )
    }

    /// The row lays out the gutter, sentence and right-aligned stat and time.
    /// The sentence paints the selected span over the code well when present. A press
    /// can start a text selection; a drawer's head folds or opens its drawer on a click, but not at the end of a drag and
    /// not on a link, which the click belongs to. The pointer over a link follows it ([`links`]).
    ///
    /// The row's sentence and link targets are from the cache ([`DirectAgentView::refresh_rows`]). A drawer's head has
    /// hover help saying what a click does (R-4J7VJ).
    fn row(
        &self,
        index: usize,
        row: &Row,
        RowSentence {
            texts,
            targets,
            cut,
            ..
        }: &RowSentence,
        timing: Option<(Pixels, AnyElement)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (AnyElement, Option<RowLinks>) {
        tally::count(Stage::RowsBuilt, 1);
        let (sentence, _) = &texts[0];
        let (sentence, layout) = self.selectable(index, 0, sentence.clone());
        let probe = (!targets.is_empty()).then(|| layout.clone());
        tally::count(Stage::ProbesMade, usize::from(probe.is_some()));
        let underline = self.links.underlined(index, cx);
        let dim = tone_color(Tone::Dim);
        let color = match row.tone {
            Tone::Prompt | Tone::Tool => theme::color(theme::TERMINAL.ansi[15]),
            tone => tone_color(tone),
        };
        let gutter = self.gutter();
        let folded = !row.indented && row.drawer.as_ref().is_some_and(|head| !head.open);
        // A slash can belong to a URL, an escaped path or a short filename.
        // Only hand the accessible name to a control when one will be drawn.
        let disclosure = row
            .line
            .as_ref()
            .filter(|(_, open)| *open || targets.contains(&LinkTarget::Label));
        let recording = row
            .drawer
            .as_ref()
            .filter(|head| matches!(head.key, super::transcript::FoldKey::Recording(_)));
        // These draw something other than their sentence, so the control announces it, with its disclosure state.
        let named = recording.is_some() || matches!(row.text, RowText::Work(_));
        // A recording's control announces the sentence, and so does a line's.
        let title_sentence = if recording.is_some() || disclosure.is_some() {
            sentence.clone().named_by_parent()
        } else {
            sentence.clone()
        };
        let title = if let RowText::Work(summary) = &row.text {
            self.work_title(index, summary)
        } else if folded {
            self.folded_title(
                title_sentence.record_cut(cut.clone()),
                color,
                row.stat
                    .as_ref()
                    .map(|stat| (stat.clone(), stat_label(row, stat))),
                Some(layout),
                underline,
                self.selection.and_then(|s| {
                    s.part(index, 0).map(|part| TitleSelection {
                        view: cx.weak_entity(),
                        cut: cut.clone(),
                        required: if part.end == usize::MAX {
                            self.selected_cuts
                                .get(&index)
                                .copied()
                                .or_else(|| cut.get())
                                .filter(|end| *end > part.start)
                                .unwrap_or(0)
                        } else {
                            part.end
                        },
                        ends: s.ends(),
                    })
                }),
            )
        } else {
            title_sentence
                .probe(layout)
                .underline_link(underline)
                .into_any_element()
        };
        let indent = if row.indented { gutter * 2. } else { gutter };
        let clock = timing
            .as_ref()
            .map_or(px(0.), |(width, _)| *width + self.metrics.char_width());
        let open_stat = row.stat.as_ref().filter(|_| !folded);
        let mark = match row.mark {
            Mark::Prompt => tone_color(Tone::Prompt),
            Mark::Reply | Mark::Fold { .. } => dim,
            Mark::Answered => tone_color(Tone::Added),
            Mark::Running { .. } => tone_color(Tone::Tool),
            _ => color,
        };
        // A lone recording heads the prompt band itself. Keep the prompt's leading mark
        // alongside its disclosure, as on a running call.
        let glyph = match (row.mark, recording) {
            (Mark::Prompt, Some(head)) if head.open => "›▾",
            (Mark::Prompt, Some(_)) => "›▸",
            _ => row.mark.glyph(),
        };
        let quiet = row.tone == Tone::Dim
            && row.drawer.is_none()
            && !row.indented
            && row.block != Block::Prompt;
        // Only sent prompts get a band, including continuation lines and attachment paths.
        // Keep all spacing inside the measured row so it counts for anchoring but not copying.
        let prompt_end = self
            .cache
            .as_ref()
            .is_some_and(|cache| ends_prompt(&cache.rows, index));
        let line = div()
            .flex()
            .w_full()
            .px(px(PANE_PADDING))
            .text_color(color)
            .when(quiet, |line| line.text_size(self.secondary_size()))
            .when(row.block == Block::Prompt, |line| {
                line.bg(tone_color(Tone::Prompt).opacity(0.12))
                    .when(row.mark == Mark::Prompt, |line| line.pt(px(6.)))
                    .when(prompt_end, |line| line.pb(px(6.)))
            })
            .when(row.block == Block::Code, |line| line.bg(dim.opacity(0.15)))
            .child(
                div()
                    .flex_none()
                    .w(gutter)
                    .whitespace_nowrap()
                    .text_color(mark)
                    // Leave space before the title even when both gutter cells carry a mark.
                    .when(
                        matches!(row.mark, Mark::Running { .. } | Mark::Failed { .. })
                            || (row.mark == Mark::Prompt && recording.is_some()),
                        |mark| mark.text_size(self.secondary_size()),
                    )
                    .when(row.mark == Mark::Prompt, |mark| {
                        mark.font_weight(gpui::FontWeight::BOLD)
                    })
                    .child(glyph),
            )
            .when(row.indented, |line| {
                line.child(
                    div()
                        .flex_none()
                        .w(gutter)
                        .border_l_1()
                        .border_color(dim.opacity(0.55)),
                )
            })
            // Reserve the two edges in padding and give that space back to the siblings
            // with margins. All three stay in flow, so a wrapped stat or wait contributes
            // to row height without sizing probes on every sentence (R-44AXK).
            .child(
                div()
                    .flex()
                    .w_full()
                    .flex_none()
                    .ml(-indent)
                    .pl(indent)
                    .pr(clock)
                    .mr(-clock)
                    .child(
                        div()
                            .flex_none()
                            .w(gpui::relative(if open_stat.is_some() { 0.6 } else { 1. }))
                            .when(matches!(row.tone, Tone::Added | Tone::Removed), |cell| {
                                cell.bg(color.opacity(0.11))
                            })
                            .child(title),
                    )
                    .when_some(open_stat, |line, stat| {
                        line.child(
                            stat_label(row, stat)
                                .child(stat.text())
                                .flex_none()
                                .w(gpui::relative(0.4))
                                .pl(self.metrics.char_width())
                                .text_right()
                                .text_size(self.secondary_size())
                                .text_color(if row.tone == Tone::Error { color } else { dim }),
                        )
                    }),
            )
            .when_some(timing, |line, (width, time)| {
                line.child(
                    div()
                        .flex_none()
                        .w(width)
                        .text_right()
                        .ml(self.metrics.char_width())
                        .text_color(dim)
                        .text_size(self.secondary_size())
                        .child(time),
                )
            });
        let name = disclosure.map(|_| sentence.accessible_name());
        let line = self.pressable(index, row, row_gap(row), line, cx);
        let line = self.with_web_menu(index, row, targets, line, window, cx);
        let element = if let Some((control, name)) = disclosure.cloned().zip(name) {
            self.line_control(index, row, control, name, line, window, cx)
        } else {
            match row.drawer.clone() {
                Some(drawer) => {
                    let help: SharedString = match &drawer.key {
                        super::transcript::FoldKey::Full(_) if drawer.open => format!(
                            "Show only the {} {} lines",
                            if drawer.tail.is_some() {
                                "last"
                            } else {
                                "first"
                            },
                            super::transcript::DRAWER_LINES
                        )
                        .into(),
                        super::transcript::FoldKey::Full(_) => "Show all available lines".into(),
                        super::transcript::FoldKey::Group(_) => {
                            "Show or hide individual tool calls".into()
                        }
                        super::transcript::FoldKey::WorkGroup(_) => WORK_HELP.into(),
                        super::transcript::FoldKey::Tool(_)
                            if row
                                .stat
                                .as_ref()
                                .is_some_and(|stat| stat.status == RowStat::EXIT_UNKNOWN) =>
                        {
                            EXIT_UNKNOWN_HELP.into()
                        }
                        _ => DRAWER_HELP.into(),
                    };
                    let id = control_id(DRAWER_ID, &drawer);
                    // Through the shared click filter like every control (R-CEG08), although the head never takes
                    // focus today, so a key's synthetic click cannot reach it.
                    let head = activate_on_click(
                        div()
                            .id(ElementId::Name(id.clone()))
                            .when(named, |head| {
                                let suffix = if drawer.open {
                                    ", expanded"
                                } else {
                                    ", collapsed"
                                };
                                head.role(Role::Label)
                                    .aria_label(sentence.clone().text(suffix).accessible_name())
                            })
                            .debug_selector(move || format!("{DRAWER_ID}-{index}"))
                            .cursor_pointer(),
                        Some(Rc::new(cx.listener(
                            move |view, event: &gpui::ClickEvent, _, cx| {
                                // A hidden row has lost its link probes. Don't mistake a late click on a link for a
                                // click to fold the drawer. A selection drag also leaves the drawer alone.
                                if view.inert
                                    || !view.links.is_drawn()
                                    || view.dragged_text
                                    || view.selected_rows().is_some()
                                    || view.links.on_link(index, event.position())
                                {
                                    return;
                                }
                                // GPUI takes a press and a release on the same heading for a click even if the heading
                                // moved in between. The user pressed something that isn't there any more.
                                if matches!(event, gpui::ClickEvent::Mouse(_))
                                    && view.links.disturbed()
                                {
                                    return;
                                }
                                // No selection to drop: the guard above returned while there was one. A selection made
                                // later is checked against the changed rows by `refresh_rows`. The row's own drawn state
                                // goes with the key, so the click flips the drawer it landed on.
                                //
                                // Any drawer can bring a link under the pointer by opening too, since in a short
                                // transcript the heading moves up by what it shows (R-NFHM0).
                                view.links.line_toggled(event.position(), cx);
                                view.series = None;
                                view.toggle_drawer(&drawer, cx);
                            },
                        ))),
                    )
                    .child(line);
                    // Not the title's help over a link in it, which has a display of its own.
                    let help = self
                        .links
                        .line_help(index, true)
                        .then(|| HoverHelp::tooltip(help));
                    with_hover_help(head, &id, help.as_ref(), true, None, window, cx)
                        .into_any_element()
                }
                None => line.into_any_element(),
            }
        };
        (
            element,
            probe.map(|probe| RowLinks {
                texts: vec![(probe, targets.len())],
                targets: targets.clone(),
                whole: false,
            }),
        )
    }

    /// Row `index`'s place for the pointer around what it draws: the selection and its tint, and the presses on its
    /// links. `gap` is the space above it.
    fn pressable(
        &self,
        index: usize,
        row: &Row,
        gap: Pixels,
        line: impl IntoElement,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        // Only a work heading is indivisible, including when drawn in its shorter form.
        let selected = matches!(row.text, RowText::Work(_))
            && self.selected_rows().is_some_and(|s| s.contains(&index));
        let target = div()
            .id(row_id(SELECTION_ID, row))
            .debug_selector(move || format!("{SELECTION_ID}-{index}"))
            .when(selected, |line| {
                line.bg(theme::color(theme::TERMINAL.ansi[4]).opacity(0.35))
            })
            .when(self.links.points_at(index, cx), |line| {
                line.cursor_pointer()
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |view, event: &MouseDownEvent, _, cx| {
                    // The last frame drawn before the scrim can still take a press. An inert surface starts no
                    // selection and no link press from it, so neither comes back after `set_inert` ended them.
                    if view.inert || !view.links.has_frame() {
                        return;
                    }
                    // A link has its own surviving probe. Plain text needs
                    // the same range check as an extension of the drag.
                    if !view.links.is_drawn()
                        && !view.links.on_link(index, event.position)
                        && !view
                            .cache
                            .as_ref()
                            .is_some_and(|cache| cache.edits.permits(index..=index))
                    {
                        return;
                    }
                    view.select_start(index, event, cx);
                    view.links.pressed(index, event.position);
                }),
            )
            .on_mouse_move(cx.listener(move |view, event: &MouseMoveEvent, _, cx| {
                // Likewise a move dispatched to that frame gives an inert surface no hover and no drag back.
                if view.inert {
                    return;
                }
                if event.pressed_button == Some(MouseButton::Left) {
                    view.select_over(index, event.position, cx);
                }
                view.links.moved_over_row(index, event.position, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(move |view, event: &MouseUpEvent, window, cx| {
                    if let Some((identity, target)) = view.links.labelled_at(index, event.position)
                        && !view.current_label(index, identity, &target)
                    {
                        view.links.dropped();
                        return;
                    }
                    if let links::Release::Reveal { row, target } =
                        view.links
                            .released(index, event.position, event.modifiers, window, cx)
                    {
                        view.reveal_address(index, row, target, event.position, cx);
                    }
                }),
            );
        if !row.nested && !matches!(row.text, RowText::Work(_)) {
            return target.pt(gap).child(line);
        }
        // Only the spacer shrinks. The body reserves the pane floor including padding, gutter and guide.
        // Give it a zero minimum to avoid probing each sentence for its intrinsic width (R-44AXK). Flex
        // layout supplies this frame's remaining width for wrapping and title fitting even during resize.
        // The target and tint span both children. The guide spans the gap above each member.
        let step = self.metrics.char_width();
        target.flex().child(div().w(step * 4.).min_w_0()).child(
            div()
                .w(crate::sidebar::MAIN_PANE_MIN_WIDTH)
                .min_w_0()
                .max_w_full()
                .flex_grow(1.)
                .flex_shrink_0()
                .pt(gap)
                .when(row.nested, |body| {
                    body.relative().pl(step).child(
                        div()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .left(px(PANE_PADDING) + (step / 2.).floor())
                            .w(px(1.))
                            .bg(tone_color(Tone::Dim).opacity(0.55)),
                    )
                })
                .child(line),
        )
    }

    /// The control that opens and closes a line's long paths and link destinations, around the line itself. `key` and
    /// `open` are the line's fold as this frame draws it, and `name` is everything the line says.
    #[allow(
        clippy::too_many_arguments,
        reason = "one control's parts, each given once"
    )]
    fn line_control(
        &self,
        index: usize,
        row: &Row,
        (key, open): (super::transcript::FoldKey, bool),
        name: SharedString,
        line: gpui::Stateful<gpui::Div>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = row_id("direct-agent-line", row);
        let help = if open {
            "Show the short version again"
        } else {
            "Show the full path or link destination"
        };
        let control = activate_on_click(
            div()
                .id(id.clone())
                .role(Role::Button)
                .aria_label(name)
                .when(open && self.links.line_help(index, open), |line| {
                    line.cursor_pointer()
                }),
            Some(Rc::new(cx.listener(
                move |view, event: &gpui::ClickEvent, _, cx| {
                    if view.inert
                        || !view.links.is_drawn()
                        || view.dragged_text
                        || view.selected_rows().is_some()
                    {
                        return;
                    }
                    if let gpui::ClickEvent::Mouse(click) = event
                        && (view.links.disturbed()
                            || !view.links.toggles_line(index, click.down.position, open))
                    {
                        return;
                    }
                    if view.links.toggles_line(index, event.position(), open) {
                        view.series = None;
                        view.toggle_line(&key, open, event.position(), cx);
                    }
                },
            ))),
        )
        .child(line);
        // Don't offer the line's tooltip over a file or loopback disclosure. The
        // painted probe tells us which part of a wrapped line the pointer is over.
        let help = self
            .links
            .line_help(index, open)
            .then(|| HoverHelp::tooltip(help));
        with_hover_help(control, &id, help.as_ref(), true, None, window, cx).into_any_element()
    }

    // ---- Tables ----------------------------------------------------------------------------------------------------

    /// This frame's tables ([`Tables::lay_out`]). Keyboard focus on a table's control that isn't drawn any more moves
    /// to the transcript's stop, since the reader is still in the transcript.
    fn table_grids(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Vec<Grid> {
        let Some(cache) = &self.cache else {
            return Vec::new();
        };
        let focused = self.tables.focused(window);
        self.table_room = self.scroll.bounds().size.width;
        let style = gpui::TextStyle {
            font_family: TERMINAL_FONT.into(),
            ..Default::default()
        };
        let hand = self.holds_on();
        let grids = self.tables.lay_out(
            &cache.tables,
            &cache.rows,
            &cache.sentences,
            self.table_room - px(2. * PANE_PADDING) - self.metrics.char_width() * 2.,
            cache.edits.unchanged_until,
            &Face {
                style: &style,
                metrics: self.metrics,
            },
            hand,
            window,
            cx,
        );
        // One deadline at a time. If the table is still being panned when it comes, that draw starts the next.
        match self.tables.wake() {
            None => self.table_wake = None,
            Some(_) if self.table_wake.is_some() => {}
            Some(left) => {
                let view = cx.weak_entity();
                self.table_wake = Some(ticker::after(left, cx, move |cx| {
                    let _ = view.update(cx, |view, cx| {
                        view.table_wake = None;
                        cx.notify();
                    });
                }));
            }
        }
        if let Some(focused) = focused
            && !self.inert
            && !grids.iter().any(|grid| grid.draws(&focused))
        {
            // At once, so that this frame already draws the transcript focused. Left alone, the control's absence from
            // it would send focus home, to the editor.
            let mark = focus::Mark::take(cx);
            focus::focus_control(&self.transcript_stop, &mark, window, cx);
        }
        tally::count(Stage::TablesVisited, grids.len());
        let moved = self.tables.moved_sideways(&grids);
        if !moved.is_empty() {
            let pointer = window.mouse_position();
            let over = moved.iter().any(|rows| self.on_rows(rows, pointer));
            self.links.table_moved(pointer, over, cx);
        }
        grids
    }

    /// Whether `position` is at the height of one of the transcript's `rows`, by the last frame's places. The rows of a
    /// table that has only just formed were ordinary lines there.
    fn on_rows(&self, rows: &Range<usize>, position: Point<Pixels>) -> bool {
        let top = self.scroll.bounds().top() + self.scroll.offset().y;
        rows.contains(&self.geometry.first_below(position.y - top))
    }

    /// `child` as row `row`, reporting where it is.
    fn placed(&self, row: usize, child: AnyElement) -> AnyElement {
        self.geometry.row(row, child).into_any_element()
    }

    /// The transcript rows of table `grid` as one block: a line with its size and Copy table, the rows, and a scrollbar
    /// if the table is wider than the pane. A wide table keeps its split scroll handler even when it leaves
    /// the Tab order (R-2ZY9Q).
    ///
    /// The heading's `timing`, the reply's when the table leads it, goes on that line with the reply's mark. In the
    /// grid it would take room from every row. The rows' links are added to `links`. `nth` is the table's number in the
    /// transcript. Of its rows in `cache` those in `reach` are drawn.
    fn table(
        &self,
        (nth, grid): (usize, &Grid),
        (cache, reach): (&RowCache, &Reach),
        timing: Option<(Pixels, AnyElement)>,
        links: &mut BTreeMap<usize, (RowIdentity, RowLinks)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = SharedString::from(format!(
            "direct-agent-table-{}-{}",
            grid.id.occurrence, grid.id.at
        ));
        let first = grid.rows.start;
        let titles: Vec<SharedString> = cache.sentences[first]
            .texts
            .iter()
            .map(|(title, _)| title.accessible_name())
            .collect();
        let mut row = |index, window: &mut Window, cx: &mut Context<Self>| {
            let (row, found) = self.table_row(grid, &titles, index, cache, window, cx);
            links.extend(found.map(|found| (index, (RowIdentity::of(&cache.rows[index]), found))));
            self.placed(index, row)
        };
        let tools = self
            .table_tools(grid, &id, &cache.rows[first], timing, cx)
            .into_any_element();
        let tools = self.geometry.tools(nth, tools).into_any_element();
        let head = row(first, window, cx);
        let body = self.geometry.run(first + 1..grid.rows.end, reach);
        let body = body
            .into_iter()
            .map(|piece| match piece {
                Piece::Row(index) => {
                    tally::count(Stage::BodyRowsBuilt, 1);
                    row(index, window, cx)
                }
                Piece::Gap(gap) => gap.into_any_element(),
            })
            .collect();
        let rail = grid
            .overflows()
            .then(|| self.table_rail(grid, &id, &cache.rows[first], window, cx))
            .map(|rail| self.geometry.rail(nth, rail).into_any_element());
        let block = div()
            .id(ElementId::Name(format!("{id}-grid").into()))
            .w_full()
            .role(Role::Table)
            .aria_label(HostSentence::name_for_all("", &titles))
            .aria_row_count(grid.rows.len())
            .aria_column_count(grid.widths.len())
            .child(TableBlock {
                id: grid.id,
                heading_row: grid.rows.start,
                tools,
                head,
                body,
                rail,
                shown: self.tables.shown.clone(),
            });
        let stop = div()
            .id(ElementId::Name(id.clone()))
            .debug_selector({
                let id = id.clone();
                move || id.to_string()
            })
            .w_full()
            .child(block);
        if self.inert {
            return stop.into_any_element();
        }
        let copy = grid.complete.then_some(&grid.copy);
        if !grid.overflows() {
            return focus::table_tab_stops(stop, copy, None).into_any_element();
        }
        let (view, table) = (cx.weak_entity(), grid.id);
        let stop = split_scroll_stop_on(
            stop,
            &id,
            &grid.stop,
            &self.scroll,
            move |step, window, cx| {
                let _ = view.update(cx, |view, cx| {
                    let now = cx.background_executor().now();
                    view.tables.pans.stepped(table, now);
                    view.pan_table(table, |at| at + step, window, cx)
                });
            },
            HostSentence::name_for_all("Table", &titles),
            Ring {
                ink: Some(theme::DARK.accent),
                ..Ring::default()
            },
            window,
            cx,
        );
        // Copy table is drawn above the rows. Going back from the transcript, the table has to come first: revealing the
        // button scrolls to the table's top, and a reader halfway down would lose their place on the way to the table.
        focus::table_tab_stops(stop, copy, Some(&grid.stop)).into_any_element()
    }

    /// What is left of a table's rows: the gutter, with the reply's mark where that is the caller's to draw, the bar of
    /// the quote the table is in, and the table's own indentation.
    fn table_lead(&self, grid: &Grid, row: &Row, mark: bool) -> gpui::Div {
        let dim = tone_color(Tone::Dim);
        let gutter = self.gutter();
        div()
            .flex()
            .flex_none()
            .child(
                div()
                    .flex_none()
                    .w(gutter)
                    .whitespace_nowrap()
                    .text_color(dim)
                    .when(mark, |lead| lead.child(row.mark.glyph())),
            )
            .when(row.indented, |lead| {
                lead.child(
                    div()
                        .flex_none()
                        .w(gutter)
                        .border_l_1()
                        .border_color(dim.opacity(0.55)),
                )
            })
            .when(grid.indent > px(0.), |lead| {
                lead.child(div().flex_none().w(grid.indent))
            })
    }

    /// The line above a table: its size, and Copy table once all of it is there to copy. The button is at the table's
    /// own right edge, which can be far from the pane's.
    fn table_tools(
        &self,
        grid: &Grid,
        id: &SharedString,
        heading: &Row,
        timing: Option<(Pixels, AnyElement)>,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        /// Room for both, in characters, over a table that is narrower than that.
        const LEAST: f32 = 24.;
        let dim = tone_color(Tone::Dim);
        let cell = self.metrics.char_width();
        let table = grid.id;
        let rows = match grid.rows.len() - 1 {
            1 => "1 row".to_owned(),
            count => format!("{count} rows"),
        };
        div()
            .flex()
            .items_stretch()
            .w_full()
            .px(px(PANE_PADDING))
            .pt(row_gap(heading).max(px(5.)))
            .child(self.table_lead(grid, heading, true))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .justify_between()
                    .pb(px(2.))
                    .gap(cell)
                    .text_size(self.secondary_size())
                    .text_color(dim)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            // From the cells' text on the left to the table's edge on the right.
                            .w(grid.view.max(cell * LEAST) - cell * PADDING)
                            .min_w_0()
                            .child(
                                div()
                                    .id(ElementId::Name(format!("{id}-size").into()))
                                    .role(Role::Label)
                                    .aria_label(rows.clone())
                                    .child(rows),
                            )
                            .when(grid.complete && !self.inert, |tools| {
                                let feedback = grid.copy_feedback.clone();
                                // Reserve the other label in both states. The accessible name
                                // follows the displayed label, even when the two differ in width.
                                let (label, reserve) = if feedback.read(cx).confirming() {
                                    (COPIED, "Copy table")
                                } else {
                                    ("Copy table", COPIED)
                                };
                                tools.child(
                                    Button::new(
                                        format!("{id}-copy"),
                                        label,
                                        HoverHelp::tooltip(
                                            "Copy every row, with tabs between the columns",
                                        ),
                                        Role::Button,
                                    )
                                    .tier(Tier::Ghost)
                                    .on_dark(true)
                                    .compact()
                                    .reserve_label(reserve)
                                    // The whole table determines reach, even when only its last row is visible.
                                    .focus(&grid.copy.clone().tab_stop(false))
                                    .on_click(cx.listener(
                                        move |view, _: &gpui::ClickEvent, _, cx| {
                                            view.copy_table(table, &feedback, cx)
                                        },
                                    )),
                                )
                            }),
                    )
                    .when_some(timing, |tools, (width, time)| {
                        tools.child(div().flex_none().w(width).text_right().child(time))
                    }),
            )
    }

    /// One row of a table, drawn as wide as the pane has room for and shifted by the table's pan. Only the cells the
    /// agent wrote are drawn. A surplus line ([`RowText::Host`]) isn't in the grid at all: it wraps over all of the pane
    /// that the table's indentation leaves and stays put, so all of it can be read without panning.
    ///
    /// Assistive technology hears each cell with its column's title. When a click opens the row, one button says it
    /// all.
    fn table_row(
        &self,
        grid: &Grid,
        titles: &[SharedString],
        index: usize,
        cache: &RowCache,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (AnyElement, Option<RowLinks>) {
        let row = &cache.rows[index];
        let RowSentence { texts, targets, .. } = &cache.sentences[index];
        tally::count(Stage::RowsVisited, 1);
        tally::count(Stage::RowsBuilt, 1);
        tally::count(Stage::CellsBuilt, texts.len());
        let id = row_id("direct-agent-table-row", row);
        let nth = index - grid.rows.start;
        let heading = nth == 0;
        let in_grid = matches!(row.text, RowText::Cells { .. });
        let cell = self.metrics.char_width();
        let dim = tone_color(Tone::Dim);
        let control = row
            .line
            .as_ref()
            .filter(|(_, open)| *open || targets.contains(&LinkTarget::Label));
        let mut underline = self.links.underlined(index, cx);
        let mut linked = Vec::new();
        let mut names = Vec::with_capacity(texts.len());
        let mut cells = Vec::with_capacity(texts.len());
        for (column, (text, count)) in texts.iter().enumerate() {
            let (text, layout) = self.selectable(index, column, text.clone());
            let probe = (*count > 0).then(|| layout.clone());
            linked.extend(probe.clone().map(|probe| (probe, *count)));
            let own = underline.filter(|link| link < count);
            underline = underline.and_then(|link| link.checked_sub(*count));
            let value = text.accessible_name();
            let name = match titles.get(column) {
                Some(title) if in_grid && !heading => HostSentence::name_in_column(title, &value),
                _ => value,
            };
            let text = text.named_by_parent().probe(layout).underline_link(own);
            let drawn = div()
                .id(ElementId::Name(format!("{id}-{column}").into()))
                .py(px(3.))
                .when(control.is_none(), |cell| {
                    cell.role(if heading {
                        Role::ColumnHeader
                    } else {
                        Role::Cell
                    })
                    .aria_label(name.clone())
                    .aria_column_index(column)
                });
            names.push(name);
            cells.push(if in_grid {
                let width = grid.widths[column];
                // Whole characters, as `Column` counts them. The added bit is lost again in the cast.
                let fits = (width / cell - 2. * PADDING + SLACK) as u16;
                let drawn = drawn
                    .flex_none()
                    .w(width)
                    .pl(cell * PADDING)
                    .pr(cell * (PADDING - SLACK));
                match grid.aligns[column] {
                    Align::Left => drawn,
                    Align::Center => drawn.text_center(),
                    Align::Right => drawn.text_right(),
                }
                .child(text.in_column(fits))
            } else {
                drawn.w_full().child(text)
            });
        }
        let content = if in_grid {
            div()
                .flex_none()
                .ml(-cell * PADDING)
                .w(grid.view)
                .overflow_hidden()
                .when(heading, |strip| {
                    strip
                        .bg(dim.opacity(0.14))
                        .border_b_1()
                        .border_color(dim.opacity(0.5))
                })
                .when(!heading && nth.is_multiple_of(2), |strip| {
                    strip.bg(dim.opacity(0.06))
                })
                .child(
                    div()
                        .flex()
                        .items_start()
                        .w(grid.total)
                        .ml(-grid.pan)
                        .children(cells),
                )
        } else {
            div().flex_1().min_w_0().children(cells)
        };
        let line = div()
            .flex()
            .w_full()
            .px(px(PANE_PADDING))
            .child(self.table_lead(grid, row, false))
            .child(content);
        let line = self.pressable(index, row, px(0.), line, cx);
        let line = self.with_web_menu(index, row, targets, line, window, cx);
        let line = match control {
            Some(control) => {
                let name = HostSentence::name_for_all("", &names);
                self.line_control(index, row, control.clone(), name, line, window, cx)
            }
            None => line.into_any_element(),
        };
        tally::count(Stage::ProbesMade, linked.len());
        let element = div()
            .id(ElementId::Name(id))
            .w_full()
            .role(Role::Row)
            .aria_row_index(nth)
            .child(line)
            .into_any_element();
        (
            element,
            (!linked.is_empty()).then(|| RowLinks {
                texts: linked,
                targets: targets.clone(),
                whole: true,
            }),
        )
    }

    /// The scrollbar under a wide table, between two arrows that show on which side there is more. An inert surface
    /// keeps its place and draws nothing there.
    fn table_rail(
        &self,
        grid: &Grid,
        id: &SharedString,
        heading: &Row,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let cell = self.metrics.char_width();
        let rail = div()
            .flex()
            .items_center()
            .w_full()
            .h(px(RAIL))
            .px(px(PANE_PADDING))
            .child(self.table_lead(grid, heading, false).h_full());
        if self.inert {
            return rail.into_any_element();
        }
        let table = grid.id;
        let step = grid.view * 0.75;
        let mut arrow =
            |side: &str, glyph: &'static str, more: bool, help: &'static str, by: Pixels| {
                let arrow = div()
                    .id(ElementId::Name(format!("{id}-{side}").into()))
                    .flex_none()
                    .w(cell * 2.)
                    .text_center()
                    .text_color(tone_color(Tone::Dim));
                let arrow = if more {
                    // Keyboard users pan at the table's existing scroll stop. Keep a click
                    // here from moving focus there or starting a transcript selection.
                    activate_on_click(
                        arrow
                            .role(Role::Button)
                            .aria_label(help)
                            .cursor_pointer()
                            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                                window.prevent_default();
                                cx.stop_propagation();
                            })
                            .child(glyph),
                        Some(Rc::new(cx.listener(
                            move |view, _: &gpui::ClickEvent, window, cx| {
                                if view.inert || !view.links.is_drawn() {
                                    return;
                                }
                                view.tables
                                    .pans
                                    .stepped(table, cx.background_executor().now());
                                view.pan_table(table, |at| at + by, window, cx);
                            },
                        ))),
                    )
                } else {
                    arrow
                };
                // An arrow the table was panned to the end of draws nothing and has no help, and gets both back when the
                // table is panned away from that end.
                let words = more.then(|| HoverHelp::tooltip(help));
                with_hover_help(
                    arrow,
                    &format!("{id}-{side}").into(),
                    words.as_ref(),
                    false,
                    None,
                    window,
                    cx,
                )
            };
        let left = arrow(
            "left",
            "←",
            grid.pan >= px(1.),
            "More columns to the left",
            -step,
        );
        let right = arrow(
            "right",
            "→",
            grid.most() - grid.pan >= px(1.),
            "More columns to the right",
            step,
        );
        let view = cx.weak_entity();
        let bar = Scrollbar::new(
            format!("{id}-bar"),
            "Table columns",
            HoverHelp::tooltip("Drag to see the other columns"),
            Role::ScrollBar,
            // Rounded so that the bar's own end is never short of the table's.
            ScrollbarLines {
                visible: f32::from(grid.view).floor() as usize,
                total: f32::from(grid.total).ceil() as usize,
                top: f32::from(grid.pan).round() as usize,
            },
            tone_color(Tone::Plain),
        )
        .horizontal()
        .shown(true)
        .on_scroll(move |event, window, cx| {
            let _ = view.update(cx, |view, cx| match event {
                ScrollbarEvent::Scroll(to) => {
                    // The last frame's bar still hears the pointer after the surface went inert or out of view. That
                    // ended the drag, and the bar won't be there to report another end.
                    if view.inert || !view.links.is_drawn() {
                        return;
                    }
                    view.tables.dragged = Some(table);
                    view.pan_table(table, |_| px(to), window, cx);
                }
                ScrollbarEvent::Released => {
                    view.tables.dragged = None;
                    cx.notify();
                }
            });
        });
        rail.child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .ml(-cell * PADDING)
                .w(grid.view)
                .h_full()
                .child(left)
                .child(div().flex_1().h(px(SCROLLBAR_WIDTH)).child(bar))
                .child(right),
        )
        .into_any_element()
    }

    /// Move the view of table `id` to where `to` says, given where it is, as far as it goes.
    fn pan_table(
        &mut self,
        id: TableId,
        to: impl FnOnce(Pixels) -> Pixels,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let Some(most) = self.tables.most(id) else {
            return;
        };
        let at = self.tables.pans.offset(id, most);
        if self.tables.pans.set(id, to(at), most) {
            // Nothing else moves, so a pointer that isn't on this table has nothing new under it.
            let pointer = window.mouse_position();
            let rows = self.cache.as_ref().and_then(|cache| {
                let table = cache.tables.iter().find(|table| table.id == id)?;
                Some(table.rows.clone())
            });
            if rows.is_some_and(|rows| self.on_rows(&rows, pointer)) {
                self.links.table_moved(pointer, true, cx);
            }
            cx.notify();
        }
    }

    /// Where the transcript's wheel events are looked at before its scroller gets them.
    ///
    /// It has to be drawn after the scroller: what is drawn later gets a bubbling event first. Taking the event as early
    /// as the capture phase would hide it from the session pane, which counts a scroll as the user attending to the
    /// session (R-8XZ82).
    fn table_events(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let view = cx.weak_entity();
        canvas(
            |_, _, _| {},
            move |_, (), window, _| {
                window.on_mouse_event(move |event: &gpui::ScrollEvent, phase, window, cx| {
                    if phase == gpui::DispatchPhase::Bubble
                        && view
                            .update(cx, |view, cx| view.table_wheel(event, window, cx))
                            .unwrap_or(false)
                    {
                        cx.stop_propagation();
                    }
                });
            },
        )
        .absolute()
        .size_0()
    }

    /// Take a wheel event over the transcript if it is a table's ([`super::pan`]). Returns whether it was.
    fn table_wheel(
        &mut self,
        event: &gpui::ScrollEvent,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        // What is left of a pan is dropped wherever in the transcript the pointer is, but not outside it.
        if self.inert || !self.scroll.bounds().contains(&event.position) {
            return false;
        }
        let over = self.tables.under_pointer(window);
        let wheel = self.tables.pans.wheel(
            over,
            event.delta.pixel_delta(self.metrics.line_height()),
            event.modifiers.shift,
            event.touch_phase == gpui::TouchPhase::Started,
            cx.background_executor().now(),
        );
        match (wheel, over) {
            (Wheel::Scroll, _) => return false,
            (Wheel::Pan(by), Some(table)) => self.pan_table(table, |at| at + by, window, cx),
            (Wheel::Pan(_), None) | (Wheel::Drop, _) => {}
        }
        true
    }

    /// Copy all of table `id` as it reads on screen, with the rows' tabs and line breaks and nothing else around it
    /// (R-Z6HX9). An open row copies what it shows, as it does in a selection.
    fn copy_table(&mut self, id: TableId, feedback: &Entity<CopyFeedback>, cx: &mut Context<Self>) {
        // As a row's press does, a click on the last frame's button does nothing once the surface is inert or hidden.
        if self.inert || !self.links.is_drawn() {
            return;
        }
        self.refresh_rows();
        let Some(cache) = &self.cache else {
            return;
        };
        let Some(table) = cache
            .tables
            .iter()
            .find(|table| table.id == id && table.complete)
        else {
            return;
        };
        let copied = table.clipboard_text(&cache.sentences);
        write_clipboard(ClipboardItem::new_string(copied.clone()), cx);
        feedback.update(cx, |feedback, cx| feedback.confirm(&copied, cx));
    }

    /// The gutter is shared with approval details, which must always get the full sentence.
    /// Only the waiting recording comes here with its own measured title.
    fn line(
        &self,
        glyph: &'static str,
        indented: bool,
        color: Hsla,
        sentence: impl IntoElement,
        stat: Option<AnyElement>,
    ) -> gpui::Div {
        let gutter = self.gutter();
        div()
            .flex()
            .flex_row()
            .w_full()
            .text_color(color)
            .child(div().flex_none().w(gutter).child(glyph))
            .when(indented, |line| line.child(div().flex_none().w(gutter)))
            .child(div().flex_1().min_w_0().child(sentence))
            .children(stat)
    }

    /// The activity line pinned above the prompt editor: where the agent stands, with the running turn's elapsed time
    /// right beside it, then the current action and the plan's progress (R-P2FZ3). The active tool's title is agent
    /// text (R-67S0N). The status and the action take the state's tone ([`DirectAgentView::activity_state`]), the times,
    /// the counts and the plan stay dim. Every glyph, the spinner's dots included, is one cell wide, so the words don't
    /// move as they change.
    ///
    /// Unless there's an optional form to open, an idle agent gets no line. The prompt's lit elbow says so, and the
    /// words are left for assistive technology on a label with no height (R-0STE1). The line stands above everything of
    /// the prompt, so the draft doesn't move as it comes and goes. The transcript's end does.
    ///
    /// Announcing the line would talk over the transcript at every turn and plan step. Keep it a plain label
    /// with a stable accessible name across ticks, with the full words however little a narrow pane draws of them. Each
    /// time is a separate label for reading the current count on demand (R-R6TZG). The closed line announces the end of
    /// the run. Of the few lines that answer a press of the user's ([`ActivityStatus::announced`]) only the status is
    /// announced, by an undrawn label of its own. Everything inside a live element is live, so announcing the line
    /// itself would read its times out at every tick (R-AMCX3).
    ///
    /// While a form waits its buttons end the line ([`DirectAgentView::dock_controls`]), on a row of their own where a
    /// narrow pane has no room beside the words. They stay outside the label, whose name would swallow them.
    /// They're also outside the form, so they need their own place for focus to return safely even with
    /// the form minimized.
    fn activity_line(
        &self,
        activity: ActivityLine,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let label = |name: SharedString| {
            div()
                .id(ACTIVITY_LINE_ID)
                .debug_selector(|| ACTIVITY_LINE_ID.into())
                .role(Role::Label)
                .aria_label(name)
        };
        // A minimized optional form leaves the agent ready for prompts. Its Answer button
        // still needs the line, including between turns.
        if activity.idle() && !self.question_waits() {
            return label(ACTIVITY_READY.words.into())
                .flex_none()
                .w_full()
                .h(px(0.))
                .into_any_element();
        }
        let ActivityLine {
            glyph,
            moves,
            status,
            who,
            turn,
            turn_duration,
            action,
            tool_duration,
            more,
            plan,
            tone,
        } = activity;
        let prefix = turn
            .map(|turn| format!("Turn {turn} · "))
            .unwrap_or_default();
        let waiting = match self.transcript.waiting() {
            _ if status.stops() => String::new(),
            0 | 1 => String::new(),
            several => format!(" · {several} waiting"),
        };
        let tail = format!("{more}{plan}{waiting}");
        let who = who.map(|who| format!(" · {who}")).unwrap_or_default();
        let name = action
            .clone()
            .unwrap_or_else(|| {
                HostSentence::new(ACTIVITY_WORDS_ID).text(format!("{}{who}", status.words()))
            })
            .prepend_text(prefix)
            .text(tail.clone())
            .accessible_name();
        let parts = ActivityParts {
            glyph: moves.then(|| self.moving_glyph(cx)).flatten().or(glyph),
            status,
            who,
            turn: turn_duration.map(|span| PinnedTime::turn(status, span)),
            action,
            tool: tool_duration
                .filter(|span| span.as_secs() > TOOL_TIME_AFTER_SECS)
                .map(PinnedTime::beside),
            tail,
            tone,
        };
        let metrics = self.metrics;
        // Use this frame's width, or a resize would paint one frame with a clipped time.
        let fitted = canvas(
            move |bounds, window, cx| {
                let (form, points) = parts.fit(bounds.size.width, metrics.font_size(), window);
                let mut line = parts
                    .draw(form)
                    .line_height(metrics.line_height())
                    .text_size(points)
                    .into_any_element();
                line.layout_as_root(
                    size(
                        AvailableSpace::Definite(bounds.size.width),
                        AvailableSpace::Definite(bounds.size.height),
                    ),
                    window,
                    cx,
                );
                line.prepaint_at(bounds.origin, window, cx);
                line
            },
            |_, mut line, window, cx| line.paint(window, cx),
        )
        .w_full()
        .h(metrics.line_height());
        // Without the turn's number, which would say `Stopping` a second time once a turn stopped early gets one. Beside
        // the line and not in it: a form's buttons put the line under one more id, and the same words under another path
        // are a new node, which is read out again. Stopping a turn withdraws its form, so every such stop would do that.
        let said = status.announced().then(|| {
            let words = div()
                .id(ACTIVITY_SAID_ID)
                .role(Role::Label)
                .aria_label(status.words())
                .h(px(0.));
            crate::host_text::announced(words, gpui::accesskit::Live::Polite)
        });
        let label = label(name).child(fitted);
        let padded = self.use_padding();
        let framed = |line: gpui::Stateful<gpui::Div>| {
            line.flex_none()
                .px(px(PANE_PADDING))
                .when(padded, |line| line.py(px(6.)))
                .border_t_1()
                .border_color(tone_color(Tone::Dim).opacity(0.3))
        };
        let line = match self.dock_controls(window, cx) {
            Some(controls) => framed(div().id("direct-agent-activity-row"))
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(6.))
                // The least width keeps the status and the turn's time readable, and the row wraps before it.
                .child(label.flex_1().min_w(px(ACTIVITY_LEAST_WIDTH)))
                .child(controls)
                .when(
                    !self.dock_open() && self.transcript.ask().is_none(),
                    |row| {
                        row.children(
                            self.context_clearance
                                .as_ref()
                                .and_then(|area| area.track()),
                        )
                    },
                )
                .into_any_element(),
            None => framed(label).into_any_element(),
        };
        div()
            .flex_none()
            .child(line)
            .children(said)
            .into_any_element()
    }

    /// The spinner's dots at this frame, for an activity line that moves. `None` under reduced motion, when the line's
    /// still glyph is drawn instead: the pulse rests at a step of its own, which would look like a stuck spinner.
    /// Without a handle (an inactive window, an inert surface) the dots stand still at their first step.
    fn moving_glyph(&self, cx: &App) -> Option<&'static str> {
        (!ticker::reduced_motion(cx)).then(|| {
            let step = self.dots.as_ref().map_or(0, |pulse| pulse.step(cx));
            DOTS[step as usize]
        })
    }

    /// The activity line's state and its tone, the first that applies (see "Startup" in the module docs).
    /// `Connecting…` comes first while an attach is under way. Then the reason the agent takes no more prompts, if
    /// there is one ([`DirectAgentView::closed`]), since that holds with or without a stream. `Not connected` follows,
    /// because everything after it describes work we can only know about from a live stream: `Starting…`, a waiting
    /// request, the running turn, `Sending`, a change the agent hasn't answered, background work, then `Ready`.
    /// Only ongoing work with nothing blocking it, `Sending` and `Stopping` move.
    ///
    /// A stop the user asked for comes ahead of all of that work, `Starting…` included, since a request or a long
    /// command could otherwise hide that the agent isn't stopping and what ends it (R-ATSYP). Only an unanswered change
    /// that the next Escape would reach comes before it ([`DirectAgentView::stop_reaches_unanswered`]).
    ///
    /// A permission request or a form can wait with no turn open (R-S4ME6). Children and background commands can
    /// outlive one too. Only the host knows how many, including work outside the pinned rows.
    /// The harness can announce a call before it starts executing. Use the drawer's action word
    /// and first line without claiming that any two calls are running in parallel.
    fn activity_state(&self) -> ActivityLine {
        let stopped = self.status_line().is_some();
        if !self.live && !self.retired && !stopped {
            return ActivityLine::state(ACTIVITY_CONNECTING, Tone::Dim);
        }
        match self.closed() {
            Some(Closed::Ended) => return ActivityLine::state(ACTIVITY_ENDED, Tone::Dim),
            Some(Closed::Failed) => return ActivityLine::state(ACTIVITY_FAILED, Tone::Error),
            Some(Closed::Lost) => return ActivityLine::state(ACTIVITY_LOST, Tone::Error),
            None => {}
        }
        if stopped {
            return ActivityLine::state(ACTIVITY_NOT_CONNECTED, Tone::Dim);
        }
        if self.stop_reaches_unanswered()
            && let Some(line) = self.unanswered_line()
        {
            return line;
        }
        if let Some(line) = self.stop_line() {
            return line;
        }
        match self.transcript.phase() {
            // Only a view retired before its first snapshot gets here.
            None => return ActivityLine::state(ACTIVITY_CONNECTING, Tone::Dim),
            Some(DirectAgentPhase::Starting) => {
                return ActivityLine::state(ACTIVITY_STARTING, Tone::Warning);
            }
            Some(
                DirectAgentPhase::Ready | DirectAgentPhase::Failed | DirectAgentPhase::SessionLost,
            ) => {}
        }
        let turn = self.transcript.turn();
        let question =
            self.transcript.ask().is_none() && (self.blocking_question() || self.dock_open());
        if self.compacting() && self.transcript.ask().is_none() && !question {
            return ActivityLine {
                moves: true,
                status: ActivityStatus::State("Compacting…"),
                ..ActivityLine::state(ACTIVITY_SENDING, Tone::Prompt)
            };
        }
        if turn.is_none() && self.transcript.ask().is_none() && !question {
            return if self.prompt_on_its_way() {
                ActivityLine {
                    moves: true,
                    ..ActivityLine::state(ACTIVITY_SENDING, Tone::Prompt)
                }
            } else if let Some(line) = self.unanswered_line() {
                line
            } else if let count @ 1.. = self.transcript.subagents.background_count
                && self.is_live()
            {
                ActivityLine {
                    glyph: Some(STILL_MARK),
                    moves: true,
                    status: ActivityStatus::Working,
                    more: format!(" · {count} in background"),
                    ..ActivityLine::state(ACTIVITY_READY, Tone::Prompt)
                }
            } else {
                ActivityLine::state(ACTIVITY_READY, Tone::Dim)
            };
        }
        let words = || HostSentence::new(ACTIVITY_WORDS_ID);
        let mut status = ActivityStatus::Working;
        let mut who = None;
        let mut tool_duration = None;
        let mut more = String::new();
        // A permission comes first here as it does under the line, since it can be holding up a command (R-N40W8).
        let action = match self.transcript.operation() {
            _ if question => {
                status = self.question_status();
                who = Some(self.agent.name(slash::Origin::Agent));
                None
            }
            Operation::Waiting => {
                status = ActivityStatus::Waiting;
                None
            }
            Operation::Tool { call, more: others } => {
                if others > 0 {
                    more = format!(" (+{others} more)");
                }
                // The call named here and no other. One carried over from an earlier turn can be older than this turn,
                // and that is what its time says.
                tool_duration = call
                    .started_at_ms()
                    .and_then(|ms| self.running_duration(ms));
                let title = layout_lines(&call.title)
                    .into_iter()
                    .next()
                    .unwrap_or_default();
                let action = tool_word(call.kind);
                Some(if title.is_empty() {
                    words().text(action.trim_end())
                } else {
                    words().text(action).host(&HostText::from_host(title))
                })
            }
            Operation::Thinking => Some(words().text("Thinking")),
            Operation::Working => {
                if self.transcript.awaits_pickup() {
                    // The strip's short name. A session row that isn't listed yet has none.
                    let agent = self.agent.short_name().unwrap_or("the agent");
                    status = ActivityStatus::PickingUp(agent);
                }
                None
            }
        };
        let waiting = status.asks();
        ActivityLine {
            glyph: Some(if waiting { "◆" } else { STILL_MARK }),
            // A view retired mid-turn keeps the turn's words but will never hear how it ended.
            moves: !waiting && self.is_live(),
            status,
            who,
            turn: turn.map(|turn| turn.turn),
            turn_duration: turn
                .filter(|turn| !turn.uncertain)
                .and_then(|turn| self.running_duration(turn.started_at_ms)),
            action,
            tool_duration,
            more,
            plan: turn
                .and_then(|_| self.transcript.plan_progress())
                .map(|(done, total)| format!(" · plan {done}/{total}"))
                .unwrap_or_default(),
            tone: if waiting { Tone::Warning } else { Tone::Prompt },
        }
    }

    /// When the user first asked to stop the work shown in this frame.
    /// A stop aimed at an earlier turn can't stand in for one aimed at Compact.
    fn stop_asked(&self) -> Option<Instant> {
        if let Some(active) = self.compact_target() {
            return self
                .stopped_compact
                .as_ref()
                .filter(|(id, _)| id == active)
                .map(|(_, at)| *at);
        }
        let open = self.transcript.turn().map(|turn| turn.turn);
        if let Some((turn, at)) = self.stopping
            && Some(turn) == open
        {
            return Some(at);
        }
        if let Some((id, at)) = &self.stopped_prompt {
            let echoed = self.transcript.starting() == Some(id.as_str());
            let idle = open.is_none()
                && self.transcript.ask().is_none()
                && !self.blocking_question()
                && self.transcript.held().is_empty();
            let coming = echoed
                || self
                    .outbox
                    .borrow()
                    .entries
                    .iter()
                    .filter(|e| e.sending())
                    .enumerate()
                    .any(|(index, e)| e.id == *id && (self.takes_at(index, e.intent) || idle));
            if coming {
                return Some(*at);
            }
        }
        None
    }

    /// How long ago `at` was at this frame.
    fn drawn_since(&self, at: Instant) -> Duration {
        self.drawn_instant
            .map_or(Duration::ZERO, |now| now.saturating_duration_since(at))
    }

    /// Only name a way out for work known to be running. Before acceptance
    /// a prompt or compaction may never have reached the agent.
    fn stop_line(&self) -> Option<ActivityLine> {
        let asked = self.stop_asked()?;
        let turn = self.transcript.turn().filter(|_| !self.compacting());
        let named = self.transcript.meta().compacting()
            || self
                .stopping
                .is_some_and(|(stopping, _)| turn.is_some_and(|turn| turn.turn == stopping));
        let overdue = named && self.drawn_since(asked) >= STOP_OVERDUE_AFTER;
        let (status, tone) = if overdue {
            (ActivityStatus::StillRunning(self.exit), Tone::Warning)
        } else {
            (ActivityStatus::Stopping, Tone::Prompt)
        };
        Some(ActivityLine {
            glyph: Some(STILL_MARK),
            moves: !overdue && self.is_live(),
            status,
            who: None,
            turn: turn.map(|turn| turn.turn),
            turn_duration: turn
                .filter(|turn| !turn.uncertain)
                .and_then(|turn| self.running_duration(turn.started_at_ms)),
            action: None,
            tool_duration: None,
            more: String::new(),
            plan: String::new(),
            tone,
        })
    }

    /// Whether the user's stop named only a prompt nothing has been heard of, so that Escape next gives up on the
    /// change the agent hasn't answered. Name it now so the next press always acts on what the user saw.
    fn stop_reaches_unanswered(&self) -> bool {
        self.transcript.turn().is_none()
            && self.transcript.ask().is_none()
            && !self.blocking_question()
            && self.stopped_prompt.as_ref().is_some_and(|(id, _)| {
                self.outbox
                    .borrow()
                    .entries
                    .iter()
                    .any(|ours| ours.id == *id && ours.sending())
            })
    }

    /// The activity line for a change the agent hasn't answered, once that has lasted long enough to show.
    fn unanswered_line(&self) -> Option<ActivityLine> {
        Some(ActivityLine {
            glyph: Some(STILL_MARK),
            status: self.unanswered_status()?,
            ..ActivityLine::state(ACTIVITY_READY, Tone::Warning)
        })
    }

    /// What the activity line says of a change the agent hasn't answered, once that has lasted long enough to show.
    fn unanswered_status(&self) -> Option<ActivityStatus> {
        let unanswered = self
            .unanswered
            .as_ref()
            .filter(|unanswered| self.drawn_since(unanswered.since) >= UNANSWERED_AFTER)?;
        Some(match unanswered.change.kind {
            PendingKind::Settings => ActivityStatus::Unconfirmed,
            PendingKind::Clear {
                can_give_up: true, ..
            } => ActivityStatus::Opening(None),
            PendingKind::Clear {
                can_give_up: false, ..
            } => {
                let named =
                    unanswered.pressed || self.drawn_since(unanswered.since) >= STOP_OVERDUE_AFTER;
                ActivityStatus::Opening(named.then_some(self.exit))
            }
        })
    }

    /// A stop, unanswered change or take-back can need a later frame even when
    /// there's no turn timer to draw it, as during startup or an uncertain turn.
    fn line_waits_on_the_clock(&self) -> bool {
        let stop = self
            .stop_asked()
            .is_some_and(|at| self.drawn_since(at) < STOP_OVERDUE_AFTER);
        let unanswered = self.unanswered.as_ref().is_some_and(|unanswered| {
            let limit = match unanswered.change.kind {
                PendingKind::Clear {
                    can_give_up: false, ..
                } => STOP_OVERDUE_AFTER,
                PendingKind::Clear {
                    can_give_up: true, ..
                }
                | PendingKind::Settings => UNANSWERED_AFTER,
            };
            self.drawn_since(unanswered.since) < limit
        });
        // A take-back during startup can be the only reason for a one-second tick.
        // Once progress is visible it stays still until the next host event.
        self.is_live()
            && (stop
                || unanswered
                || self.outbox.borrow().entries.iter().any(|entry| {
                    entry
                        .taking_back_since()
                        .is_some_and(|at| self.drawn_since(at) < TAKE_BACK_AFTER)
                }))
    }

    /// How long work still open has run at this frame, or `None` while the stream isn't live. The end of the work
    /// reaches us only through the stream, so without it the count could run on long after the work finished.
    fn running_duration(&self, started_at_ms: u64) -> Option<Duration> {
        self.is_live()
            .then(|| elapsed_duration(started_at_ms, self.drawn_at))
            .flatten()
    }

    /// [`DirectAgentView::running_duration`] as a drawer and the ask bar show it.
    fn running_for(&self, started_at_ms: u64) -> Option<String> {
        self.running_duration(started_at_ms)
            .map(crate::components::elapsed_clock)
    }

    /// Format the time from the last draw. Copy uses the same clock but omits reply ages.
    fn time_shown(&self, time: Timing) -> Option<String> {
        time.shown(self.drawn_at, self.is_live())
    }

    /// The time to draw beside `row`, with the width it takes. None for a row without one, or if none can be told.
    fn row_time(
        &self,
        row: &Row,
        zone: local_time::Zone,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<(Pixels, AnyElement)> {
        let time = row.timing?;
        let text = self.time_shown(time)?;
        tally::count(Stage::TimesShown, 1);
        let width = terminal_width(
            window,
            text.clone().into(),
            self.secondary_size(),
            gpui::FontWeight::NORMAL,
        );
        let width = if matches!(time, Timing::Waited(_)) {
            width.min(px(150.))
        } else {
            width
        };
        Some((width, time.label(row, text, zone, window, cx)))
    }

    /// Pin the oldest waiting request above the editor or open form (R-N40W8). Show the request's own title,
    /// paths and body, never the call's drawer, whose copy may be cut, trimmed away or describe the
    /// call before the request changed it (R-2G0T3). Its title alone can wrap past the bottom of the pane. Scroll it
    /// together with the whole action, keeping the answers and their keys in reach.
    ///
    /// Only redraws of the same request on the same connection can retain a choice (R-N40W8, R-K1HWE).
    ///
    /// Only an uncovered draw starts the guard, and a covered one ends it ([`Self::ask_uncovered`]). A dialog or menu
    /// opening tells this view nothing, but it always redraws the window, and the view with it since no view here is
    /// cached, so this is where that cover is noticed. An approval card comes through the store, so
    /// [`Self::follow_store`] has already disarmed the bar for it.
    ///
    /// A draw that finds the draft gone since the last one starts the guard again as well, so nothing that empties the
    /// editor has to say so. It empties the guard's cell and drops a click under way, but does not disarm the record: the
    /// user has not lost sight of the options, and a scrolled list must not have to be read again for every message sent.
    ///
    /// Only answers wait for [`Self::ask_ready`]. Copy stays available under R-N40W8.
    /// The answer buttons are busy and the line of keys is hidden while it refuses, so a bar that would ignore
    /// an answer never looks ready for one. An approval card is the one cover that can leave the bar in plain sight,
    /// with the editor focused, for as long as the card waits, so then the line, the buttons' help and their names say
    /// so ([`ASK_BLOCKED_TEXT`]). Nothing may move when the look changes, since the user may be about to click, so both
    /// the hidden line and the buttons keep the size they have when ready.
    fn ask_bar(
        &mut self,
        wait: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        // A reconnect can replace the controls even when the same request
        // still waits. Leave focus alone if the user already moved on.
        let old_copy = self.left_ask_copy.take();
        let should_forward = |copy: &FocusHandle| {
            copy.is_focused(window) && !focus::pending_card_return(copy, window, cx)
        };
        if old_copy.as_ref().is_some_and(should_forward)
            || self.rendered_ask.as_ref().is_some_and(|ask| {
                should_forward(&ask.copy) && (self.inert || self.current_ask().is_none())
            })
        {
            self.return_from_answers(window, cx);
        }
        let Some(ask) = self.transcript.ask().cloned() else {
            self.rendered_ask = None;
            return None;
        };
        let same_request = self
            .rendered_ask
            .as_ref()
            .filter(|rendered| rendered.request.same_ask_content(&ask));
        if same_request.is_none_or(|rendered| rendered.connection != self.connection) {
            // The bar takes space from the scrolling question. A field that was in view at the
            // bottom can now be entirely below it, without an edit or focus move to reveal it.
            // Wait for the new bounds and leave subsequent manual scrolling alone.
            self.reveal_question(window, cx);
            let (copy_text, copy_hidden) = super::transcript::request_copy(&ask);
            self.rendered_ask = Some(RenderedAsk {
                connection: self.connection,
                request: ask.clone(),
                copy: cx.focus_handle().tab_stop(true),
                copy_text: copy_text.into(),
                copy_hidden,
                buttons: ask
                    .options
                    .iter()
                    .map(|_| cx.focus_handle().tab_stop(true))
                    .collect(),
                drawing: self.next_ask_drawing,
                details: ScrollHandle::new(),
                options: ScrollHandle::new(),
                pressed: None,
                visible: Rc::new(RefCell::new(
                    ask.options.iter().map(|_| ActionFrame::default()).collect(),
                )),
                guard: AnswerGuard::default(),
                shown_before_clear: false,
                drafted: false,
                pick: None,
            });
            self.next_ask_drawing += 1;
        }
        // Guard shortcuts and clicks again when a draft disappears, even with focus on a button.
        let draft = self.has_draft(cx);
        if let Some(rendered) = &mut self.rendered_ask
            && std::mem::replace(&mut rendered.drafted, draft)
            && !draft
        {
            rendered.pick = None;
            rendered.shown_before_clear |= rendered.guard.shown().is_some();
            rendered.guard.disarm();
            // A click held through the whole pause began before the message went, so it was never aimed at what follows.
            rendered.pressed = None;
        }
        let uncovered = self.ask_uncovered(window, cx);
        if !uncovered {
            self.disarm_ask();
        }
        if uncovered {
            self.rendered_ask.as_mut()?.guard.arm(window, cx);
        }
        let rendered = self.rendered_ask.as_ref()?;
        let drawing = rendered.drawing;
        let card_waits = approval_card_open(cx);
        let busy = !self.ask_ready(window, cx);
        let warning = tone_color(Tone::Warning);
        // Share the first title line so the wait never pushes the answers below the fold.
        // The controls' smaller type leaves the action room to wrap at maximum terminal size.
        let mut wait = wait.map(|time| {
            div()
                .id("direct-agent-approval-wait")
                .role(Role::Label)
                .aria_label(format!("Approval waiting {time}"))
                .flex_none()
                .pl(px(8.))
                .text_size(theme::metrics::TEXT_MD)
                .text_color(tone_color(Tone::Dim))
                .child(format!("waiting {time}"))
                .into_any_element()
        });
        let title = layout_lines(&ask.title)
            .into_iter()
            .enumerate()
            .map(|(index, line)| {
                let sentence = HostSentence::new(ElementId::named_usize(ASK_TITLE_ID, index))
                    .host(&HostText::from_host(line));
                self.line(
                    if index == 0 { "?" } else { " " },
                    false,
                    warning,
                    sentence,
                    wait.take(),
                )
                .flex_none()
                .into_any_element()
            });
        let details = detail_rows(&ask)
            .into_iter()
            .enumerate()
            .map(|(index, row)| {
                self.line(
                    row.mark.glyph(),
                    row.indented,
                    tone_color(row.tone),
                    // The ask bar's details are the request's own, not the transcript's: its rows are drawn without
                    // links, which only the transcript's rows follow.
                    sentence(ElementId::named_usize(ASK_DETAILS_ID, index), index, &row).0,
                    None,
                )
                .into_any_element()
            });
        let beside_form = self.dock_open();
        let request = {
            // A keyboard user must be able to inspect the whole call before deciding (R-A06TZ, R-N40W8).
            let region = div()
                .id(ASK_DETAILS_ID)
                .debug_selector(|| ASK_DETAILS_ID.into())
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .child(
                    div()
                        .id("direct-agent-ask-scroller")
                        .min_h_0()
                        .overflow_y_scroll()
                        .track_scroll(&rendered.details)
                        .children(title)
                        .children(details),
                );
            if self.inert {
                region
            } else {
                scroll_stop(
                    region,
                    &ASK_DETAILS_ID.into(),
                    &rendered.details,
                    Role::Region,
                    "Permission details".into(),
                    Ring {
                        ink: Some(theme::DARK.accent),
                        ..Ring::default()
                    },
                    window,
                    cx,
                )
            }
        };
        let copy = (!self.inert).then(|| {
            let help = if rendered.copy_hidden {
                "Copy the exact request text, including hidden characters"
            } else {
                "Copy the exact request text"
            };
            // Scope the button's pending press to this drawing. A release
            // over the next request must never copy it (R-G9KB0).
            div()
                .id(format!("ask-copy-slot-{drawing}"))
                .flex()
                .flex_none()
                .min_h_0()
                .max_h(px(23.))
                .child(
                    crate::components::copy_button(
                        ASK_COPY_ID,
                        "Copy",
                        HoverHelp::tooltip(help),
                        rendered.copy_text.clone(),
                    )
                    .focus(&rendered.copy)
                    .on_dark(true)
                    .compact(),
                )
        });
        // Give up details before scrolling answers (R-F20D9). The large
        // shrink factor keeps the answers' share of the deficit below a
        // pixel until the row hits its floor. Stretch Copy to the row up
        // to its compact height so even a short text line sets the floor.
        let request = div()
            .flex()
            .gap(px(6.))
            .flex_shrink(1_000_000.)
            .min_h(self.metrics.line_height())
            .max_h(self.metrics.line_height() * ASK_DETAIL_LINES)
            .child(request)
            .children(copy);
        let copying = rendered.copy.is_focused(window);
        let focused = rendered.focused_button(window).is_some();
        let mut occurrences = HashMap::new();
        let options = ask.options.iter().enumerate().map(|(index, option)| {
            // The plain digit only answers while a button holds focus. Only the digits
            // 1 to 9 answer (`ask_key`), so an option past the ninth gets no hint rather than a `10` no key types, as
            // the bar's line of keys stops at 9 too (`ask_hint`, R-N40W8, R-K1HWE).
            let key = (index < 9).then(|| {
                if !focused {
                    alt_digit(index + 1)
                } else {
                    (index + 1).to_string()
                }
            });
            // Reusing the old button would carry focus and a pending press to a replacement answer.
            // Even duplicate ids need distinct controls, though neither can be sent.
            let occurrence = occurrences.entry(option.id.as_str()).or_insert(0usize);
            *occurrence += 1;
            let identity = format!("{drawing}-{occurrence}-{:?}", option.id);
            let sentence = HostSentence::new(format!("direct-agent-ask-label-{identity}"))
                .host(&HostText::from_host(option.label.as_str()));
            let label = sentence.accessible_name();
            // Keep the shortcut column the same width across focus changes. A label wrapping
            // on mouse-down could otherwise move the button before the click completes.
            let key_width = key
                .as_ref()
                .map(|_| compact_width(window, alt_digit(index + 1).into()));
            let width = compact_width(window, label.clone())
                + px(18.)
                + key_width.map_or(px(0.), |width| width + px(6.));
            // A busy button is announced as unavailable but not why, so its name has to carry the reason
            // (`Button::busy`). It is a sentence of its own because the drawn label and the width measured from it must
            // not change.
            let blocked_name = card_waits.then(|| {
                HostSentence::new(format!("direct-agent-ask-blocked-{identity}"))
                    .host(&HostText::from_host(option.label.as_str()))
                    .text(": ")
                    .text(ASK_BLOCKED_TEXT)
                    .accessible_name()
            });
            let view = cx.weak_entity();
            let primary = rendered.pick.as_ref().is_some_and(|(i, _)| *i == index);
            // At the first and last option an arrow can select without moving focus.
            // Give the spoken name the same distinction as the button fill.
            let name = blocked_name.or_else(|| {
                primary.then(|| sentence.clone().text(" (selected)").accessible_name())
            });
            let button = Button::new(
                format!("{ASK_OPTION_ID}-{identity}"),
                label,
                HoverHelp::tooltip(if card_waits {
                    ASK_BLOCKED_TEXT
                } else {
                    "Send this answer to the agent"
                }),
                Role::Button,
            )
            .focus(&rendered.buttons[index])
            .when_some(name, Button::accessible_name)
            // The key hint is drawn beside the label and is no part of the button's name.
            .on_dark(true)
            .content(
                div()
                    .flex()
                    .flex_row()
                    .min_w_0()
                    .gap(px(6.))
                    .children(key.zip(key_width).map(|(key, width)| {
                        div()
                            .w(width)
                            .flex_none()
                            .when(copying || (self.dock_engaged() && !focused), |key| {
                                key.invisible()
                            })
                            // Fainter than the name it stands beside, but not on a busy button: its name is the
                            // fainter of the two there, and a key that does nothing would stand out.
                            .when(!primary && !busy, |key| {
                                key.text_color(theme::color(theme::DARK.fg_dim))
                            })
                            .child(key)
                    }))
                    .child(div().min_w_0().child(sentence.named_by_parent())),
            )
            .tier(if primary {
                Tier::Primary
            } else {
                Tier::Neutral
            })
            .compact()
            .help_below()
            // Busy buttons still take focus so the page keys can scroll an outstanding answer.
            // Ignore later clicks of a double-click: macOS's default 500 ms double-click window
            // outlasts `ASK_GUARD`'s 400 ms pause (R-N40W8).
            .disabled(self.inert)
            .busy(busy)
            .first_click_only(true)
            .on_click(move |event, window, cx| {
                let _ = view.update(cx, |view, cx| {
                    view.option_clicked(drawing, index, event, window, cx)
                });
            });
            div()
                .flex_none()
                .w(width)
                .max_w_full()
                .capture_any_mouse_down(cx.listener(move |view, event, window, cx| {
                    view.option_pressed(drawing, index, event, window, cx)
                }))
                .child(button)
        });
        let list = div()
            .on_children_prepainted(rendered.record_options(uncovered))
            .id(ASK_OPTIONS_ID)
            .debug_selector(|| ASK_OPTIONS_ID.into())
            // The list gets all remaining room after the details shrink to one line. A minimum
            // based on the longest label could put the editor and the other answers off screen.
            .min_h(px(23.))
            .overflow_y_scroll()
            .flex()
            .flex_wrap()
            // A short answer sharing a row with a taller one must keep its own bounds for reveal.
            .items_start()
            .content_start()
            .gap(px(6.))
            // Leave room for a wrapped command refusal without pushing the last answer below the fold.
            .when(self.clear_refusal.is_some(), |list| list.gap_y(px(3.)))
            .when(self.clear_refusal.is_none(), |list| list.pl(self.gutter()))
            .children(options);
        let scroll = &rendered.options;
        let options = focus::scroll_region(scroll_from_controls(list, scroll), scroll);
        let content = if beside_form {
            // At minimum height keep one line of the action and two compact rows of answers.
            // Share extra room with the form. A single budget lets the action shrink first,
            // so a wrapped answer can still fit without scrolling (R-F20D9).
            let gap = if self.use_padding() { px(4.) } else { px(1.) };
            let extra = (self.pane_height - px(420.)).max(px(0.)) * 0.5;
            let compact = div()
                .flex()
                .flex_col()
                .gap(gap)
                .max_h(self.metrics.line_height() + gap + px(2. * 23. + 6.) + extra)
                .child(request)
                .child(options);
            [Some(compact.into_any_element()), None]
        } else {
            [
                Some(request.into_any_element()),
                Some(options.into_any_element()),
            ]
        };
        let hint = if self.dock_engaged() && !focused && !ask.options.is_empty() {
            if self.form_can_tab_to_answer(window, cx) {
                "Tab to answers".to_owned()
            } else {
                String::new()
            }
        } else {
            ask_hint(
                &ask.options,
                focused,
                self.slash_shown_open(window, cx).is_some(),
            )
        };
        Some(
            div()
                .id(ASK_BAR_ID)
                .debug_selector(|| ASK_BAR_ID.into())
                .children(
                    self.context_clearance
                        .as_ref()
                        .and_then(|area| area.track()),
                )
                .min_h_0()
                .flex()
                .flex_col()
                // The compact bar has its own budget. Keep its keys clear of a long form.
                .when(beside_form, |bar| bar.flex_none())
                .gap(px(4.))
                .px(px(PANE_PADDING))
                // The three pane rules share the ask bar's old padding budget at the minimum window.
                .py(px(2.))
                // At maximum zoom a recording and the returned prompt's file reminder
                // can leave just one row for answers. Give up spacing before that row.
                .when(!self.use_padding(), |bar| bar.gap(px(1.)).py(px(0.)))
                .when(self.clear_refusal.is_some(), |bar| bar.py(px(0.)))
                .border_t_1()
                .border_color(warning)
                .children(content.into_iter().flatten())
                .child(
                    div()
                        .id(ASK_KEYS_ID)
                        .debug_selector(|| ASK_KEYS_ID.into())
                        .flex_none()
                        // Match the controls these shortcuts describe, leaving the room for the request itself.
                        .text_size(theme::metrics::TEXT_MD)
                        .line_height(px(17.))
                        .pl(self.gutter())
                        .text_color(tone_color(Tone::Dim))
                        .relative()
                        // Hidden rather than left out, so nothing under it moves when the keys come or go. The hint can
                        // take two lines in a narrow pane, and that room stays too.
                        // The editor and button hints can wrap differently. Share a grid cell so
                        // taking focus on mouse-down never shifts the button out from under a click.
                        .grid()
                        .grid_cols(1)
                        .child(div().row_start(1).col_start(1).min_w_0().invisible().child(
                            ask_hint(
                                &ask.options,
                                !focused,
                                self.slash_shown_open(window, cx).is_some(),
                            ),
                        ))
                        .child(
                            div()
                                .row_start(1)
                                .col_start(1)
                                .min_w_0()
                                .when(busy || copying, |keys| keys.invisible())
                                .child(hint),
                        )
                        .when(card_waits, |keys| {
                            keys.child(
                                // Laid over the hidden keys, so its own size never counts.
                                div()
                                    .id(ASK_BLOCKED_ID)
                                    .debug_selector(|| ASK_BLOCKED_ID.into())
                                    .absolute()
                                    .top_0()
                                    .left(self.gutter())
                                    .whitespace_nowrap()
                                    .role(Role::Status)
                                    .aria_label(ASK_BLOCKED_TEXT)
                                    .child(ASK_BLOCKED_TEXT),
                            )
                        }),
                )
                .into_any_element(),
        )
    }

    /// Make the prompt editor's state at the first draw, before anything asks what the user has in it.
    fn ensure_composer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.composer.is_none() {
            let state = TextInputState::new_composer(1, window, cx);
            let edits = state.subscribe_composer_edits(window, cx, Self::composer_changed);
            let movement = state.observe_composer(cx, Self::composer_moved);
            let enter = state.subscribe(window, cx, |view: &mut Self, event, window, cx| {
                // The editor never answers permissions, and a repeat must not send twice (R-9K1CK).
                if let TextInputEvent::Submitted { held: false } = event {
                    view.submit(window, cx);
                }
            });
            // Restore the draft without an edit that would open the slash menu. Give Kit the
            // end selection before its first layout so it scrolls that row into view.
            if let Some(draft) = drafts::prompt(&self.target.session, cx) {
                self.show_draft(draft);
                let text = &self.slash.draft.text;
                state.replace_prompt(text.clone(), end_caret(text), window, cx);
            }
            // The first draw can come after the agent closed or partway through Replace.
            state.set_read_only(self.editor_locked(cx), cx);
            self.composer = Some(Composer {
                state,
                window: window.window_handle(),
                max_rows: None,
                room_for_menu: true,
                room_for_padding: false,
                _events: Subscription::join(Subscription::join(edits, movement), enter),
            });
            // Focus that reached the view before its editor existed goes on now.
            if self.focus.is_focused(window) {
                cx.defer_in(window, Self::forward_focus);
            }
        }
    }

    /// The prompt editor, or `None` where none is drawn: once the agent takes no more prompts (ended, failed or lost:
    /// [`DirectAgentView::closed`]), while inert, or while the user is in a form that has its place. This is the draft
    /// alone. The strip above it, the elbow in its gutter and the chips are added where the prompt area is put together
    /// ([`DirectAgentView::attach_strip`]).
    fn composer(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        // A form can temporarily occupy the editor. Keep the entries unplaced until it returns.
        if self.inert || self.closed().is_some() || self.dock_engaged() {
            return None;
        }
        let state = self.composer.as_ref()?.state.clone();
        self.put_back(&state, window, cx);
        if std::mem::take(&mut self.clear_back) {
            self.put_clear_back(&state, window, cx);
        }
        let composer = self.composer.as_ref()?;
        // Under a form that opened by itself the editor takes no room but goes on taking what is typed, so that a
        // prompt begun as the form came up loses nothing (`question_dock`).
        let hidden = self.dock_open();
        let replacing = self.replace_locked(cx);
        let (escape, interrupt, vertical, paste) = (
            cx.weak_entity(),
            cx.weak_entity(),
            cx.weak_entity(),
            cx.weak_entity(),
        );
        let input = TextInput::new(
            COMPOSER_ID,
            &composer.state,
            "Prompt",
            HoverHelp::tooltip(if replacing {
                "The prompt box is read-only during Replace. You can select and copy your draft."
            } else if self.compacting() {
                compact::WAIT
            } else if self.busy_steer().is_some() {
                "Enter steers the current turn, Ctrl+Enter queues, Shift+Enter adds a new line"
            } else {
                "Enter sends, Shift+Enter adds a new line"
            }),
        )
        .monospace()
        .line_text_size(self.metrics.font_size())
        .ink(tone_color(if replacing { Tone::Dim } else { Tone::Plain }))
        .on_escape(move |window, cx| {
            escape
                .update(cx, |view, cx| view.escape(window, cx))
                .unwrap_or(false)
        })
        .on_interrupt(move |window, cx| {
            let _ = interrupt.update(cx, |view, cx| view.interrupt(window, cx));
        })
        .on_vertical_if(move |direction, window, cx| {
            vertical
                .update(cx, |view, cx| view.vertical(direction, window, cx))
                .unwrap_or(false)
        })
        .on_paste(move |target, window, cx| {
            let _ = paste.update(cx, |view, cx| view.composer_paste(target, window, cx));
        });
        let input = if hidden || replacing {
            input
        } else {
            input.block_caret(theme::color(theme::PROMPT_ACCENT))
        };
        let (above, below) = prompt_strip::EDITOR_PADDING;
        Some(
            div()
                .flex_none()
                .flex()
                .flex_row()
                .px(px(PANE_PADDING))
                .when(self.use_padding() && !hidden, |editor| {
                    editor.pt(px(above)).pb(px(below))
                })
                .child(div().flex_none().w(self.gutter()))
                .child(div().flex_1().min_w_0().child(input))
                .into_any_element(),
        )
    }

    /// The editor with the draft's chips above it and `strip` on its top edge.
    ///
    /// `strip` is `None` while a form is open over the editor, which then has no height and shows nothing, though it
    /// can still have focus. The chips go with it, and the strip stands alone at the bottom of the pane.
    fn attach_strip(
        &self,
        editor: AnyElement,
        strip: Option<(AnyElement, bool)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let chips = self
            .chip_list(window, cx)
            .map(|chips| div().flex_none().px(px(PANE_PADDING)).child(chips));
        let area = div().flex_none().flex().flex_col().children(chips);
        let Some((strip, has_settings)) = strip else {
            return area.h(px(0.)).overflow_hidden().child(editor);
        };
        let padded = self.use_padding();
        area.child(
            div()
                .relative()
                .flex_none()
                .flex()
                .flex_col()
                .child(strip)
                .child(editor)
                .child(self.elbow(self.strip_fit.height(padded), !has_settings, padded)),
        )
    }

    /// Only a permission request can shrink the stacked values (R-Q52B9). A form
    /// gives up the spacing around the strip but keeps its normal type and height.
    fn pad_strip(&self) -> bool {
        self.transcript.ask().is_none() || self.use_padding()
    }

    /// Keep the draft and transcript in place during approvals whenever the fixed controls fit.
    fn use_padding(&self) -> bool {
        (self.transcript.ask().is_none() && !self.dock_open())
            || self.composer.as_ref().is_some_and(|c| c.room_for_padding)
    }

    /// Give the missing-file reminder what the last frame left it and the transcript together, less the transcript's
    /// floor. `spare` is the transcript's height above that floor, negative when it is below. The two trade height
    /// one for one, so their sum doesn't depend on how it was split and one more frame settles it. Measuring it
    /// accounts for whichever rows are up. A sum of their expected heights would go wrong with every new one.
    fn fit_names(&mut self, spare: Pixels, cx: &mut Context<Self>) {
        let room = self.missing_scroll.bounds().size.height + spare;
        // The split changes how the two edges round, so a pixel's difference must not ask for frames forever.
        if (room - self.names_room).abs() > px(1.) {
            self.names_room = room;
            cx.notify();
        }
    }

    /// Leave the escaped copy beside the literal draft for as long as the editor shows hidden
    /// characters. The cue stays put even when the line with the character has scrolled away.
    /// Two lines of room bound what a long prompt can take from a waiting permission request.
    fn draft_spelling(&self, text: &str, window: &mut Window, cx: &mut App) -> AnyElement {
        const CUE: &str = "Hidden characters";
        let body = draft_body("direct-agent-spelling-body", text);
        let name = HostSentence::name_for_all(CUE, &[body.accessible_name()]);
        let scroll = scroll_handle(format!("{SPELLING_ID}-scroll"), window, cx);
        let region = div()
            .id(SPELLING_ID)
            .debug_selector(|| SPELLING_ID.into())
            .flex()
            .flex_none()
            .items_center()
            .h(px(SPELLING_ROOM))
            .px(px(PANE_PADDING))
            .gap(px(6.))
            .text_size(theme::metrics::TEXT_SM)
            .line_height(px(17.))
            .child(
                div()
                    .flex_none()
                    .text_color(tone_color(Tone::Warning))
                    .child(CUE),
            )
            .child(
                div()
                    .id("direct-agent-spelling-scroller")
                    .min_w_0()
                    .flex_1()
                    .h_full()
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .child(body.named_by_parent()),
            );
        scroll_stop(
            region,
            &SPELLING_ID.into(),
            &scroll,
            Role::Region,
            name,
            Ring {
                ink: Some(theme::DARK.accent),
                ..Ring::default()
            },
            window,
            cx,
        )
        .into_any_element()
    }

    /// Fit a long draft to the pane less pinned children, voice, steering and the escaped copy. Basing the cap on
    /// transcript height would make it depend on the editor's own height. Changing it on a warning could grow
    /// the transcript and clamp a scrolled-up reader to the bottom (R-Q76YA).
    ///
    /// The prompt strip's height comes out of the same budget, in the shape this frame drew. A new width can call for
    /// another shape, which is worth another frame only when it would look different.
    fn fit_composer(
        &mut self,
        width: Pixels,
        height: Pixels,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        // The opening form scrolls against the layout we just drew. A narrower pane can
        // stack the settings on the next draw and take room from it even at the same height.
        let mut layout_pending = self.pane_height != height;
        if self.pane_width != width {
            self.pane_width = width;
            let padded = self.pad_strip();
            let fit = self
                .prompt_strip(window, cx)
                .fit(width, self.metrics, padded, window);
            if fit != self.strip_fit {
                layout_pending = true;
                cx.notify();
            }
        }
        if self.pane_height != height {
            self.pane_height = height;
            if self.dock_open() {
                cx.notify();
            }
        }
        let line = self.metrics.line_height();
        let (bare, strip) = (self.strip_fit.height(false), self.strip_fit.height(true));
        // Without a request, budget 274 px for eight 17 px warning lines (see `ASK_CONTROLS`), three chip rows
        // (85 px) and the slot the upload strip and the menu share (44 px, `STRIP_ROOM`). Allow two terminal lines for
        // the activity line, plus at least one for the request's scrolling text when it is up. Those three and one for
        // the draft must fit with the strip before keeping the extra padding.
        let roomy = height >= px(ASK_CONTROLS + TURN_PADDING) + strip + line * 4.;
        if let Some(composer) = &mut self.composer
            && composer.room_for_padding != roomy
        {
            composer.room_for_padding = roomy;
            layout_pending = true;
            cx.notify();
        }
        if !self.inert
            && let Some(dock) = &mut self.dock
        {
            dock.measured(layout_pending);
        }
        let Some(composer) = &mut self.composer else {
            return;
        };
        // When even the fixed controls might not fit, let the menu yield to the request (R-51AQN).
        // Keep this independent of the current warnings, of how much text the request happens to hold and of the
        // prompt strip's shape. The smallest pane has little more than this left beside a recording.
        let room_for_menu = height >= px(ASK_CONTROLS);
        if composer.room_for_menu != room_for_menu {
            composer.room_for_menu = room_for_menu;
            cx.notify();
        }
        let (controls, lines) = if self.transcript.ask().is_some() {
            let strip = if roomy {
                px(TURN_PADDING) + strip
            } else {
                bare
            };
            (px(ASK_CONTROLS) + strip, 3)
        } else {
            // The last pixel is the activity line's border.
            (px(274. + TURN_PADDING + 1.) + strip, 2)
        };
        let rows = ((height - controls) / line) as usize;
        let max_rows = rows
            .saturating_sub(lines)
            .clamp(1, TextInputState::COMPOSER_MAX_ROWS);
        let previous = composer.max_rows.replace(max_rows);
        if previous.unwrap_or(TextInputState::COMPOSER_MAX_ROWS) != max_rows {
            composer.state.set_composer_max_rows(max_rows, cx);
        }
        // The first fit can shrink the editor while the session filter has focus.
        // Kit only follows the caret on resize with focus. Later fits must respect manual scrolling.
        if previous.is_none() {
            composer.state.reveal_prompt_row(cx);
        }
    }

    /// The draft's chips once the agent takes no more prompts, drawn above the closed line in the editor's place, or
    /// `None` while the surface is open (they stand above the strip then, [`Self::attach_strip`]) or inert (R-1S9PD).
    ///
    /// The draft outlives the run (R-F8PMQ), and an upload admitted while the agent was starting can finish after its
    /// setup failed, its chip joining that draft (`uploaded`). Hiding the chips with the editor left such a file on
    /// the host and on the kept draft with nothing on screen to say so (R-EDBS2), so they stay, removable, and removing
    /// one updates the kept draft as it does with the editor drawn. The buttons are Tab stops after the transcript's,
    /// the stop a closed surface gives focus to (R-40VYY). Under the veil they are not drawn at all, since a button
    /// there would be a Tab stop behind the unavailable card (R-WHJ9X, R-CZFGC).
    fn closed_chips(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.inert || self.closed().is_none() {
            return None;
        }
        let list = self.chip_list(window, cx)?;
        Some(
            div()
                .flex_none()
                .px(px(PANE_PADDING))
                .child(list)
                .into_any_element(),
        )
    }

    /// Leave room for the editor and its warnings even when the chips wrap to 32 rows (R-1S9PD). The buttons are
    /// the list's tab stops. Tab reveals the button it reaches and the page keys scroll the list from there.
    /// In an editable or closed draft only the × removes a chip. During Replace the whole
    /// chip takes that button's place in the Tab order, with removal unavailable.
    fn chip_list(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let buttons: Vec<_> = if self.closed().is_some()
            && let Some(walk) = &self.history
        {
            walk.chip_ids
                .iter()
                .copied()
                .zip(walk.draft.attachments.iter().map(|(name, _)| name))
                .collect()
        } else {
            self.chips
                .iter()
                .map(|chip| (chip.id, &chip.name))
                .collect()
        };
        if buttons.is_empty() {
            return None;
        }
        let scroll = scroll_handle(format!("{CHIPS_ID}-scroll"), window, cx);
        // Size each chip once (R-44AXK). Both compact buttons have 8 px pads and a border
        // on each side. Keep the × outside the ellipsis even at the 320 px pane floor.
        let locked = self.replace_locked(cx);
        let padding = px(2. * (8. + 1.));
        let remove_width = padding + compact_width(window, "×".into());
        let chips = buttons.into_iter().map(|(id, name)| {
            let label =
                HostSentence::new(ElementId::named_usize("direct-agent-chip-label", id)).host(name);
            let width = compact_width(window, label.accessible_name()).min(px(224.));
            let words = HostSentence::new(ElementId::named_usize("direct-agent-chip-name", id));
            let button_id = format!("{CHIP_ID}-{id}");
            if locked {
                // The one busy button is still the keyboard's way into the scrolling list.
                let words = words
                    .text("Attachment ")
                    .host(name)
                    .text(". Can't remove attachments during Replace.");
                let button = Button::new(
                    button_id,
                    words.accessible_name(),
                    HoverHelp::paragraphs([words]),
                    Role::Button,
                )
                .busy(true)
                .discards(false)
                .on_dark(true)
                .content(
                    div()
                        .flex_none()
                        .w(width)
                        .truncate()
                        .child(label.named_by_parent()),
                )
                .tier(Tier::Neutral)
                .compact();
                return div().flex_none().w(width + padding).child(button);
            }

            // The name is a hover target in its own right. Only the adjacent × can remove it.
            let inset = px(6.);
            let name_width = width + inset * 2.;
            let mark = StatusMark::new(
                format!("{CHIP_ID}-file-{id}"),
                label.accessible_name(),
                HoverHelp::paragraphs([words.host(name)]),
                Role::Label,
                "",
            )
            .ink(theme::DARK.fg_0)
            .content(label.named_by_parent())
            .described(false)
            .truncate();
            let view = cx.weak_entity();
            let button = Button::new(
                button_id,
                HostSentence::new(ElementId::named_usize("direct-agent-chip-remove", id))
                    .text("Remove attachment ")
                    .host(name)
                    .accessible_name(),
                HoverHelp::tooltip("Remove attachment from the next prompt"),
                Role::Button,
            )
            // Removing a chip edits the kept draft, even on the closed line.
            // Only the live history walk shows a recalled copy instead.
            .discards(self.history.is_none() || self.closed().is_some())
            .on_dark(true)
            .content("×")
            .tier(Tier::Neutral)
            .compact()
            .on_click(move |_, _, cx| {
                let _ = view.update(cx, |view, cx| view.remove_chip(id, cx));
            });
            div()
                .flex_none()
                .flex()
                .items_center()
                .rounded(theme::metrics::RADIUS_SM)
                .bg(theme::color(theme::DARK.bg_2))
                .font_weight(gpui::FontWeight::MEDIUM)
                .line_height(px(17.))
                .w(name_width + remove_width)
                .child(div().flex_none().w(name_width).px(inset).child(mark))
                .child(div().flex_none().w(remove_width).child(button))
        });
        // A compact button takes a 17 px line, 2 px padding and a border on each side. While a request
        // is up, leave room for its answers and the editor even at the largest terminal size.
        let rows = if self.transcript.ask().is_some() {
            1.
        } else {
            3.
        };
        let list = div()
            .id(CHIPS_ID)
            .debug_selector(|| CHIPS_ID.into())
            .flex()
            .flex_wrap()
            .gap(px(6.))
            .pl(self.gutter())
            .py(px(2.))
            .max_h(px(4. + rows * 23. + (rows - 1.) * 6.))
            .overflow_y_scroll()
            .children(chips);
        Some(focus::scroll_region(scroll_from_controls(list, &scroll), &scroll).into_any_element())
    }

    /// The current mode's name, as the agent advertised it, or its ID when that name would show as nothing.
    fn current_mode(&self) -> Option<HostText> {
        let meta = self.transcript.meta();
        let current = meta.current_mode.as_deref()?;
        meta.modes
            .iter()
            .find(|mode| mode.id == current)
            .map(|mode| HostText::from_host(shown_name(&mode.name, current)))
    }

    /// Keep the status beside the editor, or after a form that occupies its place (R-7Q1B1).
    /// Reserve room for wrapping at the pane's minimum width, including the space Cancel takes.
    fn replace_status(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Option<gpui::Div>, f32) {
        let lock = self
            .replace_lock(cx)
            .filter(|_| !self.inert && self.closed().is_none());
        if !matches!(lock, Some(ReplaceLock::YoloQuestion))
            && self.replace_cancel_focus.is_focused(window)
            && !focus::pending_card_return(&self.replace_cancel_focus, window, cx)
        {
            self.forward_focus(window, cx);
        }
        let (text, cancel) = match lock {
            None => return (None, 0.),
            Some(ReplaceLock::InFlight) => {
                ("Replacing this session. The prompt box is read-only.", None)
            }
            Some(ReplaceLock::TimedOut) => (
                "Host reply timed out. Replace may still finish. The prompt box is read-only.",
                None,
            ),
            Some(ReplaceLock::YoloQuestion) => (
                "Replace is waiting for YOLO confirmation. The prompt box is read-only.",
                self.replace_cancel(cx),
            ),
        };
        let lines = if cancel.is_some() { 3. } else { 2. };
        let row = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(6.))
            .px(px(PANE_PADDING))
            .py(px(3.))
            .text_size(theme::metrics::TEXT_SM)
            .line_height(px(17.))
            .text_color(tone_color(Tone::Dim))
            .child(
                div()
                    .id(REPLACE_STATUS_ID)
                    .debug_selector(|| REPLACE_STATUS_ID.into())
                    .role(Role::Status)
                    .aria_label(text)
                    .min_w_0()
                    .child(text),
            )
            .children(cancel);
        (Some(row), lines * 17. + 6.)
    }

    /// Give the question's second Cancel its own stop. A click may never
    /// focus the button, so focus rescue on removal alone wouldn't suffice.
    fn replace_cancel(&self, cx: &Context<Self>) -> Option<gpui::Div> {
        let question = replace_yolo::open_question(&self.target.session, cx)?;
        let owner = cx.weak_entity();
        let focus = owner.clone();
        Some(question.cancel_button(
            REPLACE_CANCEL_ID,
            HoverHelp::tooltip("Cancel Replace and unlock the prompt box"),
            &self.replace_cancel_focus,
            move |cx| {
                owner.upgrade().is_some_and(|view| {
                    let view = view.read(cx);
                    !view.inert && !view.hidden && !view.retired && view.closed().is_none()
                })
            },
            move |window, cx| {
                let _ = focus.update(cx, |view, cx| {
                    view.replace_changed(cx);
                    view.forward_focus(window, cx);
                });
            },
            cx,
        ))
    }

    /// Keep the two destinations visible even when the settings and queue
    /// count fill the strip. Announce just the shortcuts, under a stable id
    /// so updates to the turn don't repeat them. Only the button takes a
    /// focus stop.
    fn steering_controls(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<gpui::Div> {
        if self.busy_steer().is_none()
            || !self.conversation_uncovered()
            || self.editor_locked(cx)
            || self.blocking_question()
            || self.dock_open()
        {
            if self.queue_focus.is_focused(window)
                && !focus::pending_card_return(&self.queue_focus, window, cx)
            {
                self.forward_focus(window, cx);
            }
            return None;
        }
        let frame = self.prompt_frame.current();
        let view = cx.weak_entity();
        let button = Button::new(
            "direct-agent-queue",
            "Queue",
            HoverHelp::tooltip("Send after the current turn finishes (Ctrl+Enter)"),
            Role::Button,
        )
        .on_dark(true)
        .tier(Tier::Neutral)
        .compact()
        .focus(&self.queue_focus)
        .first_click_only(true)
        .on_click(move |_, window, cx| {
            let _ = view.update(cx, |view, cx| {
                if frame
                    .as_ref()
                    .and_then(|shown| shown.shown_before_press(cx))
                    == Some(&view.busy_steer())
                    && let Some(editor) = view.composer_focus(cx)
                {
                    focus::focus_control(&editor, &focus::Mark::take(cx), window, cx);
                    view.submit_as(PromptIntent::Queue, window, cx);
                }
            });
        });
        Some(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(6.))
                .px(px(PANE_PADDING))
                .line_height(px(17.))
                .text_size(theme::metrics::TEXT_SM)
                .text_color(tone_color(Tone::Plain))
                .child(button)
                .child(
                    HostSentence::new("direct-agent-steer-keys")
                        .text("Enter steers · Ctrl+Enter queues")
                        .announced(gpui::accesskit::Live::Polite),
                ),
        )
    }

    /// A reattach can replace every transcript row. Keep the editor's own refusal
    /// beside it, separate from the host's refusal in the transcript.
    fn clear_notes(&self) -> impl Iterator<Item = gpui::Div> + use<> {
        let line = || {
            div()
                .flex_none()
                // Like the attachment warning, these notes keep their control size.
                // A startup approval can arrive while both warnings are pinned, and
                // changing their line height would move the draft at large zoom.
                .text_size(theme::metrics::TEXT_MD)
                .line_height(px(17.))
                .px(px(PANE_PADDING))
                .text_color(tone_color(Tone::Warning))
        };
        self.clear_refusal
            .as_ref()
            .map(|refusal| {
                let reason: SharedString = match refusal {
                    ClearRefusal::Static(words) => (*words).into(),
                    ClearRefusal::Obstacle { obstacle, .. } => {
                        clear_refused(obstacle.reason()).into()
                    }
                };
                line().child(HostSentence::new(CLEAR_REFUSAL_ID).text(reason))
            })
            .into_iter()
    }

    /// A waiting prompt has no drawer. Keep the user's words or the ordinary attachment count
    /// when present. Notes about unsent prompts still quote the original text (R-A70GF).
    fn waiting_prompt(
        &self,
        id: ElementId,
        suffix: &'static str,
        text: &str,
        attachments: &[String],
        recordings: &[farhelm_proto::direct_agent::PromptRecording],
        names: impl ExactSizeIterator<Item = HostText>,
    ) -> AnyElement {
        let parts = super::transcript::prompt_parts(text, recordings);
        if let Some(line) = parts
            .into_iter()
            .find_map(super::transcript::first_prompt_line)
        {
            return HostSentence::new(id)
                .host(&HostText::from_host(line))
                .text(suffix)
                .into_any_element();
        }
        let ([path], [recording]) = (attachments, recordings) else {
            return with_prompt(HostSentence::new(id), "", names)
                .text(suffix)
                .into_any_element();
        };
        // Reserve the status before cutting the title. A duration wrapped down beside
        // "queued" looks like time in the queue.
        let title = recording_label(HostSentence::new("recording"), path, recording.duration_ms);
        let status = suffix.trim_start();
        div()
            .id(id)
            .role(Role::Label)
            .aria_label(title.clone().text(suffix).accessible_name())
            .child(self.folded_title(
                title.named_by_parent(),
                tone_color(Tone::Dim),
                // After dispatch only the title remains on this line. Progress
                // needs its own line at large text sizes.
                (!status.is_empty()).then(|| {
                    (
                        RowStat {
                            status: status.into(),
                            ..RowStat::default()
                        },
                        div().id("status"),
                    )
                }),
                None,
                None,
                None,
            ))
            .into_any_element()
    }

    /// Whether a line may say what a message waits for (R-F20D9). Without a live, ready agent what the host last said
    /// may no longer hold. A blocking form or a `/clear` is what everything waits for then, and says so itself.
    fn waits_show(&self) -> bool {
        self.is_live()
            && self.ready()
            && !self.blocking_question()
            && !self.outbox.borrow().opening()
            && !self
                .unanswered
                .as_ref()
                .is_some_and(|u| matches!(u.change.kind, PendingKind::Clear { .. }))
    }

    /// What this frame's times and wait lines are read at.
    fn moment(&self) -> Moment {
        Moment {
            now: self.drawn_at,
            live: self.is_live(),
            waits: self.waits_show(),
        }
    }

    /// What a message the host lists waits for, if it is time to say so.
    /// Explain the permission wait before checking for an open turn (R-ACCKR): it holds every listed message, whatever
    /// else the host says of it, and comes at once and without a time because the user can end it. After an answer the
    /// same row may still need to explain another wait.
    ///
    /// The host's listing after a turn's end can come a moment later than the end. Without an open turn its reasons are
    /// already out of date.
    fn listed_wait(&self, listed: &QueuedPrompt) -> Option<String> {
        if !self.waits_show() {
            return None;
        }
        if self.transcript.root_permission_waits() {
            return Some("Waiting for your answer to the permission request".into());
        }
        self.transcript.turn()?;
        Wait::listed(listed)?.text(self.drawn_at)
    }

    /// Whether a line under a listed message counts or is still to show, for which this needs a frame every second. The
    /// lines under rows of the conversation are the row clocks' ([`Clocks`]).
    fn listed_waits_change(&self) -> bool {
        self.waits_show()
            && !self.transcript.root_permission_waits()
            && self.transcript.turn().is_some()
            && self
                .transcript
                .listed()
                .filter_map(Wait::listed)
                .any(|wait| wait.changes(self.drawn_at))
    }

    /// The line under a prompt of the conversation that says what it waits for. It stands outside the prompt's tint and
    /// outside what a press selects, since it is the app's status and no part of the message (R-NZ6AQ). A plain label:
    /// it can be read on demand, and nothing announces it as it counts (R-R6TZG).
    fn wait_line(&self, row: &Row, words: String) -> gpui::Div {
        div()
            .flex()
            .w_full()
            .px(px(PANE_PADDING))
            .pt(px(5.))
            .text_color(tone_color(Tone::Dim))
            .child(div().flex_none().w(self.gutter()))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(HostSentence::new(row_id(PICKUP_ID, row)).text(words)),
            )
    }

    /// Use the same deadline whether the host still lists the prompt or
    /// has already removed it for dispatch.
    fn slow_take_back(&self, entry: &super::outbox::Entry<Message>) -> bool {
        self.is_live()
            && entry
                .taking_back_since()
                .is_some_and(|at| self.drawn_since(at) >= TAKE_BACK_AFTER)
    }

    /// Keep the original prompt and status together, even for a recording whose
    /// duration has to share one measured line with the status. The explanation
    /// can wrap below it within the same row and has its own accessible name.
    fn waiting_status(
        &self,
        id: &str,
        entry: Option<&super::outbox::Entry<Message>>,
        waiting: Option<String>,
        prompt: AnyElement,
    ) -> AnyElement {
        let taking_back = entry.is_some_and(|entry| self.slow_take_back(entry));
        if waiting.is_none() && !taking_back {
            return prompt;
        }
        div()
            .w_full()
            .child(prompt)
            .when_some(waiting, |row, words| {
                row.child(
                    HostSentence::new(ElementId::Name(format!("direct-agent-wait-{id}").into()))
                        .text(words),
                )
            })
            .when(taking_back, |row| {
                row.child(
                    HostSentence::new(ElementId::Name(format!("direct-agent-return-{id}").into()))
                        .text("Taking it back…"),
                )
            })
            .into_any_element()
    }

    /// The rows after the transcript's own: the steers the agent accepted, which reach the conversation first, the
    /// prompts the supervisor holds, then those on their way.
    /// The warnings (an unsent prompt, a refused submission or command, attachment refusals and the clear's notes)
    /// stay by the editor instead, where scrolling the transcript cannot take them away ([`Self::prompt_warnings`]).
    fn local_rows(&self) -> Vec<AnyElement> {
        let dim = tone_color(Tone::Dim);
        let mut rows = Vec::new();
        let outbox = self.outbox.borrow();
        for listed in self.transcript.listed() {
            let entry = outbox
                .entries
                .iter()
                .find(|entry| entry.id == listed.prompt_id);
            let (prefix, suffix) = if listed.accepted() {
                (ACCEPTED_ID, "")
            } else {
                (HELD_ID, HELD_SUFFIX)
            };
            rows.push(
                self.line(
                    "◌",
                    false,
                    dim,
                    // The supervisor lists a held prompt's attachments by host path alone, so a prompt of
                    // attachments alone is named after its file's last part, as a chip taken back would be.
                    self.waiting_status(
                        &listed.prompt_id,
                        entry,
                        self.listed_wait(listed),
                        self.waiting_prompt(
                            ElementId::Name(format!("{prefix}-{}", listed.prompt_id).into()),
                            suffix,
                            &listed.text,
                            &listed.attachments,
                            &listed.recordings,
                            listed
                                .attachments
                                .iter()
                                .map(|path| HostText::from_host(chip_name(path))),
                        ),
                    ),
                    None,
                )
                .into_any_element(),
            );
        }
        for entry in &outbox.entries {
            let in_flight = &entry.payload;
            // Dispatch can remove the row before the echo (R-6A50T).
            // Keep the request identifiable without giving Escape a new
            // target or counting the message as queued.
            let (glyph, prefix, suffix) = if entry.sending() {
                (Mark::Prompt.glyph(), SENDING_ID, "  sending…")
            } else if self.slow_take_back(entry)
                && !self
                    .transcript
                    .held()
                    .iter()
                    .any(|held| held.prompt_id == entry.id)
            {
                ("◌", "direct-agent-dispatched", "")
            } else {
                continue;
            };
            rows.push(
                self.line(
                    glyph,
                    false,
                    dim,
                    self.waiting_status(
                        &entry.id,
                        Some(entry),
                        None,
                        self.waiting_prompt(
                            ElementId::Name(format!("{prefix}-{}", entry.id).into()),
                            suffix,
                            &in_flight.text,
                            &in_flight.attachments,
                            &in_flight.recordings,
                            in_flight.names.iter().cloned(),
                        ),
                    ),
                    None,
                )
                .into_any_element(),
            );
        }
        rows
    }

    /// One note for the submissions still to account for. Count afresh so a
    /// Restart can resolve any subset of them without leaving a stale count.
    fn recovery_note(&self, closed: bool, window: &Window, cx: &App) -> Option<RecoveryNote> {
        let outbox = self.outbox.borrow();
        let entries = outbox.entries.iter().filter_map(|e| {
            Some((
                e.returned()?,
                &e.payload,
                e.payload.place?,
                e.steer_turn.is_some(),
            ))
        });
        let lead = entries
            .clone()
            .find(|(_, _, place, _)| *place == Place::Editor)
            .or_else(|| {
                entries
                    .clone()
                    .find(|(_, _, place, _)| *place == Place::History)
            });
        // A skipped conversation changes the explanation, not the delivery status. Group
        // these with other unsent prompts so a mixed count still says they never went out.
        let delivery = |why| match why {
            HandedBack::SkippedConversation => HandedBack::CutOff,
            other => other,
        };
        let mut skipped = 0;
        let mut counts = Counts::default();
        let mut recallable = 0;
        for (why, message, place, _) in entries {
            // The editor's lead may still be visible after an edit. Only
            // the other payloads compete for a place in history, including
            // those represented by a count instead of a quote.
            recallable += usize::from(
                place != Place::Editor
                    && drafts::recallable_prompt(&message.text, !message.attachments.is_empty()),
            );
            skipped += usize::from(why == HandedBack::SkippedConversation);
            if !lead.is_some_and(|(_, named, _, _)| std::ptr::eq(named, message)) {
                counts.add(delivery(why), message.attachments.len());
            }
        }
        let skipped = match skipped {
            0 => None,
            1 => Some(
                HostSentence::new(SKIPPED_ID)
                    .text("1 prompt wasn't sent because the conversation changed again."),
            ),
            n => Some(HostSentence::new(SKIPPED_ID).text(format!(
                "{n} prompts weren't sent because the conversation changed again."
            ))),
        };
        let mut sentence = HostSentence::new(NOTE_ID);
        if closed {
            let missing: usize = self
                .missing_attachments()
                .map(|entry| entry.attachments.len() + usize::from(entry.missing_files))
                .sum();
            if missing > 0 {
                sentence = sentence.text(format!(
                    "Missing from prompt history: {}.",
                    files_text(missing)
                ));
                if lead.is_none() && counts.count == 0 {
                    return Some(RecoveryNote {
                        skipped,
                        sentence,
                        quoted: false,
                    });
                }
                sentence = sentence.text(" ");
            }
        }
        let hint = if recallable == 0 || closed || self.dock_open() {
            HistoryHint::Hidden(recallable)
        } else if self.replace_locked(cx)
            || self.slash_shown_open(window, cx).is_some()
            || self.guards_history_repeats(self.transcript.ask().is_some(), cx)
        {
            HistoryHint::Location(recallable)
        } else {
            HistoryHint::Browse(recallable)
        };
        let Some((why, message, place, steer)) = lead else {
            return (counts.count > 0).then(|| RecoveryNote {
                skipped,
                sentence: sentence.text(others_unsent_text(counts, closed, hint)),
                quoted: false,
            });
        };
        if place == Place::Editor {
            let text = match why {
                HandedBack::Retracted if counts.count == 0 => return None,
                HandedBack::Retracted => RETRACTED_TEXT,
                HandedBack::Refused if steer => {
                    "This message couldn't join the turn. It's back in the editor."
                }
                HandedBack::Refused => REFUSED_TEXT,
                HandedBack::CutOff => UNSENT_TEXT,
                HandedBack::SkippedConversation => "This prompt is back in the editor.",
                HandedBack::Possible => unreachable!("possible delivery stays in history"),
            };
            let sentence = sentence.text(text);
            return Some(RecoveryNote {
                skipped,
                sentence: if counts.count == 0 {
                    sentence
                } else {
                    sentence.text(more_unsent_text(delivery(why), counts, hint))
                },
                quoted: false,
            });
        }
        let prompt = message.handed();
        let words = before_quote(why, steer, &prompt, counts, closed, hint);
        Some(RecoveryNote {
            skipped,
            sentence: named_prompt(sentence.text(words), &prompt),
            quoted: true,
        })
    }

    /// Give the outcome before any host text. Only the first two lines are
    /// visible, while the accessible name includes the entire escaped refusal.
    fn action_note(&self) -> Option<HostSentence> {
        if self.retired || self.awaiting_snapshot || self.catch_up.is_some() {
            return None;
        }
        let actions = self.actions.borrow();
        let mut words = Vec::<String>::new();
        let mut queued = 0;
        let mut sent = 0;
        let mut sent_with_stop = false;
        let mut clear_refused = false;
        let mut refused = false;
        let mut details = Vec::new();
        const STOP: &str = "The stop may not have gone through.";
        for action in actions.shown() {
            let line = match action {
                Action::Turn(_)
                | Action::CompactStop(_)
                | Action::Request(_)
                | Action::Pending(_)
                | Action::Prompt { .. } => STOP,
                Action::Setting { category, .. } => match category {
                    ConfigCategory::Model => "The model change may not have gone through.",
                    ConfigCategory::Effort => "The effort change may not have gone through.",
                    ConfigCategory::Other => "The setting change may not have gone through.",
                },
                Action::Permission { .. } => {
                    "The permission change may not have gone through. Check Permissions."
                }
                Action::Clear { .. } => "/clear may not have gone through.",
                Action::Queued { label, .. } => {
                    details.push(("Queued: ", label.clone()));
                    queued += 1;
                    continue;
                }
                Action::Sent(label) => {
                    details.push(("Sent: ", label.clone()));
                    sent += 1;
                    continue;
                }
                Action::SentWithStop(_, label) => {
                    details.push(("Sent: ", label.clone()));
                    sent += 1;
                    sent_with_stop = true;
                    STOP
                }
                Action::ClearRefused(text) => {
                    details.push(("/clear: ", PromptLabel::Host(text.clone())));
                    clear_refused = true;
                    continue;
                }
                Action::Refused(text) => {
                    details.push(("Reason: ", PromptLabel::Host(text.clone())));
                    refused = true;
                    continue;
                }
            };
            if !words.iter().any(|word| word == line) {
                words.push(line.to_owned());
            }
        }
        if sent > 0 {
            words.insert(
                0,
                match sent {
                    1 if sent_with_stop => "The message went to the agent.".into(),
                    1 => "The message already went to the agent.".into(),
                    _ => format!("{sent} messages already went to the agent."),
                },
            );
        }
        if queued > 0 {
            words.insert(
                0,
                if queued == 1 {
                    "The message is still queued.".into()
                } else {
                    format!("{queued} messages are still queued.")
                },
            );
        }
        if clear_refused {
            words.push("/clear was refused.".into());
        }
        if refused {
            words.push("An action was refused.".into());
        }
        if words.is_empty() {
            return None;
        }
        // A colon ties a quote to the last outcome. Keep explicit labels
        // when that would tie a message to a stop or mix up two outcomes.
        let direct = if queued + sent == 0 {
            clear_refused != refused
        } else {
            words.len() == 1
        };
        details.retain(|(_, label)| !matches!(label, PromptLabel::Attachments(0)));
        let lead = words.join(" ");
        let mut sentence = HostSentence::new(ACTION_NOTE_ID);
        if details.is_empty() {
            return Some(sentence.text(lead));
        }
        sentence = if direct {
            sentence.text(format!("{}:", lead.trim_end_matches('.')))
        } else {
            sentence.text(lead)
        };
        let mut separator = " ";
        for (tag, detail) in details {
            sentence = sentence.text(separator);
            if !direct {
                sentence = sentence.text(tag);
            }
            sentence = detail.append(sentence);
            separator = " · ";
        }
        Some(sentence)
    }

    /// A truncated list can lack the message even when the host still knows its paths.
    /// Without the message, don't offer to send those files on their own. Keep each name
    /// escaped separately and count only the paths that neither side can supply.
    fn missing_files(&self) -> Option<HostSentence> {
        let mut names = Vec::new();
        let mut unnamed = 0;
        for entry in self.missing_attachments() {
            names.extend(entry.attachments.iter());
            unnamed += usize::from(entry.missing_files);
        }
        let count = names.len() + unnamed;
        if count == 0 {
            return None;
        }
        let line = HostSentence::new(MISSING_FILES_ID);
        if names.is_empty() {
            return Some(line.text(format!(
                "Re-attach {unnamed} missing {}.",
                if unnamed == 1 { "file" } else { "files" }
            )));
        }
        let mut line = line.text(if count == 1 {
            "Re-attach the missing file "
        } else {
            "Re-attach the missing files "
        });
        for (index, path) in names.iter().enumerate() {
            if index > 0 {
                line = line.text(", ");
            }
            line = line.host(&HostText::from_host(chip_name(path)));
        }
        if unnamed > 0 {
            if names.len() > 1 {
                line = line.text(",");
            }
            line = line.text(format!(" and {unnamed} more"));
        }
        Some(line.text("."))
    }

    /// No warning can replace another or scroll away with the transcript (R-1S9PD, R-A70GF): the result of a manual
    /// compaction, the note about a prompt that may not have gone, its file reminder, the action note, the warning
    /// about a stop pressed while disconnected, the editor's refusal of a submission or command, an attachment refusal
    /// and a paste that came too late each get a row of their own, in that order above the editor.
    /// A quoted prompt or typed value can fill the pane, so limit those previews to two wrapped lines
    /// while keeping the whole line that names the prompt
    /// ([`with_prompt`]) in the sentence's escaped accessible name. What a note says beside the quote comes before it, so
    /// a long quote can't push it past the cut ([`before_quote`]). The reminder shows every missing file
    /// name while the pane has room. Many names could push out the editor or a request, so it is the first to give up
    /// height, down to one line that scrolls. A request or a form takes it by shrinking the row. The transcript would
    /// give up its last line first, so beside it the row is held to a measured height ([`Self::fit_names`]). It stays a
    /// scroll stop either way, so wrapping never moves the Tab order (R-7Q1B1).
    fn prompt_warnings(&self, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
        // Beside a permission request, the extra two-line note can push
        // the key hint into the first warning at maximum zoom. Tighten
        // the spacing across the notices without shrinking their type.
        let action = self.action_note();
        let compact = action.is_some() && !self.use_padding();
        let warning = |id: &'static str, sentence| {
            self.line(
                Mark::Notice.glyph(),
                false,
                tone_color(Tone::Warning),
                sentence,
                None,
            )
            .id(id)
            .debug_selector(|| id.into())
            .flex_none()
            // These pinned notices use the compact controls' type. They keep the transcript's gutter, but
            // growing both with terminal text would crowd out the editor at the narrowest width (R-7V91N).
            .text_size(theme::metrics::TEXT_MD)
            .line_height(px(if compact { 14. } else { 17. }))
            .px(px(PANE_PADDING))
        };
        let mut rows = Vec::new();
        let closed = self.closed().is_some();
        if let Some(sentence) = self.compact_note() {
            rows.push(
                warning("direct-agent-compact-row", sentence)
                    .line_clamp(2)
                    .text_ellipsis()
                    .into_any_element(),
            );
        }
        if let Some(note) = self.recovery_note(closed, window, cx) {
            if let Some(reason) = note.skipped {
                rows.push(warning(SKIPPED_ROW_ID, reason).into_any_element());
            }
            rows.push(
                warning(NOTE_ROW_ID, note.sentence)
                    .when(note.quoted, |row| row.line_clamp(2).text_ellipsis())
                    .into_any_element(),
            );
        }
        if !closed && let Some(reminder) = self.missing_files() {
            // Keep the thumb outside the scrolling text. The permission bar and an open form shrink by the default
            // factor of 1 beside this row. A far larger one here takes the whole deficit from the reminder before
            // either of them loses a line.
            let line = px(if compact { 14. } else { 17. });
            let beside_reply = self.transcript.ask().is_none() && !self.dock_open();
            let row = div()
                .id(MISSING_FILES_ROW_ID)
                .debug_selector(|| MISSING_FILES_ROW_ID.into())
                .relative()
                .flex()
                .flex_col()
                .flex_shrink(1e12)
                .min_h(line)
                .when(beside_reply, |row| row.max_h(self.names_room.max(line)))
                .child(
                    div()
                        .id("direct-agent-missing-files-scroller")
                        .min_h_0()
                        .overflow_y_scroll()
                        .track_scroll(&self.missing_scroll)
                        .child(warning("direct-agent-missing-files-line", reminder)),
                )
                .child(crate::components::overflow_cue(
                    &self.missing_scroll,
                    theme::DARK.fg_dim,
                ));
            let row = if self.inert {
                row
            } else {
                scroll_stop(
                    row,
                    &MISSING_FILES_ROW_ID.into(),
                    &self.missing_scroll,
                    Role::Region,
                    "Missing attachments".into(),
                    Ring {
                        ink: Some(theme::DARK.accent),
                        ..Ring::default()
                    },
                    window,
                    cx,
                )
            };
            rows.push(row.into_any_element());
        }
        if let Some(sentence) = action {
            rows.push(
                warning(ACTION_NOTE_ROW_ID, sentence)
                    .line_clamp(2)
                    .text_ellipsis()
                    .into_any_element(),
            );
        }
        if let Some(key) = self.offline_warning {
            let text = match key {
                StopKey::Escape => "Escape didn't stop the agent. The session was disconnected.",
                StopKey::CtrlC => "Ctrl+C didn't stop the agent. The session was disconnected.",
            };
            rows.push(
                warning(
                    "offline-stop-row",
                    HostSentence::new("offline-stop")
                        .text(text)
                        .announced(gpui::accesskit::Live::Polite),
                )
                .into_any_element(),
            );
        }
        // Replace locks the editor. Keep the draft's advice for when the
        // keys it offers work again, without hiding other refusals.
        if let Some(note) = self.voice_note
            && !self.replace_locked(cx)
        {
            rows.push(
                warning(VOICE_NOTE_ROW_ID, note.sentence(self))
                    .line_clamp(2)
                    .text_ellipsis()
                    .into_any_element(),
            );
        }
        if let Some(refusal) = &self.refusal {
            rows.push(
                warning(REFUSAL_ROW_ID, refusal.sentence(self.agent))
                    .line_clamp(2)
                    .text_ellipsis()
                    .into_any_element(),
            );
        }
        let attachment_words = match &self.attachment_refusal {
            Some(AttachmentRefusal::ReadOnlyPaste) => {
                Some("Nothing attached. The prompt box was read-only when you pasted.".into())
            }
            Some(AttachmentRefusal::Replacing) => Some("Can't attach files during Replace.".into()),
            Some(AttachmentRefusal::Closed) => self
                .closed()
                .map(|reason| SharedString::from(reason.attachment_refusal())),
            Some(AttachmentRefusal::Limit(words)) => Some(words.clone().into()),
            None => None,
        };
        if let Some(words) = attachment_words {
            let note = HostSentence::new(ATTACHMENT_NOTE_ID).text(words);
            rows.push(warning(ATTACHMENT_NOTE_ROW_ID, note).into_any_element());
        }
        if self.late_paste {
            let note = HostSentence::new(LATE_PASTE_ID).text(LATE_PASTE_TEXT);
            rows.push(warning(LATE_PASTE_ROW_ID, note).into_any_element());
        }
        rows
    }

    /// Keep the thumb visible briefly even if the pointer has left the pane.
    fn hold_scrollbar(&mut self, cx: &mut Context<Self>) {
        let view = cx.weak_entity();
        self.scrollbar_hold = Some(ticker::after(SCROLLBAR_HOLD, cx, move |cx| {
            let _ = view.update(cx, |view, cx| {
                view.scrollbar_hold = None;
                cx.notify();
            });
        }));
    }

    /// During a drag the bar itself keeps the thumb visible even outside the pane.
    pub(super) fn scrollbar_shown(&self) -> bool {
        self.pointer_over || self.scrollbar_hold.is_some()
    }

    /// Measure history in pixels so wrapped rows and expanded drawers share one track.
    /// Only an actual offset change can resume following. Grabbing the thumb at the bottom
    /// must leave a reader inspecting an open drawer there (R-Q76YA).
    fn history_bar(&self, cx: &Context<Self>) -> AnyElement {
        let view = cx.weak_entity();
        let bar = Scrollbar::vertical_pixels(
            "direct-agent-scrollbar",
            "Transcript history",
            HoverHelp::tooltip("Drag to scroll back through the conversation"),
            Role::ScrollBar,
            &self.scroll,
            tone_color(Tone::Plain),
        )
        .shown(self.scrollbar_shown())
        .on_scroll(move |event, _, cx| {
            let _ = view.update(cx, |view, cx| {
                if view.inert || !view.links.is_drawn() {
                    return;
                }
                if let ScrollbarEvent::Scroll(top) = event {
                    view.scroll
                        .set_offset(point(px(0.), -px(top).min(view.scroll.max_offset().y)));
                }
                view.hold_scrollbar(cx);
                cx.notify();
            });
        });
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .right_0()
            .w(px(PANE_PADDING))
            .child(bar)
            .into_any_element()
    }

    /// Decide whether to follow the newest rows and count the rows appended since the reader last saw the bottom.
    /// Otherwise return a surviving visible row to anchor the next layout. A snapshot replaces the old positions,
    /// so even a first ready snapshot hiding notices leaves the offset alone (R-Q76YA).
    ///
    /// An inner drawer can shrink back to the bottom. Keep the enclosing
    /// group's reading position until inspection ends (R-Q76YA).
    ///
    /// While following it scrolls to the bottom on every frame, not only when rows were added: a reply streaming into
    /// its last row grows that row by wrapping, which adds no row, and would otherwise slide below the view.
    fn follow_tail(&mut self, rows: usize, cx: &mut Context<Self>) -> Tail {
        // Compared as plain numbers: GPUI orders `Pixels` totally, which puts -0 below +0, and its clamp leaves -0 at
        // the top of a transcript that cannot scroll, so a +0 there would read as a scroll up of nothing.
        //
        // GPUI's wheel handler moves the offset unclamped and clamps it only at the next layout, so an upward wheel
        // over a transcript shorter than the pane leaves a positive offset here though nothing moved. Clamped, it is
        // the top, where the last frame left it.
        let offset = f32::from(self.scroll.offset().y).min(0.);
        let last = f32::from(self.drawn_offset.get());
        let bottom = -f32::from(self.scroll.max_offset().y);
        if offset != last && !self.inert {
            self.hold_scrollbar(cx);
        }
        // The offset is negative and grows toward zero as the user scrolls up.
        if offset > last {
            self.following = false;
        } else if offset < last && offset - bottom <= FOLLOW_SLACK {
            self.following = true;
            self.transcript.stop_inspecting();
        } else if offset <= bottom && !self.transcript.inspecting() {
            // Exactly at the bottom, with no slack: a fold or a resize clamped the reader there, or a scroll down
            // found them already there. They see the newest row, so the next one must not slide in below them.
            self.following = true;
        }
        if std::mem::take(&mut self.jump) {
            self.following = true;
            self.transcript.stop_inspecting();
        }
        let tailing = self.following && !self.selection.is_some_and(|s| s.dragging);
        let anchor = self.cache.as_ref().and_then(|cache| {
            let previous = self.transcript.mark_drawn(cache.positions.clone());
            if tailing {
                return None;
            }
            // A row behind a pinned heading isn't the one being read.
            let covered = self.tables.shown.readable_from();
            let top = self.geometry.first_below(covered - self.scroll.offset().y);
            let (old, row, stands_in) = if previous.same(&cache.positions) {
                // The rows are the same ones, but their heights can still change, as lines wrap with the pane. What
                // the frame holds still is also what it draws around ([`Self::reach`]).
                (top, top, false)
            } else {
                let place = previous.survivor(&cache.positions, top)?;
                (place.old, place.new, place.stands_in)
            };
            let table = cache.tables.iter().find(|table| table.rows.contains(&row));
            let mut top = self.geometry.top(old)?;
            if stands_in {
                // Not above the view, where most of the row it replaces may have been.
                top = top.max(covered - self.scroll.offset().y);
            }
            Some(ReaderAnchor {
                row,
                top,
                // What the last frame says about headings holds only for where it was scrolled to. If the user has
                // scrolled since, a heading may have been reached that way, and that must not move anything.
                //
                // The end of a table pushing its heading out is left alone too. The row found there can be the table's
                // last one although it is out of sight, because the offset can have a fraction of a pixel and what is
                // drawn is on whole ones.
                heading: table
                    .filter(|table| offset == last && row > table.rows.start)
                    .and_then(|table| Some((table.rows.start, self.tables.shown.heading_room()?))),
            })
        });
        if tailing {
            tally::count(Stage::ScrollsSet, 1);
            self.scroll.scroll_to_bottom();
            self.seen_end = self.appended(rows);
        }
        let new_lines = self.unread(rows);
        // Not following at the bottom means that the user is reading work there.
        let in_sight = !self.following && offset <= bottom && new_lines > 0;
        Tail {
            tailing,
            new_lines: if in_sight { 0 } else { new_lines },
            anchor,
            unsettled: in_sight.then(|| self.appended(rows)),
        }
    }

    /// The rows this frame has to draw, given what of the reader's it holds in place.
    ///
    /// Assistive technology reads what is out of view too, and in GPUI only what is drawn can be read (R-PW8TS,
    /// R-R6TZG). So every row is drawn from the frame on in which some connects, which GPUI draws the window for.
    fn reach(&self, tailing: bool, anchor: Option<&ReaderAnchor>, window: &Window) -> Reach {
        let whole = match self.rendering {
            Rendering::InReach => window.driver_enabled(),
            Rendering::Whole => true,
            Rendering::InReachForDriver => false,
        };
        let look = match anchor {
            _ if whole || window.is_a11y_active() => Look::All,
            _ if tailing => Look::End,
            // GPUI takes back a scroll beyond the top.
            Some(anchor) => Look::Row {
                row: anchor.row,
                at: anchor.top + self.scroll.offset().y.min(px(0.)),
            },
            // A new snapshot can drop the held row. Until layout finds a replacement,
            // keep the rows under the pointer even if the old geometry ended above them.
            None if self.selection.is_some_and(|s| s.dragging) => Look::All,
            // Among the prompts that wait below the transcript, with nothing of it in view that isn't behind a table's
            // heading. [`Self::follow_tail`] finds no row to hold still there, as it doesn't look behind one either.
            None if self
                .geometry
                .end_above(self.tables.shown.readable_from() - self.scroll.offset().y) =>
            {
                Look::End
            }
            None => Look::All,
        };
        // The transcript's own height may not be what it was in the last frame, but it stays within the window's.
        let view = self.scroll.bounds().size.height;
        self.geometry
            .reach(look, view, window.viewport_size().height)
    }

    /// The pill's count: the rows appended since the reader last saw the bottom, given that the model lays out as
    /// `rows` rows now. Only this count stops at zero, never [`DirectAgentView::appended`] or the mark it is compared
    /// with. A snapshot carries this count across its rebuild, so it carries no shortfall below zero either.
    fn unread(&self, rows: usize) -> usize {
        (self.appended(rows) - self.seen_end).max(0).cast_unsigned()
    }

    /// How many rows the model has appended, given that it lays out as `rows` rows now: every one of them is still
    /// here, among the rows its trims dropped, or folded away since. The transcript size limit notice is none
    /// of them, and neither is a row a fold opened. Counted since the model was made, rebuilds included, so it means
    /// something only against [`DirectAgentView::seen_end`], which a rebuild rebases.
    ///
    /// It can be negative and is not clamped: the fold count survives a rebuild (R-Q76YA), so drawers opened in
    /// history a shorter snapshot then replaced leave more fold rows than rows. Clamped at zero, the rows arriving
    /// after went uncounted until they made up that shortfall.
    fn appended(&self, rows: usize) -> isize {
        let trimmed = self.transcript.trimmed_rows();
        let marker = self.transcript.earlier_omitted();
        (trimmed + rows).cast_signed() - isize::from(marker) - self.transcript.fold_rows()
    }
}

/// The host may rename the upload. Use its final name even before the supervisor echoes the prompt.
fn recording_label(sentence: HostSentence, path: &str, duration_ms: u64) -> HostSentence {
    let duration = crate::components::elapsed_clock(Duration::from_millis(duration_ms));
    sentence
        .text("Voice prompt · ")
        .host(&HostText::from_host(chip_name(path)))
        .text(format!(" · {duration}"))
}

/// End `sentence` with what names a prompt in a note or in its one-row queue or `sending…` entry: the first line of its
/// text that holds more than whitespace, or, when no line does (a prompt of attachments alone, or of blank lines and
/// attachments), its one attachment's name or how many attachments it has (`2 attachments`). The first line alone
/// named nothing for a prompt of attachments alone or one starting with a blank line, and its note ended blank after
/// the colon or the dash, though R-A70GF and R-ATSYP want the prompt named. The line and an attachment's name are host
/// text and go in as host parts, escaped and isolated (R-67S0N, R-07RYQ); the count is the app's own words. A prompt
/// with neither, which Enter never sends, adds nothing.
///
/// `names` are the attachments' names as their chips showed them, in order. They are read only when the text names
/// nothing, and then only their count and the first, so a caller that knows attachments by host path alone can name
/// them lazily.
pub(crate) fn with_prompt(
    sentence: HostSentence,
    text: &str,
    names: impl ExactSizeIterator<Item = HostText>,
) -> HostSentence {
    prompt_label(text, names).append(sentence)
}

/// Choose the same name whether the row shows now or a later reconnect
/// reports its fate after the outbox has released the full prompt.
fn prompt_label(text: &str, mut names: impl ExactSizeIterator<Item = HostText>) -> PromptLabel {
    if let Some(line) = super::transcript::first_prompt_line(text) {
        return PromptLabel::Host(HostText::from_host(line));
    }
    if names.len() == 1
        && let Some(name) = names.next()
    {
        return PromptLabel::Host(name);
    }
    PromptLabel::Attachments(names.len())
}

impl PromptLabel {
    /// Isolate and escape the host's words once. The count is our own.
    fn append(&self, sentence: HostSentence) -> HostSentence {
        match self {
            Self::Host(text) => sentence.host(text),
            Self::Attachments(0) => sentence,
            Self::Attachments(count) => sentence.text(format!("{count} attachments")),
        }
    }
}

/// [`with_prompt`] for a prompt handed back or dropped ([`Handed`]), named by the names its chips showed.
fn named_prompt(sentence: HostSentence, (text, attachments): &Handed) -> HostSentence {
    with_prompt(
        sentence,
        text,
        attachments.iter().map(|(name, _)| name.clone()),
    )
}

/// The name a chip shows for an attachment handed back to the editor that this view knows by host path alone (a
/// prompt as the supervisor's queue lists it, taken back): its host path's last part. A prompt's attachments are host
/// paths alone (`SendPrompt.attachments`). The host names an upload's file after the file the user offered (or a name
/// made for a pasted image or text), made shell-safe and given a free name (R-YWXPG), so this is recognizably,
/// though not always exactly, the name the chip had when the prompt was sent; a prompt this view sent keeps the
/// exact names ([`Message::names`]). A path with no last part shows whole.
fn chip_name(path: &str) -> String {
    std::path::Path::new(path).file_name().map_or_else(
        || path.to_owned(),
        |name| name.to_string_lossy().into_owned(),
    )
}

impl Render for DirectAgentView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        render_count::record("direct-agent", cx);
        tally::begin_pass();
        let was_hidden = self.hidden;
        self.hidden = false;
        self.sync_settings_menu(window, cx);
        if self.focus_in.is_none() {
            self.focus_in = Some(cx.on_focus(&self.focus, window, Self::forward_focus));
        }
        if self.activation.is_none() {
            // Going inactive must disarm the ask bar at once rather than at the next draw. A window behind others may
            // draw nothing until it is back, and that draw would find the bar or form uncovered and its old guard spent.
            self.activation = Some(cx.observe_window_activation(window, |view, window, cx| {
                if !ticker::is_active(window, cx) {
                    view.disarm_guards();
                    // The end of a drag can go to the window that has focus now, and tables hold their columns still
                    // until they hear of it.
                    view.cancel_gesture(cx);
                    view.tables.let_go();
                }
                cx.notify();
            }));
        }
        // A retired view never draws current state again, so give it no clock at all. Even reply ages would go stale
        // with nothing left to refresh them. A view whose stream merely stopped keeps its clock for those ages and
        // drops only the running counts ([`Self::running_for`]).
        self.drawn_at = if self.retired {
            UNIX_EPOCH
        } else {
            ticker::wall_now(cx)
        };
        self.drawn_instant = Some(cx.background_executor().now());
        self.ensure_composer(window, cx);
        // Until this draw a finished file goes to the kept draft (or the previous editor). Read that draft
        // first, then take over and subscribe in the same update. Each chip reaches this editor once (R-1S9PD).
        if !self.retired && self.upload_subscription.is_none() {
            let id = cx.entity_id();
            self.attachments
                .update(cx, |queue, cx| queue.attach_view(id, cx));
            self.upload_subscription = Some(cx.subscribe_in(
                &self.attachments,
                window,
                |view, _, uploaded, window, cx| {
                    view.uploaded(uploaded, window, cx);
                },
            ));
            self.update_upload_visibility(cx);
        } else if was_hidden {
            self.update_upload_visibility(cx);
        }
        // Whether a form has the editor's place decides what the rest of this frame draws.
        self.follow_dock(window, cx);
        let composer = self.composer(window, cx);
        let held = self.held(cx);
        let status = self.status_line();
        let banner = status.filter(|_| held != Hold::Everything).map(|line| {
            let view = cx.weak_entity();
            div()
                .debug_selector(|| chrome::STATUS_BANNER_ID.into())
                .child(chrome::status_banner(line, !self.inert, move |cx| {
                    let _ = view.update(cx, |view, cx| view.reconnect(cx));
                }))
        });
        let card =
            self.reconnecting() && !self.inert && !self.recovery_held && held == Hold::Nothing;
        let activity = self.activity_state();
        let naming_unanswered = matches!(
            activity.status,
            ActivityStatus::Unconfirmed | ActivityStatus::Opening(_)
        );
        // The card and the line never move together: the card shows only while the stream is down, and the line moves
        // only while it is live. Hold each handle for exactly as long as what it moves is drawn, because each of its
        // steps redraws the whole pane, the transcript included.
        let active = ticker::is_active(window, cx);
        let card = self.recovery.as_ref().filter(|_| card);
        if card.is_some() {
            self.links.covered(cx);
        }
        let spins = card.is_some_and(|recovery| !recovery.lasting_refusal()) && active;
        if spins != self.spinner.is_some() {
            self.spinner = spins.then(|| Spinner::start(window, cx));
        }
        let moves = activity.moves && !self.inert && active;
        if moves != self.dots.is_some() {
            self.dots = moves.then(|| ticker::pulse(window, cx));
        }
        self.reconnect_busy = chrome::busy_deadline(card, cx);
        let card = card.map(|recovery| {
            let step = self.spinner.as_ref().map_or(0, |spinner| spinner.step(cx));
            let view = cx.weak_entity();
            chrome::reconnect_card(
                step,
                recovery,
                &self.card_scroll,
                move |cx| {
                    let _ = view.update(cx, |view, cx| view.reconnect_now(cx));
                },
                // A file dropped on the card is offered as one dropped anywhere else on the surface is, and refused
                // visibly while the surface cannot send.
                {
                    let view = cx.weak_entity();
                    move |paths, _, cx| {
                        let _ = view.update(cx, |view, cx| view.dropped(paths, cx));
                    }
                },
                cx,
            )
        });
        self.refresh_rows();
        let zone = local_time::zone(cx);
        let wait = self
            .transcript
            .ask()
            .and_then(|ask| ask.requested_at_ms)
            .and_then(|ms| self.running_for(ms));
        let (pins, pin_room, child_clock) = self.pinned_subagents(window, cx);
        let mut cadence = (activity.counts()
            || wait.is_some()
            || child_clock
            || self.line_waits_on_the_clock()
            || self.listed_waits_change())
        .then_some(Cadence::Seconds);
        // As `Transcript::counted_rows` counts them.
        let row_count = self
            .cache
            .as_ref()
            .map_or(0, |cache| cache.rows.len() - usize::from(cache.pending));
        let Tail {
            tailing,
            new_lines,
            anchor,
            unsettled,
        } = self.follow_tail(row_count, cx);
        let experimental = self.experimental.then(|| {
            self.line(
                Mark::Notice.glyph(),
                false,
                tone_color(Tone::Dim),
                HostSentence::new("direct-agent-experimental").text(EXPERIMENTAL_NOTICE),
                None,
            )
            .px(px(PANE_PADDING))
            // The first thing in the pane, so keep it off the pane's edge.
            .pt(px(6.))
            .text_size(self.secondary_size())
        });
        let grids = self.table_grids(window, cx);
        let moment = self.moment();
        if let Some(cache) = &mut self.cache {
            let changed = cache.clocks.follow(moment);
            self.geometry
                .begin(window, self.metrics, &grids, &cache.clocks, &changed);
            cadence = cadence.max(cache.clocks.cadence());
        }
        let reach = self.reach(tailing, anchor.as_ref(), window);
        let mut rows: Vec<AnyElement> = Vec::new();
        self.painted_text.get_mut().clear();
        let mut row_links = BTreeMap::new();
        if let Some(cache) = &self.cache {
            let mut next = 0;
            // Each table with the rows before it, and at last the rows after them all.
            for table in grids.iter().enumerate().map(Some).chain([None]) {
                let until = table.map_or(cache.rows.len(), |(_, grid)| grid.rows.start);
                for piece in self.geometry.run(next..until, &reach) {
                    let index = match piece {
                        Piece::Row(index) => index,
                        Piece::Gap(gap) => {
                            rows.push(gap.into_any_element());
                            continue;
                        }
                    };
                    tally::count(Stage::RowsVisited, 1);
                    let row = &cache.rows[index];
                    let timing = self.row_time(row, zone, window, cx);
                    let sentence = &cache.sentences[index];
                    let (child, links) = self.row(index, row, sentence, timing, window, cx);
                    // Part of the row's measured height, so it scrolls and goes away with the prompt.
                    let child = match cache.clocks.wait(index) {
                        Some(words) => div()
                            .w_full()
                            .child(child)
                            .child(self.wait_line(row, words))
                            .into_any_element(),
                        None => child,
                    };
                    rows.push(self.placed(index, child));
                    row_links.extend(links.map(|links| (index, (RowIdentity::of(row), links))));
                }
                if let Some(table) = table {
                    next = table.1.rows.end;
                    let timing = self.row_time(&cache.rows[until], zone, window, cx);
                    rows.push(self.table(
                        table,
                        (cache, &reach),
                        timing,
                        &mut row_links,
                        window,
                        cx,
                    ));
                }
            }
        }
        // A listening recording above the composer is a running count too (R-EF4P7). Take the
        // one-second clock for it here, so the view keeps a single handle (R-S3PJN) and lends it
        // to the recording instead of the recording starting a second one beside the age clock.
        let voice = crate::voice::overlay::for_surface(cx.entity_id(), cx).filter(|_| !self.inert);
        if voice.as_ref().is_some_and(|status| {
            matches!(
                status.phase,
                crate::voice::controller::Phase::Listening { .. }
            )
        }) {
            cadence = Some(Cadence::Seconds);
        }
        // Drop the old subscription before taking the new one (R-S3PJN). A retired view can
        // still draw behind a veil, but no more stream events will ever close its open calls.
        let cadence = cadence.filter(|_| !self.retired);
        if cadence != self.clock.as_ref().map(|(period, _)| *period) {
            self.clock = None;
            self.clock = cadence.map(|period| {
                let clock = match period {
                    Cadence::Ages => ticker::clock(cx),
                    Cadence::Seconds => ticker::every_second(cx),
                };
                (period, clock)
            });
        }
        self.links.drawn(row_links, cx);
        if let Some(cache) = &mut self.cache {
            cache.edits.unchanged_until = cache.rows.len();
            cache.edits.reworded.clear();
        }
        // Under the veil there is no hover to follow or display to place: going inert dropped the hover, and the
        // scrim keeps the pointer from finding another (see `set_inert`). These calls then only close a display and
        // withdraw a file check left from before the veil, which is why they are not skipped while inert.
        self.links.follow_hover(cx);
        let pressing = self.selection.is_some_and(|selection| selection.dragging);
        // A press that hasn't moved yet is still a click, judged by the display it began on (R-NFHM0). Keep that one
        // until the release. Only a drag that is selecting text holds displays back.
        let selecting = self
            .selection
            .is_some_and(|selection| selection.dragging && selection.moved);
        let disclosure_anchor = self.links.place_disclosure(pressing, selecting, window, cx);
        // A refused link click's explanation or the file links' status line, and under it the session's tunnel notice
        // (a failed tunnel read, open or close, R-14Z7Z), over the top of the transcript, stacked as a terminal
        // stacks them over the top of its grid so neither hides the other; they take no room. Neither is drawn under
        // the inert veil (R-CZFGC), where the notice's Dismiss would be a control nobody may use.
        // The transcript's root sets the terminal font and line height, which the explanation's raised copy, drawn
        // outside the transcript, would otherwise lose.
        let look = LineLook {
            font_family: Some(TERMINAL_FONT),
            line_height: Some(self.metrics.line_height()),
        };
        let link_message = self.links.message(look, pressing, window, cx);
        let tunnel_notice = tunnels::notice_line(&self.tunnels, window, cx);
        let link_message = (!self.inert && (link_message.is_some() || tunnel_notice.is_some()))
            .then(|| {
                div()
                    .absolute()
                    .top(px(4.))
                    .left(px(PANE_PADDING + 4.))
                    .right(px(PANE_PADDING + 4.))
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .children(link_message)
                    .children(tunnel_notice)
            });
        let local = self.local_rows();
        // Record what this frame shows a press can stop or take back, for once it is on screen.
        let keys = if self.conversation_uncovered() {
            let shown = self.stoppable_drawn(naming_unanswered);
            let keys = OfflineStop::from_frame(&shown);
            self.escape_frame.capture(shown, self.connection, window);
            if self.steers() {
                self.prompt_frame
                    .capture(self.busy_steer(), self.connection, window);
            } else {
                self.prompt_frame.clear();
            }
            keys
        } else {
            self.escape_frame.clear();
            self.prompt_frame.clear();
            OfflineStop::default()
        };
        self.note_conversation(keys, window, cx);
        // Before any snapshot the pane says it is catching up, unless a notice says why it is not. A status, as the
        // terminal's reconnecting card is, so a screen reader hears the pane is not empty but still loading (R-R6TZG).
        // It flows below the experimental notice, which wraps to several lines in a narrow pane or at a large text size.
        let connecting = (self.status_line().is_none()
            && !self.reconnecting()
            && !self.retired
            && self.transcript.items().is_empty()
            && !self.live)
            .then(|| {
                div()
                    .id(CONNECTING_ID)
                    .debug_selector(|| CONNECTING_ID.into())
                    .role(Role::Status)
                    .aria_label(CONNECTING_TEXT)
                    .p(px(PANE_PADDING * 3.))
                    .text_color(tone_color(Tone::Dim))
                    .child(CONNECTING_TEXT)
            });
        // A short conversation stands right above the prompt, with whatever room is left over above it (R-P2FZ3,
        // R-Q76YA). The spacer takes only that room: it starts from nothing and grows, and the content never shrinks,
        // so once the content overflows the spacer is gone and scroll offset zero is the first row's top. Aligning the
        // content to the end instead would put the overflow above offset zero, out of reach. The content is one block,
        // so its rows are laid out as they would be with no spacer.
        //
        // The room below the last row keeps its letters off the strip or the activity line's rule. It belongs to the
        // content, so it scrolls away with it, and a short pane gives it to a waiting request.
        let content = div()
            .flex_none()
            .w_full()
            .when(self.use_padding(), |content| content.pb(px(6.)))
            .children(experimental)
            .children(connecting)
            .children(rows)
            .children(
                local
                    .into_iter()
                    .map(|line| div().px(px(PANE_PADDING)).child(line)),
            );
        let scroller = div()
            .id(TRANSCRIPT_ID)
            .debug_selector(|| TRANSCRIPT_ID.into())
            .size_full()
            .flex()
            .flex_col()
            .overflow_y_scroll()
            // A wheel turn that moves the transcript redraws this view by itself (GPUI notifies the view that drew a
            // scrolled element), so the pill hears of a scroll back to the bottom with no listener here; the cached
            // rows keep that redraw cheap.
            .track_scroll(&self.scroll)
            // Before the layer manager closes a file display on the press, record whether the display was fully
            // visible.
            .capture_any_mouse_down(cx.listener(|view, event: &MouseDownEvent, window, cx| {
                // Neither Dismiss gets to clear a download failure or a refused link's explanation.
                // Only the upload strip needs to restore a link preview. For a session outcome
                // the root stops the press before the layer manager can close the preview.
                if focus::absorbs_click(event, cx) {
                    return;
                }
                if view.links.message_presses().absorbs(event, cx) {
                    view.links.press_absorbed();
                    return;
                }
                if event.button == MouseButton::Left {
                    view.dragged_text = false;
                    if event.first_mouse || event.click_count <= 1 {
                        view.series = None;
                    }
                }
                view.links.capture_press(event, window, cx)
            }))
            .on_mouse_move(cx.listener(|view, event: &MouseMoveEvent, _, cx| {
                if view.pointer.replace(event.position) != Some(event.position) {
                    view.tables.pans.pointer_moved();
                }
                view.links.moved(event.position, cx)
            }))
            // Typing does not count as the pointer leaving, as in a terminal. By default GPUI reports the hover as ended
            // at any key press, which would forget that Escape put an address's display away, stop looking for links
            // that move under the pointer, and lower a refused click's explanation behind the approval cards.
            .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
            .on_hover(cx.listener(|view, hovered: &bool, window, cx| {
                // The last painted frame can still receive a move after a keyboard tab switch.
                if view.hidden {
                    return;
                }
                if view.pointer_over != *hovered {
                    view.pointer_over = *hovered;
                    cx.notify();
                }
                if *hovered {
                    view.links.entered();
                } else {
                    view.links.left(window, cx);
                }
            }))
            // A drag's release may land outside the row it ended on, or outside the transcript altogether. A link press
            // is settled by the row's own release first (a row's listener runs before the transcript's); one still
            // standing here was released off every row.
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|view, event: &MouseUpEvent, _, cx| {
                    view.select_end(event.position, cx);
                    view.links.dropped();
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|view, event: &MouseUpEvent, _, cx| {
                    view.select_end(event.position, cx);
                    view.links.dropped();
                }),
            )
            .child(div().flex_1())
            .child(content);
        // An inert surface tracks no focus handle, so it holds none (see `set_inert`), and has no scroll stop either.
        // Otherwise the transcript is the component layer's scroll stop (see "Keyboard scrolling" in the module docs):
        // the stop wraps the scrolling element, and a press inside still focuses the view's handle, the innermost.
        let has_tables = !grids.is_empty();
        let transcript = div()
            .id(TRANSCRIPT_STOP_ID)
            .debug_selector(|| TRANSCRIPT_STOP_ID.into())
            .size_full()
            // This canvas must prepaint before the scroller. GPUI then clamps the corrected offset to this frame's
            // bounds and the offset recorder sees that final value, just as for a scroll to the bottom. The tables in
            // the scroller report themselves for this frame while they prepaint, so the last frame's go first.
            .child({
                let scroll = self.scroll.clone();
                let geometry = self.geometry.clone();
                let metrics = self.metrics;
                let shown = self.tables.shown.clone();
                let view = cx.weak_entity();
                canvas(
                    move |bounds, window, cx| {
                        shown.clear();
                        let room = Room::of(window, bounds.size.width, metrics);
                        // Tables ask for another frame below too, for their columns. Prose has only this.
                        if geometry.read(bounds.top(), room, window) {
                            window.defer(cx, move |_, cx| {
                                let _ = view.update(cx, |_, cx| cx.notify());
                            });
                        }
                        if let Some(anchor) = anchor
                            && let Some(top) = geometry.top(anchor.row)
                        {
                            // Move by the difference alone, so a row that stayed put can't creep by rounding.
                            let offset = scroll.offset();
                            // The scroll handle still has the last frame's bounds here.
                            let view = bounds.size.height;
                            let grown = anchor.heading.map_or(px(0.), |(row, was)| {
                                geometry
                                    .height(row)
                                    .filter(|height| *height <= view * PINNED)
                                    .unwrap_or(px(0.))
                                    - was
                            });
                            // The two heights are measured differently. At a fractional display scale the same heading
                            // comes out a tiny bit different, which is no move, and taking it for one on every redraw
                            // would keep every link from being clicked.
                            let grown = if grown.abs() < px(0.5) { px(0.) } else { grown };
                            if grown != px(0.) {
                                shown.shift();
                            }
                            tally::count(Stage::ScrollsSet, 1);
                            let y = offset.y - (top - anchor.top) + grown;
                            scroll.set_offset(point(offset.x, y));
                        }
                    },
                    |_, (), _, _| {},
                )
                .absolute()
                .top_0()
                .size_full()
            });
        let transcript = if self.inert {
            transcript.child(scroller)
        } else {
            let events = self.table_events(cx);
            let scroller = focus::track(scroller, &self.focus, OnPress::Focus);
            // Enter at home would send the prompt, or answer a form that opened by itself.
            // A question the user took up supplies its own neutral frame instead, even
            // with a draft behind it.
            if !self.dock_engaged() {
                let target = if self.has_draft(cx) || self.dock_open() {
                    &self.transcript_stop
                } else {
                    // An upload can still supply the first chip before the return settles.
                    &self.focus
                };
                focus::card_home(&self.focus, target, window, cx);
            }
            // The tables' controls are inside it: Page Up and the like go on scrolling from them, and Tab brings the
            // one it reaches into view.
            let scroller = scroll_from_controls(scroller, &self.scroll);
            let scroller = focus::scroll_region(scroller, &self.scroll);
            let transcript = transcript.capture_key_down(cx.listener(Self::page_key));
            let transcript = scroll_stop_on(
                transcript.child(scroller).child(events),
                &SharedString::from(TRANSCRIPT_STOP_ID),
                &self.transcript_stop,
                &self.scroll,
                Role::Region,
                TRANSCRIPT_STOP_LABEL.into(),
                Ring {
                    ink: Some(theme::DARK.accent),
                    ..Ring::default()
                },
                window,
                cx,
            );
            let transcript = transcript.children(self.settings_menu.tab_position());
            focus::stop_after_contents(transcript, &self.transcript_stop)
        };
        // The pill is a button, so drawn under the veil it would be a Tab stop behind the unavailable card (R-40VYY).
        // The count goes on, and the pill comes back with it when the veil goes.
        let scrollable = self.scroll.max_offset().y > px(0.);
        let above_bottom = scrolled_up(&self.scroll);
        let history_bar = (!self.inert && scrollable).then(|| self.history_bar(cx));
        let pill = (!self.inert && !self.following && (new_lines > 0 || above_bottom)).then(|| {
            let view = cx.weak_entity();
            let button = div()
                .absolute()
                .bottom(px(4.))
                .right(px(PANE_PADDING))
                // A button lets a click through to what is behind it. Here that is often a heading the user has open,
                // and going to the newest rows must not fold it. The wheel still scrolls the transcript.
                .block_mouse_except_scroll()
                // The button's own fill is see-through, and an open heading's failure count is often right behind it.
                // Without a backing of its own the two texts are drawn into each other.
                .rounded(theme::metrics::RADIUS_SM)
                .bg(theme::color(theme::TERMINAL.background))
                .child(
                    Button::new(
                        NEW_LINES_ID,
                        match new_lines {
                            0 => "↓ Latest".to_owned(),
                            1 => "↓ 1 new line".to_owned(),
                            count => format!("↓ {count} new lines"),
                        },
                        HoverHelp::tooltip("Jump to latest output"),
                        Role::Button,
                    )
                    .on_dark(true)
                    .tier(Tier::Neutral)
                    .compact()
                    .on_click(move |_, _, cx| {
                        let _ = view.update(cx, |view, cx| view.show_newest(cx));
                    }),
                );
            JumpButton {
                button: button.into_any_element(),
                arrow_width: self.metrics.char_width() * 2.,
                shown: self.tables.shown.clone(),
            }
        });
        // The calm line where the editor was, once the agent takes no more prompts (R-0HQSX). It is a status, so a screen
        // reader announces why the editor went (R-R6TZG). Its words are the app's own, with nothing from the host in its
        // name to escape.
        let ended = self.closed().map(|closed| {
            let line = closed.line(self.exit);
            div()
                .id(ENDED_ID)
                .debug_selector(|| ENDED_ID.into())
                .role(Role::Status)
                .aria_label(line)
                .flex_none()
                .px(px(PANE_PADDING))
                .py(px(6.))
                .border_t_1()
                .border_color(tone_color(Tone::Dim).opacity(0.3))
                .text_color(tone_color(Tone::Dim))
                .child(line)
        });
        // Records the transcript's scroll offset as this frame leaves it. GPUI clamps the offset and applies a scroll
        // to the bottom while the transcript prepaints, after this render, and this canvas prepaints after the
        // transcript, so it reads the final offset; the next frame tells the user's scrolling from it (see
        // `follow_tail`).
        let offset_recorder = {
            let scroll = self.scroll.clone();
            let drawn_offset = self.drawn_offset.clone();
            let room = self.table_room;
            let view = cx.weak_entity();
            canvas(
                move |_, window, cx| {
                    drawn_offset.set(scroll.offset().y);
                    if let Some(appended) = unsettled {
                        // As plain numbers, like `follow_tail`'s own check. In a transcript that can't scroll one of
                        // these can be -0, and if the two checks disagree, each frame asks for another without end.
                        let bottom = -f32::from(scroll.max_offset().y);
                        let in_sight = f32::from(scroll.offset().y) <= bottom;
                        let view = view.clone();
                        window.defer(cx, move |_, cx| {
                            let _ = view.update(cx, |view, cx| {
                                if in_sight {
                                    view.seen_end = appended;
                                } else {
                                    cx.notify();
                                }
                            });
                        });
                    }
                    // First overflow or a fold can change the controls after render. Streaming more rows
                    // into an already scrolling pane must not cost another frame for every append.
                    if (scroll.max_offset().y > px(0.)) != scrollable
                        || scrolled_up(&scroll) != above_bottom
                        || (has_tables && scroll.bounds().size.width != room)
                    {
                        window.defer(cx, move |_, cx| {
                            let _ = view.update(cx, |_, cx| cx.notify());
                        });
                    }
                },
                |_, (), _, _| {},
            )
            .absolute()
            .size_0()
        };
        // Keep the prompt and attachment warnings and the clear's notes under the menu and out of the transcript (and
        // below the upload strip), so a short window hides the menu before it covers one. The anchor goes away with
        // the editor, but the warnings, notes and the draft's chips stay beside a closed agent's status line.
        self.slash.begin_frame(window, cx);
        let text = self
            .composer
            .as_ref()
            .map(|composer| composer.state.text(cx).to_string())
            .unwrap_or_default();
        // A withdrawn default stays selected without becoming a pick. Its
        // note can go when the list returns or the menu goes away. A pick
        // still needs the note after a close.
        if self.clear_refusal == Some(ClearRefusal::Static(PICK_WITHDRAWN_TEXT))
            && self
                .slash
                .shown()
                .and_then(|shown| shown.selected())
                .or_else(|| self.slash.draft.kind.pick())
                .is_none_or(|row| row.offered(self.transcript.meta()))
        {
            self.clear_refusal = None;
        }
        // The strip goes on the editor. Where a form or nothing at all is in the editor's place, it stands by itself at
        // the bottom of the pane.
        // Prepare the strip first. Only while its help waits or shows does the protected row need to
        // record its bounds. That row prepaints before the strip, including when a form puts it last.
        self.context_clearance = ((self.agent.short_name().is_some()
            || self.transcript.meta().context.is_some()
            || self.slash.draft.kind.pick().is_some())
            && (self.transcript.ask().is_some() || self.question_waits()))
        .then(Rc::default);
        let settings = self.prompt_strip(window, cx);
        let padded = self.pad_strip();
        let fit = settings.fit(self.pane_width, self.metrics, padded, window);
        self.strip_fit.replace(fit, window, cx);
        let has_settings = settings.has_leading_item();
        let settings = settings.draw(
            self.settings_menu.targets(cx),
            &self.strip_fit,
            self.strip_fit.height(padded),
            self.gutter(),
            window,
            cx,
        );
        let (attached, standalone) = if composer.is_some() && !self.dock_open() {
            (Some((settings, has_settings)), None)
        } else {
            let gap = px(if self.use_padding() {
                prompt_strip::STANDALONE_PADDING
            } else {
                0.
            });
            (None, Some(div().flex_none().py(gap).child(settings)))
        };
        // A recalled command may have had spaces in its name. Even after an edit takes away the
        // slash, its hidden characters can still be in the editor. Check the whole current draft.
        let spelling = (attached.is_some() && needs_disclosure(&text))
            .then(|| self.draft_spelling(&text, window, cx));
        let spelling_room = if spelling.is_some() {
            SPELLING_ROOM
        } else {
            0.
        };
        // The hint and the editor's arrows use the last measured anchor.
        // This frame can move it across the menu's minimum height even
        // when the editor's own size stays the same.
        let menu_lacked_room = self
            .slash
            .is_open(window, cx)
            .then(|| self.slash.lacks_room(window));
        let warnings = self.prompt_warnings(window, cx);
        // When a long call can take up the whole pane, leave room above the prompt area for one menu row (R-51AQN)
        // even before the first warning. Growing a short transcript when the menu opens or an offer is refused can
        // clamp a scrolled-up reader to the bottom. The room is kept across the transcript and the upload strip
        // together, since the menu opens over the strip (see `STRIP_ROOM`). The few pixels a popover keeps from its
        // anchor are not in it: the menu can use the room above the pane too, where the session's top row always is.
        let asking = self.transcript.ask().is_some();
        let reserve = asking
            && self
                .composer
                .as_ref()
                .is_some_and(|editor| editor.room_for_menu);
        // A long list of missing files can fill the pane too. Only the plain editor needs the measurement
        // (`prompt_warnings`).
        let reminding = !asking
            && !self.dock_open()
            && self.closed().is_none()
            && self.missing_files().is_some();
        // A kept recording can share the pane with either kind of question.
        let compact_kept = asking || self.dock_open();
        let kept = (voice.is_none() && !self.inert)
            .then(|| crate::voice::recordings::kept(&self.target.session, cx))
            .flatten();
        // Keep the activity line and the recording inside the slash menu's anchor so the menu can't cover either.
        // Like the draft it stays in full view while the transcript and permission details shrink.
        // A tap can replace the hint with buttons without changing the recording phase.
        // A microphone error can outlive a question arriving in the dock.
        // Reserve and draw the same compact bar on that very frame.
        let compact_voice = asking
            || (compact_kept
                && voice
                    .as_ref()
                    .is_some_and(|status| status.dismiss.is_some()));
        let voice_room = match (&voice, &kept) {
            (Some(status), _) => crate::voice::overlay::composer_room(status, compact_voice),
            (None, Some(_)) => crate::voice::overlay::kept_room(compact_kept),
            (None, None) => 0.,
        };
        let (replace_status, replace_room) = self.replace_status(window, cx);
        let prompt_area = div()
            // The same id with and without an editor. A click on an open question form can be what takes the editor
            // away, and GPUI pairs a press with its release by the ids above the control: if one of them came or went
            // in between, the click that took up the form would be lost.
            .id(slash::ANCHOR_ID)
            .flex()
            .flex_col()
            .min_h_0()
            .children(pins)
            .child(self.activity_line(activity, window, cx))
            .children(voice.map(|status| {
                crate::voice::overlay::indicator(
                    status,
                    self.links.message_presses(),
                    crate::voice::overlay::Placement::AboveComposer {
                        // A listening recording made the view hold the one-second clock above. Lend only
                        // that one: the 30-second age clock would leave the recording's count stale.
                        clock: self
                            .clock
                            .as_ref()
                            .filter(|(period, _)| *period == Cadence::Seconds)
                            .map(|(_, clock)| clock),
                        asking: compact_voice,
                    },
                    window,
                    cx,
                )
                // Keep the indicator at the controls' line height even at maximum terminal zoom.
                .line_height(px(17.))
            }))
            .children(kept.map(|kept| {
                crate::voice::overlay::kept_bar(
                    kept,
                    self.voice_accepts_kept(cx),
                    self.voice_model_ready(),
                    &crate::voice::overlay::Placement::AboveComposer {
                        clock: None,
                        asking: compact_kept,
                    },
                    cx,
                )
                .line_height(px(17.))
            }))
            .children(self.ask_bar(wait, window, cx))
            .children(self.question_dock(window, cx))
            .children(warnings)
            .children(self.clear_notes())
            .children(replace_status);
        let steering = self.steering_controls(window, cx);
        // The compact Queue button's line, padding and border sit below the editor.
        let steering_room = if steering.is_some() { 23. } else { 0. };
        let prompt_area = if let Some(composer) = composer {
            prompt_area
                .debug_selector(|| slash::ANCHOR_ID.into())
                .relative()
                .child(self.slash.track_anchor(window, cx))
                .child(self.settings_menu.track(window, cx))
                .child(self.attach_strip(composer, attached, window, cx))
                .children(steering)
                .children(spelling)
                .into_any_element()
        } else {
            prompt_area
                .children(self.closed_chips(window, cx))
                .when(!self.inert && ended.is_some(), |area| {
                    area.children(ended_draft(&self.target.session, true, cx))
                })
                .into_any_element()
        };
        // The upload strip is a row of its own between the transcript and the prompt area, never an overlay on the
        // transcript as it is on a terminal: there it would cover the newest rows, which scrolling never uncovers, and
        // the last can be why the supervisor refused a prompt or a `/clear` (R-QHC43). It takes room only while it
        // shows, and never more than its slot in the editor's budgets (`STRIP_ROOM`); a reader following the newest
        // rows keeps them in view as it comes and goes (R-Q76YA). Past its slot it scrolls, so it is a scroll stop
        // (R-7Q1B1), drawn with its buttons after the transcript's and before the prompt area's. An inert surface
        // keeps only the status text (R-40VYY).
        let strip = self.attachments.read(cx).strip_in_flow(
            px(STRIP_ROOM),
            (!self.inert).then(|| self.attachments.downgrade()),
            self.links.message_presses(),
        );
        let view = cx.weak_entity();
        // Fit the editor and the set's hidden tabs after the frame. Kit's notify must land outside
        // layout (R-6A4K7).
        let showing = self.showing;
        let measure = canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                let scale = window.scale_factor();
                window.defer(cx, move |window, cx| {
                    let _ = view.update(cx, |view, cx| {
                        let measured = PaneMeasured {
                            pane: bounds,
                            scale,
                            showing,
                        };
                        if view.still_shown(&measured) {
                            let height = bounds.size.height
                                - px(voice_room + spelling_room + steering_room + replace_room)
                                - pin_room;
                            view.fit_composer(bounds.size.width, height, window, cx);
                            // By now the anchor has its new bounds. Refresh
                            // the shortcut without waiting for another key.
                            if menu_lacked_room
                                .is_some_and(|before| before != view.slash.lacks_room(window))
                            {
                                cx.notify();
                            }
                            cx.emit(measured);
                        }
                    });
                });
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        div()
            .id(VIEW_ID)
            .debug_selector(|| VIEW_ID.into())
            // An inert surface takes no keys and no actions, and its key context goes with them, as an inert
            // terminal's grid does (`AttachedTerminal::set_inert`): focus left anywhere inside the view under the veil
            // gets none of the view's keys, so Tab and Escape are the window's.
            .when(!self.inert, |root| {
                root.key_context(actions::DIRECT_AGENT_CONTEXT)
                    .capture_key_down(cx.listener(Self::key_down))
                    // Compare at release too. The user can press and release Cmd while
                    // holding the mouse, visiting the other route in between.
                    .on_modifiers_changed(cx.listener(
                        |view, event: &gpui::ModifiersChangedEvent, _, cx| {
                            view.links.modifiers_changed(event.modifiers, cx);
                        },
                    ))
                    .capture_action(cx.listener(
                        |view, _: &gpui_component::input::MovePageUp, window, cx| {
                            view.page_menu(true, window, cx);
                        },
                    ))
                    .capture_action(cx.listener(
                        |view, _: &gpui_component::input::MovePageDown, window, cx| {
                            view.page_menu(false, window, cx);
                        },
                    ))
                    .when(
                        THIS_PLATFORM == Platform::Linux && (self.steers() || self.compacting()),
                        |root| {
                            root.capture_action(cx.listener(
                                |view, enter: &gpui_component::input::Enter, window, cx| {
                                    if enter.secondary
                                        && !enter.shift
                                        && view.editor_has_focus(window, cx)
                                    {
                                        cx.stop_propagation();
                                        if !focus::key_held(cx) {
                                            view.submit_as(PromptIntent::Queue, window, cx);
                                        }
                                    }
                                },
                            ))
                        },
                    )
                    // Plain Tab completes the open slash-command menu's highlighted row instead of moving focus
                    // (R-Y35VV's exception for the menu). Caught on its way down, before the root's focus step;
                    // Shift+Tab is another action and goes on untouched, so the transcript stays reachable backwards
                    // (R-7Q1B1).
                    .capture_action(cx.listener(|view, _: &actions::FocusNext, window, cx| {
                        if view.complete_slash(window, cx)
                            || view.tab_to_answer(window, cx)
                            || view.dock_tab(window, cx)
                        {
                            cx.stop_propagation();
                        }
                    }))
                    // Escape in a form, or on the buttons beside its line, comes before the window's own uses of it.
                    .capture_action(cx.listener(|view, _: &actions::Dismiss, window, cx| {
                        if view.leave_answers(window, cx)
                            || view.dock_escape(window, cx)
                            || view.controls_escape(window, cx)
                        {
                            cx.stop_propagation();
                        }
                    }))
                    // On a Mac the copy key reaches the surface as Kit's Copy wherever focus is (Kit's window root
                    // binds it), and the Edit menu's Copy does too while the editor holds focus: unless the drawn,
                    // focused editor has its own selection, a transcript selection is what the user means. Linux's Ctrl+C is
                    // the editor's interrupt there, so its copy chord is the key listener's instead.
                    .when(THIS_PLATFORM == Platform::Mac, |root| {
                        root.capture_action(cx.listener(
                            |view, _: &gpui_component::input::Copy, window, cx| {
                                if !view.editor_selects(window, cx)
                                    && view.selected_rows().is_some()
                                {
                                    cx.stop_propagation();
                                    view.copy_selection(cx);
                                }
                            },
                        ))
                    })
                    // The Edit menu's Copy is the terminal's action ([`crate::components::EditCommand`]). The editor's
                    // field takes it first while it holds focus, handing it on as Kit's Copy above, so it arrives here
                    // only with focus elsewhere in the surface: the transcript's stop, or the stop a closed surface
                    // gives focus to. GPUI enables the menu item only while something on the focused path handles the
                    // action (R-C65ZF), so without this the menu could not copy selected rows from there, though the
                    // copy key can (R-BKMZE, R-KJ5VF). Not limited to the Mac: nothing else dispatches the
                    // action inside the surface, and tests on any machine can drive it.
                    .on_action(cx.listener(
                        |view, _: &actions::CopyTerminalSelection, window, cx| {
                            if !view.editor_selects(window, cx) && view.selected_rows().is_some() {
                                view.copy_selection(cx);
                            }
                        },
                    ))
                    .on_action(cx.listener(|view, _: &actions::PasteViaFileUpload, _, cx| {
                        view.paste_via_file_upload(cx)
                    }))
            })
            .on_drop(cx.listener(|view, paths: &ExternalPaths, _, cx| view.dropped(paths, cx)))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(theme::color(theme::TERMINAL.background))
            .text_color(tone_color(Tone::Plain))
            .font_family(TERMINAL_FONT)
            .text_size(self.metrics.font_size())
            .line_height(self.metrics.line_height())
            .children(banner)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .when(reserve, |area| area.min_h(px(slash::MENU_MIN_ROOM)))
                    // The reminder leaves enough for one menu row, which can cover the upload strip but must not leave
                    // the transcript without a line when the strip fills its slot. That is a limit on the reminder,
                    // not a least height here: where even its one line doesn't leave this much, the transcript yields
                    // before anything below it is pushed out. The odd pixel is for `fit_names`' tolerance.
                    .when(reminding, |area| {
                        let beside_strip = if strip.is_some() {
                            17. + STRIP_ROOM
                        } else {
                            0.
                        };
                        let floor = px(slash::MENU_MIN_ROOM.max(beside_strip) + 1.);
                        let view = cx.weak_entity();
                        area.relative().child(
                            canvas(
                                |_, _, _| (),
                                move |bounds, (), window, cx| {
                                    window.defer(cx, move |_, cx| {
                                        let _ = view.update(cx, |view, cx| {
                                            view.fit_names(bounds.size.height - floor, cx);
                                        });
                                    });
                                },
                            )
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full(),
                        )
                    })
                    // The form's share alone can't guarantee a visible transcript after
                    // the activity buttons wrap and warnings take their rows. Reserve
                    // one compact line here so only the scrollable form body yields.
                    .when(self.dock_open(), |area| {
                        area.min_h(px(17. + if strip.is_some() { STRIP_ROOM } else { 0. }))
                    })
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_h_0()
                            .children(self.frame.map(|color| chrome::host_frame(color, cx)))
                            .child(transcript)
                            .child(offset_recorder)
                            .child(self.links.origin_recorder(cx.weak_entity()))
                            .child(super::links::TranscriptLinks::press_follower(
                                cx.weak_entity(),
                            ))
                            .children(disclosure_anchor)
                            .children(link_message)
                            .children(history_bar)
                            .children(pill),
                    )
                    .children(strip),
            )
            .child(prompt_area)
            .children(ended)
            .children(standalone)
            // A tall form can reclaim the strip's share of the minimum
            // height, moving its controls under Dismiss too.
            .child(self.links.message_presses().guard())
            .children(card)
            .children(self.inert.then(|| chrome::inert_scrim(cx)))
            .child(measure)
    }
}

#[cfg(test)]
mod recall_tests {
    use super::*;
    use farhelm_proto::direct_agent::After;

    /// The host drops labels and the list drops recordings. Use two files
    /// so a mistaken match on just the recording path is observable.
    fn submitted() -> Message {
        Message {
            synthetic: false,
            text: "Listen".into(),
            attachments: vec!["/one".into(), "/two".into()],
            recordings: vec![PromptRecording {
                attachment: 1,
                duration_ms: 123,
                instruction: Some(0..6),
            }],
            names: vec![HostText::from_host("notes"), HostText::from_host("speech")],
            place: None,
        }
    }

    /// A local label applies only to its exact ordered paths and ID. An
    /// instruction needs the same text too, even if the replacement fits it.
    #[test]
    fn recording_and_label_follow_their_own_message() {
        let mut recall = Recall::default();
        let outbox = Outbox::default();
        recall.copies.insert("a".into(), submitted());
        let original = submitted();
        let mut row = RecallPrompt {
            synthetic: false,
            id: Some("a"),
            text: Some("Edited"),
            attachments: &original.attachments,
            recordings: &[],
            missing_files: 0,
        };
        let changed = recall.message(row, &outbox).unwrap();
        assert_eq!(changed.names, original.names);
        assert_eq!(changed.recordings[0].instruction, None);
        assert_eq!(changed.recordings[0].duration_ms, 123);
        for id in [None, Some("b")] {
            let other = recall.message(RecallPrompt { id, ..row }, &outbox).unwrap();
            assert!(other.recordings.is_empty());
            assert_eq!(other.names[1], HostText::from_host("two"));
        }
        let reversed = ["/two".to_string(), "/one".to_string()];
        row.attachments = &reversed;
        let other = recall.message(row, &outbox).unwrap();
        assert!(other.recordings.is_empty());
        assert_eq!(other.names[1], HostText::from_host("one"));
    }

    /// A save can leave no outstanding send while the host still has a
    /// queued message. A later count alone can restore that exact copy,
    /// but clearing the list must also retire its fallback and Quit warning.
    #[test]
    fn a_saved_queue_copy_expires_with_its_list_entry() {
        let mut recall = Recall::default();
        let mut outbox = Outbox::default();
        let mut transcript = Transcript::default();
        let message = Message {
            synthetic: true,
            ..submitted()
        };
        let queued = QueuedPrompt {
            wait: None,
            prompt_id: "a".into(),
            synthetic: message.synthetic,
            text: message.text.clone(),
            attachments: message.attachments.clone(),
            recordings: message.recordings.clone(),
            checkpoint_bytes: 1,
        };
        outbox.send(
            "a".into(),
            message.clone(),
            PromptIntent::Default,
            None,
            MidTurnBehavior::default(),
        );
        recall.observe((&queued).into(), &outbox, true);
        outbox.queued("a");
        outbox.saved(&["a".into()], 1);
        assert!(outbox.entries.is_empty());
        recall.reconcile(&transcript, &outbox, false);
        assert_eq!(
            recall.message((&queued).into(), &outbox).unwrap().names,
            message.names
        );
        let lost = UndeliveredPrompt {
            prompt_id: "a".into(),
            // Without the host's text, the saved copy supplies both the text and its source.
            synthetic: false,
            text: None,
            attachments: Vec::new(),
            missing_files: 2,
            uncertain: true,
            after: After::First,
        };
        assert!(transcript.remember(vec![lost.clone()]));
        recall.reconcile(&transcript, &outbox, false);
        assert!(recall.missing.is_empty());
        assert_eq!(
            recall
                .message((&lost).into(), &outbox)
                .unwrap()
                .history_draft(),
            message.history_draft()
        );
        recall.reconcile(&Transcript::default(), &outbox, true);
        assert!(recall.message((&lost).into(), &outbox).is_none());
    }
}

#[cfg(test)]
mod history_exit_tests {
    use super::*;

    /// Repeating the first or last byte of an instruction could be an edit on
    /// either side of the edge. Never hide what the user may have typed there.
    #[test]
    fn ambiguous_edges_lose_the_instruction() {
        for (old, new, expected) in [
            ("read", "rread", None),
            ("read", "readd", None),
            ("read", "readread", None),
            ("read", "read!", Some(0..4)),
            ("read", "!read", Some(1..5)),
            ("read", "read", Some(0..4)),
            ("readd", "read", None),
            ("read!", "read", Some(0..4)),
        ] {
            let mut recordings = [PromptRecording {
                attachment: 0,
                duration_ms: 1,
                instruction: Some(0..4),
            }];
            follow_instructions(&mut recordings, old, new);
            assert_eq!(recordings[0].instruction, expected, "{old} to {new}");
        }
    }

    /// A recalled /clear and a typed /clear look alike. Losing the record can turn a prompt
    /// into a command that leaves the conversation.
    fn walk() -> Browse {
        Browse {
            index: 0,
            shown: None,
            draft: slash::message("/clear").into(),
            selections: vec![(2..5, true)],
            recall_caret: None,
            chip_ids: vec![],
        }
    }

    /// A vanished last entry must offer the same way home as Down past newest, including
    /// the kind that keeps Enter from running a message as a command.
    #[test]
    fn arrows_restore_the_whole_draft() {
        for (older, entries) in [
            (
                false,
                vec![HistoryEntry {
                    source: None,
                    payload: slash::message("old").into(),
                }],
            ),
            (false, vec![]),
            (true, vec![]),
        ] {
            let draft = walk();
            let expected = draft.draft.clone();
            let (restored, selections, history) = draft.step(older, &entries).show(&entries);
            assert!(history.is_none());
            assert_eq!(restored, expected);
            assert_eq!(selections, [(2..5, true)]);
        }
    }

    /// Ctrl+C must make both versions reachable in order even when only their command
    /// records distinguish them. A later edit must not save the displaced draft twice.
    #[test]
    fn interrupt_keeps_shown_then_displaced() {
        let mut kept = vec![];
        let mut slash = Slash::default();
        slash.draft.text = "/clear".into();
        let mut history = Some(walk());
        HistoryExit::Interrupt(Box::new(slash.draft.clone().into())).apply(
            &mut history,
            &mut kept,
            &mut Outbox::default(),
            &mut slash,
            false,
            true,
        );
        HistoryExit::Edit.apply(
            &mut history,
            &mut kept,
            &mut Outbox::default(),
            &mut slash,
            false,
            false,
        );
        assert_eq!(
            kept,
            [
                Kept {
                    text: "/clear".into(),
                    ..Kept::default()
                }
                .into(),
                walk().draft
            ]
        );
    }

    /// A returned prompt waiting in the editor and optionally a second in history.
    /// Losing the editor should retire only the first.
    fn returned_pair(history: bool) -> Outbox<Message> {
        let mut outbox = Outbox::default();
        for (id, place) in [("first", Place::Editor), ("second", Place::History)] {
            outbox.send(
                id.into(),
                Message {
                    synthetic: false,
                    text: id.into(),
                    attachments: vec![],
                    recordings: vec![],
                    names: vec![],
                    place: Some(place),
                },
                PromptIntent::Default,
                None,
                MidTurnBehavior::Wait,
            );
            outbox.refused(id);
            if !history {
                break;
            }
        }
        outbox
    }

    /// Outside history, replacing all text in a single edit never empties the editor.
    /// Keep that exception even when the replacement no longer resembles the returned prompt.
    #[test]
    fn outside_a_walk_only_emptying_the_editor_retires_the_note() {
        let mut note = returned_pair(false);
        let mut kept = vec![];
        let mut slash = Slash::default();
        HistoryExit::Edit.apply(&mut None, &mut kept, &mut note, &mut slash, false, false);
        assert_eq!(note.entries.len(), 1);
        HistoryExit::Edit.apply(&mut None, &mut kept, &mut note, &mut slash, false, true);
        assert!(note.entries.is_empty());
        assert!(kept.is_empty());
    }

    /// Editing a recalled entry displaces the returned prompt, even on an identical paste.
    /// Chips shown after an edit belong to the recalled entry. Counts for other
    /// prompts survive whether or not the recalled entry has chips.
    #[test]
    fn only_the_part_of_the_notice_about_the_editor_retires() {
        for chips in [false, true] {
            for exit in [
                HistoryExit::Edit,
                HistoryExit::Setting,
                HistoryExit::Interrupt(Box::new(slash::message("shown").into())),
                HistoryExit::Clear,
            ] {
                let empty = !chips && !matches!(exit, HistoryExit::Edit);
                let mut note = returned_pair(true);
                let mut history = Some(walk());
                let mut kept = vec![];
                exit.apply(
                    &mut history,
                    &mut kept,
                    &mut note,
                    &mut Slash::default(),
                    false,
                    empty,
                );
                assert!(history.is_none());
                assert_eq!(kept.last(), Some(&walk().draft));
                assert_eq!(note.entries.len(), 1);
                assert_eq!(note.entries[0].id, "second");
                assert_eq!(note.entries[0].payload.place, Some(Place::Count));
            }
        }
    }

    /// An upload can outlive both the walk and the editor. Its destination must
    /// already be fixed before another draft gets added, even with nothing yet to show.
    #[test]
    fn pending_upload_reserves_its_own_history_entry() {
        let mut draft = walk();
        draft.draft = PromptDraft::default();
        let mut kept = vec![PromptDraft::from(slash::message("earlier"))];
        let index = HistoryExit::Edit.apply(
            &mut Some(draft),
            &mut kept,
            &mut Outbox::default(),
            &mut Slash::default(),
            true,
            false,
        );
        assert_eq!(index, Some(1));
        assert!(!kept[1].recallable());
        kept.push(slash::message("later").into());
        kept[1]
            .attachments
            .push((HostText::from_host("file"), "/file".into()));
        assert!(kept[1].recallable());
        assert_eq!(kept[2].draft.text, "later");
    }

    /// Sending replaces the previous notice. An empty draft adds no blank history entry,
    /// and editing a message's first word makes the result a typed draft.
    #[test]
    fn send_keeps_only_nonempty_text_with_valid_identity() {
        for text in ["", "/changed"] {
            let mut draft = walk();
            let word = &mut draft.draft.draft;
            word.kind.edit(&word.text, text, None);
            word.text = text.into();
            let mut kept = vec![];
            let mut note = returned_pair(false);
            HistoryExit::Sent.apply(
                &mut Some(draft),
                &mut kept,
                &mut note,
                &mut Slash::default(),
                false,
                true,
            );
            assert!(note.entries.is_empty());
            if text.is_empty() {
                assert!(kept.is_empty());
            } else {
                assert_eq!(
                    kept,
                    [PromptDraft::from(Kept {
                        text: text.into(),
                        ..Kept::default()
                    })]
                );
            }
        }
    }
}

#[cfg(test)]
mod path_tests {
    use super::*;

    /// A literal link must survive the shortening pass as well as parsing. A
    /// path earlier on the same line keeps its own disclosure while we stream.
    #[test]
    fn literal_links_keep_long_destinations_as_typed() {
        use crate::terminal::files::LinkRange;
        let path = "/workspace/inbox/recordings/voice-1.wav";
        let mut transcript = Transcript::default();
        transcript.apply(DirectAgentOutput::AssistantTextDelta {
            item_id: "reply".into(),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            observed_at_ms: None,
            text: format!("![image]({path})\n[notes]({path}\n{path} [notes]({path}"),
        });
        let rows = transcript.rows();
        let line = |index| sentence("literal".into(), index, &rows[index]);
        assert_eq!(line(0).0.shown_text(), format!("![image]({path})"));
        assert_eq!(line(1).0.shown_text(), format!("[notes]({path}"));
        let (shown, hits) = line(2);
        assert_eq!(
            shown.shown_text(),
            format!("/workspace/inbox/…/voice-1.wav [notes]({path}")
        );
        let text = shown.shown_text();
        assert!(matches!(hits.as_slice(),
            [LinkTarget::Label, LinkTarget::File(LinkRange::Span { range, .. })]
                if &text[range.clone()] == path));
        transcript.apply(DirectAgentOutput::AssistantTextDelta {
            item_id: "reply".into(),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            observed_at_ms: None,
            text: ")".into(),
        });
        let (shown, hits) = sentence("closed".into(), 2, &transcript.rows()[2]);
        assert_eq!(shown.shown_text(), "/workspace/inbox/…/voice-1.wav notes");
        assert_eq!(hits, [LinkTarget::Label, LinkTarget::Label]);
    }

    /// Labels written side by side are separate links, and a long path in the second must be as readable as one in the
    /// first (R-Z6HX9). Both are drawn short, and each label is still one link, with none made of its path.
    #[test]
    fn a_label_right_after_another_shortens_its_path() {
        let path = "/workspace/inbox/recordings/voice-1.wav";
        let mut transcript = Transcript::default();
        transcript.apply(DirectAgentOutput::AssistantTextDelta {
            item_id: "reply".into(),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            observed_at_ms: None,
            text: format!("[{path} ](/a)[{path}](/b)"),
        });
        let (shown, hits) = sentence("touching".into(), 0, &transcript.rows()[0]);
        let short = "/workspace/inbox/…/voice-1.wav";
        assert_eq!(shown.shown_text(), format!("{short} {short}"));
        assert_eq!(hits, [LinkTarget::Label, LinkTarget::Label]);
    }

    /// A fragment of an attachment may name a different file. Check both
    /// the short control and the file actions available after disclosure.
    #[test]
    fn attachment_links_require_the_entire_filename() {
        let path = "/workspace/inbox/recordings/voice-1.wav notes.txt";
        let mut transcript = Transcript::default();
        transcript.apply(DirectAgentOutput::UserPrompt {
            synthetic: false,
            text: "Review".into(),
            attachments: vec![path.into(), "notes.txt:12".into()],
            recordings: Vec::new(),
            prompt_id: None,
        });
        let rows = transcript.rows();
        assert_eq!(sentence("path".into(), 1, &rows[1]).1, [LinkTarget::Label]);
        assert!(sentence("suffix".into(), 2, &rows[2]).1.is_empty());
        let (key, open) = rows[1].line.as_ref().unwrap();
        transcript.toggle(key, *open);
        let (shown, hits) = sentence("path".into(), 1, &transcript.rows()[1]);
        assert_eq!(shown.shown_text(), format!("attached {path}"));
        assert!(hits.is_empty());
    }

    /// A table row of `cells`, each read as a line of reply markup is, in a line that is closed or `open`.
    fn table_row(cells: &[&str], open: bool) -> Row {
        let mut transcript = Transcript::default();
        transcript.apply(DirectAgentOutput::AssistantTextDelta {
            item_id: "reply".into(),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            observed_at_ms: None,
            text: cells.join("\n"),
        });
        let rows = transcript.rows();
        let cells = rows.iter().zip(cells).map(|(row, cell)| match &row.text {
            RowText::Markdown(spans) => spans.clone(),
            _ if cell.is_empty() => Vec::new(),
            _ => vec![Span {
                text: (*cell).to_owned(),
                ..Span::default()
            }],
        });
        let text = RowText::Cells {
            cells: cells.collect(),
            links: true,
        };
        let line = Some((super::super::transcript::FoldKey::Line("row".into()), open));
        Row {
            text,
            line,
            ..rows[0].clone()
        }
    }

    /// The files named by a row's links, with the text each link covers in the copied row.
    fn files(row: &RowSentence) -> Vec<(&str, String)> {
        let shown = row.shown_text();
        let files = row.targets.iter().filter_map(|target| match target {
            LinkTarget::File(crate::terminal::files::LinkRange::Span { path, range, .. }) => {
                Some((path.as_str(), shown[range.clone()].to_owned()))
            }
            _ => None,
        });
        files.collect()
    }

    /// Cells sit side by side on screen, so text from two of them can look like one address and a link has to say
    /// which cell it is in. Specified: a cell's links are the ones it would have alone, numbered through the row in
    /// reading order. Each file link covers its own path in the copied row, also when two cells print the same one.
    /// Cells are copied with tabs between them, empty ones included.
    #[test]
    fn a_table_rows_links_belong_to_their_cells() {
        let row = table_row(
            &[
                "src/",
                "main.rs",
                "",
                "/tmp/a.txt and https://example.com/a",
                "/tmp/a.txt",
            ],
            false,
        );
        let row = row_sentence(3, &row);
        assert_eq!(
            row.shown_text(),
            "src/\tmain.rs\t\t/tmp/a.txt and https://example.com/a\t/tmp/a.txt"
        );
        let counts: Vec<usize> = row.texts.iter().map(|(_, count)| *count).collect();
        assert_eq!(counts.iter().sum::<usize>(), row.targets.len());
        assert_eq!(counts[2..], [0, 2, 1]);
        assert!(
            row.targets
                .contains(&LinkTarget::Web("https://example.com/a".into()))
        );
        let found = files(&row);
        let same: Vec<_> = found
            .iter()
            .filter(|(path, _)| *path == "/tmp/a.txt")
            .collect();
        assert_eq!(same.len(), 2);
        assert!(found.iter().all(|(path, shown)| path == shown), "{found:?}");
        let ranges: std::collections::HashSet<_> = row
            .targets
            .iter()
            .map(|target| format!("{target:?}"))
            .collect();
        assert_eq!(ranges.len(), row.targets.len(), "no two links are the same");
    }

    /// A pipe in a cell was written with a backslash, so a printed address or path with one in it isn't what the agent
    /// wrote. Specified: nothing in a word with a pipe links, whichever side of the pipe it is on, while the words
    /// beside it still do.
    #[test]
    fn a_word_with_a_pipe_never_links() {
        let row = table_row(
            &[
                "https://example.com/a|b",
                "x|/tmp/a.txt",
                "/tmp/a.txt|",
                "a | /tmp/b.txt",
            ],
            false,
        );
        assert_eq!(
            files(&row_sentence(0, &row)),
            [("/tmp/b.txt", "/tmp/b.txt".into())]
        );
        assert_eq!(row_sentence(0, &row).targets.len(), 1);
    }

    /// A pipe next to a label isn't in that label's address. Specified: an open row links the destinations on both
    /// sides of one, each whole.
    #[test]
    fn a_pipe_between_labels_leaves_their_destinations_alone() {
        let cell = "[#1](https://e.com/1)|[#2](https://e.com/2)";
        let row = row_sentence(0, &table_row(&[cell], true));
        assert_eq!(
            row.shown_text(),
            "#1 (https://e.com/1)|#2 (https://e.com/2)"
        );
        for target in ["https://e.com/1", "https://e.com/2"] {
            assert!(row.targets.contains(&LinkTarget::Web(target.into())));
        }
    }

    /// A browser can normalize away evidence. The hit must carry the complete original address, even when its
    /// spelling would change on opening. A label that claims another address owns its whole hit. A claim running
    /// into the next word, an escape or a refused destination must never grant a browser action.
    #[test]
    fn only_a_whole_plain_address_acts_through_its_label() {
        let raw = "https://EXAMPLE.com/a/../b(c)?q=é#here";
        let source = format!("[**https://other.example**]({raw})");
        let row = row_sentence(0, &table_row(&[&source], false));
        assert_eq!(row.shown_text(), "https://other.example");
        assert!(matches!(row.targets.as_slice(),
            [LinkTarget::Labelled { label, raw: url, .. }] if label == "https://other.example" && url == raw));
        assert_eq!(
            farhelm_grid_model::web_target(raw, true).unwrap().as_str(),
            "https://example.com/b(c)?q=%C3%A9#here"
        );
        for source in [
            "[https://example.org](https://example.net).invalid/path",
            "src/[main.rs](https://example.net)",
            "[bad](https://example.com/a,)",
            "[bad](https://example.com:bad/x)",
            "[bad](custom:https://example.com/a)",
            "[bad](file:///tmp/demo.txt)",
            "[bad](https://example.com/a\u{202e}b)",
            "[b\u{202e}ad](https://example.com/a)",
            "\u{202e}[bad](https://example.com/a)",
            "[bad](https://example.com/a)\u{202e}",
        ] {
            let row = row_sentence(0, &table_row(&[source], false));
            assert_eq!(row.targets, [LinkTarget::Label], "{source}");
        }
        for source in [
            "[https://example.com/a](https://example.com/a)",
            "`[notes](https://example.com/a)`",
            "[notes](https://example.com/a",
        ] {
            let row = row_sentence(0, &table_row(&[source], false));
            assert_eq!(
                row.targets,
                [LinkTarget::Web("https://example.com/a".into())],
                "{source}"
            );
        }
    }

    /// A long path needs its usual toggle even when used as the label for a web address. Once the path is in
    /// full the label must still close the line. The address alongside it is then an ordinary printed link.
    #[test]
    fn a_shortened_web_label_stays_a_toggle_when_open() {
        let source = "[/workspace/inbox/recordings/voice-1.wav](https://example.com/a)";
        let closed = row_sentence(0, &table_row(&[source], false));
        assert_eq!(closed.shown_text(), "/workspace/inbox/…/voice-1.wav");
        assert_eq!(closed.targets, [LinkTarget::Label]);
        let open = row_sentence(0, &table_row(&[source], true));
        assert_eq!(
            open.shown_text(),
            "/workspace/inbox/recordings/voice-1.wav (https://example.com/a)"
        );
        assert_eq!(
            open.targets,
            [
                LinkTarget::Label,
                LinkTarget::Web("https://example.com/a".into())
            ]
        );
    }

    /// A touching fold control would leave no boundary between revealing and
    /// navigating. A space restores that boundary in either order.
    #[test]
    fn a_web_label_cannot_touch_a_toggle() {
        let toggle = "[details](docs/help.md)";
        let web = "[site](https://example.org)";
        for source in [format!("{toggle}{web}{web}"), format!("{web}{web}{toggle}")] {
            let row = row_sentence(0, &table_row(&[&source], false));
            assert_eq!(row.targets, vec![LinkTarget::Label; 3]);
        }
        for source in [format!("{toggle} {web}"), format!("{web} {toggle}")] {
            let row = row_sentence(0, &table_row(&[&source], false));
            assert_eq!(
                row.targets
                    .iter()
                    .filter(|target| matches!(target, LinkTarget::Labelled { .. }))
                    .count(),
                1
            );
        }
    }

    /// A reveal splits the prose into several host values. Addresses inserted between identical labels must
    /// neither change their source indices nor shift later file hits away from the paths the user can copy.
    #[test]
    fn a_web_reveal_belongs_to_one_span() {
        let path = "/workspace/inbox/recordings/voice-1.wav";
        let short = "/workspace/inbox/…/voice-1.wav";
        let link = "[read](https://example.com/a)";
        let source = format!("{path} {link}{link} {path} /tmp/notes.txt [details](docs/help.md)");
        let mut transcript = Transcript::default();
        transcript.apply(DirectAgentOutput::AssistantTextDelta {
            item_id: "reply".into(),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            observed_at_ms: None,
            text: source,
        });
        let mut row = transcript.rows().remove(0);
        let compact = row_sentence(0, &row);
        assert_eq!(
            compact.shown_text(),
            format!("{short} readread {short} /tmp/notes.txt details")
        );
        assert!(matches!(
            compact.targets.as_slice(),
            [
                LinkTarget::Label,
                LinkTarget::Labelled { span: 1, .. },
                LinkTarget::Labelled { span: 2, .. },
                LinkTarget::Label,
                LinkTarget::File(_),
                LinkTarget::Label
            ]
        ));
        let revealed = &compact.targets[1..2];
        let one = row_sentence_revealed(0, &row, revealed);
        assert!(one.has_reveal);
        assert_eq!(
            one.shown_text(),
            format!("{short} read (https://example.com/a)read {short} /tmp/notes.txt details")
        );
        assert_eq!(one.targets[1], compact.targets[1]);
        assert_eq!(
            one.targets[2],
            LinkTarget::Web("https://example.com/a".into())
        );
        assert_eq!(one.targets[3], compact.targets[2]);
        assert_eq!(files(&one), [("/tmp/notes.txt", "/tmp/notes.txt".into())]);
        row.line.as_mut().unwrap().1 = true;
        let open = row_sentence_revealed(0, &row, revealed);
        assert_eq!(
            open.shown_text(),
            format!(
                "{path} read (https://example.com/a)read {path} /tmp/notes.txt details (docs/help.md)"
            )
        );
        for line in [&compact, &one, &open] {
            assert_eq!(
                line.texts[0].0.accessible_name().to_string(),
                format!(
                    "{path} read (https://example.com/a)read (https://example.com/a) {path} /tmp/notes.txt details (docs/help.md)"
                )
            );
        }
    }

    /// Count both destinations, including the one still hidden, before looking for links or shortening paths.
    /// Revealing one at the exact UTF-16 boundary must charge it only once.
    #[test]
    fn hidden_destinations_count_once_toward_the_line_limit() {
        let link = "[a](https://example.com)";
        let compact = format!("{link} {link} ");
        let expanded = "a (https://example.com) a (https://example.com) ";
        let padding = "🎙".repeat((8192 - expanded.len()) / 2);
        assert_eq!(expanded.len() + padding.encode_utf16().count(), 8192);
        let mut transcript = Transcript::default();
        transcript.apply(DirectAgentOutput::AssistantTextDelta {
            item_id: "reply".into(),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            observed_at_ms: None,
            text: format!("{compact}{padding}\n{compact}{padding}x"),
        });
        let rows = transcript.rows();
        let fits = row_sentence(0, &rows[0]);
        assert!(matches!(
            fits.targets.as_slice(),
            [LinkTarget::Labelled { .. }, LinkTarget::Labelled { .. }]
        ));
        let one = row_sentence_revealed(0, &rows[0], &fits.targets[..1]);
        assert!(matches!(
            one.targets.as_slice(),
            [
                LinkTarget::Labelled { .. },
                LinkTarget::Web(_),
                LinkTarget::Labelled { .. }
            ]
        ));
        assert_eq!(
            row_sentence(1, &rows[1]).targets,
            [LinkTarget::Label, LinkTarget::Label]
        );
    }

    /// Opening a shortened path must leave web labels compact and live. Revealing one puts its address in
    /// just that cell. An overlong original row has no live addresses even when each cell would fit alone.
    #[test]
    fn a_table_row_discloses_in_its_cells() {
        let cells = [
            "[#421](https://example.com/421)",
            "/workspace/inbox/recordings/voice-1.wav",
        ];
        let closed = row_sentence(0, &table_row(&cells, false));
        assert_eq!(closed.shown_text(), "#421\t/workspace/inbox/…/voice-1.wav");
        assert!(matches!(
            closed.targets.as_slice(),
            [
                LinkTarget::Labelled {
                    cell: 0,
                    span: 0,
                    ..
                },
                LinkTarget::Label
            ]
        ));
        let name = closed.texts[0].0.accessible_name();
        assert!(name.contains("https://example.com/421"), "{name}");
        assert!(closed.texts[1].0.accessible_name().contains(cells[1]));
        let mut row = table_row(&cells, true);
        let open = row_sentence(0, &row);
        assert_eq!(
            open.shown_text(),
            "#421\t/workspace/inbox/recordings/voice-1.wav"
        );
        assert_eq!(open.targets[0], closed.targets[0]);
        let open = row_sentence_revealed(0, &row, &closed.targets[..1]);
        assert_eq!(
            open.shown_text(),
            "#421 (https://example.com/421)\t/workspace/inbox/recordings/voice-1.wav"
        );
        assert!(
            open.targets
                .contains(&LinkTarget::Web("https://example.com/421".into()))
        );
        assert_eq!(files(&open), [(cells[1], cells[1].to_owned())]);
        let RowText::Cells { links, .. } = &mut row.text else {
            unreachable!()
        };
        *links = false;
        assert_eq!(row_sentence(0, &row).targets, [LinkTarget::Label]);
        row.line.as_mut().unwrap().1 = false;
        assert_eq!(row_sentence(0, &row).targets, [LinkTarget::Label]);
    }

    /// Opening a recording promises the file's full path (R-MQKCY). Shortening it there would leave
    /// nothing to reveal the rest, and a tail after a space could name another file.
    #[test]
    fn an_opened_recording_keeps_its_whole_path() {
        use super::super::transcript::FoldKey;
        let links = |path: &str| {
            let mut transcript = Transcript::default();
            transcript.apply(DirectAgentOutput::UserPrompt {
                synthetic: false,
                text: String::new(),
                attachments: vec![path.into()],
                recordings: vec![PromptRecording {
                    attachment: 0,
                    duration_ms: 6_000,
                    instruction: None,
                }],
                prompt_id: None,
            });
            transcript.toggle(&FoldKey::Recording(path.into()), false);
            let rows = transcript.rows();
            let find = |wanted: fn(&RowText) -> bool| {
                let index = rows.iter().position(|row| wanted(&row.text)).unwrap();
                sentence("row".into(), index, &rows[index])
            };
            let (_, head) = find(|text| matches!(text, RowText::Recording { .. }));
            assert!(head.is_empty());
            let (shown, hits) = find(|text| matches!(text, RowText::Path(_)));
            assert_eq!(shown.shown_text(), path);
            hits
        };
        let hits = links("/workspace/inbox/recordings/voice-1.wav");
        assert!(matches!(hits.as_slice(), [LinkTarget::File(_)]));
        assert!(links("/workspace/my inbox/recordings/voice-1.wav").is_empty());
    }

    /// The limit applies to the original line, even when collapsing the path would
    /// make it fit. A diagnostic suffix stays outside a hit. A long filename
    /// survives intact, including when it alone exceeds the budget (R-Z6HX9).
    #[test]
    fn shortening_respects_the_recognizers_limit_and_keeps_the_filename() {
        let name = "a-very-long-recording-name-from-this-morning.wav";
        let path = format!("/workspace/recordings/{name}");
        let long = format!("{path} {}", "🎙".repeat(4065));
        assert!(long.encode_utf16().count() > 8192);
        assert!(
            long.replace(&path, &format!("/…/{name}"))
                .encode_utf16()
                .count()
                <= 8192
        );
        let mut transcript = Transcript::default();
        transcript.apply(DirectAgentOutput::AssistantTextDelta {
            item_id: "reply".into(),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            observed_at_ms: None,
            text: format!("{long}\n{path}:32\n{name}\n/éééé/voice-1.wav\nread/write/execute scripts/gui-agent.py\n[{path}](file://{path})"),
        });
        let rows = transcript.rows();
        let line = |index| sentence("reply".into(), index, &rows[index]);
        let (first, links) = line(0);
        assert!(links.is_empty());
        assert_eq!(first.shown_text(), long);
        assert_eq!(line(1).0.shown_text(), format!("/…/{name}:32"));
        assert_eq!(line(2).0.shown_text(), name);
        assert_eq!(line(3).0.shown_text(), "/éééé/voice-1.wav");
        assert_eq!(
            line(4).0.shown_text(),
            "read/write/execute scripts/gui-agent.py"
        );
        let (label, hits) = line(5);
        assert_eq!(label.shown_text(), format!("/…/{name}"));
        assert_eq!(hits, [LinkTarget::Label]);
    }
}
