//! The direct-agent surface: the owner of one directly integrated agent's stream, and the view that draws its
//! transcript, its ask bar and its prompt editor in the terminal's palette and face (R-P2FZ3).
//!
//! ## The stream
//!
//! The view owns one stream from the helm client, the same state machine an attached terminal owns over the other
//! codec, and handles its states as the terminal does: the reconnect card while the stream comes back by itself, the
//! red band where it waits for the user, the hold while the session's own Restart or Delete explains an outage, and
//! the six-rung restart after a protocol fault, all drawn by the shared [`chrome`]. Unlike a terminal it opens at once,
//! since a transcript has no size to fit first.
//!
//! Every attachment's catch-up starts with one snapshot, which rebuilds the transcript from the supervisor's record
//! (see the transcript model), then replays events, then goes live. The snapshot must come first and only once: an
//! event before it, a second one, or the end of the replay marker before it breaks the format, and the view treats it
//! as a protocol fault (the restart ladder), as it does a message the helm client could not decode (R-6TMK4). A
//! snapshot that does not come is no fault: the stream gives that attempt up and reconnects by itself, and the view
//! hears of an attachment only once it has a first message (R-48NJ4).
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
//! replaces the editor, and what was waiting to go is dropped with a note ([`Closed`]). None of these words name a
//! remedy: whether Restart can help depends on why the run failed.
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
//! A refusal of the prompt settles it, which ends `Sending` too (R-A70GF). Lost output (`OutputLost`) ends it for
//! everything sent before the gap, since the line then claims only what new evidence shows (R-F20D9). It changes
//! nothing else about those prompts, whose answers the supervisor still gives: only the agent's own output was lost. A
//! prompt's echo or its turn then brings the motion back. Any other notice says nothing about a prompt.
//!
//! ## Prompts and the queue
//!
//! The view holds no prompt queue of its own. The supervisor keeps the session's one queue (R-ATSYP, R-ACCKR): the
//! view draws what it holds (`◌ … queued`) from the snapshot's list, replaced whole by each live queue update
//! ([`Transcript::held`]), and decides nothing about when a prompt goes. Enter on a live, usable, open surface sends
//! the prompt at once, whatever the agent is doing; the supervisor sends it to the agent or queues it. A surface that
//! is not connected refuses the prompt and keeps the draft and its chips ([`NOT_CONNECTED_TEXT`]): nothing is held here
//! to go later, since nothing here could be trusted to survive until then.
//!
//! What the view does keep is each prompt it sent and has not yet seen settled ([`InFlight`]), drawn as `sending…`. It
//! never holds a later prompt back. Each prompt carries an ID made here ([`InFlight::id`]), and only an answer naming
//! that ID settles it: its `UserPrompt` (it went to the agent), a queue update listing it (it is held now), or its
//! `PromptRefused` (the host did not take it). Text and attachments are never compared, so another window's prompt, or
//! an earlier one, with the same words settles nothing.
//!
//! The supervisor sends `TurnStarted` right after a `UserPrompt`, but the two can reach the view in different
//! deliveries, so a `UserPrompt` while the agent is ready marks a turn about to start (`turn_pending`) until a turn
//! starts or ends or the agent exits. That feeds an early stop (R-DBDAA) and the guess at send time of whether the
//! supervisor will send a prompt at once or queue it ([`InFlight::queued`]), which only a stop and the full-queue check
//! below read. One that comes while the agent starts is either a load's replay, with no turn to follow, or a prompt sent
//! as the agent became ready (the launch's, say), whose `TurnStarted` comes before the move to ready is told.
//!
//! The view refuses a prompt the supervisor's queue would refuse (more than [`DIRECT_AGENT_MAX_QUEUED_PROMPTS`]
//! waiting, or [`DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES`] of them) before it clears the editor, by the same measure, so
//! the draft is kept. It can only judge by the guess above, so the supervisor's refusal stays the authority.
//!
//! Nothing is ever resent (R-PXT0D). A reattach's catch-up is a snapshot and then live events, with no replayed tail,
//! so prompts in flight across a reattach are settled once the new attachment is live, from the snapshot alone: each is
//! delivered if the rebuilt transcript has a prompt with its ID, held if the snapshot's queue does, and otherwise of
//! unknown fate. The oldest of those goes back into an empty editor, its chips included under the names they showed,
//! and the rest go to the prompt history with a count in the note, and the user decides. A send outstanding at `/clear`
//! is an exception. The clear replaces the transcript, so a missing prompt may still have gone. Name it as uncertain
//! even when the editor is empty (R-A70GF). A retraction whose answer the reattach cut off is settled more strictly,
//! since its prompt may have gone to the agent since: it goes back to the editor only when the whole transcript is
//! shown and neither it nor the queue has the prompt's ID, and is named otherwise, as is any prompt without an ID
//! ([`DirectAgentView::settle_stale`]).
//!
//! A prompt handed back (taken back, refused, or cut off as above) goes into the editor only when the editor is empty:
//! no text, no chips, no upload under way, and no history walk, since the editor then shows an entry, not the draft the
//! walk set aside. Otherwise its text goes to the prompt history and a note names it. The history keeps text alone, so
//! its attachments do not come back, and the note says how many to attach again ([`DirectAgentView::put_back`]). A
//! prompt that had only files leaves the history nothing to recall ([`recallable`]), so its note offers no Up.
//! Prompts can come back one at a time with draws between them, so a note takes over the count of the one it replaces
//! ([`Unsent::outside_editor`]), and none that isn't in the editor goes uncounted. The exception is the note a closed run
//! leaves, which speaks only for the prompts lost with that run. A note that quotes a prompt gives the count before the
//! quote, since the note is cut to two lines ([`before_quote`]).
//!
//! The note over a prompt put back in the editor says it is back there, so it goes once that stops being true: when the
//! editor is left with no text and no chips (typing, Ctrl+C, removing chips, or dispatching `/model` or `/effort`),
//! when the user dispatches `/clear`, which empties it and leaves any chips to the next prompt, or when an edit or a
//! paste over an escaped command name ends a history walk with no chips, moving the draft that walk set aside to the
//! prompt history. The closed status line replacing the editor also retires the note, even though the draft survives. A
//! count of others handed back with it stays unless a warning names a prompt dropped because its run closed
//! ([`put_back_gone`], R-A70GF). The count leaves out the Up hint while closed. Other notes keep their own lifetimes.
//!
//! Farhelm's `/clear` starts a new conversation or does nothing (R-QHC43). The view refuses it, keeping the draft, for
//! whatever it can see in the way ([`DirectAgentView::clear_obstacle`]). The supervisor refuses it for whatever changed
//! meanwhile, and the command then comes back ([`DirectAgentView::clear_back`]).
//!
//! Once the agent takes no more prompts (it exited, or its run failed or lost its session) nothing can reach it, so the
//! prompts in flight are dropped, and so is one waiting to go back in the editor. A note names the first of them and
//! counts the rest, since nothing keeps their text ([`DirectAgentView::drop_unsendable`]). One cut off by a reattach is
//! settled against the snapshot first, and is dropped rather than put back in an editor that is no longer drawn. What
//! the supervisor held, it drops with a warning of its own.
//!
//! Every note and row that names a prompt names it the same way ([`with_prompt`]): by the first line of its text that
//! is not blank, or, when its text has none (a prompt of attachments alone), by its attachment's name or count. So each
//! of those notes keeps the prompt's attachments, not its text alone.
//!
//! Prompts in flight belong to one run of the agent (R-A70GF): the run the first snapshot this view applies names.
//! Every later snapshot names its run too, and one that names another run (a Restart's replacement, whatever its
//! transcript still shows) or cannot name one ends them as the attachment goes live: the cut-off prompts whose ID the
//! new snapshot does not show go to the prompt history, the note names the first and counts the rest, and nothing typed
//! for the old run reaches the new one. The supervisor names each prompt the old run still held in the new run's
//! transcript. The editor's draft and its chips are not waiting prompts and stay.
//!
//! A prompt the supervisor refuses (its output is backed up, or its queue filled up meanwhile, say) comes back as a
//! `PromptRefused` to this viewer, which names it, and is handed back at once as above ([`DirectAgentView::refused`]).
//! It says nothing about our earlier prompts, since a refusal can overtake an earlier one's answer. A flood of refusals
//! can drop one, though (R-1RGP7), and order then makes up for it: the supervisor handles one attachment's input in the
//! order sent, and the events it causes reach viewers in that order
//! (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, R-HCKBW), so once a later prompt of ours is echoed or
//! queued, an earlier one still unsettled was refused ([`DirectAgentView::settle_in_flight`]). With nothing of ours
//! after it, a prompt whose refusal was dropped stays `sending…` until the next reattach settles it, holding no later
//! prompt up. Escape and Ctrl+C each name it once and then go on to what else is shown, so it can't block a stop.
//!
//! Enter submits and Shift+Enter breaks the line (the shared text input's composer).
//!
//! Escape, pressed again and again, gets the agent idle from any state, and never touches the draft
//! ([`DirectAgentView::escape`], R-ATSYP). A user who can't clear a busy conversation needs one key that always leads
//! to an idle one. Each press does one thing: puts an open form away, takes back the newest prompt the supervisor
//! holds, or stops what runs or waits. A prompt taken back goes into the editor as above, or beside a draft into the
//! prompt history. Ctrl+C with nothing selected clears a draft first (kept in the prompt history, so a slip loses
//! nothing) and never takes back a prompt. In the empty editor it stops the turn, but not one that waits on a form.
//!
//! Both act only on what the frame on screen showed ([`Stoppable`]), and a stop names it, so a press that finds its
//! target gone stops nothing else. That can be the turn of a prompt of ours still on its way, even before the view
//! hears it start. A live prompt during startup can be history, so a stop then waits for the very next event to confirm
//! the turn, whose number it names (`DirectAgentView::stop_shown`, R-DBDAA). An Escape with nothing to stop is not the
//! editor's: it goes on to close a tooltip or put focus help away, as from any other text field (R-X7RG1, R-MJM9P).
//!
//! A stop can come to nothing: the agent may ignore it, or not be reading its input. The user then needs to hear that
//! it didn't work and what does, so the view remembers what was asked and when ([`DirectAgentView::stopping`]) and the
//! activity line says so ([`DirectAgentView::stop_line`]).
//!
//! Up on the editor's first line steps back through the prompt history (the transcript's prompts, the drafts kept
//! there and the prompts handed back that found the editor taken, then what the supervisor holds and what is still on
//! its way, each only if it has text) and Down on its last line forward again, back to the draft the user left. A walk
//! whose entries have all gone (a held prompt taken back by another viewer, or dropped by a failed run) ends on either
//! arrow, back to that draft. Leaving a walk any other way (sending the entry, running a built-in, Ctrl+C over it,
//! typing or a paste that ends it) keeps that draft in the prompt history instead, as Ctrl+C keeps a draft it clears
//! (`DirectAgentView::end_history_walk`, R-F8PMQ).
//! A prompt that went out comes back as a prompt, which Enter sends again until its leading name is edited, even when
//! it reads as a built-in; a kept draft comes back as the text it was (`slash::put_back`, R-51AQN). The draft and
//! its attachments outlive the view for the UI session's lifetime (`drafts::PromptDraft`), never across a reset.
//! The recordings follow the chips. Their instruction ranges follow only this draft, so sending a history
//! entry can carry the WAV but never hides the recalled text (R-04EA0).
//!
//! A draft that starts with `/` on one line opens the slash-command menu ([`slash`] has the commands and the rows), and
//! while it is open the menu takes some of these keys first: Up and Down move its highlight instead of walking the
//! history, Enter runs the highlighted row instead of submitting the draft, and plain Tab completes the row instead of
//! moving focus (R-51AQN). The menu never takes focus; it opens only from a user edit (the composer's `Changed` event,
//! which neither a restored draft nor a history walk raises), and an Escape that closed it keeps it closed until the
//! next edit. With the menu closed, Enter on a built-in command typed in full runs it rather than sending it as a prompt.
//!
//! The interaction watcher and the post-dialog Escape guard are not this view's: the session pane's capture-phase
//! watcher sees every press here as it does in a terminal (R-8XZ82), and the focus module's guard swallows an Escape
//! that closed the last layer before it can reach the editor (R-REG31), so neither is repeated here.
//!
//! ## Answering by key
//!
//! While a permission request waits, the view's own key listener (never a keymap binding, R-AMSNJ) answers it: `y`
//! allows once, `a` allows always, `n` rejects, a digit picks that option, and Up, Down and Enter pick and answer.
//! Those plain keys act only while the editor is empty and no input method is composing, so a prompt being typed is
//! never read as an answer. Empty means no text and no completed attachment: a chip alone is a prompt, and Enter sends
//! it (`DirectAgentView::has_draft`, R-N40W8). With a draft, Alt with a digit answers instead, and the bar's hints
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
//! in content resets the pick to the first option and starts a new guard. A new connection always starts a new
//! guard, but keeps the pick if the content still matches. Losing the request timestamp alone must never move
//! a highlighted Reject back to an Allow listed first. An unchanged uncovered redraw keeps the record and its guard.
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
//! be shown starts over. The pick stays, since the question is still the same one.
//!
//! The guard starts again when the editor empties too (R-N40W8). A draft turns the plain keys into typing, so the moment
//! it goes they mean answers again, and the second of two quick Enters meant for a message would approve what the
//! message was about. The record remembers whether it was last drawn with a draft ([`RenderedAsk::drafted`]), which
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
//! back while one waits, has Escape put the form away before anything else, and keeps Ctrl+C from stopping the turn
//! under it (R-ATSYP).
//!
//! ## Attachments
//!
//! Files and images pasted into the editor, files dropped on the surface and anything pasted via file upload (its
//! key or the Mac Edit menu item while the surface holds focus) use the terminal's upload queue and status strip
//! (R-PGWZB, R-E2PP7). A successful upload gives the editor a removable chip. Its host path goes in
//! `SendPrompt.attachments`. A disconnected or inert surface refuses files visibly (R-ZQQ17), as does one whose
//! agent takes no more prompts, even if the attachment stays live. Unless inert, that surface still draws the draft's
//! chips beside its closed line, removable, among them those of uploads that finish after it closed (R-1S9PD).
//!
//! Each chip and each outstanding upload occupies one of the prompt's 32 slots (R-1S9PD, R-MQ6EB). A drop or paste
//! that does not fit is refused whole, before any of its uploads start. Its warning stays beside the note about an
//! unsent prompt. Submitting takes only the chips, leaving unfinished uploads for the next draft.
//!
//! ## A paste that comes too late
//!
//! On Wayland a paste of another program's text waits for that program, twice: for the view's own read, which looks for
//! files and images first, and then for the editor's own paste, which reads the text again. The agent can close (see
//! [`Closed`]) while either is on its way. The text then stays out of the kept draft, which nobody can see any more, and
//! a note says that it was not added ([`LATE_PASTE_TEXT`], R-5W6NH). [`WaitingPaste`] is what the view remembers of
//! such a paste. A closed surface holds its editor read-only, so the editor drops what its own read brings, and a read
//! still on its way when a restarted run brings the editor back is given up as well ([`TextInputState::abandon_paste`]).
//!
//! Only a paste the closing itself cut off gets the note: one that would still have landed at that moment. A paste the
//! user had already given up, by typing or moving the caret, is dropped silently as in an open editor, and so is one
//! whose read failed or found nothing (R-3FK26).
//!
//! ## Selection and copy
//!
//! The transcript selects by whole rows: a drag across rows selects them and copies them as it ends (R-D132T), and the
//! platform copy key copies them again. On Linux that is Ctrl+Shift+C, read anywhere in the surface. On a Mac the Edit
//! menu's Copy copies the rows from anywhere in the surface, the transcript's stop and a closed surface included
//! (R-NZ6AQ, R-C65ZF), and so does Cmd+C, which GPUI Kit's window root binds to its Copy wherever focus is, so it
//! reaches the surface as Kit's Copy from the editor and the transcript's stop alike. Either copies the editor's own
//! selection instead while the editor is drawn, holds focus and has text selected. A selection Kit keeps
//! in an editor that lost focus, or that a closed or inert surface no longer draws, never takes precedence. A copy is
//! what the rows show: a folded drawer's entire summary even when cut to one line, an open drawer's lines,
//! Markdown without its markers, host values escaped, paths as shortened, and stats and times as of
//! the last draw. A cut summary offers no links. The gutter and the exact reply
//! time shown only on hover stay out. A copy goes through the tracked clipboard write, so it supersedes a
//! file copy still pending (R-1JGRX). Switching to a shell tab cancels an unfinished drag without copying. A completed
//! selection survives the switch as long as its rows stay the same.
//!
//! A table's rows are selected like any others, and a copy of one has every cell, with tabs between them, however far
//! the table is panned. Copy table over a finished table takes all of its rows and leaves out times. Both use the same
//! spelling ([`RowSentence::shown_text`]), and an open row copies what it shows.
//!
//! ## Tables
//!
//! A pipe table in a reply is drawn as a grid ([`super::grid`] has its layout and why it is no scrolling region of its
//! own). The view adds what a grid needs from the pane: the row of tools over it, wheel events, links, Tab stops and
//! focus.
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
//! reaches the transcript, passing any attachment and permission buttons, the permission details' own stop, and the
//! upload strip's while it shows: capped at two lines' room, it is a scroll stop too, named by every line it holds.
//! The view's own focus handle
//! is no tab stop (see "Focus"). A press on the transcript still sends focus to the editor, since the
//! innermost focus target under a press wins and the transcript's own is the view's handle. Group headings,
//! drawer heads, body previews, link labels and shortened paths toggle by click only.
//! None adds a tab stop between the editor and transcript.
//!
//! Tables do have tab stops: a wide one itself, where Left and Right pan it and the other scroll keys scroll the
//! transcript (R-2ZY9Q), and every finished one's Copy table. In the Tab order they come before the transcript's stop,
//! so Shift+Tab from the editor goes to the transcript first however many tables there are. When the focused one goes
//! away, because the table fits now or its reply was trimmed, focus goes to the transcript.
//!
//! A pinned heading and scrollbar stand in place of rows, so no page key may go on by so much that a row passes behind
//! them unseen, whichever of these has focus (R-PW8TS).
//!
//! ## Links
//!
//! Printed web addresses and file paths in the agent's text are clickable (R-Z6HX9), found by the terminal's own rules
//! and followed through the terminal's file links; [`links`] has the rules. Each row's sentence carries its links and, if
//! it has any, a probe of its drawn text. The row's pointer handlers ask the probe which link is under the pointer, and
//! the transcript draws the file display's anchor and the refusal or status line over its top. A press on a link still
//! starts a row selection; a click on a link in a drawer's head is the link's, not a fold.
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
//! The prompt area below it starts with the activity line (R-P2FZ3), which shows the agent's state with the open turn's
//! elapsed time right beside it, then the current operation and plan. A tool call that has been open for a while shows
//! its own time after its title. Between turns there is no line and no room kept for one. It stands above the draft, so
//! the draft stays put as it comes and goes, and it is outside the transcript, so it stays in view while the user reads
//! earlier output. Nothing else in the pane shows the turn's status or clock.
//!
//! The upload strip has its own space above the activity line. The recording controls and ask bar (R-N40W8) have theirs
//! below it, so none of them covers the newest rows. The draft's chips are next, and then the prompt strip on the
//! editor's top edge: model, effort and permissions, with the queue's count and an experimental integration's `· exp`
//! at the far end ([`prompt_strip`]). Once the agent takes no more prompts a calm line replaces the editor beside any
//! remaining chips, with the strip by itself below it.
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
//! The transcript follows its newest rows while `following` is set, scrolling to the bottom on every frame, so a row
//! still growing at the bottom stays in view too. Reaching the bottom sets it (a wheel, the scroll keys, End), as do
//! the `↓ N new lines` pill and sending a prompt, and so does finding the reader exactly at the bottom, where a fold or
//! a resize can clamp them; any upward scroll the user makes clears it, however small, and the transcript then stays
//! put while the pill counts the rows appended since the reader left the bottom.
//!
//! Opening a stretch of work clears it as well, since the next output would otherwise take away what the user opened
//! it for. Until they close that work, being at the bottom without having gone there says nothing about what they want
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
//! focused one sends focus home, and so back to that stop. An inert surface draws none of these and holds none, as an
//! inert terminal holds none. The handle is no tab stop: it is only ever focused by code, and as a stop drawn before
//! the editor it would take Shift+Tab from the editor and hand it straight back, trapping the user there.

pub(crate) mod prompt_strip;
pub(crate) mod question_dock;

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::ops::Range;
use std::rc::Rc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use farhelm_helm_client::terminal::{
    Attachment, AttachmentLease, DirectAgentAttach, DirectAgentEvent, DirectAgentEvents,
    DirectAgentHandle, StreamEvent, StreamState,
};
use farhelm_input_mapping::Platform;
use farhelm_proto::FailedRun;
use farhelm_proto::approvals::PendingApproval;
use farhelm_proto::direct_agent::{
    ClearObstacle, ConfigCategory, DIRECT_AGENT_MAX_ATTACHMENTS,
    DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES, DIRECT_AGENT_MAX_QUEUED_PROMPTS, DirectAgentInput,
    DirectAgentOutput, DirectAgentPhase, NoticeKind, PendingChange, PendingKind, PermissionOption,
    PermissionOptionKind, PermissionRequest, PromptRecording, StopTarget, clear_refused,
    diff_common_lines, queued_prompt_bytes,
};
use farhelm_proto::host_appearance::HostColor;
use farhelm_proto::launch::LaunchHarness;
use farhelm_proto::text::blank_placeholder;
use farhelm_proto::ui_channel::SessionRow;
use gpui::{
    AnyElement, AnyWindowHandle, App, AppContext as _, AvailableSpace, ClipboardItem, Context,
    ElementId, Entity, ExternalPaths, FocusHandle, Hsla, InteractiveElement, IntoElement,
    KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels,
    Point, Render, ScrollHandle, SharedString, StatefulInteractiveElement, Styled, Subscription,
    Task, Window, canvas, div, point, prelude::FluentBuilder as _, px, size,
};

use super::columns::{PADDING, SLACK};
use super::geometry::{
    Cadence, Clocks, Geometry, Look, Piece, Reach, Room, RowIdentity, ends_prompt,
};
use super::grid::{Face, Grid, PINNED, RAIL, TableBlock, Tables};
use super::links::{self, LinkTarget, RowLinks, TranscriptLinks};
use super::pan::{TableId, Wheel};
use super::slash::{self, Entry, Run, Shown, Slash};
use super::table::Align;
use super::tally::{self, Stage};
use super::transcript::{
    Block, Layout, Mark, Operation, Row, RowText, Span, Summary, TableRows, Timing, Tone,
    Transcript, detail_rows, layout_lines, tool_word,
};
use crate::actions::{self, THIS_PLATFORM};
use crate::assets::TERMINAL_FONT;
use crate::components::{
    Button, HoverHelp, PasteTarget, Ring, Role, SCROLLBAR_WIDTH, Scrollbar, ScrollbarEvent,
    ScrollbarLines, Spinner, TextInput, TextInputEvent, TextInputState, Tier, Vertical,
    activate_on_click, scroll_from_controls, scroll_handle, scroll_page_beside, scroll_stop,
    scroll_stop_on, split_scroll_stop_on, with_hover_help, write_clipboard,
};
use crate::desktop::linux_title_bar;
use crate::drafts::{self, PromptDraft};
use crate::focus::{self, OnPress};
use crate::host_text::{Emphasis, HostSentence, HostText, TextProbe};
use crate::main_view::reveal_main_pane;
use crate::prompt::{ActionFrame, ShownAction};
use crate::session::{self, UiSession};
use crate::session_list::age;
use crate::terminal::attached::{BATCH, Measured, yield_now};
use crate::terminal::attachments::{self, Attachments, Offered, Paste, Unready, Uploaded};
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

/// The calm line in the editor's place once the agent's protocol session was lost while its process still ran
/// (`DirectAgentPhase::SessionLost`; the supervisor's R-ZE9PQ says when). It says what Farhelm knows, not why: an agent
/// that hangs with its stream open stays ready, so this is never "stopped responding" (R-0HQSX).
pub(crate) const LOST_TEXT: &str =
    "Lost connection to the agent. The transcript above is still available.";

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
    /// A permission request is waiting, inside a turn or between turns (R-S4ME6), or a form nobody has open.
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
    fn words(self) -> &'static str {
        match self {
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
        }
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
            Self::Waiting => "Waiting",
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
            | Self::Waiting
            | Self::Question
            | Self::Questions
            | Self::Review => false,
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

    /// Whether the agent is ready with nothing to do and nothing to wait for, which the prompt's lit elbow says without
    /// a line (R-0STE1).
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
            self.status.short_words()
        } else {
            self.status.words()
        };
        match self.glyph {
            Some(glyph) if words.is_empty() => glyph.to_owned(),
            Some(glyph) => format!("{glyph} {words}"),
            None => words.to_owned(),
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

/// A prompt the editor refuses, because the stream's codec would refuse it.
pub(crate) const TOO_LONG_TEXT: &str = "This prompt is too long to send. Shorten it and try again.";

/// A prompt or a command refused because the surface cannot reach the agent right now (reconnecting). Neither waits
/// here to go later: the supervisor holds the session's only queue (R-ATSYP), and a setting or a new conversation
/// asked for minutes ago may no longer be what the user wants. The draft and its chips stay, so sending again once the
/// agent is back is one key.
pub(crate) const NOT_CONNECTED_TEXT: &str =
    "Not connected to the agent, so this wasn't sent. Try again once it reconnects.";

/// A prompt refused because the supervisor already holds [`DIRECT_AGENT_MAX_QUEUED_PROMPTS`] for the agent, so it
/// would refuse this one too ([`DirectAgentView::queue_would_refuse`]). Said here, before the editor clears, so the
/// draft is kept.
pub(crate) const QUEUE_FULL_TEXT: &str =
    "Too many prompts are queued. Wait for some to finish and try again.";

/// A prompt refused because the prompts the supervisor holds and this one would take more than
/// [`DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES`], so it would refuse it too. One escape-heavy prompt can do that alone, and
/// a prompt the agent takes at once never waits, hence the advice.
pub(crate) const QUEUE_TOO_LARGE_TEXT: &str =
    "Queued prompts exceed the size limit. Try again once the current turn finishes.";

/// The note left when a reattach's replay does not hold the prompt that was on its way (see the module docs).
pub(crate) const UNSENT_TEXT: &str =
    "Connection dropped before this prompt was received. It's back in the editor.";

/// The note left when the supervisor refused a prompt (the warning in the transcript says why) and the view put it
/// back in the editor ([`HandedBack::Refused`]).
pub(crate) const REFUSED_TEXT: &str = "The host rejected this prompt. It's back in the editor.";

/// The note left when a taken-back prompt went back in the editor and others handed back in the same delivery went
/// to the prompt history, which only the count that follows names. A lone taken-back prompt needs no note: the user
/// asked for it.
pub(crate) const RETRACTED_TEXT: &str = "Removed from the queue and restored to the editor.";

/// Said after a put-back prompt's note when more prompts than it came back (`more`): what became of those
/// ([`came_back_text`]). `lead` is why the prompt put back came back, which its note says. When the others came back for
/// another reason the words say which, so a refused prompt is never read as one the user took back; for mixed reasons
/// they say only that they came back.
///
/// A note that quotes a prompt counts the others before the quote instead ([`before_quote`]).
pub(crate) fn more_unsent_text(lead: HandedBack, more: More, closed: bool) -> String {
    let reason = more.why.filter(|why| *why != lead);
    let words = came_back_text(&format!("{} more", more.count), reason, more, closed);
    format!(" {words}")
}

/// Why a full prompt can't take a recording.
pub(crate) fn slots_full() -> String {
    format!(
        "All {DIRECT_AGENT_MAX_ATTACHMENTS} attachment slots are in use. Remove an attachment first."
    )
}

/// Count the other prompts that came back once the lead prompt or the editor itself is gone ([`Unsent::Others`]).
/// Without the original notice, the count itself has to say why they came back and how many files to attach again.
/// The count can outlive a closed run, so check at draw time whether the closed line still takes the editor's place.
fn others_unsent_text(more: More, closed: bool) -> String {
    let prompts = match more.count {
        1 => "1 prompt".to_owned(),
        count => format!("{count} prompts"),
    };
    came_back_text(&prompts, more.why, more, closed)
}

/// The sentence on where `more`'s prompts are now, `subject` being how the note counts them and `reason` why they came
/// back, if the note has to say it. The prompt history keeps text alone, so the words also say how many attachments the
/// prompts carried, for the user to attach again.
///
/// Up has only the prompts with text ([`recallable`]). One that had only files must never be counted as in the history,
/// or the user would press Up for it and be shown some other prompt (R-A70GF, R-F8PMQ). While `closed`, a calm line has
/// taken the editor's place, so the words offer neither Up nor attaching again.
fn came_back_text(subject: &str, reason: Option<HandedBack>, more: More, closed: bool) -> String {
    let reason = reason.map_or(String::new(), |why| format!(", {},", handed_back_text(why)));
    let up = if closed { "" } else { " (Up)" };
    let is = |count| if count == 1 { "is" } else { "are" };
    let files = files_text(more.files);
    match (more.with_text, more.count - more.with_text) {
        (_, 0) => {
            let place = match more.why {
                Some(_) => format!("{} in", is(more.count)),
                None => "came back to".to_owned(),
            };
            let lost = match (more.count, more.files) {
                (_, 0) => String::new(),
                (1, _) => format!(" without its {files}"),
                (_, _) => format!(" without their {files}"),
            };
            format!("{subject}{reason} {place} the prompt history{up}{lost}.")
        }
        (0, _) => {
            let again = match (closed, more.files) {
                (true, _) => "",
                (false, 1) => " Re-attach it to send it again.",
                (false, _) => " Re-attach them to send them again.",
            };
            // For mixed reasons nothing else in the note says that these came back.
            let came = if more.why.is_some() {
                "had"
            } else {
                "came back with"
            };
            format!("{subject}{reason} {came} no text, only {files}.{again}")
        }
        (text, bare) => {
            // One file is a file-only prompt's own, since each of those has at least one.
            let rest = if more.files == 1 {
                format!("{bare} had only 1 file, which wasn't restored")
            } else {
                format!(
                    "{bare} had no text. {} attached files weren't restored",
                    more.files
                )
            };
            format!(
                "{subject}{reason} came back: {text} {} in the prompt history{up}, and {rest}.",
                is(text)
            )
        }
    }
}

/// Whether the prompt history has anything to show for a prompt or draft with this text: any text that isn't blank. A
/// prompt sent with files alone has none, and a blank entry would look like an empty editor in the middle of a walk
/// (R-F8PMQ). The history ([`DirectAgentView::history_entries`]) and the notes that say what Up recalls both ask here,
/// so a note never offers an entry the history leaves out.
fn recallable(text: &str) -> bool {
    !text.trim().is_empty()
}

/// Why a prompt came back, in the words the notes counting prompts in the prompt history use.
fn handed_back_text(why: HandedBack) -> &'static str {
    match why {
        HandedBack::Retracted => "taken back from the queue",
        HandedBack::Refused => "rejected by the host",
        HandedBack::CutOff => "unconfirmed when the connection dropped",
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
/// chips or an upload under way), which a restore must never overwrite or join (R-RBT5F): its text went to the prompt
/// history instead.
pub(crate) const RETRACTED_NAMED_TEXT: &str = "Taken back from the queue";

/// The start of the note naming a prompt the supervisor refused while the editor already held a new draft: its text
/// went to the prompt history instead.
pub(crate) const REFUSED_NAMED_TEXT: &str = "Rejected by the host";

/// The start of the note naming a prompt of unknown fate when the editor already held a new draft, or one that may have
/// gone to the agent already and so is never put back in the editor. Keep it short enough that a note about one prompt
/// shows the start of the quote in its two lines even at the minimum pane width. With others to count, the count takes
/// that room and can push the quote out of view ([`before_quote`]).
pub(crate) const UNSENT_NAMED_TEXT: &str = "Connection dropped before confirmation";

/// What a note says first about the prompt it quotes, when that prompt and any it counts are not in the editor. The rest
/// of the words before the quote are the same for all of them ([`before_quote`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lead {
    /// It was handed back beside a draft, or may have reached the agent ([`Unsent::Named`]).
    HandedBack(HandedBack),
    /// Another run replaced the one it was typed for ([`Unsent::Replaced`]). `waiting` says that it was already on its
    /// way back to the editor, so it surely was not sent.
    Restarted { waiting: bool },
}

/// Everything a note says before it quotes `prompt`, which came back: the `lead`, how many others (`more`) came back,
/// and what the user can do about them. The prompt history keeps text alone, so it gives the files that all of them
/// carried, for the user to attach again.
///
/// The note is cut to two lines, so a count after the quote would be lost behind a long prompt, and with it that other
/// prompts came back at all (R-A70GF). It says only that they came back, which holds whatever their reasons were, so a
/// reason that differs from the quoted prompt's needs no words of its own. The count comes before the hints as well: in
/// the narrowest pane these words alone can fill the two lines, and then only the count is sure to show.
///
/// Up is offered only for the prompts that have text ([`recallable`]), and where some had only files the words say for
/// how many it works, since it would show the user a different prompt in place of the others (R-A70GF).
///
/// While `closed`, no editor is drawn, so Up does nothing and no file can be attached; the words leave both out. They
/// return with the editor, since the note is drawn anew each time.
fn before_quote(lead: Lead, prompt: &Handed, more: More, closed: bool) -> String {
    let (words, hints_up) = match lead {
        Lead::HandedBack(HandedBack::Retracted) => (RETRACTED_NAMED_TEXT, true),
        Lead::HandedBack(HandedBack::Refused) => (REFUSED_NAMED_TEXT, true),
        Lead::HandedBack(HandedBack::CutOff) => (UNSENT_NAMED_TEXT, false),
        Lead::Restarted { waiting: true } => (REPLACED_UNSENT_TEXT, false),
        Lead::Restarted { waiting: false } => (REPLACED_UNCONFIRMED_TEXT, false),
    };
    let others = more.count;
    let files = prompt.1.len() + more.files;
    let with_text = usize::from(recallable(&prompt.0)) + more.with_text;
    // Only the Restart words already say "this prompt". After the others, a bare "more" would leave the note saying
    // nothing of prompts once the quote is out of view.
    let count = match (others, lead) {
        (0, _) => String::new(),
        (_, Lead::Restarted { .. }) => format!(", and {others} more came back"),
        (1, Lead::HandedBack(_)) => ", and 1 other prompt came back".to_owned(),
        (_, Lead::HandedBack(_)) => format!(", and {others} other prompts came back"),
    };
    // For a prompt alone the other leads say nothing of Up, which leaves more of the quote in view. Beside a count, Up
    // tells where the others went.
    let hints_up = (hints_up || others > 0) && with_text > 0;
    let hint = if closed {
        String::new()
    } else if !hints_up {
        match files {
            0 => String::new(),
            _ => format!(" ({})", reattach_text(others, files)),
        }
    } else if files == 0 {
        format!(" (Up recalls {})", if others == 0 { "it" } else { "them" })
    } else {
        // Up works for only some of them. This is the one place that has to say so: a prompt can't be sent with neither
        // text nor files, so where one has no text there are files to attach.
        // "Then" would say that the files go with the recalled text, so it's only for when they do.
        let (which, then) = match with_text {
            all if all == others + 1 => (String::new(), "then"),
            1 => (" the one with text".to_owned(), "and"),
            some => (format!(" the {some} with text"), "and"),
        };
        format!(
            " (press Up to recall{which}, {then} {})",
            reattach_text(others, files)
        )
    };
    format!("{words}{count}{hint}: ")
}

/// "re-attach its 1 file", or "re-attach 3 files" when the `files` are not the named prompt's alone but shared with
/// `others`.
fn reattach_text(others: usize, files: usize) -> String {
    let whose = if others == 0 { "its " } else { "" };
    format!("re-attach {whose}{}", files_text(files))
}

/// Falling back to the draft could run Farhelm's `/clear` in place of another pick, or send a partial
/// filter and its chips as a prompt in place of the agent's `/clear` or of a command an arrow picked that
/// the agent withdrew before the user saw the menu settle on it. Enter on a default highlight the agent moved before a
/// frame showing the new one went up gets it too: the command the user saw highlighted is no longer the one Enter would
/// run (R-51AQN).
const PICK_GONE_TEXT: &str = "That command is no longer shown. Choose again.";

/// The prompt strip's key hint while the slash-command menu is open and drawn, in place of "Enter sends": Enter then
/// runs the highlighted command or choice, Tab completes it into the draft, and Escape closes the menu, never the turn
/// (R-P8XKC, R-QHC43). Shift+Enter still breaks the line, which ends the one-line `/` draft the menu reads, so the hint
/// leaves it out.
pub(super) const SLASH_KEYS_TEXT: &str = "Enter runs · Tab completes · Esc closes";

/// The note naming the one prompt the agent's exit left unsent (see "Prompts and the queue"). [`Closed::unsent`] has
/// the words for several.
pub(crate) const ENDED_UNSENT_TEXT: &str = "The agent ended before this prompt was sent: ";

/// The note naming the one prompt a failed or lost session left unsent: the agent still runs, so it did not end, but it
/// takes no prompt (see "Prompts and the queue"). [`Closed::unsent`] has the words for several.
pub(crate) const CLOSED_UNSENT_TEXT: &str =
    "The agent cannot take prompts, so this one was not sent: ";

/// The start of the note naming a prompt that was waiting to go back in the editor when another run replaced the one it
/// was typed for. The host had already refused it or given it back, or an earlier snapshot had shown that it never
/// arrived, so the note can say that it wasn't sent.
pub(crate) const REPLACED_UNSENT_TEXT: &str = "The agent restarted, so this prompt wasn't sent";

/// The start of the note naming the first prompt cut off by the reattach that found another run. It claims less than
/// [`REPLACED_UNSENT_TEXT`]: a Restart can lose the row that would show the old run got the prompt (R-A70GF).
pub(crate) const REPLACED_UNCONFIRMED_TEXT: &str =
    "The agent restarted before confirming this prompt";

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

/// The editor's refusal in the app's own words alone, as a host sentence with no host part.
fn refusal_sentence(words: impl Into<SharedString>) -> HostSentence {
    HostSentence::new(REFUSAL_ID).text(words)
}

/// Why the editor refused the last submission or command, kept as its cause rather than as drawn text so that a later
/// change can tell which refusal it answers: the agent becoming ready (or its run ending) and the app reconnecting
/// retire the fixed notes that asked for exactly that, and a setting the agent advertises later retires the command
/// refusal that said it was missing ([`slash::Refusal::settled`]). Every other refusal stays until a prompt sent, a
/// command run or another refusal replaces it.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ViewRefusal {
    /// One of the app's fixed sentences: not ready, not connected, the pane closed, too long, or a queue limit.
    Static(&'static str),
    /// A value command's refusal (`/model`, `/effort`), which can quote what the user typed.
    Slash(slash::Refusal),
}

impl ViewRefusal {
    /// The sentence drawn in the editor's refusal row.
    fn sentence(&self) -> HostSentence {
        match self {
            ViewRefusal::Static(words) => refusal_sentence(*words),
            ViewRefusal::Slash(refusal) => refusal.sentence(REFUSAL_ID),
        }
    }
}

/// Whether reading the draft as `typed` would stand in for `picked`, a menu row (by [`slash::row_id`]) the user picked
/// that Enter cannot run: one the menu no longer draws, the agent withdrew, or a close lost. That is the case for the
/// agent's `/clear` (the draft could be a fragment such as `/cl`, sent with its chips as a prompt) and, while the draft
/// reads as Farhelm's `/clear`, for any row but Farhelm's own `/clear`, which would leave the conversation in place of
/// another pick (R-51AQN). `submit` refuses then, with [`PICK_GONE_TEXT`].
fn draft_stands_in_for(picked: &SharedString, typed: &Run) -> bool {
    let clear = slash::Builtin::Clear;
    *picked == slash::agent_row_id(clear.name())
        || (*typed == Run::NewConversation && *picked != slash::row_id(&Entry::Builtin(clear)))
}

/// What a prompt the supervisor holds for the agent says after its text. The supervisor's is the session's only
/// queue (R-ATSYP), so it needs no word saying whose queue it is.
pub(crate) const HELD_SUFFIX: &str = "  queued";

/// A drawer head's hover help (R-4J7VJ: every clickable control says what it does).
pub(crate) const DRAWER_HELP: &str = "Show or hide details";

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
pub(crate) const SENDING_ID: &str = "direct-agent-sending";
pub(crate) const HELD_ID: &str = "direct-agent-held";
pub(crate) const TRANSCRIPT_STOP_ID: &str = "direct-agent-transcript-stop";
pub(crate) const NOTE_ID: &str = "direct-agent-note";
pub(crate) const CLEAR_REFUSAL_ID: &str = "direct-agent-clear-refusal";
pub(crate) const UNCERTAIN_ID: &str = "direct-agent-clear-uncertain";
pub(crate) const NOTE_ROW_ID: &str = "direct-agent-note-row";
pub(crate) const REFUSAL_ID: &str = "direct-agent-refusal";
pub(crate) const REFUSAL_ROW_ID: &str = "direct-agent-refusal-row";
pub(crate) const ATTACHMENT_NOTE_ID: &str = "direct-agent-attachment-note";
pub(crate) const ATTACHMENT_NOTE_ROW_ID: &str = "direct-agent-attachment-note-row";
pub(crate) const LATE_PASTE_ID: &str = "direct-agent-late-paste";
pub(crate) const LATE_PASTE_ROW_ID: &str = "direct-agent-late-paste-row";
/// Text pasted into the prompt editor reached it only after the agent had closed (R-5W6NH). It does not say that the
/// text is still on the clipboard, since the user may have copied something else meanwhile.
pub(crate) const LATE_PASTE_TEXT: &str =
    "The prompt editor closed before your paste finished, so the text wasn't added.";
pub(crate) const STATUS_ID: &str = "direct-agent-status";
pub(crate) const EXP_ID: &str = "direct-agent-exp";
/// What marks an experimental integration on the prompt strip (R-X7A0R).
pub(crate) const EXP_TEXT: &str = "· exp";
pub(crate) const NEW_LINES_ID: &str = "direct-agent-new-lines";
pub(crate) const ENDED_ID: &str = "direct-agent-ended";
pub(crate) const CONNECTING_ID: &str = "direct-agent-connecting";
pub(crate) const ASK_DETAILS_ID: &str = "direct-agent-ask-details";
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
        FoldKey::Tool(_) | FoldKey::Thought { .. } | FoldKey::Question { .. } => "head",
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

/// How far, in pixels, a press must travel before it is a drag that selects rows rather than a click.
const DRAG_SLOP: f32 = 4.;

/// At most this many lines of a call fit above the permission buttons. Short panes can show fewer.
const ASK_DETAIL_LINES: f32 = 12.;

/// Rough height in pixels to leave for fixed-size controls with a request up. The three warnings (the unsent
/// prompt's note and the editor's refusal at two lines each, the attachment count's full row) can take eight 17 px
/// lines, the chip row 27 px and the slot the upload strip and the slash menu share 44 px ([`STRIP_ROOM`]). That
/// leaves about 145 px for the permission buttons, their key hint and the bar's spacing at the narrowest width. The note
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

/// How far from the bottom a scroll down may stop and still count as reaching the bottom, in pixels: a rounding
/// allowance, not a feature. Following, once set, is cleared by any upward scroll, however small.
const FOLLOW_SLACK: f32 = 2.;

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

/// A prompt handed to the stream that the supervisor's answer has not settled yet (see "Prompts and the queue" in the
/// module docs), drawn as `sending…`. It never holds a later prompt back; it is kept so that a disconnect, a refusal or
/// a pre-echo interrupt never loses text the user just submitted (R-A70GF, R-DBDAA).
struct InFlight {
    /// The ID it was sent with ([`DirectAgentInput::SendPrompt`]), which the supervisor's answers and its history name
    /// it by. The supervisor's measure of a queued prompt counts it ([`DirectAgentView::queue_would_refuse`]).
    id: String,
    /// The sending row follows this submission as earlier rows leave (R-SAMRN).
    /// Even identical submissions need distinct labels before the host assigns queue ids.
    label_id: u64,
    text: String,
    /// The host paths it was sent with, which go back into the editor as chips if it is handed back.
    attachments: Vec<String>,
    /// Ranges in the text sent.
    recordings: Vec<PromptRecording>,
    /// The name each of those chips showed, in the same order. The wire omits chip labels, and an upload's host
    /// name can differ from the file the user offered (the supervisor makes it shell-safe and picks a free name,
    /// R-YWXPG), so a chip handed back keeps the name the user saw only because the view kept it here.
    names: Vec<HostText>,
    /// Sent under an attachment that has since ended, so only the next snapshot can say whether it arrived.
    stale: bool,
    /// A `/clear` went out after this send, so a transcript without it doesn't show that it never went
    /// ([`DirectAgentView::settle_cut_off`]). The next send, even of the same text, has no such history.
    before_clear: bool,
    /// The view's guess, when it sent the prompt, that the supervisor would queue it rather than send it to the agent
    /// at once ([`DirectAgentView::takes_prompt_now`]). Only a stop (one bound for the agent is a turn about to start,
    /// and one bound for the queue is work only if nothing is ahead of it) and the full-queue check read it. Nothing
    /// waits on it.
    queued: bool,
    /// Some of the agent's output was lost (`OutputLost`) after this prompt went out, so the activity line stops saying
    /// `Sending` for it until something new shows it ([`DirectAgentView::prompt_on_its_way`], R-F20D9). The prompt's
    /// answer comes from the supervisor and can't be lost that way, so nothing else reads this:
    /// the prompt is still unsettled, keeps its `sending…` row, and counts for Escape and an interrupt as before.
    warned: bool,
}

impl InFlight {
    /// This prompt as handed back to the user, its chips under the names they showed when it was sent.
    fn handed(self) -> (Handed, Vec<PromptRecording>) {
        // `names` and `attachments` are parallel, both built from the same chips in `send_prompt`; a length mismatch
        // would make the zip drop attachments silently.
        debug_assert_eq!(self.names.len(), self.attachments.len());
        let chips = self.names.into_iter().zip(self.attachments).collect();
        ((self.text, chips), self.recordings)
    }
}

/// A prompt handed back to the user (R-A70GF, R-ATSYP): its text, and its attachments as the chips they would go back
/// into the editor as, each a name and a host path. A prompt this view sent keeps the names its chips showed
/// ([`InFlight::handed`]). The supervisor omits those names, so queue chips use [`named_by_path`].
/// Recordings travel alongside this pair only until we know whether the prompt can go back into the editor.
type Handed = (String, Vec<(HostText, String)>);

/// Chips for attachments known by host path alone, as the supervisor's queue lists a prompt: each is named after its
/// path's last part ([`chip_name`]).
fn named_by_path(paths: Vec<String>) -> Vec<(HostText, String)> {
    paths
        .into_iter()
        .map(|path| (HostText::from_host(chip_name(&path)), path))
        .collect()
}

/// A retraction this view asked for and the supervisor has not answered yet: the prompt as the queue listed it, so its
/// text and attachments can go back into the editor once the supervisor confirms (R-ATSYP, R-HCKBW).
struct Retracting {
    /// The queue id the request quoted, good on the attachment it was made on (R-ACCKR).
    id: u64,
    text: String,
    attachments: Vec<String>,
    recordings: Vec<PromptRecording>,
    /// The prompt's own ID, which unlike `id` holds across attachments. `None` for one queued before prompts had IDs.
    prompt_id: Option<String>,
    /// Asked under an attachment that has since ended. The queue id means nothing to the next one, whose snapshot
    /// settles it by the prompt's own ID ([`DirectAgentView::settle_stale`]).
    stale: bool,
}

/// A prompt to hand back to the editor at the next draw, which has the window the editor needs.
struct Restore {
    text: String,
    recordings: Vec<PromptRecording>,
    /// Its attachments as the chips they go back as: each one's name and host path ([`Handed`]).
    attachments: Vec<(HostText, String)>,
    /// Why it came back, which the note says.
    why: HandedBack,
    /// The prompts handed back with it, whose text, where they had any, went to the prompt history; the note counts
    /// them.
    more: More,
}

/// The prompts handed back beside another one, which did not go into the editor, as the note counts them
/// ([`more_unsent_text`], [`before_quote`]). The prompt history has the text of those that had any.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct More {
    /// How many there are.
    pub(crate) count: usize,
    /// How many of them have text, which Up recalls ([`recallable`]). The others had only files, so nothing of them is
    /// in the prompt history, and the note must not send the user there for them (R-A70GF).
    pub(crate) with_text: usize,
    /// Why they came back, when they all came back for the same reason; `None` for mixed reasons (or none at all).
    pub(crate) why: Option<HandedBack>,
    /// How many attachments they carried. The prompt history keeps text alone, so none of them comes back, and the
    /// note says how many to attach again.
    pub(crate) files: usize,
}

impl More {
    /// Count one more prompt, handed back for `why`: its `text`, and how many attachments it had.
    fn add(&mut self, why: HandedBack, text: &str, files: usize) {
        self.join(Self {
            count: 1,
            with_text: usize::from(recallable(text)),
            why: Some(why),
            files,
        });
    }

    /// Count `other`'s prompts too, keeping a shared reason only while every prompt counted has it.
    fn join(&mut self, other: More) {
        if other.count == 0 {
            return;
        }
        self.why = if self.count == 0 || self.why == other.why {
            other.why
        } else {
            None
        };
        self.count += other.count;
        self.with_text += other.with_text;
        self.files += other.files;
    }
}

/// Why a prompt the user submitted came back to them rather than staying with the supervisor (see "Prompts and the
/// queue" in the module docs). Where the prompt goes is decided the same way for all three; this picks the note's
/// words, and whether one is needed at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HandedBack {
    /// The supervisor confirmed taking it back from the queue at the user's Escape (R-ATSYP).
    Retracted,
    /// The supervisor refused it: its refusal named it, or a later prompt of ours was echoed or queued while it had no
    /// answer (R-A70GF).
    Refused,
    /// A reattach cut off the supervisor's answer, to the prompt or to a retraction of it, and the new snapshot does
    /// not account for it (R-A70GF).
    CutOff,
}

/// What one frame showed that Escape, Ctrl+C or Stop turn can act on. A press goes by the frame on screen, never by the
/// state it finds, so each names what it is aimed at and nothing newer is stopped in its place (R-HCKBW, R-TS3VJ).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Stoppable {
    /// A form open in the editor's place, which Escape puts away.
    form: bool,
    /// The user's own newest prompt still on its way, by the ID it was sent with. It is newer than every held one.
    sending: Option<String>,
    /// The newest prompt the supervisor holds, by its queue ID, which Escape takes back.
    held: Option<u64>,
    /// The newest prompt whose turn the view has not seen start ([`DirectAgentView::starting`]).
    starting: Option<Starting>,
    /// The open turn's number.
    turn: Option<u64>,
    /// The permission request shown with no turn open.
    request: Option<String>,
    /// The unanswered change the activity line named, by its [`PendingChange::id`].
    pending: Option<u64>,
}

/// A prompt that is about to start a turn, as a stop can name it before the turn has a number.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Starting {
    /// By the ID it was sent with. The supervisor finds its turn.
    Prompt(String),
    /// A launch's first prompt, or another without an ID, which only its `TurnStarted` can name
    /// ([`DirectAgentView::cancel_on_start`]).
    Unnamed,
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

/// What happened to the first prompt the agent never confirmed, or one handed back that could not go into the editor
/// (R-A70GF, R-ATSYP).
///
/// Each variant that names a prompt keeps it whole ([`Handed`]), attachments included, only to name it: a prompt of
/// attachments alone, or of blank lines and attachments, is named by its attachments ([`with_prompt`]). Nothing here
/// goes back to the editor or the prompt history.
///
/// A note stays up until the user's next send, and more prompts can come back meanwhile. Only the count then says what
/// became of those, so it only ever grows: a prompt that joins them is added to the note ([`Self::count`]), and a note
/// that takes this one's place takes its prompts over ([`Self::outside_editor`]). A closed run's note
/// ([`Self::Dropped`]) is the exception: it replaces any other, count included, and counts only prompts lost with the run
/// (R-A70GF).
enum Unsent {
    /// A handed-back prompt put back in the editor, attachments included; of `more` others the prompt history has
    /// the text alone, where they had any. Never left for a lone taken-back prompt, which the user asked for.
    ///
    /// The note says the prompt "is back in the editor". Once the draft no longer justifies that claim or the
    /// closed line replaces the editor, [`put_back_gone`] retires it (R-A70GF).
    Restored { why: HandedBack, more: More },
    /// What is left of [`Unsent::Restored`] once its prompt or the editor is gone. Nothing else speaks for the others
    /// handed back with it, so the note keeps counting them ([`others_unsent_text`]).
    Others(More),
    /// A handed-back prompt named because the editor already held a draft, or because it may have reached the agent
    /// already. The text it and `more` others had went to the prompt history, and the note says how many attachments
    /// all of them lost ([`before_quote`]).
    Named {
        why: HandedBack,
        prompt: Handed,
        more: More,
    },
    /// The first prompt lost to the agent's exit, or to its failed or lost session, and how many `others` were lost
    /// with it. Nothing keeps the text of any of them, so what this note shows is all that is left, and the count is
    /// the only word of the others ([`DirectAgentView::drop_unsendable`]).
    Dropped {
        closed: Closed,
        prompt: Handed,
        others: usize,
    },
    /// A prompt typed for a run that another run replaced. The text it and `more` others had went to the prompt
    /// history, and the note says how many attachments all of them lost ([`before_quote`]).
    Replaced {
        /// Why it had come back, for the count of a later note that takes this one's place.
        why: HandedBack,
        /// It was already waiting to go back in the editor ([`Restore`]), so it surely was not sent. Otherwise the
        /// reattach that found the new run cut it off, and the old run may have got it. Each has its own words.
        waiting: bool,
        prompt: Handed,
        more: More,
    },
}

impl Unsent {
    /// The prompts this note speaks for that are not in the editor, the one it names included, for a note that replaces
    /// it to count. A put-back prompt is the editor's, and a dropped one is gone for good, which its own note says.
    fn outside_editor(&self) -> More {
        let (why, prompt, more) = match self {
            Self::Restored { more, .. } | Self::Others(more) => return *more,
            Self::Dropped { .. } => return More::default(),
            Self::Named { why, prompt, more }
            | Self::Replaced {
                why, prompt, more, ..
            } => (*why, prompt, *more),
        };
        let mut all = more;
        all.add(why, &prompt.0, prompt.1.len());
        all
    }

    /// Count `others`, which just went to the prompt history, in this note. `false` for a note about dropped prompts,
    /// which counts only prompts whose text is gone and so gives way to a new one.
    fn count(&mut self, others: More) -> bool {
        match self {
            Self::Restored { more, .. }
            | Self::Others(more)
            | Self::Named { more, .. }
            | Self::Replaced { more, .. } => more.join(others),
            Self::Dropped { .. } => return false,
        }
        true
    }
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
    /// The calm line drawn where the editor was.
    pub(crate) fn line(self) -> &'static str {
        match self {
            Closed::Ended => ENDED_TEXT,
            Closed::Failed => FAILED_TEXT,
            Closed::Lost => LOST_TEXT,
        }
    }

    /// The note's words before the first prompt this lost, with the count of the `others` lost with it. The count comes
    /// before the quote for the reason [`before_quote`] gives. "Lost" is true of the quoted prompt too: what the note
    /// shows is all that is left of it. The words never offer Up or attaching files again, not even once a Restart
    /// brings the editor back, since there is nothing to recall.
    pub(crate) fn unsent(self, others: usize) -> String {
        match (self, others) {
            (Closed::Ended, 0) => ENDED_UNSENT_TEXT.to_owned(),
            (Closed::Failed | Closed::Lost, 0) => CLOSED_UNSENT_TEXT.to_owned(),
            (Closed::Ended, _) => {
                format!("The agent ended, so this prompt and {others} more were lost: ")
            }
            (Closed::Failed | Closed::Lost, _) => {
                format!("The agent cannot take prompts, so this one and {others} more were lost: ")
            }
        }
    }
}

/// The transcript's rows as last laid out, with each row's sentence and link targets, valid while the model's
/// generation is `generation` (see "The row cache" in the module docs).
struct RowCache {
    /// The tables among `rows`.
    tables: Vec<TableRows>,
    /// The times beside `rows`.
    clocks: Clocks,
    /// One row is a delimiter that may still go away ([`super::transcript::Layout::pending`]).
    pending: bool,
    generation: u64,
    rows: Vec<Row>,
    positions: super::transcript::SinceDraw,
    sentences: Vec<RowSentence>,
}

/// What a row draws and copies, with its links found.
pub(super) struct RowSentence {
    /// Its texts in reading order, each with how many of the links are in it. Only a table row has more than one.
    pub(super) texts: Vec<(HostSentence, usize)>,
    /// What each link does, numbered through all the texts.
    targets: Vec<LinkTarget>,
}

impl RowSentence {
    fn one((sentence, targets): (HostSentence, Vec<LinkTarget>)) -> Self {
        Self {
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
    /// The pill's count.
    new_lines: usize,
    /// What to hold in place, if the reader isn't following.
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
    Limit(String),
}

/// An ordinary paste into the prompt editor whose text may still be on its way, remembered so that the agent closing
/// meanwhile can be told to the user (the module docs, "A paste that comes too late"). Only the newest is kept: pasting
/// again gives up the older paste's claim to a note. So when the agent closes with two pastes on their way and the newer
/// one brings no text, nothing says that the older one's text was dropped.
struct WaitingPaste {
    target: PasteTarget,
    /// The view has handed the text back, and the editor's own read is the one still waiting. The task watches for that
    /// read's turn ([`DirectAgentView::editor_read_answered`]). `None` while the view's own read waits.
    with_editor: Option<Task<()>>,
    /// The agent closed while the view's own read was waiting and the paste would still have landed, or it had closed
    /// already when the user pasted, into an editor still on screen until the next frame. What that read brings is not
    /// known yet, so the note waits for it: text gets the note, even if the surface has opened again by then, while
    /// files and images are offered as ever.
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

    /// Input checks the clock itself even if the redraw hasn't run yet.
    fn elapsed(&self, cx: &App) -> bool {
        self.cell
            .as_ref()
            .and_then(|cell| cell.get())
            .is_some_and(|shown| {
                cx.background_executor()
                    .now()
                    .saturating_duration_since(shown.at)
                    >= ASK_GUARD
            })
    }
}

/// The action and ordered choices a key or click would answer. The guard starts over when these, the request ID or
/// the connection change (R-N40W8, R-K1HWE). Request time is display metadata. A reconnect can lose it without
/// changing the question, in which case the new guard must still leave a highlighted Reject where the user put it.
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
    /// A new presentation starts at the first row even if a reconnect preserves a pick further down.
    options: ScrollHandle,
    /// Each option has its own presentation gate. Scrolling a different option into view must not disable
    /// one that remained visible, and a redraw for a key can precede presentation (R-TS3VJ).
    visible: Rc<RefCell<Vec<ActionFrame<bool>>>>,
    /// The primary press that began on a fully shown, eligible button of this drawing. GPUI can
    /// retain its pending click while scrolling, including from a partly clipped button.
    pressed: Option<(usize, Point<Pixels>)>,
    /// Emptying the draft restarts this pause without forgetting which options were in view.
    guard: AnswerGuard,
    /// Whether the editor held a draft ([`DirectAgentView::has_draft`]) when the bar was last drawn. A draw that finds
    /// the draft gone starts the guard again (R-N40W8). [`DirectAgentView::ask_ready`] also asks for it: a key-down draws
    /// a changed window before anything handles it, but a click does not, and one landing in between must wait as well.
    drafted: bool,
    /// The option Up and Down picked, which Enter in an empty editor answers.
    pick: usize,
}

impl RenderedAsk {
    /// The user can no longer see the bar or act on it, or is only now getting it back. Forget everything that says
    /// they have seen it: the guard's start, each option's presentation and a press under way. Dropping the guard cell
    /// cancels any pending callback for that drawing. The next uncovered draw starts over
    /// ([`DirectAgentView::ask_bar`]).
    ///
    /// The pick and the scroll positions stay. It is the same question, and moving a highlighted Reject back to the
    /// Allow listed first would be worse than any guard (R-N40W8, R-K1HWE).
    fn disarm(&mut self) {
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

    /// All answer paths use this check. A reveal leaves the editor's pick and the request's guard alone.
    fn presented(&self, index: usize, window: &Window) -> bool {
        Self::whole(&self.options, index, window)
            && self.visible.borrow()[index]
                .current()
                .as_ref()
                .and_then(ShownAction::shown)
                == Some(&true)
    }
}

/// An entry the prompt history holds besides the transcript's prompts and the queues ([`DirectAgentView::cleared`]).
enum Kept {
    /// A draft that never went out: one the user cleared with Ctrl+C, or the draft a history walk set aside when the
    /// walk ended any way but stepping back to it ([`DirectAgentView::end_history_walk`], R-F8PMQ). It is in the
    /// editor's spelling, with the record of a command name Farhelm wrote into it ([`slash::Completed`]: Tab's, or a
    /// recalled or put-back prompt's), if that name was still intact. The text is already escaped where Farhelm wrote a
    /// name, so without the record a recalled entry could only go out as shown, never as the command or prompt it was.
    Draft(String, Option<slash::Completed>),
    /// A prompt that went out and was handed back while the editor held a draft, as its raw text. It is read for the
    /// editor at each walk ([`DirectAgentView::read_back`]), like the transcript's prompts, so it meets what the view
    /// knows then, not what it knew when the prompt came back.
    Prompt(String),
}

/// A walk through the prompt history: the entry shown, and the draft to put back past the newest one.
///
/// While a walk is under way the editor shows an entry, not the user's draft, so the draft set aside here is what the
/// UI session keeps for the session ([`DirectAgentView::keep_draft`], R-F8PMQ). The chips are not set aside: they stay
/// on the view, shared by every entry the walk shows, and are kept as they stand.
///
/// A walk outlives its editor being hidden: an inert surface, and a run that ended, failed or lost its session
/// (R-0HQSX), stop drawing the editor without ending the walk, and nothing ends it while no key can reach the editor.
/// That needs no unwinding, since keeping goes through the walk either way: the view's own changes that still come
/// while the editor is hidden (an upload finishing after a failed setup) keep the draft set aside here, not the entry
/// shown. An editor drawn again on this view (the surface shown again, a Restart's run that takes prompts) finds the
/// walk where it stood, still showing its entry. That entry may be gone from the history by then (a failed run drops
/// what the host held), so the arrows must still be able to end the walk with no entry left to step to
/// ([`DirectAgentView::browse`]).
struct Browse {
    index: usize,
    /// The editor's text when the walk began, in the editor's own spelling.
    draft: String,
    /// The draft's completed agent command, set aside while the walk shows other entries: an entry is not what Tab
    /// completed, even when it starts with the same name, and the walk's way back to the draft restores it.
    completed: Option<slash::Completed>,
    /// A pick the menu lost over the draft ([`slash::Slash::lost`]), set aside the same way: an entry that reads the
    /// same is a prompt of its own, and the way back restores the pick.
    lost: Option<slash::LostPick>,
}

impl Browse {
    /// The list can shrink while an entry is on screen. Either direction on an empty list must
    /// miss, so the next arrow gets the user back to their draft.
    fn step(mut self, older: bool, newest: usize) -> Self {
        self.index = if older {
            self.index.min(newest).saturating_sub(1)
        } else {
            self.index + 1
        };
        self
    }

    /// On a miss the UI session already holds the right draft. Restore its command and lost
    /// pick without saving anything to history or disturbing the note about that draft.
    fn show(
        self,
        entries: &[(String, Option<slash::Completed>)],
        slash: &mut Slash,
    ) -> (String, Option<Self>) {
        if let Some((text, completed)) = entries.get(self.index) {
            // Only the record distinguishes a command shown escaped from the same literal text
            // typed by the user. Enter needs it to recover the raw name (R-51AQN).
            slash.completed = completed.clone();
            (text.clone(), Some(self))
        } else {
            slash.completed = self.completed;
            slash.lost = self.lost;
            (self.draft, None)
        }
    }

    /// The draft set aside as the UI session keeps it: its text, the completed command it still holds intact, and the
    /// pick the menu lost over it. No menu is open over a set-aside draft (the walk closed it), so a lost pick is the
    /// only pick it can carry, and only while it was lost over this very text.
    fn kept(&self) -> (String, Option<slash::Completed>, Option<SharedString>) {
        let completed = self
            .completed
            .clone()
            .filter(|completed| completed.intact(&self.draft));
        let pick = self
            .lost
            .as_ref()
            .filter(|lost| lost.draft == self.draft)
            .map(|lost| lost.row.clone());
        (self.draft.clone(), completed, pick)
    }
}

/// Actions that replace the draft, whether or not the editor was showing a history entry.
/// Only the arrows restore the draft instead (see [`Browse::show`]).
enum HistoryExit {
    /// Kit reported a change to the text, including an undo.
    Edit,
    /// The paste already invalidated an escaped name. The editor may never report a text change.
    Paste,
    /// Ctrl+C over text. The editor has already been emptied, so carry what it showed.
    Interrupt(String),
    /// The prompt went out, taking the current chips with it.
    Sent,
    /// A dispatched /clear leaves any chips for the next prompt.
    Clear,
    /// A dispatched /model or /effort leaves chips on the same draft.
    Setting,
}

impl HistoryExit {
    /// Take the walk once, even when an edit callback follows a paste. Ctrl+C saves the shown
    /// entry first so Up reaches the displaced draft first among kept entries. A menu pick is
    /// specific to the old draft, but an intact command name still determines what Enter sends.
    /// History holds no chips, so even a draft with attachments adds no entry if it has no text.
    /// Only an editor with neither text nor chips counts as empty (R-A70GF).
    fn apply(
        self,
        history: &mut Option<Browse>,
        kept: &mut Vec<Kept>,
        unsent: &mut Option<Unsent>,
        slash: &mut Slash,
        has_chips: bool,
        empty: bool,
    ) {
        let mut save = |text: String, completed: Option<slash::Completed>| {
            if !text.is_empty() {
                let intact = completed.filter(|name| name.intact(&text));
                kept.push(Kept::Draft(text, intact));
            }
        };
        let walked = history.is_some();
        let retire = match self {
            Self::Interrupt(text) => {
                save(text, slash.completed.take());
                slash.lost = None;
                !has_chips
            }
            Self::Sent => {
                slash.lost = None;
                *unsent = None;
                false
            }
            // After /clear any chips belong to the next prompt. A setting keeps them on this one.
            Self::Clear => true,
            Self::Setting => !has_chips,
            // The recalled text can't belong to the returned prompt. Only its chips can remain.
            Self::Edit => empty || (walked && !has_chips),
            Self::Paste => walked && !has_chips,
        };
        if let Some(walk) = history.take() {
            save(walk.draft, walk.completed);
        }
        if retire {
            put_back_gone(unsent);
        }
    }
}

/// Retire only the claim about the editor. The count and lost files can be the only trace
/// of other prompts returned to history alongside this one (R-A70GF).
fn put_back_gone(unsent: &mut Option<Unsent>) {
    if let Some(Unsent::Restored { more, .. }) = unsent {
        *unsent = (more.count > 0).then_some(Unsent::Others(*more));
    }
}

/// The transcript rows a press selects, as row indices.
#[derive(Clone, Copy, Debug)]
struct Selection {
    anchor: usize,
    head: usize,
    /// Where the press began, for the drag's slop.
    origin: Point<Pixels>,
    /// The button is still down.
    dragging: bool,
    /// The press travelled past the slop: a drag, which selects and copies, not a click.
    moved: bool,
}

impl Selection {
    /// The selected rows, first to last.
    fn rows(&self) -> std::ops::RangeInclusive<usize> {
        self.anchor.min(self.head)..=self.anchor.max(self.head)
    }
}

/// The prompt editor and its one subscription ([`TextInputState::subscribe`]).
struct Composer {
    state: TextInputState,
    /// Kit asks for a redraw even if told the same cap again.
    max_rows: usize,
    /// Whether there's room to keep the menu's minimum height above a permission request.
    room_for_menu: bool,
    /// Whether the draft can keep its position when an approval arrives.
    room_for_padding: bool,
    _events: Subscription,
}

/// A directly integrated agent's main surface. See the module docs.
pub struct DirectAgentView {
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
    /// The stream's report while it comes back by itself (the reconnect card's phase and reason lines).
    recovery: Option<chrome::Recovery>,
    /// The owner's hold covered the card as this recovery began (the terminal's rule: a Restart's own reattach).
    recovery_held: bool,
    /// The stream error once protocol faults ran past the restarts' bound.
    fault: Option<SharedString>,
    /// The current attachment, which input is stamped with.
    attachment: Option<Attachment>,
    /// The current attachment's snapshot has not arrived yet.
    awaiting_snapshot: bool,
    /// The run the current attachment's snapshot named, until the attachment goes live and binds the prompts on their
    /// way to it ([`DirectAgentView::bind_run`]). `None` for the first snapshot applied, which establishes `run`
    /// instead.
    attached_run: Option<FailedRun>,
    /// The run the prompts on their way belong to: the first applied snapshot's, then each later one's once it went
    /// live. `None` until a snapshot has been applied.
    run: Option<FailedRun>,
    /// The current attachment's replay is over (its marker, or the idle bound).
    caught_up: bool,
    /// The current attachment is live: caught up, with its snapshot applied.
    live: bool,
    transcript: Transcript,
    /// The prompts this view sent that the supervisor's answer has not settled yet, oldest first (see "Prompts and the
    /// queue" in the module docs).
    in_flight: VecDeque<InFlight>,
    next_send_label: u64,
    /// The retraction this view asked for and the supervisor has not answered yet. At most one: a press while it waits
    /// does nothing, since the newest prompt is the one it is taking back.
    retracting: Option<Retracting>,
    /// What each render drew for Escape, Ctrl+C and Stop turn to act on, once that frame is on screen, not merely drawn
    /// (R-TS3VJ, [`Stoppable`]). The same things drawn again keep their snapshot, so streaming output never makes a
    /// press wait for a frame.
    ///
    /// Offered per [`Self::connection`], since turn numbers start again with a Restart and an earlier run's turn 1
    /// would pass for the new one. Cleared whenever the conversation leaves the screen or is covered: out of view
    /// ([`DirectAgentView::tab_hidden`]), inert, cut off from its stream or under the reconnect card. The frame that
    /// uncovers it usually shows the same things, and would otherwise count as on screen before it is.
    escape_frame: ActionFrame<Stoppable, u64>,
    /// The prompt that a press last asked to stop and whose turn hasn't been seen to start, with when it was first
    /// asked. The next press goes on to what else is shown, since the supervisor may have refused the prompt without
    /// the view ever hearing of it (R-A70GF). Its turn takes the time over ([`Self::stopping`]).
    stopped_prompt: Option<(String, Instant)>,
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
    /// Drafts the user cleared with Ctrl+C or left behind by ending a history walk, and prompts handed back that found
    /// the editor holding a draft, oldest first, for the prompt history ([`Kept`]). It lives and dies with the view;
    /// only the editor's own draft is kept for the UI session (`drafts::PromptDrafts`, R-F8PMQ).
    cleared: Vec<Kept>,
    /// The prompt history walk under way, if any.
    history: Option<Browse>,
    /// The waiting request as the ask bar drew it, which the answer keys and the option buttons act on. Released as
    /// soon as an applied event leaves another request, or none, waiting first ([`Self::release_rendered_ask`]), so a
    /// resolved request's action outlives its resolution nowhere, drawn or not (R-9AFFA).
    rendered_ask: Option<RenderedAsk>,
    /// Whether an agent approval card was waiting when [`Self::follow_store`] last looked. It only tells a change from
    /// the store's other updates. Whether the bar can be answered is always read from the store
    /// ([`approval_card_open`]), since a key can arrive before this is brought up to date.
    approvals_open: bool,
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
    /// Like the chips these belong to the draft, even while history shows another entry.
    /// Only stepping back to that draft can restore its ranges (R-04EA0).
    recordings: Vec<PromptRecording>,
    /// Never reuse an id in this view. A click from an older frame must still name the upload the button showed.
    next_chip_id: usize,
    /// The newest paste waiting for its clipboard read, an ordinary paste into the editor or a paste via file upload;
    /// each waits for the one before it, as an attached terminal's do.
    paste: Option<Task<()>>,
    /// The newest ordinary paste whose text may still be on its way, to the view or to the editor's own paste.
    waiting_paste: Option<WaitingPaste>,
    /// The window of the newest ordinary paste since the surface last closed. Agent output arrives without a window, and
    /// only one can say whether the editor still holds focus, or give up what the editor is still reading. Kept apart
    /// from [`Self::waiting_paste`], because the editor can still wait for a paste the view no longer remembers.
    paste_window: Option<AnyWindowHandle>,
    /// The agent closed before a paste's text arrived, so the text was not added ([`LATE_PASTE_TEXT`]). Apart from
    /// [`Self::attachment_refusal`], because only a later offer or a submission may replace that one (R-1S9PD). Goes
    /// once the surface opens again, and with the next edit, paste or prompt when the text came after that.
    late_paste: bool,
    /// The selected transcript rows.
    selection: Option<Selection>,
    /// The transcript's web addresses and file paths, and the hover, press, display and refusal they drive
    /// ([`links`]).
    pub(super) links: TranscriptLinks,
    /// A ready agent's `UserPrompt` came and the view is waiting for its turn's start. The next `TurnStarted`,
    /// `TurnFinished`, `Exited` or snapshot clears this flag. The user can already interrupt the turn, and a prompt
    /// sent meanwhile to an agent that takes none mid-turn is one the supervisor will queue
    /// ([`DirectAgentView::takes_prompt_now`]). The activity line reads `Sending` until then
    /// ([`DirectAgentView::prompt_on_its_way`]). It holds how a stop names that prompt.
    turn_pending: Option<Starting>,
    /// One stop pressed after a prompt that only its turn's start can name ([`Starting::Unnamed`]), good only for the
    /// next output on this usable attachment (R-DBDAA). Repeated presses in that gap still ask for one stop. A new
    /// submission or losing the ability to send ends the wait even if no output comes. It holds when it was first
    /// pressed, which its turn takes over ([`Self::stopping`]).
    cancel_on_start: Option<Instant>,
    /// A prompt to put back in the editor at the next draw, which has the window it needs: one of unknown fate after a
    /// reattach, or one the supervisor confirmed taken back from the queue.
    restore: Option<Restore>,
    /// The prompt warning stays visible even when an attachment is refused (R-1S9PD).
    unsent: Option<Unsent>,
    /// Why the view refused a `/clear`, or a pick the menu no longer shows ([`PICK_GONE_TEXT`]). A line of its own,
    /// because a refused command must leave an existing upload warning visible.
    clear_refusal: Option<SharedString>,
    /// The supervisor refused a `/clear`, which had emptied the editor as it went out. The next draw of the editor
    /// gives the command back ([`Self::put_clear_back`]).
    clear_back: bool,
    /// A send missing on reattach after a clear. Keep it beside the editor, clear of the upload strip.
    uncertain_before_clear: Option<HostSentence>,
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
    /// [`Self::unsent`]: a refusal never takes the place of the note about a prompt that may not have gone, and both
    /// show beside the editor (R-A70GF).
    refusal: Option<ViewRefusal>,
    /// A count refusal stays beside the unsent prompt until a later offer or successful submission supersedes it.
    /// An earlier upload can still be finishing.
    attachment_refusal: Option<AttachmentRefusal>,
    /// The slash-command menu's state besides the draft ([`slash`]).
    slash: Slash,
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
    /// The request, open form or minimized form's Answer row, whichever is closest above the prompt strip.
    /// Context help can use the space between them (e.g. attachment chips) but must leave the answers uncovered.
    context_clearance: Option<Rc<crate::components::HelpClearance>>,
    /// Made at the first draw, which has the window a text input needs.
    composer: Option<Composer>,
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
    /// The reconnect card's animation, held while the card is drawn in an active window.
    spinner: Option<Spinner>,
    /// The activity line's animation, held while its dots are drawn moving (see "Motion" in the module docs).
    dots: Option<ticker::Pulsing>,
    card_scroll: ScrollHandle,
    frame: Option<HostColor>,
    /// The session's agent type is an experimental integration (`LaunchHarness::is_experimental`).
    experimental: bool,
    /// The session's agent as the slash-command menu marks and names the commands it advertises, from the pushed row
    /// ([`agent_origin`]).
    agent: slash::AgentOrigin,
    /// The session's tunnels, which the terminal set hands its shell tabs, as the agent terminal's are.
    tunnels: Entity<Tunnels>,
    /// One subscription for every age and elapsed count on the surface.
    clock: Option<(Cadence, ticker::Clock)>,
    /// Copy must use the frame's clock even if the next tick falls between drawing and copying.
    drawn_at: SystemTime,
    /// Told the pane's size after each frame, so the set can fit its hidden shell tabs.
    measured: Option<Measured>,
    _session: [Subscription; 2],
    _store: session::ObservingCurrent,
    _size_steps: Subscription,
    _tunnels: Subscription,
    /// Redraws the bar of a recording kept at this session.
    _kept: Option<Subscription>,
    _attachments: Subscription,
    /// Uploads start from controls on a drawn surface. Their completion needs the window to update Kit's editor.
    _uploaded: Option<Subscription>,
    /// Changes when a recording already sent may no longer submit itself: the view was lost, even for a moment (a
    /// parked set stays live), or the user ran `/clear` (R-27FD6). It doesn't say that the user left.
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
        // A retiring session notifies its observers; one that is dropped outright never does, hence both.
        let subscriptions = [
            cx.observe(session, |view, session, cx| {
                if session.read(cx).is_retired() {
                    view.retire(cx);
                }
            }),
            cx.observe_release(session, |view, _, cx| view.retire(cx)),
        ];
        let tunnels = Tunnels::for_session(&target.session, cx);
        let tunnel_watch = cx.observe(&tunnels, |_, _, cx| cx.notify());
        let kept_watch = crate::voice::recordings::watch(cx);
        let store = session::observe_current(cx, |view: &mut Self, cx| view.follow_store(cx));
        let size_steps =
            cx.observe_global::<text_size::State>(|view, cx| view.follow_text_size(cx));
        // The session's carried upload lines are the terminal set's to hand out: to the shown shell tab, or to this
        // surface's attachments when it is what the pane shows (`TerminalSet::take_carried`), so it takes none itself.
        let transfers = session.read(cx).transfers().cloned();
        let links = TranscriptLinks::new(
            target.session.clone(),
            transfers.clone(),
            tunnels.clone(),
            cx,
        );
        let attachments =
            cx.new(|cx| Attachments::new(target.session.clone(), false, transfers, cx));
        // The text size shortcut steps while this surface is open, a session with no shell tab included.
        text_size::enroll(cx.weak_entity(), cx);
        let attachment_watch = cx.observe(&attachments, |_, _, cx| cx.notify());
        let mut view = DirectAgentView {
            frame: chrome::frame_color(&target.session, cx),
            experimental: is_experimental(&target.session, cx),
            agent: agent_origin(&target.session, cx),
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
            attached_run: None,
            run: None,
            caught_up: false,
            live: false,
            transcript: Transcript::default(),
            in_flight: VecDeque::new(),
            next_send_label: 0,
            retracting: None,
            escape_frame: ActionFrame::default(),
            stopped_prompt: None,
            stopping: None,
            unanswered: None,
            exit: Exit::Stop,
            drawn_instant: None,
            cleared: Vec::new(),
            history: None,
            rendered_ask: None,
            approvals_open: approval_card_open(cx),
            connection: 0,
            drawn_connection: None,
            shown_connection: 0,
            next_ask_drawing: 0,
            attachments,
            chips: Vec::new(),
            recordings: Vec::new(),
            next_chip_id: 0,
            paste: None,
            waiting_paste: None,
            paste_window: None,
            late_paste: false,
            selection: None,
            links,
            turn_pending: None,
            cancel_on_start: None,
            restore: None,
            unsent: None,
            clear_refusal: None,
            clear_back: false,
            uncertain_before_clear: None,
            cache: None,
            geometry: Geometry::default(),
            rendering: Rendering::default(),
            tables: Tables::default(),
            table_wake: None,
            table_room: px(0.),
            pointer: None,
            refusal: None,
            attachment_refusal: None,
            slash: Slash::default(),
            answering: None,
            dock: None,
            docks: 0,
            left_dock: None,
            last_editor_activity: None,
            pane_height: px(0.),
            pane_width: px(0.),
            strip_fit: prompt_strip::StripFit::default(),
            context_clearance: None,
            composer: None,
            scroll: ScrollHandle::new(),
            following: true,
            seen_end: 0,
            drawn_offset: Rc::new(Cell::new(px(0.))),
            jump: false,
            retired,
            // No tab stop: see "Focus" in the module docs.
            focus: cx.focus_handle(),
            transcript_stop: cx.focus_handle().tab_stop(true),
            focus_in: None,
            activation: None,
            inert: false,
            spinner: None,
            dots: None,
            card_scroll: ScrollHandle::new(),
            tunnels,
            clock: None,
            drawn_at: UNIX_EPOCH,
            measured: None,
            _session: subscriptions,
            _store: store,
            _size_steps: size_steps,
            _tunnels: tunnel_watch,
            _kept: kept_watch,
            _attachments: attachment_watch,
            _uploaded: None,
            voice_generation: 0,
            hidden: false,
        };
        view.open(cx);
        view
    }

    // ---- What the session view and the set ask ---------------------------------------------------------------------

    /// The surface's focus handle, for the focus coordinator, as an attached terminal's is: the session view makes it
    /// home and passes it to [`focus::choose_terminal`]. Focus that lands on it goes on to the prompt editor (see
    /// "Focus" in the module docs). Never focus it any other way.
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

    /// Tell `measured` the pane's size after each frame the surface is drawn in, as an attached terminal does
    /// (`AttachedTerminal::on_measured`), so the set fits its hidden shell tabs to the pane they would be shown in.
    pub(crate) fn on_measured(&mut self, measured: Measured) {
        self.measured = Some(measured);
    }

    /// The set chose a shell tab or the session pane parked this set. Withdraw the row probes until the next
    /// draw and disarm dictation. The agent and the prompts on their way stay live in the background.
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
        self.disarm_guards();
        self.drawn_connection = None;
        // Coming back to the tab is not typing in it, so a form found waiting then may open at once.
        self.last_editor_activity = None;
        self.escape_frame.clear();
        self.interrupt_voice(Stopped::Switched, cx);
        self.cancel_gesture(cx);
        self.tables.let_go();
        self.table_wake = None;
        // The slash menu closes only once a frame leaves the editor out, so a press held on one of its rows could still
        // run that row, `/clear` included, on the hidden conversation. `cancel_gesture` is only about the transcript's
        // own link press and row drag.
        self.slash.pressed = None;
        self.links.hidden(cx);
        self.clock = None;
        self.spinner = None;
        self.dots = None;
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
        // Both ways: the veil ends a press under way before the next draw, and lifting it must not leave a guard that
        // ran out underneath, or the first key would answer before the uncovered bar is shown (R-K1HWE).
        self.disarm_guards();
        if inert {
            self.interrupt_voice(Stopped::Disconnected, cx);
            self.cancel_on_start = None;
            self.escape_frame.clear();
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
            self.links.went_inert(cx);
            // The scrollbar goes with its drag, so it never reports the release.
            self.tables.let_go();
            // Nor a press held on a slash-menu row, which would run if the surface came back before the menu closed with
            // the next frame (R-51AQN).
            self.slash.pressed = None;
        } else if self.is_live() {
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

    /// The current attachment's stamp, for tests whose premise is that two attachments share one: a stream a protocol
    /// fault restarts numbers its attachments from 1 again ([`Self::connection`] is what tells them apart).
    #[cfg(test)]
    pub(super) fn attachment(&self) -> Option<Attachment> {
        self.attachment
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
    /// file status line, so a save that ends meanwhile has to be reported somewhere else.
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
    fn note_conversation(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.drawn_connection = self.conversation_uncovered().then_some(self.connection);
        if self.drawn_connection.is_none() || self.conversation_shown() {
            return;
        }
        let view = cx.weak_entity();
        crate::prompt::when_shown(window, move |_, cx| {
            let _ = view.update(cx, |view, _| {
                if view.conversation_uncovered() && view.drawn_connection == Some(view.connection) {
                    view.shown_connection = view.connection;
                }
            });
        });
    }

    /// Whether the user handed this surface work it has not settled yet: a prompt went out and the supervisor's answer
    /// has not come back, a retraction waits for its confirmation, the answer to a question is on its way, or a prompt
    /// (cut off by a reattach, or taken back) waits to be put back in the editor.
    ///
    /// The session pane asks when the user selects another session. While this holds, it keeps the surface, its set
    /// and their attachment instead of dropping them with the pane, so that answer still settles the prompt, and a
    /// confirmed retraction still reaches the editor, while the user looks elsewhere (R-CZFGC). Prompts the supervisor
    /// holds do not count: they are the supervisor's, whether or not a surface is open (R-ATSYP). A draft does not
    /// count either: it outlives the surface on its own (R-F8PMQ).
    pub(crate) fn holds_submitted_work(&self) -> bool {
        !self.in_flight.is_empty()
            || self.retracting.is_some()
            || self.restore.is_some()
            || self.answer_on_its_way()
    }

    /// Whether a note beside the editor names a prompt whose only copy is this surface: one it dropped instead of
    /// sending, because the agent ended, failed to set up or lost its protocol session; one a reattach cut off before a
    /// `/clear` whose delivery it cannot vouch for (R-A70GF); or one handed back to the prompt history rather than the
    /// editor, taken back, refused, cut off or left by a run that another replaced, with any others handed back beside
    /// one put back (R-ATSYP). The prompt history is the surface's own, not the kept draft (R-F8PMQ).
    ///
    /// The session pane keeps a parked surface while this is true, so such a prompt is still named, and still in the
    /// prompt history, when the user comes back rather than vanishing with the surface (R-CZFGC). Whether it also
    /// parks one on a switch is [`Self::parks_on_switch`]'s call. A prompt put back in the editor alone is not
    /// counted: the kept draft holds it.
    pub(crate) fn names_unsent_work(&self) -> bool {
        let named = match &self.unsent {
            Some(
                Unsent::Replaced { .. }
                | Unsent::Dropped { .. }
                | Unsent::Named { .. }
                | Unsent::Others(_),
            ) => true,
            Some(Unsent::Restored { more, .. }) => more.count > 0,
            None => false,
        };
        named || self.uncertain_before_clear.is_some()
    }

    /// Whether the session pane parks this surface when the user selects another session (R-CZFGC): it holds
    /// submitted work ([`Self::holds_submitted_work`]), or a note names a prompt whose only copy it holds
    /// ([`Self::names_unsent_work`]) and the run can still take prompts.
    ///
    /// The note's lifetime is what decides it. On a run that takes prompts the note stays until the user's next send,
    /// so a set parked for it is released once the user sends and switches away again. A run that cannot take prompts
    /// (ended, failed to set up, lost its protocol session) refuses every send, so its note never goes; parking for it
    /// on every switch would hold the set, its streams and its lease for as long as the session lists. Such a note
    /// keeps a set the pane parked already, until the user comes back and reads it, and then goes with the surface on
    /// the next switch: shown once, as notes were before the prompt history held them.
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

    /// Whether the stream dropped and is coming back by itself, which the reconnect card says: from `Reconnecting`
    /// until the attachment it comes back on is live.
    pub fn reconnecting(&self) -> bool {
        self.recovery.is_some() && self.fault.is_none() && !self.retired
    }

    /// The user's Reconnect now: skip what is left of the wait, as `AttachedTerminal::reconnect_now` does.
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

    /// The row of a pick the menu lost over the current draft, for tests: the premise of the lost-pick tests.
    #[cfg(test)]
    pub(crate) fn lost_pick(&self, cx: &App) -> Option<SharedString> {
        let text = self.composer.as_ref()?.state.text(cx).to_string();
        self.slash.lost_pick(&text).cloned()
    }

    /// The prompts on their way, oldest first, for tests.
    #[cfg(test)]
    pub(crate) fn in_flight(&self) -> Vec<String> {
        self.in_flight
            .iter()
            .map(|in_flight| in_flight.text.clone())
            .collect()
    }

    /// The IDs the prompts of [`Self::in_flight`] were sent with, in the same order, for tests: what the host's answers
    /// name them by.
    #[cfg(test)]
    pub(crate) fn in_flight_ids(&self) -> Vec<String> {
        self.in_flight
            .iter()
            .map(|in_flight| in_flight.id.clone())
            .collect()
    }

    /// For each prompt on its way, oldest first, whether the view guessed the supervisor would queue it rather than
    /// send it to the agent at once ([`InFlight::queued`]), for tests: the premise of the tests whose outcome hangs on
    /// that guess (a stop right after a send).
    #[cfg(test)]
    pub(crate) fn bound_for_queue(&self) -> Vec<bool> {
        self.in_flight
            .iter()
            .map(|in_flight| in_flight.queued)
            .collect()
    }

    /// The id of the prompt this view asked the supervisor to take back, while it waits for the answer, for tests.
    #[cfg(test)]
    pub(crate) fn retracting(&self) -> Option<u64> {
        self.retracting.as_ref().map(|retracting| retracting.id)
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
        self.chips.iter().map(|chip| chip.path.clone()).collect()
    }

    /// The prompt history's entries as the editor would show them, oldest first, for tests: what a walk can reach,
    /// without walking it.
    #[cfg(test)]
    pub(crate) fn history(&self, cx: &App) -> Vec<String> {
        self.history_entries(cx)
            .into_iter()
            .map(|(text, _)| text)
            .collect()
    }

    /// The oldest prompt on its way, for tests.
    #[cfg(test)]
    pub(crate) fn sending(&self) -> Option<&str> {
        self.in_flight
            .front()
            .map(|in_flight| in_flight.text.as_str())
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
        self.slash.highlighted.clone()
    }

    /// Apply one agent output at once, for tests: unlike the fake stream, inside the caller's update, so a test can
    /// change the agent's state and run a frame request's callbacks before any draw, in the order GPUI's frame loop
    /// does.
    #[cfg(test)]
    pub(crate) fn output_now(&mut self, output: DirectAgentOutput, cx: &mut Context<Self>) {
        self.output(output, cx);
        cx.notify();
    }

    /// How many rows the open menu's latest shown frame drew for `draft`, for tests: what the arrows step over
    /// ([`slash::Slash::presented_rows`]); `None` when no frame for that draft has gone up.
    #[cfg(test)]
    pub(crate) fn presented_rows(&self, draft: &str) -> Option<usize> {
        self.slash.presented_rows(draft).map(|rows| rows.ids.len())
    }

    /// The row id the open menu's latest shown frame drew highlighted for `draft`, for tests: what tells a pick the
    /// user saw the menu settle on from one an arrow made since ([`slash::Slash::unseen_pick`]).
    #[cfg(test)]
    pub(crate) fn presented_highlight(&self, draft: &str) -> Option<SharedString> {
        self.slash
            .presented_rows(draft)
            .and_then(|rows| rows.highlighted)
    }

    /// Whether a frame drawn after the latest choose-again refusal, and shown, drew `row` highlighted for `draft`, for
    /// tests: the condition a refused pick waits on ([`slash::Slash::shown_again`]). [`Self::presented_highlight`]
    /// cannot tell this apart, since a frame from before the refusal can draw the same highlight.
    #[cfg(test)]
    pub(crate) fn shown_since_refusal(&self, draft: &str, row: &SharedString) -> bool {
        self.slash.shown_again(draft, Some(row))
    }

    /// The rows the open menu's latest shown frame for `draft` had wholly in view, for tests: what lets Enter run the
    /// default highlight ([`slash::Slash::in_view`]); `None` when no frame for that draft has gone up.
    #[cfg(test)]
    pub(crate) fn presented_in_view(&self, draft: &str) -> Option<Vec<SharedString>> {
        self.slash.presented_in_view(draft)
    }

    /// The rows the open menu's latest drawn frame for `draft` had wholly in view, for tests: the frame a key sees
    /// ([`slash::Slash::in_view`]); `None` when no frame for that draft has been drawn.
    #[cfg(test)]
    pub(crate) fn drawn_in_view(&self, draft: &str) -> Option<Vec<SharedString>> {
        self.slash.drawn_in_view(draft)
    }

    /// The prompt editor's focus handle, for tests; `None` before the first draw.
    #[cfg(test)]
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
        for event in batch {
            if self.handle.is_none() {
                break;
            }
            match event {
                StreamEvent::Output(output) => self.output(output, cx),
                StreamEvent::ReplayComplete => self.replay_ended(true, cx),
                StreamEvent::ReplayIdle => self.replay_ended(false, cx),
                StreamEvent::State(state) => self.stream_changed(state, cx),
                // A message the helm client could not decode: the stream has ended itself, and the view counts it as it
                // counts a breach of the catch-up's shape (R-48NJ4, R-6TMK4).
                StreamEvent::ProtocolFault => self.fail(chrome::UNDECODABLE, cx),
            }
        }
        self.drop_unsendable();
        self.settle_sending();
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
        // A startup prompt can be history (R-6A50T). Consume the press on the next output, even if it is a warning
        // or another prompt with identical text. A later turn could be unrelated.
        //
        // The stop goes out by the number of the turn that started. A prompt the user queued can have taken that turn
        // over by the time it arrives, and then it does nothing (R-HCKBW).
        let armed = self.cancel_on_start.take();
        // The turn that starts now, with when a press asked to stop it: the armed one, or one that named its prompt.
        let stopped = match &output {
            DirectAgentOutput::TurnStarted { turn, .. } => armed
                .or_else(|| match (&self.stopped_prompt, &self.turn_pending) {
                    (Some((stopped, at)), Some(Starting::Prompt(starting)))
                        if stopped == starting =>
                    {
                        Some(*at)
                    }
                    _ => None,
                })
                .map(|at| (*turn, at)),
            _ => None,
        };
        let change = match &output {
            DirectAgentOutput::Snapshot(snapshot) => {
                // Another run numbers its changes anew, so nothing known of the last run's says anything about them.
                let same_run = self
                    .run
                    .is_none_or(|run| run.check(Some(snapshot.run)).is_ok());
                self.unanswered.take_if(|_| !same_run);
                Some(snapshot.pending.clone())
            }
            DirectAgentOutput::PendingChanged { pending } => Some(pending.clone()),
            _ => None,
        };
        if let Some(change) = change {
            self.follow_unanswered(change, cx);
        }
        match &output {
            // A ready agent's turn is about to start even when this view didn't send the prompt. That matters for
            // an interrupt even when the agent takes prompts mid-turn.
            DirectAgentOutput::UserPrompt { prompt_id, .. } => {
                if let Some(id) = prompt_id {
                    self.settle_in_flight(id);
                }
                // Only a ready agent's prompt starts a turn. One that comes while the agent starts is either the
                // history a loaded conversation replays, whose turn never comes, or a prompt sent as the agent became
                // ready (the launch's, say), whose `TurnStarted` comes before the move to ready (R-6A50T).
                if self.ready() {
                    self.turn_pending = Some(
                        prompt_id
                            .clone()
                            .map_or(Starting::Unnamed, Starting::Prompt),
                    );
                }
            }
            DirectAgentOutput::TurnStarted { .. }
            | DirectAgentOutput::TurnFinished { .. }
            | DirectAgentOutput::Exited { .. }
            | DirectAgentOutput::Snapshot(_) => {
                self.turn_pending = None;
            }
            DirectAgentOutput::PromptRefused { prompt_id, .. } => self.refused(prompt_id),
            DirectAgentOutput::QuestionResponseRefused {
                request_id,
                submission_id,
                text,
            } => self.question_refused(request_id, submission_id, text, cx),
            DirectAgentOutput::ClearRefused { .. } => self.clear_back = true,
            // After a gap in the agent's output the line claims only what new evidence shows (R-F20D9). A prompt
            // already echoed is not in `in_flight`, and nothing comes between its echo and its turn (R-6A50T), so
            // `turn_pending` stays. No other notice is about a prompt.
            DirectAgentOutput::Notice {
                kind: NoticeKind::OutputLost,
                ..
            } => {
                for in_flight in &mut self.in_flight {
                    in_flight.warned = true;
                }
            }
            _ => {}
        }
        // The prompt a queue update names retracted, for settling what this view sent or asked to take back once the
        // new list is applied.
        let queue_update = match &output {
            DirectAgentOutput::QueueUpdated { retracted, .. } => Some(*retracted),
            _ => None,
        };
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
        let was_open = self.closed().is_none();
        self.transcript.apply(output);
        match (was_open, self.closed().is_none()) {
            (true, false) => {
                self.interrupt_voice(Stopped::AgentEnded, cx);
                self.close_editor(cx);
            }
            (false, true) => self.reopen_editor(cx),
            _ => {}
        }
        self.release_rendered_ask();
        if let Some(retracted) = queue_update {
            self.queue_updated(retracted);
        }
        if let Some((turn, at)) = stopped {
            self.stopping = Some((turn, at));
            if armed.is_some() {
                // The turn is known now: stop it at once, as the press asked.
                self.send_stop(StopTarget::Turn { turn });
            }
        }
        self.settle_stops();
        if matches!(self.attachment_refusal, Some(AttachmentRefusal::Closed))
            && self.closed().is_none()
        {
            self.attachment_refusal = None;
        }
        // The still-starting refusal is stale once the agent is ready or the pane has closed (it exited, or its setup
        // failed or lost its session), by a live change or a reattach's snapshot: left up, it would contradict the
        // activity line and the failure line beside it. Every other refusal still says what is wrong.
        if self.ready() || self.closed().is_some() {
            if self.refusal == Some(ViewRefusal::Static(NOT_READY_TEXT)) {
                self.refusal = None;
            }
            if self.clear_refusal.as_deref() == Some(NOT_READY_TEXT) {
                self.clear_refusal = None;
            }
        }
        // Whatever kept `/clear` from running went with the agent, and so did the editor to follow the line's advice in
        // and to dismiss it with.
        if self.closed().is_some() {
            self.clear_refusal = None;
        }
        // Settings arrive by a snapshot or a live update, both of which come through here.
        self.retire_settled_refusal();
        if let Some(pending) = pending {
            self.seen_end = self.appended(self.transcript.counted_rows()) - pending.cast_signed();
        }
        if snapshot {
            self.awaiting_snapshot = false;
            // The first snapshot applied names the run whatever waits now was typed for, even if this attachment
            // drops before it goes live: the next one may already be a replacement. Only later ones need binding.
            if self.run.is_none() {
                self.run = run;
                self.attached_run = None;
            } else {
                self.attached_run = run;
            }
            // A new connection's state: whatever the ask bar drew from the last one no longer says what an answer
            // means, even when the snapshot carries the same request and option IDs (R-N40W8).
            self.connection += 1;
            // A rebuild may lay the rows out differently, so a selection by row no longer names what was selected, and
            // the last layout no longer says where a reader's rows went.
            self.selection = None;
            if self.caught_up {
                self.went_live(cx);
            }
        }
        // Once the output is applied, so the form is judged against what waits now.
        self.follow_questions(snapshot, cx);
    }

    /// Note what the supervisor waits for now. A change keeps its time while it stays the same one.
    ///
    /// A `/clear` is one wait to the user, but each request it makes of the agent has an ID of its own, and the
    /// supervisor attaches every viewer again once the new conversation opens. So it keeps its time, and that the user
    /// pressed Escape on it, from one `/clear` step to the next.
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

    /// Drop the stops whose turn is over, or whose prompt starts none: it was queued or refused.
    fn settle_stops(&mut self) {
        let open = self.transcript.turn().map(|turn| turn.turn);
        self.stopping.take_if(|(turn, _)| Some(*turn) != open);
        let (in_flight, starting) = (&self.in_flight, &self.turn_pending);
        self.stopped_prompt.take_if(|(id, _)| {
            !in_flight.iter().any(|in_flight| in_flight.id == *id)
                && !matches!(starting, Some(Starting::Prompt(starting)) if starting == id)
        });
    }

    /// The attachment is over, and with it every stop asked for on it. The next one's snapshot says what still runs.
    ///
    /// The unanswered change stays until that snapshot replaces it ([`Self::follow_unanswered`]), so that a `/clear`
    /// keeps its time. Nothing shows it or acts on it before then.
    fn forget_stops(&mut self) {
        self.cancel_on_start = None;
        self.stopped_prompt = None;
        self.stopping = None;
    }

    /// Settle our prompt `id`: the supervisor echoed or queued it, so it arrived. Any other ID settles nothing: it is
    /// another viewer's prompt, or one of ours that settled already. A prompt cut off by a reattach is the next
    /// snapshot's to settle, not a live event's.
    ///
    /// Prompts of ours sent before it, under the same attachment and still unsettled, were refused, and go back to the
    /// user ([`HandedBack::Refused`]): the oldest to the editor, the rest to the prompt history. This covers a refusal
    /// that a flood of them dropped (R-1RGP7), without which such a prompt would show as sending until the next
    /// reattach. It rests on order: an accepted prompt's echo or queue update comes before anything a later input on
    /// the same attachment causes (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, R-HCKBW; the helm client
    /// and the helm keep send order, R-GTBE3 and R-4DZA6). A refusal keeps no such order, so it never comes here
    /// ([`Self::refused`]).
    fn settle_in_flight(&mut self, id: &str) {
        let Some(index) = self
            .in_flight
            .iter()
            .position(|in_flight| !in_flight.stale && in_flight.id == id)
        else {
            return;
        };
        self.in_flight.remove(index);
        let mut refused = Vec::new();
        let mut kept = VecDeque::new();
        for (at, in_flight) in std::mem::take(&mut self.in_flight).into_iter().enumerate() {
            if at < index && !in_flight.stale {
                refused.push(in_flight);
            } else {
                kept.push_back(in_flight);
            }
        }
        self.in_flight = kept;
        self.hand_back_all(
            refused.into_iter().map(InFlight::handed),
            HandedBack::Refused,
        );
    }

    /// The supervisor refused our prompt `id`: hand it back, and it alone. A refusal can overtake an earlier prompt's
    /// echo (R-HCKBW), so an earlier one still unsettled may have run, and handing it back too would invite the user to
    /// run it twice. One already handed back (a later prompt settled first) needs nothing more.
    fn refused(&mut self, id: &str) {
        let index = self
            .in_flight
            .iter()
            .position(|in_flight| in_flight.id == id);
        let refused = index.and_then(|index| self.in_flight.remove(index));
        self.hand_back_all(refused.map(InFlight::handed), HandedBack::Refused);
    }

    /// Hand `prompts` back to the user, oldest first, all for the same reason: the oldest to the editor
    /// ([`Self::hand_back`]), the rest to the prompt history with their count in its note. Nothing if `prompts` is
    /// empty.
    fn hand_back_all(
        &mut self,
        prompts: impl IntoIterator<Item = (Handed, Vec<PromptRecording>)>,
        why: HandedBack,
    ) {
        let mut prompts = prompts.into_iter();
        let Some(((text, attachments), recordings)) = prompts.next() else {
            return;
        };
        let mut more = More::default();
        for ((text, attachments), _) in prompts {
            more.add(why, &text, attachments.len());
            self.cleared.push(Kept::Prompt(text));
        }
        self.hand_back(Restore {
            text,
            recordings,
            attachments,
            why,
            more,
        });
    }

    /// A live queue update was applied: settle what this view sent or asked to take back against the new list (R-A70GF,
    /// R-DBDAA).
    ///
    /// - A prompt of ours the list now has is held.
    /// - Our retraction is confirmed when the update names its queue id as `retracted`, and its prompt goes back to the
    ///   editor. Another viewer's retraction of the same prompt confirms it too, as the update cannot say who asked,
    ///   so both editors get it back. An update that drops the id without naming it (it went to the agent, the run
    ///   dropped it) ends the wait with nothing restored.
    fn queue_updated(&mut self, retracted: Option<u64>) {
        let held = self.transcript.held();
        let listed: Vec<String> = held
            .iter()
            .filter_map(|prompt| prompt.prompt_id.clone())
            .collect();
        let still_held = self
            .retracting
            .as_ref()
            .filter(|retracting| !retracting.stale)
            .map(|retracting| {
                (
                    retracting.id,
                    held.iter().any(|prompt| prompt.id == retracting.id),
                )
            });
        match still_held {
            Some((id, _)) if retracted == Some(id) => {
                if let Some(Retracting {
                    text,
                    attachments,
                    recordings,
                    ..
                }) = self.retracting.take()
                {
                    self.hand_back_all(
                        [((text, named_by_path(attachments)), recordings)],
                        HandedBack::Retracted,
                    );
                }
            }
            Some((_, false)) => self.retracting = None,
            Some((_, true)) | None => {}
        }
        // Rows that settled when the list gained them are no longer in flight, so going over all of them is harmless.
        for id in listed {
            self.settle_in_flight(&id);
        }
    }

    /// Put `restore` back in the editor at the next draw. Should one already wait there (a confirmed retraction and a
    /// refused prompt in the same delivery, say), the later one, and any it brought, goes to the prompt history and
    /// joins the waiting one's count, rather than taking its place: the note has room for one prompt's words, and the
    /// waiting one's still hold. The count keeps the later ones' reason ([`More`]), so the note never reads a refused
    /// prompt as one the user took back.
    fn hand_back(&mut self, restore: Restore) {
        let Some(waiting) = self.restore.as_mut() else {
            self.restore = Some(restore);
            return;
        };
        waiting
            .more
            .add(restore.why, &restore.text, restore.attachments.len());
        self.cleared.push(Kept::Prompt(restore.text));
        waiting.more.join(restore.more);
    }

    /// Only the new attachment's snapshot can settle prompts cut off by reattachment, and a retraction whose answer it
    /// cut off (R-A70GF). A prompt it shows delivered or held needs no recovery. A missing one could have gone to the
    /// agent before a clear replaced the transcript, and then even an empty editor must stay empty. Otherwise the
    /// oldest goes back to the editor and the rest to the prompt history, unless the run closed, in which case
    /// [`DirectAgentView::drop_unsendable`] accounts for them.
    ///
    /// A retraction is settled conservatively, since its prompt was already the supervisor's to send. Still held, it
    /// never went: the user can press again. In the transcript, it went to the agent and nothing comes back. In
    /// neither, it was taken back and its confirmation lost, or its row is gone. Only a snapshot that shows the whole
    /// transcript of this conversation rules the second out, and only then does it go back to the editor, ahead of the
    /// cut-off prompts as the oldest. A `/clear` from another viewer during the gap starts a new conversation, whose
    /// transcript cannot show a prompt sent before it: a retraction whose prompt went out before that clear reads as
    /// never sent and comes back under the unconfirmed note, an accepted gap (R-A70GF). Any other is named and goes to
    /// the prompt history: put back, Enter would run it twice. So is one with no ID, which can't be looked up, even if
    /// the queue still lists it. A closed run names it too, through `drop_unsendable` when it surely never went.
    fn settle_stale(&mut self) {
        // The cut-off retraction's prompt, split by whether it may have reached the agent.
        let mut never_sent = None;
        let mut maybe_sent = None;
        if let Some(retracting) = self.retracting.take_if(|retracting| retracting.stale) {
            let prompt = (retracting.text, named_by_path(retracting.attachments));
            match retracting.prompt_id {
                Some(id) if self.transcript.has_prompt(&id) => {}
                Some(_) if !self.transcript.earlier_omitted() => {
                    never_sent = Some((prompt, retracting.recordings));
                }
                _ => maybe_sent = Some(prompt),
            }
        }
        let unknown = self.settle_cut_off();
        if self.closed().is_some() {
            // Dropped and named by `drop_unsendable`, as the closed run takes no prompt: the retraction's prompt, as
            // the oldest, ahead of those cut off.
            if let Some(prompt) = never_sent {
                self.hand_back_all([prompt], HandedBack::CutOff);
            }
            self.in_flight.extend(unknown);
        } else {
            self.hand_back_all(
                never_sent
                    .into_iter()
                    .chain(unknown.into_iter().map(InFlight::handed)),
                HandedBack::CutOff,
            );
        }
        if let Some((text, attachments)) = maybe_sent {
            self.cleared.push(Kept::Prompt(text.clone()));
            if let Some(waiting) = self.restore.as_mut() {
                // The note a waiting prompt will leave counts this one too.
                waiting
                    .more
                    .add(HandedBack::CutOff, &text, attachments.len());
            } else {
                self.name_in_history(HandedBack::CutOff, (text, attachments), More::default());
            }
        }
    }

    /// Speak for `prompt`, handed back for `why`, and for the `more` handed back with it, all of which just went to the
    /// prompt history: in the count of the note already up, or in a note of their own that names it.
    fn name_in_history(&mut self, why: HandedBack, prompt: Handed, more: More) {
        let mut all = more;
        all.add(why, &prompt.0, prompt.1.len());
        if self.unsent.as_mut().is_some_and(|note| note.count(all)) {
            return;
        }
        self.unsent = Some(Unsent::Named { why, prompt, more });
    }

    /// Settle the prompts a reattach cut off against the new snapshot ([`Self::settle_stale`]) and return those it
    /// does not account for, oldest first, leaving the prompts sent since on their way. One cut off before a
    /// dispatched `/clear` is not returned: it gets the uncertain note instead.
    fn settle_cut_off(&mut self) -> Vec<InFlight> {
        let mut unknown = Vec::new();
        let mut kept = VecDeque::new();
        for in_flight in std::mem::take(&mut self.in_flight) {
            if !in_flight.stale {
                kept.push_back(in_flight);
            } else if !self.transcript.has_prompt(&in_flight.id) {
                unknown.push(in_flight);
            }
        }
        self.in_flight = kept;
        let (before_clear, unknown): (Vec<InFlight>, Vec<InFlight>) = unknown
            .into_iter()
            .partition(|in_flight| in_flight.before_clear);
        if let Some(first) = before_clear.first() {
            self.uncertain_before_clear = Some(with_prompt(
                HostSentence::new(UNCERTAIN_ID)
                    .text("Not sure if this prompt went through before /clear: "),
                &first.text,
                first.names.iter().cloned(),
            ));
        }
        unknown
    }

    /// The live attachment's snapshot named its run: bind the prompts on their way to it, and if it is not the run
    /// they were typed for, end them (R-A70GF, see "Prompts and the queue").
    ///
    /// The first snapshot applied only establishes the run ([`DirectAgentView::output`]): whatever is on its way by
    /// then was typed for it. After that, a different run, or `Unknown` on either side, is a replacement, since only a
    /// positive match ([`FailedRun::check`]) shows the prompts would reach the run they were typed for; the transcript
    /// is no evidence either way. What the old run left goes to the prompt history, oldest first, and one note names
    /// the first and counts the rest: a prompt waiting to be put back that the next draw has not put back yet, then the
    /// cut-off prompts whose ID the new snapshot does not show. Handed back to the editor, any of them would get a note
    /// inviting the user to send it again without saying a different run would take it. One cut off before a dispatched
    /// `/clear` keeps its own uncertain note instead ([`DirectAgentView::settle_stale`]). A retraction still waiting
    /// named a prompt by the old run's id and goes too: what that run held, the supervisor names in the new run's
    /// transcript. A refused `/clear` was about the old run's conversation: the new one doesn't get the command, and what
    /// the refusal said to do about it ("use Restart") is over. Runs before `settle_stale`, which then finds nothing
    /// of the old run to settle but what the snapshot accounts for.
    fn bind_run(&mut self) {
        let Some(run) = self.attached_run.take() else {
            return;
        };
        let same = self
            .run
            .replace(run)
            .is_some_and(|before| before.check(Some(run)).is_ok());
        if same {
            return;
        }
        self.retracting = None;
        self.clear_back = false;
        self.clear_refusal = None;
        // The prompt the note names, with why it came back and whether it was waiting to be put back.
        let mut named = None;
        let mut more = More::default();
        if let Some(restore) = self.restore.take() {
            self.cleared.push(Kept::Prompt(restore.text.clone()));
            named = Some((restore.why, true, (restore.text, restore.attachments)));
            more = restore.more;
        }
        let mut kept = VecDeque::new();
        for in_flight in std::mem::take(&mut self.in_flight) {
            if !in_flight.stale
                || in_flight.before_clear
                || self.transcript.has_prompt(&in_flight.id)
            {
                kept.push_back(in_flight);
                continue;
            }
            let (prompt, _) = in_flight.handed();
            self.cleared.push(Kept::Prompt(prompt.0.clone()));
            if named.is_none() {
                named = Some((HandedBack::CutOff, false, prompt));
            } else {
                more.add(HandedBack::CutOff, &prompt.0, prompt.1.len());
            }
        }
        self.in_flight = kept;
        if let Some((why, waiting, prompt)) = named {
            if let Some(note) = &self.unsent {
                more.join(note.outside_editor());
            }
            self.unsent = Some(Unsent::Replaced {
                why,
                waiting,
                prompt,
                more,
            });
        }
    }

    /// The agent takes no more prompts (it exited, or its run failed or lost its session: [`DirectAgentView::closed`]),
    /// so nothing can reach it: drop the prompts on their way and one waiting to be put back in the editor, name the
    /// first of them in the note and count the rest, so nothing typed vanishes unremarked (see "Prompts and the
    /// queue"). A retraction still waiting goes too: the supervisor drops what it held, with a warning naming each
    /// prompt.
    ///
    /// The view keeps no copy of these prompts, not even in the prompt history, unlike the ones a Restart cuts off
    /// ([`Self::bind_run`]). The history goes with the view, so the maintainer wants such prompts kept on the host
    /// instead. The count is therefore of prompts whose text is gone. Prompts that came back earlier are in the prompt
    /// history or the editor and stay out of it, those handed back with the waiting one ([`Restore::more`]) included.
    ///
    /// A closed snapshot replaces the editor immediately, even if replay ends in a later delivery. Retire the
    /// claim about the editor then, but wait for replay to settle earlier sends before naming a dropped prompt.
    /// Otherwise the warning could name a prompt the snapshot shows delivered.
    fn drop_unsendable(&mut self) {
        let Some(closed) = self.closed() else {
            return;
        };
        put_back_gone(&mut self.unsent);
        if !self.live {
            return;
        }
        self.retracting = None;
        self.clear_back = false;
        // A prompt waiting to be put back (the next draw does that) is the oldest of them: the agent closing before
        // that draw leaves no editor to put it in.
        let restore = self
            .restore
            .take()
            .map(|restore| (restore.text, restore.attachments));
        let first = restore.or_else(|| self.in_flight.pop_front().map(|prompt| prompt.handed().0));
        let others = std::mem::take(&mut self.in_flight).len();
        if let Some(prompt) = first {
            self.unsent = Some(Unsent::Dropped {
                closed,
                prompt,
                others,
            });
        }
    }

    /// The current attachment's catch-up is over. `marker` says the helm said so; without it the idle bound ended a
    /// replay that went quiet, which can only be after its snapshot: an attach that brings none is a failed attempt the
    /// stream makes again (R-48NJ4). Only the marker can fault, and only by coming before the snapshot.
    fn replay_ended(&mut self, marker: bool, cx: &mut Context<Self>) {
        if self.caught_up || self.attachment.is_none() {
            return;
        }
        if marker && self.awaiting_snapshot {
            self.fail("unexpected protocol data from the agent stream", cx);
            return;
        }
        self.caught_up = true;
        if !self.awaiting_snapshot {
            self.went_live(cx);
        }
    }

    /// The attachment is live: the reconnect card goes, and a restart's fault count is forgotten once it stays live.
    fn went_live(&mut self, cx: &mut Context<Self>) {
        self.live = true;
        // The catch-up can draw this connection's request behind the reconnect card. Its guard starts once the card is
        // off it (R-K1HWE).
        self.disarm_guards();
        self.bind_run();
        self.settle_stale();
        self.recovery = None;
        self.recovery_held = false;
        // The not-connected refusals asked for exactly this, so they go: the upload one, and the editor's. Left up, the
        // editor's would contradict the live surface beside the note a reattach may have just written.
        self.attachments
            .update(cx, |attachments, cx| attachments.live(cx));
        if self.refusal == Some(ViewRefusal::Static(NOT_CONNECTED_TEXT)) {
            self.refusal = None;
        }
        if self.clear_refusal.as_deref() == Some(NOT_CONNECTED_TEXT) {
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

    /// The stream moved to `state`. The recovery bookkeeping is the attached terminal's (`stream_changed` there).
    fn stream_changed(&mut self, state: StreamState, cx: &mut Context<Self>) {
        if self.live {
            self.interrupt_voice(Stopped::Disconnected, cx);
        }
        self.live = false;
        self.forget_stops();
        self.escape_frame.clear();
        self.caught_up = false;
        if let StreamState::Attached(attachment) = state {
            self.attachment = Some(attachment);
            self.awaiting_snapshot = true;
            // A prompt on its way, and a retraction, belong to the attachment that ended; only the new snapshot can
            // settle them, and the new one's held prompts may carry new ids (R-ACCKR).
            for in_flight in &mut self.in_flight {
                in_flight.stale = true;
            }
            if let Some(retracting) = &mut self.retracting {
                retracting.stale = true;
            }
            // So does an answer this view gave: the snapshot's pending requests say what is still open.
            self.answering = None;
        }
        match &state {
            StreamState::Reconnecting { status, reason } => {
                let reattach_dropped =
                    self.recovery.is_some() && matches!(self.stream, StreamState::Attached(_));
                let recovery = chrome::Recovery::reported(*status, reason.as_deref());
                self.recovering(recovery, reattach_dropped, cx);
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

    /// The surface is coming back by itself, and `recovery` is where that stands (the terminal's `recovering`).
    fn recovering(&mut self, recovery: chrome::Recovery, failed: bool, cx: &mut Context<Self>) {
        if self.recovery.is_none() {
            self.card_scroll = ScrollHandle::new();
            self.recovery_held = self.held(cx) == Hold::ReconnectCard;
        }
        if recovery.status.attempt > 1 || failed {
            self.recovery_held = false;
        }
        self.recovery = Some(recovery);
    }

    /// The catch-up broke its shape, or the helm client could not decode a message (`error` says which, in the app's
    /// words, never peer text): close the stream and restart it on the next rung, or past the last show the stream
    /// error with Reconnect, as the terminal does for a message its grid model refused (R-48NJ4). The transcript stays
    /// as it was until the restart's snapshot replaces it.
    fn fail(&mut self, error: &str, cx: &mut Context<Self>) {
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
                self.recovering(status.into(), failed, cx);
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
            recovery.status.next_attempt_in = None;
        }
        self.open(cx);
        cx.notify();
    }

    /// The session retired or went away: close the stream and open no other. The transcript stays drawn.
    ///
    /// Everything the view runs on its own stops with the stream: a reset drops the UI's async owners (R-PFA82), but
    /// the session pane or a parked set can keep a retired view alive a while (R-CZFGC), and a task or timer it held
    /// would go on working for a surface that will never send again. Dropping the paste task drops the clipboard read
    /// still in flight and the earlier ones it waits on, as retiring an attached terminal does, so a read that finishes
    /// later offers nothing and posts no refusal. The surface's clock and its animations go too, and the draw starts
    /// none of them again on a retired view.
    fn retire(&mut self, cx: &mut Context<Self>) {
        if self.retired {
            return;
        }
        self.retired = true;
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
        self.dots = None;
        self.live = false;
        // As for a terminal: the pane can keep this view a while longer, and its queue must not start another upload
        // for a connection that is gone.
        self.attachments
            .update(cx, |attachments, cx| attachments.hand_over(cx));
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

    /// The view's guess at whether the supervisor sends a prompt sent now to the agent at once, rather than queueing it
    /// (R-ATSYP, R-S4ME6). Nothing waits on the answer: it only says whether a prompt on its way is a turn about to
    /// start, for a stop, and whether the full-queue check applies ([`InFlight::queued`]).
    ///
    /// The supervisor queues a prompt while the agent starts, while it holds others (they go first), and while a
    /// permission request waits. An agent that takes a prompt mid-turn gets it otherwise, turn or no turn: the
    /// supervisor ends the open turn where the new one starts, so neither the running turn nor `turn_pending` counts.
    /// Any other agent takes one only between turns, with no turn running and none about to start. A prompt of ours on
    /// its way is counted as the supervisor will see it: one bound for the queue means this one queues behind it, and,
    /// for an agent that takes none mid-turn, one bound for the agent means a turn about to start.
    ///
    /// The guess can be wrong when the agent's state changed on the way (a permission request came first, say): the
    /// supervisor's own decision stands, and the prompt settles by its answer all the same.
    fn takes_prompt_now(&self) -> bool {
        if !self.ready()
            || !self.transcript.held().is_empty()
            || self.in_flight.iter().any(|in_flight| in_flight.queued)
            || self.transcript.ask().is_some()
        {
            return false;
        }
        self.transcript.meta().mid_turn_prompts
            || (self.turn_pending.is_none()
                && self.transcript.turn().is_none()
                && self.in_flight.is_empty())
    }

    /// Whether a prompt is on its way to an idle agent, for the activity line's `Sending`: one this view sent on this
    /// attachment that nothing has settled, or one the agent has echoed whose turn hasn't started yet, which covers
    /// another viewer's prompt too. The caller has already ruled out a running turn and a waiting request, either of
    /// which says more.
    ///
    /// Judged from what the supervisor last reported, not from the guess made at the send ([`InFlight::queued`]). An
    /// idle agent whose queue is empty gets the next prompt at once, while a prompt whose refusal was dropped stays
    /// unsettled and makes that guess wrong for every prompt after it.
    ///
    /// Nothing here is timed. The prompt's settling (its refusal included), its turn's start, the end of the stream or
    /// lost output ends it ([`InFlight::warned`]).
    fn prompt_on_its_way(&self) -> bool {
        self.is_live()
            && (self.turn_pending.is_some()
                || (self.transcript.held().is_empty()
                    && self
                        .in_flight
                        .iter()
                        .any(|in_flight| !in_flight.stale && !in_flight.warned)))
    }

    /// Why the supervisor's queue would refuse a prompt of `text` and `attachments` bound for it, if it would: it holds
    /// [`DIRECT_AGENT_MAX_QUEUED_PROMPTS`] already, or this one would take what it holds past
    /// [`DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES`], measured as the supervisor measures it ([`queued_prompt_bytes`]).
    /// Prompts of ours on their way to the queue count as held, as they will be by the time this one arrives.
    ///
    /// Asked only for a prompt the view expects the supervisor to queue ([`Self::takes_prompt_now`]): one the agent
    /// takes at once never meets the bound. Refusing here keeps the draft as it is, where the supervisor's refusal
    /// hands the prompt back, to the prompt history without its files if the user has typed since (R-A70GF).
    fn queue_would_refuse(
        &self,
        text: &str,
        attachments: &[String],
        recordings: &[PromptRecording],
        id: &str,
    ) -> Option<&'static str> {
        let held = self.transcript.held();
        let waiting = || self.in_flight.iter().filter(|in_flight| in_flight.queued);
        if held.len() + waiting().count() >= DIRECT_AGENT_MAX_QUEUED_PROMPTS {
            return Some(QUEUE_FULL_TEXT);
        }
        let bytes = held
            .iter()
            .map(|prompt| {
                queued_prompt_bytes(
                    &prompt.text,
                    &prompt.attachments,
                    &prompt.recordings,
                    prompt.prompt_id.as_deref(),
                )
            })
            .chain(waiting().map(|in_flight| {
                queued_prompt_bytes(
                    &in_flight.text,
                    &in_flight.attachments,
                    &in_flight.recordings,
                    Some(&in_flight.id),
                )
            }))
            .fold(
                queued_prompt_bytes(text, attachments, recordings, Some(id)),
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
    /// next draw keeps the user's pick and restarts the guard for the new connection, as before.
    fn release_rendered_ask(&mut self) {
        if self.rendered_ask.as_ref().is_some_and(|rendered| {
            self.transcript
                .ask()
                .is_none_or(|pending| !rendered.request.same_ask_content(pending))
        }) {
            self.rendered_ask = None;
        }
    }

    /// Drop an answer the supervisor has resolved, so its request no longer reads as being answered.
    fn settle_sending(&mut self) {
        let open = self.transcript.ask().map(|ask| ask.request_id.as_str());
        if self.answering.as_deref() != open {
            self.answering = None;
        }
    }

    /// Enter runs the visible choice; failing that, sends the agent command whose name Farhelm wrote into the draft
    /// (Tab's completion, or a prompt that went out and was recalled or put back) while the draft still holds it
    /// ([`slash::Completed`]), as a click on its row would; failing that, reads the draft as a command or prompt. Never
    /// substitute Farhelm's `/clear` for a different pick or submit the draft for a hidden, withdrawn or lost agent
    /// `/clear`, or for any arrow pick the agent withdrew before a shown frame drew it highlighted (R-51AQN), whether
    /// gone when the arrow reached it or just after. A pick in the open menu that Enter refused as gone stays refused,
    /// even once the agent lists it again, until a frame drawn after the refusal and shown draws it highlighted
    /// (R-TS3VJ). A pick the menu lost on automatic closure or a press outside it ([`slash::Slash::lost`])
    /// counts as a hidden one until the user edits the draft. A recalled or put-back prompt goes out as that prompt whatever its own row's
    /// state. A default highlight runs only once a shown frame drew it highlighted and in view: one that moved since
    /// that frame is refused with the choose-again note, one merely out of view is scrolled back without one. With no
    /// draft ([`Self::has_draft`]: neither text nor chips) Enter answers a waiting request with the option Up and Down
    /// picked. Chips alone are a prompt, sent like any other (R-P8XKC).
    ///
    /// While a form that opened by itself stands in the editor's place, Enter is the form's
    /// (`DirectAgentView::dock_enter`).
    pub(crate) fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dock_enter(window, cx) {
            return;
        }
        let Some(composer) = &self.composer else {
            return;
        };
        let state = composer.state.clone();
        let text = state.text(cx).to_string();
        if !self.has_draft(cx) && !state.is_composing(window, cx) && self.ask_ready(window, cx) {
            if let Some(pick) = self.rendered_ask.as_ref().map(|ask| ask.pick) {
                self.answer_rendered(pick, window, cx);
            }
            return;
        }
        // A visible selection wins. Otherwise a completed agent command, then the typed text, subject to the stale
        // pick exceptions below.
        // An unrecognized `/command` is a prompt (R-QHC43).
        let shown_open = self.slash_shown_open(window, cx);
        let selected = shown_open
            .as_ref()
            .and_then(|shown| shown.selected().cloned());
        // A highlight the user did not choose has to be on screen before Enter runs it ([`Self::hold_unseen_default`]).
        if let Some(shown) = &shown_open
            && self.hold_unseen_default(shown, cx)
        {
            return;
        }
        // A pick in the open menu that Enter refused as gone and the agent has since listed again is not back until a
        // frame drawn after the refusal and shown draws it highlighted ([`Self::refused_pick_unshown`]): refuse again,
        // keeping the note, the draft and the chips. A pick still withdrawn, a hidden menu, a completed command with
        // the menu closed and a lost pick all go on to the rules below, which already refuse or read the draft as
        // R-51AQN says.
        if self.refused_pick_unshown(&text, selected.is_some()) {
            cx.notify();
            return;
        }
        // Past the gate, Enter acts on what is on screen (a shown frame drew this default, or drew the menu empty, or
        // the user chose a row), so a moved default's note has had its answer. Drop its marker now rather than when a
        // run succeeds: a refusal further on (not connected, not ready, too many files) must not leave "Choose again"
        // standing beside its own note.
        self.slash.moved_default = None;
        // An agent command whose name Farhelm wrote (Tab's completion or a put-back prompt) is still the user's pick
        // once the menu has closed over it, as most such completions close it: Enter sends it as a click on its row
        // would, never as whatever the draft reads as when typed (R-51AQN, R-P8XKC). `follow_slash` already drops a
        // record the draft no longer holds; checking again here keeps Enter honest should a change to the text ever
        // reach it before that does.
        let completed = self
            .slash
            .completed
            .as_ref()
            .filter(|completed| completed.intact(&text));
        // The prompt's command name, if it goes out as an agent's command: the record the view keeps of what it sent
        // (`drafts::note_sent`) is how a recalled or put-back prompt later knows where that name ends (R-51AQN).
        let (run, command) = match selected {
            Some(entry) => (
                entry.run(self.transcript.meta()),
                entry.command_name().map(str::to_owned),
            ),
            None => {
                let meta = self.transcript.meta();
                let typed = slash::typed(&text, meta);
                // The agent can withdraw a picked row or the menu can run out of room. Down alone can pick
                // the agent's `/clear` while the draft still says `/cl`. Don't send that fragment and its
                // chips, or substitute Farhelm's `/clear` for any other pick (R-51AQN). A dismissal counts
                // even before the next draw drops the highlight. An arrow pick withdrawn before any shown
                // frame drew it highlighted is refused whatever the draft reads as: the user aimed at a
                // command and never saw the menu settle on it.
                let by_completion = completed.and_then(|completed| completed.run(&text, meta));
                // A prompt that went out and came back highlights its own name's row in a menu an edit opens over it,
                // whether or not the agent still offers that row and whether or not the menu is drawn; it is no pick
                // that can go missing, and Enter sends it as a prompt, as with the menu closed (R-P8XKC). An intact
                // restored record always runs (`Completed::run`), so `by_completion` holds that prompt.
                let restored_row = completed
                    .filter(|completed| completed.restored())
                    .map(slash::Completed::row_id);
                // The unseen-pick refusal is for a withdrawn row only. `selected` is also empty while the menu is
                // open but hidden for want of room, and a live pick there follows the hidden-menu rules instead
                // (R-51AQN), so ask the live rows whether the pick is still listed.
                let pick_withdrawn = !self
                    .slash_shown(cx)
                    .is_some_and(|shown| shown.selected().is_some());
                let open_pick_gone = self
                    .slash
                    .highlighted
                    .as_ref()
                    .filter(|_| self.slash.is_open(window, cx))
                    .filter(|picked| restored_row.as_ref() != Some(*picked))
                    .is_some_and(|picked| {
                        (self.slash.unseen_pick_held(&text) && pick_withdrawn)
                            || draft_stands_in_for(picked, &typed)
                    });
                // Losing the editor, a press outside or walking history can close the menu without a dismissal.
                // A conflict still calls for a fresh choice (R-51AQN). Keep the draft, chips and queue intact.
                let lost_pick_gone = self.lost_pick_conflicts(&text);
                // A completed agent command the agent has since withdrawn is still a pick Farhelm's `/clear` must
                // not stand in for, with the menu closed or not.
                let completion_gone =
                    completed.is_some() && by_completion.is_none() && typed == Run::NewConversation;
                if open_pick_gone || lost_pick_gone || completion_gone {
                    self.refuse_pick_gone();
                    cx.notify();
                    return;
                }
                match by_completion {
                    Some(run) => {
                        let command = completed
                            .and_then(|completed| completed.sent_name(meta))
                            .map(str::to_owned);
                        (run, command)
                    }
                    None => (typed, None),
                }
            }
        };
        match run {
            Run::Prompt(text) => self.send_prompt(text, command, &state, window, cx),
            run => self.run_slash(run, &state, window, cx),
        }
    }

    /// Send `text` with the completed chips to the supervisor at once, which sends it to the agent or queues it
    /// (R-ATSYP), and keep it as on its way until the supervisor's answer settles it ([`InFlight`]). Unfinished uploads
    /// still count towards the next draft in `offer`. Enter with only whitespace and no chips does nothing. A prompt
    /// that cannot go now stays in the editor, chips included, with the reason: one for an agent that ended, one while
    /// the surface is not connected (nothing here holds it to go later), one while the agent waits for the answer to a
    /// question, one the stream or the supervisor's queue would refuse.
    ///
    /// `command` is the raw agent command name the prompt goes out under (a row clicked or run, Tab's completion, a
    /// recalled prompt read back to the raw name), `None` for text sent as typed. A prompt that goes is recorded with
    /// it for the UI session (`drafts::note_sent`), so that when it comes back to the editor its whole command name
    /// shows escaped and what the user wrote after it comes back as it was ([`slash::put_back`]).
    fn send_prompt(
        &mut self,
        text: String,
        command: Option<String>,
        state: &TextInputState,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.recordings.is_empty() && self.history.is_none() {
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
            self.refusal = Some(ViewRefusal::Static(closed.line()));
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
        // The user may think they are answering. A prompt behind a permission is held as ever (R-ATSYP).
        if self.question_waits() {
            self.refusal = Some(ViewRefusal::Static(question_dock::QUESTION_FIRST_TEXT));
            cx.notify();
            return;
        }
        // A kept draft from before the check in `offer` may already have too many chips. Refuse it intact before
        // encoding, or the codec's failure would tell the user the prompt was too long. A refusal on that draft
        // already says to remove files. Keep its count of the files that never uploaded too.
        if attachments.len() > DIRECT_AGENT_MAX_ATTACHMENTS {
            if self.attachment_refusal.is_none() {
                self.refuse_attachment(AttachmentRefusal::Limit(too_many_files_text()), cx);
            }
            return;
        }
        // A command name can go out raw even though the editor shows it escaped. Keep the
        // draft's ranges in its own spelling if the send fails.
        let mut recordings = self.recordings.clone();
        if self.history.is_some() {
            forget_instructions(&mut recordings);
        } else {
            follow_instructions(&mut recordings, &state.text(cx), &text);
        }
        // Random, so neither another window nor another app can pick the same one, and there is no counter to save.
        let id = uuid::Uuid::new_v4().to_string();
        let input = DirectAgentInput::SendPrompt {
            text: text.clone(),
            attachments: attachments.clone(),
            recordings: recordings.clone(),
            prompt_id: id.clone(),
        };
        if input.encode().is_err() {
            self.refusal = Some(ViewRefusal::Static(TOO_LONG_TEXT));
            cx.notify();
            return;
        }
        let queued = !self.takes_prompt_now();
        if let Some(reason) = queued
            .then(|| self.queue_would_refuse(&text, &attachments, &recordings, &id))
            .flatten()
        {
            self.refusal = Some(ViewRefusal::Static(reason));
            cx.notify();
            return;
        }
        // The handle was checked above; it is borrowed again only here, since holding that borrow would have kept the
        // refusal paths in between from writing `self`. Nothing in between drops it.
        if let Some(handle) = &self.handle {
            handle.input(attachment, vec![input]);
        }
        state.set_text("", window, cx);
        self.chips.clear();
        self.recordings.clear();
        self.end_history_walk(HistoryExit::Sent, cx);
        self.follow_slash(false, window, cx);
        self.refusal = None;
        self.attachment_refusal = None;
        self.late_paste = false;
        self.clear_refusal = None;
        self.uncertain_before_clear = None;
        self.cancel_on_start = None;
        drafts::note_sent(&self.target.session, &text, command.as_deref(), cx);
        self.in_flight.push_back(InFlight {
            id,
            label_id: self.next_send_label,
            text,
            attachments,
            recordings,
            names,
            stale: false,
            before_clear: false,
            queued,
            warned: false,
        });
        self.next_send_label += 1;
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
    ///    ones. If the supervisor has queued it, the stop does nothing and the next press takes it back.
    /// 3. Take back the newest prompt the supervisor holds ([`Self::retract`]).
    /// 4. Stop what else is shown ([`Self::stop_shown`]).
    ///
    /// A press whose target is gone, or that something newer has overtaken, does nothing, never the next thing in its
    /// place. The case this guards: the supervisor sends the newest held prompt on the moment the turn ahead of it
    /// ends, which can be before any frame shows it gone, so a press meant to take that prompt back would otherwise
    /// find the queue empty and stop the turn it just started. The same holds for a prompt queued after the frame on
    /// screen and for a frame drawn but not yet presented, whose press is not replayed when it shows. A retraction
    /// still waiting for its answer also leaves the press with nothing to do.
    ///
    /// GPUI draws a dirty window before it dispatches a key, so in practice a stale press lands in the "not on screen"
    /// arm. The comparisons against the live state guard a change that skipped a redraw.
    ///
    /// The answer says whether the press was the editor's, which keeps it from going on to close a tooltip or put focus
    /// help away (R-X7RG1, R-MJM9P): every press aimed at something the user was shown, or made while what they saw is
    /// unknown, is the editor's even when it does nothing. Only an idle press is not. With the conversation covered or
    /// cut off nothing can be stopped, so there a press is the editor's only over an open form, which it puts away, or
    /// a prompt that still shows waiting. A held repeat is the editor's too and does nothing, since each press acts on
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
            None if self.form_shown() => {
                self.minimize(window, cx);
                true
            }
            None => {
                self.in_flight.iter().any(|in_flight| in_flight.queued)
                    || !self.transcript.held().is_empty()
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
        if shown.form || self.form_shown() {
            if shown.form && self.form_shown() {
                self.minimize(window, cx);
            }
            return true;
        }
        if let Some(id) = &shown.sending
            && !self.asked_to_stop(id)
        {
            self.stop(
                StopTarget::Prompt {
                    prompt_id: id.clone(),
                    if_waiting: None,
                },
                cx,
            );
            return true;
        }
        let newest = self.transcript.held().last().map(|newest| newest.id);
        let sent_since = self
            .sending_newest()
            .is_some_and(|ours| Some(ours) != shown.sending.as_deref());
        if let Some(held) = shown.held {
            if newest == Some(held) && !sent_since && self.retracting.is_none() {
                self.retract(held);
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
    fn sending_newest(&self) -> Option<&str> {
        self.in_flight
            .iter()
            .rfind(|in_flight| !in_flight.stale)
            .map(|ours| ours.id.as_str())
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
            form: self.form_shown(),
            sending: self.sending_newest().map(str::to_owned),
            held: self.transcript.held().last().map(|newest| newest.id),
            starting: self.starting(),
            turn,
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

    /// The prompt whose turn is about to start, for a stop to name: ours still on its way, or one the supervisor
    /// echoed.
    ///
    /// Ours is the newer, except that one bound for the queue will wait behind the turn of the other: an echoed one's,
    /// or that of an earlier one of ours that went straight to the agent.
    fn starting(&self) -> Option<Starting> {
        let ours = |queued: bool| {
            self.in_flight
                .iter()
                .rfind(|in_flight| !in_flight.stale && in_flight.queued == queued)
                .map(|ours| Starting::Prompt(ours.id.clone()))
        };
        ours(false)
            .or_else(|| self.turn_pending.clone())
            .or_else(|| {
                self.transcript
                    .settling_startup_prompt()
                    .then_some(Starting::Unnamed)
            })
            .or_else(|| ours(true))
    }

    /// What the frame on screen showed a press can act on: `None` while the latest frame drawn is not on screen, or
    /// with the conversation covered.
    fn stoppable(&self) -> Option<Stoppable> {
        let drawn = self.escape_frame.current();
        drawn.as_ref().and_then(ShownAction::shown).cloned()
    }

    /// Ask the supervisor to take back held prompt `id`, keeping its text and attachments to put back in the editor
    /// once the supervisor confirms (R-ATSYP, R-HCKBW). One the supervisor has already sent on is a silent no-op there,
    /// and its queue update ends the wait here ([`Self::queue_updated`]); nothing is ever cancelled in its place.
    fn retract(&mut self, id: u64) {
        if !self.is_live() || self.inert || self.closed().is_some() {
            return;
        }
        let (Some(handle), Some(attachment)) = (&self.handle, self.attachment) else {
            return;
        };
        let Some(prompt) = self.transcript.held().iter().find(|prompt| prompt.id == id) else {
            return;
        };
        handle.input(attachment, vec![DirectAgentInput::RetractQueued { id }]);
        self.retracting = Some(Retracting {
            id,
            text: prompt.text.clone(),
            attachments: prompt.attachments.clone(),
            recordings: prompt.recordings.clone(),
            prompt_id: prompt.prompt_id.clone(),
            stale: false,
        });
    }

    /// With nothing selected Ctrl+C clears the draft. In an empty editor it asks [`Self::stop_shown`] to stop the turn,
    /// even before the turn shows up, leaving the queue alone (R-DBDAA). It doesn't while the agent waits on a form:
    /// stopping would withdraw the question, which nobody means by the key that clears a draft (R-ATSYP). Escape gets
    /// there one visible step at a time.
    fn interrupt(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let draft = self
            .composer
            .as_ref()
            .filter(|composer| !composer.state.text(cx).is_empty())
            .map(|composer| composer.state.clone());
        match draft {
            Some(state) => {
                let text = state.text(cx).to_string();
                state.set_text("", window, cx);
                self.end_history_walk(HistoryExit::Interrupt(text), cx);
                // set_text raises no edit. A menu left open here would take the next Escape
                // even though the cleared editor has no rows for it to show.
                self.follow_slash(false, window, cx);
            }
            // The field takes Ctrl+C with nothing selected either way (`TextInput::on_interrupt`), so whether a turn
            // was there to stop changes nothing here, unlike Escape's answer.
            None if self.question_waits() => {}
            None => {
                if let Some(shown) = self.stoppable() {
                    self.stop_shown(&shown, StopKey::CtrlC, cx);
                }
            }
        }
        cx.notify();
    }

    /// Stop what the frame on screen showed (R-DBDAA, R-HCKBW): the turn of a prompt on its way, which is the newer, or
    /// else the turn shown. With no turn Escape also refuses the permission request shown, or gives up on the change
    /// the agent hasn't answered. Each is named, so one that is gone when the supervisor handles the stop costs nothing
    /// newer.
    ///
    /// A prompt of ours is named by its ID at once, without waiting for its echo or its turn's start: input on one
    /// attachment stays in order, so the stop follows it. The supervisor may queue it instead of starting a turn.
    /// Ctrl+C then means the turn shown, which that prompt waits behind. An Escape leaves everything as it is, since
    /// its next press takes the prompt back. The press after a prompt was named goes to what else is shown
    /// ([`Self::stopped_prompt`]).
    ///
    /// Only a prompt without an ID needs its turn's start to name it. A load replays history the same way, so wait for
    /// the very next output (R-6A50T).
    ///
    /// Answers whether the frame showed anything to stop: `false` lets an idle Escape go on to the window
    /// ([`Self::escape`]).
    fn stop_shown(&mut self, shown: &Stoppable, key: StopKey, cx: &App) -> bool {
        if !self.can_stop() {
            return false;
        }
        let open = shown
            .turn
            .map(|turn| StopTarget::Turn { turn })
            .or_else(|| {
                let request_id = shown.request.clone().filter(|_| key == StopKey::Escape)?;
                Some(StopTarget::Request { request_id })
            });
        // What a press after the one that named a prompt can go to instead, or it names the prompt again.
        let further = open.is_some() || (key == StopKey::Escape && shown.pending.is_some());
        let target = match (&shown.starting, open) {
            (Some(Starting::Unnamed), _) => {
                // Its turn may have started since that frame, and the next output would then start another.
                if self.starting() == Some(Starting::Unnamed) {
                    let now = cx.background_executor().now();
                    self.cancel_on_start.get_or_insert(now);
                }
                return true;
            }
            (Some(Starting::Prompt(id)), _) if !further || !self.asked_to_stop(id) => {
                StopTarget::Prompt {
                    prompt_id: id.clone(),
                    if_waiting: shown.turn.filter(|_| key == StopKey::CtrlC),
                }
            }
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
        if matches!(target, StopTarget::Request { .. }) && approval_card_open(cx) {
            return true;
        }
        self.stop(target, cx);
        true
    }

    /// Give up on the unanswered change `id`. The supervisor would not give up on a Guarded `/clear` whose conversation
    /// is being set up (R-3CZP5), so for that one the press only makes the activity line name the way out at once.
    fn give_up(&mut self, id: u64, cx: &App) {
        let Some(unanswered) = self
            .unanswered
            .as_mut()
            .filter(|unanswered| unanswered.change.id == id)
        else {
            return;
        };
        match unanswered.change.kind {
            PendingKind::Clear { can_give_up: false } => unanswered.pressed = true,
            PendingKind::Clear { can_give_up: true } | PendingKind::Settings => {
                self.stop(StopTarget::Pending { id }, cx);
            }
        }
    }

    /// Stop the turn whose activity line the pressed Stop turn button stood on. A press that began over an earlier
    /// frame, whose turn may have been another, does nothing.
    fn stop_turn_shown(&mut self, cx: &mut Context<Self>) {
        let drawn = self.escape_frame.current();
        let turn = drawn
            .as_ref()
            .and_then(|drawn| drawn.shown_before_press(cx))
            .and_then(|shown| shown.turn);
        if let Some(turn) = turn
            && self.can_stop()
        {
            self.stop(StopTarget::Turn { turn }, cx);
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
                *if_waiting
            }
            StopTarget::Request { .. } | StopTarget::Pending { .. } => None,
        };
        if let Some(turn) = turn
            && self.stopping.is_none_or(|(stopping, _)| stopping != turn)
        {
            self.stopping = Some((turn, now));
        }
        self.send_stop(target);
    }

    fn send_stop(&self, target: StopTarget) {
        if self.can_stop()
            && let (Some(handle), Some(attachment)) = (&self.handle, self.attachment)
        {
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
    /// then repeat the live request and visibility checks at release. Enter and Space come directly
    /// from the button's fresh key-down and need no pointer press (R-N40W8).
    fn option_clicked(
        &mut self,
        drawing: u64,
        index: usize,
        event: &gpui::ClickEvent,
        window: &Window,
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
    fn answer_rendered(&mut self, index: usize, window: &Window, cx: &mut Context<Self>) {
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
    }

    /// Whether the editor holds a draft as the answer keys see it: any text, even a space, or a completed attachment.
    /// The one predicate for Enter, the plain answer keys, the arrows' pick and the bar's key hints, so none of them
    /// reads an editor holding only chips as empty (R-N40W8, R-P8XKC). An attachment alone is a prompt, and Enter
    /// pressed to send it must never approve the waiting request instead. Uploads still under way are not chips yet and
    /// do not count (R-1S9PD).
    fn has_draft(&self, cx: &App) -> bool {
        !self.chips.is_empty()
            || self
                .composer
                .as_ref()
                .is_some_and(|composer| !composer.state.text(cx).is_empty())
    }

    /// Retire the note when chip removal leaves neither chips nor draft text. During a walk only
    /// the set-aside text counts, even when the recalled entry fills the editor (R-A70GF).
    fn retire_put_back_if_emptied(&mut self, cx: &App) {
        let emptied = match &self.history {
            Some(walk) => self.chips.is_empty() && walk.draft.is_empty(),
            None => !self.has_draft(cx),
        };
        if emptied {
            put_back_gone(&mut self.unsent);
        }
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
        let Some(ask) = &self.rendered_ask else {
            return false;
        };
        ask.connection == self.connection
            && self
                .transcript
                .ask()
                .is_some_and(|pending| ask.request.same_ask_content(pending))
            && self.transcript.ask_unique()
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

    /// Which drawn option `keystroke` answers with, if it answers at all: Alt with a digit at any time, the plain
    /// letters and digits only with no draft (neither text nor chips), and nothing while an input method composes or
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
        let options = &self.rendered_ask.as_ref()?.request.options;
        let composer = self.composer.as_ref()?;
        if composer.state.is_composing(window, cx) {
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
        if modifiers.modified() || self.has_draft(cx) {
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
    /// it types into the editor as any held key does there; that draft then keeps the plain keys from answering until
    /// the user clears it. A plain key with no native key identity, which is how a Wayland input method's committed
    /// character arrives, never answers either and types as well; Alt with a digit still answers. The paging keys and
    /// the copy chord still act on repeats, as scrolling and copying are harmless to repeat.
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
        if self.dock_key(event, window, cx) {
            cx.stop_propagation();
            return;
        }
        if !self.dock_open() && self.editor_has_focus(window, cx) {
            self.editor_used(cx);
        }
        // A repeat never answers. The guard and the empty-editor rule cannot stand in for this: when something else
        // empties the editor (a click on a slash-menu choice clears it and leaves focus there), the guard starts again,
        // but a key held since before then would answer as soon as it is over. Only the platform's held flag tells its
        // repeats from a new press.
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

    /// The editor offered Up or Down: take up a form that opened over it, move the open slash-command menu's highlight,
    /// pick among a waiting request's options with no draft ([`Self::has_draft`]), or walk the prompt history from the
    /// first or last line. `true` takes the arrow; `false` leaves it to move the caret.
    ///
    /// Only a fresh press moves the pick (R-N40W8, R-K1HWE): a held arrow's repeat is taken and does nothing, so the
    /// answer a fresh Enter sends is never one a held key walked to. The hazard is the same as for the answer keys: an
    /// arrow held while walking the slash menu, still down when a click on a choice closes the menu and empties the
    /// editor, would otherwise walk the pick to the last option. That click also starts the guard again, so the repeat is
    /// taken while the request takes no answers too, or it would start a history walk and put an old prompt in the
    /// editor. A held arrow still moves through the open slash menu, goes on with a history walk and moves the caret,
    /// since none of those is an answer.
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
        // The open slash-command menu takes the arrows ahead of the prompt history: its draft is one line, where Up
        // would otherwise start a walk.
        if let Some(shown) = self.slash_shown_open(window, cx) {
            self.clear_refusal = None;
            let highlighted = self.slash_step(&shown, vertical);
            // Choosing another row with the arrows replaces a completed agent command as the pick (R-51AQN), in the
            // kept draft too, so a view made again does not bring the replaced pick back. An arrow that leaves the
            // highlight on the command's own row (a menu of that one row) leaves it the pick; one that moves away ends
            // it, and coming back later is an arrow pick like any other, which Escape dismisses. A recalled or put-back
            // prompt is no pick but the prompt it was, and only an edit ends that (R-P8XKC): an arrow merely moves the
            // highlight, so Enter on a drawn row still runs that row, and Escape then Enter still sends the prompt.
            if self.slash.completed.as_ref().is_some_and(|completed| {
                !completed.restored() && Some(completed.row_id()) != highlighted
            }) {
                self.slash.completed = None;
            }
            // Every arrow pick starts out unseen: until a frame that went up draws it highlighted, the user has not
            // seen what the key chose, so if the agent withdraws the row meanwhile (before the key or just after it)
            // Enter refuses rather than reading the draft (R-51AQN). The render clears the mark once such a frame is
            // in ([`slash::Slash::note_seen`]).
            self.slash.unseen_pick = highlighted.clone();
            self.slash.highlighted = highlighted;
            self.slash.moved_default = None;
            // The kept draft carries the pick, so a view made again before the next edit still knows it (R-51AQN).
            self.keep_draft(cx);
            cx.notify();
            return true;
        }
        let picks =
            !self.has_draft(cx) && self.history.is_none() && !state.is_composing(window, cx);
        // Taken while the request waits, ready or not, so a held arrow cannot fall through to the history walk or the
        // caret either. Kit's binding runs this before any key listener could read the key-down, so the held flag comes
        // from the focus coordinator's record of it (R-7H6BW).
        if picks && self.rendered_ask.is_some() && crate::focus::key_held(cx) {
            return true;
        }
        if picks
            && self.ask_ready(window, cx)
            && let Some(ask) = &mut self.rendered_ask
        {
            let last = ask.request.options.len().saturating_sub(1);
            ask.pick = match vertical {
                Vertical::Up => ask.pick.saturating_sub(1),
                Vertical::Down => (ask.pick + 1).min(last),
            };
            // Focus stays in the editor, so the coordinator's ordinary Tab reveal doesn't run.
            ask.options.scroll_to_item(ask.pick);
            cx.notify();
            return true;
        }
        let (line, lines) = state.caret_line(cx);
        match vertical {
            Vertical::Up if line == 0 => self.browse(true, &state, window, cx),
            Vertical::Down if line + 1 == lines && self.history.is_some() => {
                self.browse(false, &state, window, cx)
            }
            Vertical::Up | Vertical::Down => false,
        }
    }

    /// The row an arrow moves the open menu's highlight to, by its row id: one step over the rows the user was last
    /// shown for this draft ([`slash::Slash::presented_rows`]), from the highlighted row's place among them, wrapping.
    /// A row the agent added since that frame is skipped until a frame shows it, and a row it withdrew since is
    /// still stepped onto, becoming a withdrawn pick that Enter refuses ([`slash::Slash::unseen_pick`], R-51AQN)
    /// rather than letting the step slide onto a row the user never saw there, such as Farhelm's `/clear` past the end.
    /// The same refusal covers a live row stepped onto and withdrawn before any shown frame drew it highlighted.
    /// A highlight on a row those shown rows lack (a pick withdrawn before that frame) steps as from no row. With no
    /// arrow pick yet, the step starts from the highlight that frame drew, not the default the live rows give now: the
    /// agent can move that default unseen (by withdrawing the default row, or changing a value command's active
    /// choice), and stepping from the moved one would skip the row the user expected. Before any frame for this draft
    /// has gone up, the rows and default as drawn now are all there are.
    fn slash_step(&self, shown: &Shown, vertical: Vertical) -> Option<SharedString> {
        let Some(rows) = self.slash.presented_rows(&shown.draft) else {
            return slash::step(shown.highlighted, vertical, shown.entries.len())
                .map(|index| slash::row_id(&shown.entries[index]));
        };
        let from = self
            .slash
            .highlighted
            .clone()
            .or(rows.highlighted)
            .and_then(|current| rows.ids.iter().position(|row| *row == current));
        slash::step(from, vertical, rows.ids.len()).map(|index| rows.ids[index].clone())
    }

    /// The prompt history, oldest first: the transcript's prompts, the drafts the user cleared or a history walk left
    /// behind and the prompts handed back that found the editor taken, then the prompts the supervisor holds and those
    /// on their way, with a repeat right after itself shown once. An entry without text, such as a prompt sent with
    /// files alone, is left out ([`recallable`]): a walk stopped on one looks like an empty editor, and the arrows
    /// would go on walking the history while a waiting permission request asks for them (R-F8PMQ, R-N40W8). Each entry
    /// is as the editor shows it, with the record of a command name Farhelm wrote into it ([`slash::Completed`]), so
    /// that sending it again sends what it meant: a kept draft brings the record it had when kept, a prompt that went
    /// out one that keeps it a prompt ([`Self::read_back`]), and a kept draft without a record stays typed text,
    /// recorded only where its first word had to be escaped ([`slash::put_back_draft`]). A repeat is one that matches
    /// in both: a raw name and the user's literal notation for it look the same in the editor, and a sent `/clear` and
    /// a typed one too, and only the record says which of the two to send or run. So the same text can show twice in a
    /// row when the two differ that way, or only in their record's origin (a kept draft Tab completed after the same
    /// prompt sent).
    fn history_entries(&self, cx: &App) -> Vec<(String, Option<slash::Completed>)> {
        let mut entries: Vec<(String, Option<slash::Completed>)> = self
            .transcript
            .prompts()
            .map(|prompt| self.read_back(prompt, cx))
            .collect();
        // A kept draft is already in the editor's spelling where Farhelm wrote a name, and escaping it again would
        // change it (the escaping is not idempotent); any other kept draft is shown as a prompt would be, so a raw
        // invisible character pasted into it still comes back escaped, but stays typed text, since it never went out.
        entries.extend(self.cleared.iter().map(|kept| match kept {
            Kept::Draft(text, Some(completed)) => (text.clone(), Some(completed.clone())),
            Kept::Draft(text, None) => slash::put_back_draft(text),
            Kept::Prompt(text) => self.read_back(text, cx),
        }));
        entries.extend(
            self.transcript
                .held()
                .iter()
                .map(|held| self.read_back(&held.text, cx)),
        );
        entries.extend(
            self.in_flight
                .iter()
                .map(|in_flight| self.read_back(&in_flight.text, cx)),
        );
        // Blank entries go first, so that the same prompt on either side of one still shows once.
        entries.retain(|(text, _)| recallable(text));
        // Text alone would merge a prompt sent with an agent's raw name into the user's literal notation for it right
        // after it (or before it), and recalling one would then send the other's text: the hidden character for text
        // the user typed as visible notation, or the reverse.
        entries.dedup();
        entries
    }

    /// `prompt`, a prompt that went out, as the editor shows it when it comes back, with its record
    /// ([`slash::put_back`]). Where its leading command name ends comes from what this UI session recorded when it
    /// sent that exact text (`drafts::note_sent`), else from the commands the agent advertises now: read at the moment
    /// it comes back, never frozen earlier, so a walk meets the commands as they are then.
    fn read_back(&self, prompt: &str, cx: &App) -> (String, Option<slash::Completed>) {
        let recorded = drafts::sent_command(&self.target.session, prompt, cx);
        let sent = match &recorded {
            Some(Some(name)) => slash::Sent::Command(name),
            Some(None) => slash::Sent::Typed,
            None => slash::Sent::Unknown,
        };
        slash::put_back(prompt, sent, self.transcript.meta())
    }

    /// Commit the replacement draft and its history and notice changes together (R-F8PMQ, R-A70GF).
    /// Call only after the editor and chips reflect the action. For edits the menu must also have followed
    /// the new text so the UI session keeps the right pick. Refusals and menu fills leave the walk alone.
    /// Call even outside a walk. The view still closes the menu after clearing the editor.
    fn end_history_walk(&mut self, exit: HistoryExit, cx: &mut Context<Self>) {
        let empty = !self.has_draft(cx);
        if self.history.is_some() {
            forget_instructions(&mut self.recordings);
        }
        exit.apply(
            &mut self.history,
            &mut self.cleared,
            &mut self.unsent,
            &mut self.slash,
            !self.chips.is_empty(),
            empty,
        );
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
        let entries = self.history_entries(cx);
        if entries.is_empty() && self.history.is_none() {
            return false;
        }
        let newest = entries.len().saturating_sub(1);
        let walk = match self.history.take() {
            Some(walk) => walk.step(older, newest),
            None if older => {
                let draft = state.text(cx).to_string();
                // Save any unreported edit before the walk takes over the editor.
                // A hidden menu's default may also have moved since the last save.
                self.keep_draft(cx);
                // Up can reach history while the menu is hidden for lack of room. Keep its pick with
                // this draft (R-51AQN). Check the live layer since dismissal can precede the next draw.
                if self.slash.lost.is_none() && self.slash.is_open(window, cx) {
                    self.slash.lose(self.shown_pick(cx), draft.clone());
                }
                Browse {
                    index: newest,
                    draft,
                    completed: self.slash.completed.take(),
                    lost: self.slash.lost.take(),
                }
            }
            None => return false,
        };
        let (text, history) = walk.show(&entries, &mut self.slash);
        self.history = history;
        state.set_text(text, window, cx);
        // A walk is not an edit, so it never opens the menu (R-51AQN); nor may a menu already registered but hidden
        // for lack of room (`slash::MENU_MIN_ROOM`) come back over the entry once there is room again.
        self.slash.close(window, cx);
        cx.notify();
        true
    }

    /// Compare against the last kept draft before saving over it. Kit reports
    /// neither marked text nor its acceptance via unmark. Even a chip or menu
    /// change can be the first save to see an edit (R-04EA0).
    fn follow_draft_edit(&mut self, cx: &App) {
        if self.history.is_none()
            && !self.recordings.is_empty()
            && let Some(composer) = &self.composer
            && let Some(previous) = drafts::prompt_ref(&self.target.session, cx)
        {
            follow_instructions(
                &mut self.recordings,
                &previous.text,
                &composer.state.text(cx),
            );
        }
    }

    /// The user edited the draft: a history walk ends where it stands, the edited entry becoming the draft and the
    /// draft the walk set aside going to the prompt history ([`Self::end_history_walk`], R-F8PMQ), the draft is kept
    /// for the UI session, and the slash-command menu follows the new text, opening if it now asks for one. Only a
    /// user's edit reaches here (`set_text` reports none), so a draft restored on remount or shown by a history walk
    /// never opens the menu (R-51AQN).
    fn composer_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.editor_used(cx);
        self.slash.dismissed = false;
        self.slash.lost = None;
        self.clear_refusal = None;
        self.late_paste = false;
        self.slash.highlighted = None;
        self.slash.unseen_pick = None;
        self.slash.moved_default = None;
        self.slash.pressed = None;
        self.follow_slash(true, window, cx);
        // An agent command Tab completed, or a recalled or put-back prompt, whose name the edit left intact is still
        // the pick, so a menu the edit opened again (a Backspace over the space after the name) highlights its row
        // rather than the default, which may be Farhelm's own `/clear` (R-51AQN). Only an open menu gets it: a closed
        // one holds no highlight, and the withdrawn-pick refusal reads one left behind as a pick still missing from the
        // menu (for Tab's pick; `submit` sends a recalled prompt whose row is missing as the prompt it is).
        if self.slash.is_open(window, cx)
            && let Some(completed) = &self.slash.completed
        {
            self.slash.highlighted = Some(completed.row_id());
        }
        self.end_history_walk(HistoryExit::Edit, cx);
        // The ask bar's key hints follow whether the editor holds a draft (`has_draft`). A chip's arrival or removal
        // redraws the bar too.
        cx.notify();
    }

    /// Keep the user's draft and chips for the UI session ([`drafts::keep_prompt`]), so a view made again for the
    /// session opens on them. Called after every change, the user's and the view's own (`set_text` reports none), and
    /// after every change to the menu's pick (an arrow, a close that lost it).
    ///
    /// The kept pick is the row the user's pick stood on: the open menu's highlighted row (their arrow pick, or the
    /// default it showed), or a pick a close lost. A view made again opens with it as a lost pick, since its menu is
    /// closed and nobody dismissed the old one (R-51AQN). The default can change with the agent's rows after the last
    /// keep; a stale one only ever refuses.
    ///
    /// During a history walk the draft kept is the one the walk set aside ([`Browse::kept`]), never the entry the
    /// editor shows, with the chips as they stand now (R-F8PMQ). The view changes the shown entry without ending the
    /// walk (Enter filling a recalled `/model` with its choices) and adds or removes chips mid-walk (an upload that
    /// finishes, a chip's remove button), and each such change keeps the draft. Keeping the shown entry then left a
    /// view made again opening on that entry, while Down past the newest entry put the user's own draft back on screen
    /// only. An edit ends the walk before it keeps (`composer_changed`), so the edited entry becomes the draft. A prompt
    /// handed back mid-walk never joins the set-aside draft: it goes to the prompt history (`put_back`).
    fn keep_draft(&mut self, cx: &mut App) {
        self.follow_draft_edit(cx);
        self.keep_current_ranges(cx);
    }

    /// Save ranges already measured in the new text. Restoring a prompt and
    /// inserting a voice instruction both supply their own ranges.
    fn keep_current_ranges(&self, cx: &mut App) {
        let (text, completed, pick) = match &self.history {
            Some(walk) => walk.kept(),
            None => {
                let text = self
                    .composer
                    .as_ref()
                    .map(|composer| composer.state.text(cx).to_string())
                    .unwrap_or_default();
                let completed = self
                    .slash
                    .completed
                    .clone()
                    .filter(|completed| completed.intact(&text));
                let pick = self.kept_pick(&text, cx);
                (text, completed, pick)
            }
        };
        let draft = PromptDraft {
            completed,
            pick,
            text,
            recordings: self.recordings.clone(),
            attachments: self
                .chips
                .iter()
                .map(|chip| (chip.name.clone(), chip.path.clone()))
                .collect(),
        };
        drafts::keep_prompt(&self.target.session, draft, cx);
    }

    /// The row the user's slash-command pick stands on over `text`, for the kept draft ([`Self::keep_draft`]). Only a
    /// draft that asks for the menu has one: a draft the view just emptied (Ctrl+C, a command that ran) is kept before
    /// the view closes the menu, whose highlight is then no pick over it.
    fn kept_pick(&self, text: &str, cx: &App) -> Option<SharedString> {
        slash::query(text)?;
        if self.slash.opened() {
            return self.shown_pick(cx);
        }
        self.slash.lost_pick(text).cloned()
    }

    /// The row the menu shows highlighted, by its row id: the user's arrow pick, or the default for the current draft
    /// and the agent's rows when they have not moved it. What a close that loses the pick records, and what the kept
    /// draft carries while the menu is open.
    fn shown_pick(&self, cx: &App) -> Option<SharedString> {
        self.slash.highlighted.clone().or_else(|| {
            self.slash_shown(cx)
                .and_then(|shown| shown.selected().map(slash::row_id))
        })
    }

    /// Whether a pick the menu lost over `text` ([`slash::Slash::lost`]) rules out what Enter would otherwise do:
    /// reading the draft would stand in for it ([`draft_stands_in_for`]), and it is not the command an intact record
    /// sends (Tab's completion, or a recalled prompt's own name), which Enter runs as the pick it is. `submit` refuses
    /// then, and render keeps that refusal up only while this holds.
    fn lost_pick_conflicts(&self, text: &str) -> bool {
        let meta = self.transcript.meta();
        let typed = slash::typed(text, meta);
        let record_row = self
            .slash
            .completed
            .as_ref()
            .filter(|completed| completed.intact(text) && completed.run(text, meta).is_some())
            .map(slash::Completed::row_id);
        self.slash
            .lost_pick(text)
            .filter(|picked| record_row.as_ref() != Some(*picked))
            .is_some_and(|picked| draft_stands_in_for(picked, &typed))
    }

    // ---- The slash-command menu --------------------------------------------------------------------------------------

    /// The menu's rows and highlighted row for the current draft, whether or not the menu is open; `None` when the
    /// draft asks for no menu (see [`slash`]'s module docs: the draft is the state).
    pub(super) fn slash_shown(&self, cx: &App) -> Option<Shown> {
        let text = self.composer.as_ref()?.state.text(cx);
        let query = slash::query(&text)?;
        let entries = slash::entries(query, self.transcript.meta());
        // The row the user picked, found by what it shows; `None` once it is withdrawn, so the highlight never slides
        // onto a neighbour the user did not pick.
        let highlighted = match &self.slash.highlighted {
            Some(picked) => entries
                .iter()
                .position(|entry| &slash::row_id(entry) == picked),
            None => (!entries.is_empty()).then(|| slash::default_highlight(query, &entries)),
        };
        Some(Shown {
            draft: text.to_string(),
            entries,
            highlighted,
        })
    }

    /// The session's agent as the slash-command menu marks and names its commands ([`slash::AgentOrigin`]).
    pub(super) fn slash_agent(&self) -> slash::AgentOrigin {
        self.agent
    }

    /// [`DirectAgentView::slash_shown`], only while the menu is open and drawn: what Enter, Tab and the arrows act on.
    /// A menu the room above the editor cannot show one row of is not drawn ([`slash::MENU_MIN_ROOM`]), so these keys
    /// treat it as closed rather than acting on rows the user cannot see. This does not dismiss the user's pick
    /// (`submit` still checks it before falling back to the draft). Escape is the layer manager's and still closes it.
    fn slash_shown_open(&self, window: &Window, cx: &App) -> Option<Shown> {
        if !self.slash.is_open(window, cx) || self.slash.lacks_room(window) {
            return None;
        }
        self.slash_shown(cx)
    }

    /// Bring the menu in line with the draft: close it when the draft no longer asks for one or nothing matches, and,
    /// when `edit` says the user just edited the draft and they have not closed the menu over it, open it with that
    /// edit's mark (R-35JH4). Changes the view makes itself (a completion, a sent prompt) pass `edit` false: they may
    /// close the menu or leave it open, never open it.
    ///
    /// It also forgets a completed agent command ([`slash::Completed`]) the draft no longer holds intact, handing over
    /// to the record's fallback where it has one the draft does hold (an old prompt's first word, as shown, once an edit
    /// ends the record of the stretch [`slash::put_back`] could not place, R-51AQN). Every change to the draft comes
    /// through here except three, none of which can leave a stale record: a history walk sets the record aside itself,
    /// and the draft a view made again opens on and a prompt put back after a reattach each go into an empty editor
    /// with their own record, the first checked against its text and the second made from the very text it puts there
    /// ([`slash::put_back`]). So a name edited away never counts again, even if the same text is typed later or a sent
    /// prompt leaves the editor empty first.
    fn follow_slash(&mut self, edit: bool, window: &mut Window, cx: &mut Context<Self>) {
        let mut choices_over_agent = false;
        if let Some(completed) = &self.slash.completed {
            let text = self
                .composer
                .as_ref()
                .map(|composer| composer.state.text(cx).to_string())
                .unwrap_or_default();
            if !completed.intact(&text) {
                self.slash.completed = self
                    .slash
                    .completed
                    .take()
                    .and_then(slash::Completed::fallback)
                    .filter(|fallback| fallback.intact(&text));
            }
            // An intact record whose name reads as Farhelm's choice query (an agent's `model pro`) owns the draft
            // while Enter sends the agent's command by it: the menu would list Farhelm's matching choices, never
            // the agent's row, so it would show rows Enter does not run (R-51AQN). A fallback that has just taken
            // over from an edited record answers the same question.
            if let Some(completed) = &self.slash.completed {
                choices_over_agent = completed.keeps_menu_closed(&text, self.transcript.meta());
            }
        }
        let wanted = !choices_over_agent
            && self
                .slash_shown(cx)
                .is_some_and(|shown| !shown.entries.is_empty());
        if !wanted {
            self.slash.close(window, cx);
        } else if edit && !self.slash.dismissed && !self.slash.is_open(window, cx) {
            let mark = focus::Mark::take(cx);
            self.slash.open(&mark, window, cx);
        }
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

    /// A click on the menu row for `entry`: run it as Enter would, but only if the menu it was pressed in is still open
    /// over the draft it was pressed over, with no edit between ([`slash::Slash::release`]). GPUI hands a release to the
    /// listeners of the frame last drawn, so without that a release could run a row of a menu the user had already left
    /// or changed: Undo restoring the draft a `/` replaced, then a release a slight move kept on the row, ran `/clear`
    /// and cleared the draft Undo had just brought back (R-51AQN).
    ///
    /// The click also runs only while the transcript still shows the connection the row's frame showed when pressed
    /// ([`Self::connection()`], R-G9KB0, R-DT3YT). A reconnect can bring a new attachment live, snapshot and all,
    /// in one update with no frame drawn, and a reattach leaves the menu open over the same draft, so the draft check
    /// does not notice it: a `/clear` clicked on the old frame then cleared the new connection's conversation before
    /// the user had seen it. Such a click does nothing and says nothing, as for any target no longer in view; once the
    /// new conversation has been on screen a click runs as usual. On screen means shown, not merely drawn, since GPUI can
    /// draw that transcript for a key event first (R-TS3VJ), and it means uncovered, since the transcript is often drawn
    /// under the reconnect card first. The press is checked for both ([`slash::Slash::press`]).
    ///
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
        let draft = state.text(cx).to_string();
        if !self.slash.release(&draft, self.connection, window, cx) {
            return;
        }
        let editor = state.focus_handle(cx);
        if !editor.is_focused(window) {
            focus::focus_control(&editor, &focus::Mark::take(cx), window, cx);
        }
        // A click is the user choosing a row, so a refused moved default's note asks nothing of them any more: the
        // next draw retires it unless the run that follows says something of its own (R-51AQN).
        self.slash.moved_default = None;
        self.choose_clicked_row(entry, cx);
        match entry.run(self.transcript.meta()) {
            Run::Prompt(text) => {
                let command = entry.command_name().map(str::to_owned);
                self.send_prompt(text, command, &state, window, cx);
            }
            run => self.run_slash(run, &state, window, cx),
        }
    }

    /// Make the clicked row `entry` the menu's pick, as an arrow onto it would, before the click runs it. A click can be
    /// refused (a `/model` the agent offers no models for, an agent not ready yet) and leave the menu open; without
    /// this the highlight stayed on whatever it was before, which after Enter refused a withdrawn pick is that
    /// withdrawn row, so the "Choose again" note stayed up with nothing able to retire it, though the user had just
    /// chosen. Clearing the highlight instead would be worse on a bare `/` draft: the default highlight there is
    /// Farhelm's `/clear`, and the next Enter would run it (R-51AQN).
    ///
    /// The pick is seen, unlike an arrow's: the user clicked it where it was drawn, so it gets no unseen mark. A
    /// completed agent command stops being the pick when another row is clicked, as it does when an arrow moves away
    /// from it; a recalled or put-back prompt stays what it was, which only an edit ends (R-P8XKC). Only the
    /// withdrawn-pick note goes: the not-ready and not-connected notes describe the agent, not the pick, and the run
    /// that follows says its own.
    fn choose_clicked_row(&mut self, entry: &Entry, cx: &mut Context<Self>) {
        let row = slash::row_id(entry);
        if self.clear_refusal.as_deref() == Some(PICK_GONE_TEXT) {
            self.clear_refusal = None;
        }
        if self
            .slash
            .completed
            .as_ref()
            .is_some_and(|completed| !completed.restored() && completed.row_id() != row)
        {
            self.slash.completed = None;
        }
        self.slash.unseen_pick = None;
        self.slash.highlighted = Some(row);
        self.keep_draft(cx);
        cx.notify();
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
        let input = match run {
            Run::Prompt(text) => return self.send_prompt(text, None, state, window, cx),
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
                state.set_text_at_end(text, window, cx);
                self.slash.highlighted = None;
                self.slash.unseen_pick = None;
                self.slash.moved_default = None;
                self.follow_slash(false, window, cx);
                // Kept once the menu followed the new text, so the kept pick is not the row that filled it. A fill is
                // the view's change, not an edit, so a history walk goes on over it, and what is kept then is the draft
                // the walk set aside, not the filled entry (`keep_draft`, R-F8PMQ).
                self.keep_draft(cx);
                return;
            }
            Run::NewConversation => Some(DirectAgentInput::NewConversation),
            Run::SetConfig { option_id, value } => {
                Some(DirectAgentInput::SetConfigOption { option_id, value })
            }
        };
        let clear = input == Some(DirectAgentInput::NewConversation);
        let refuse = |view: &mut Self, reason: &'static str, cx: &mut Context<Self>| {
            if clear {
                view.clear_refusal = Some(reason.into());
            } else {
                view.refusal = Some(ViewRefusal::Static(reason));
            }
            cx.notify();
        };
        if let Some(closed) = self.closed() {
            return refuse(self, closed.line(), cx);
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
            self.clear_refusal = Some(clear_refused(obstacle.reason()).into());
            cx.notify();
            return;
        }
        // A refusal on a ready, open agent was said above.
        let Some(input) = input else {
            return;
        };
        if clear {
            // A prompt that Escape stopped can still read as on its way (`clear_obstacle`). The clear replaces the
            // transcript, so one a reattach then cannot account for is named as uncertain (R-A70GF).
            for in_flight in &mut self.in_flight {
                in_flight.before_clear = true;
            }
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

    /// What this view can see in the way of a `/clear`, in the supervisor's order and words, so that the user never has
    /// to tell which of the two refused (R-QHC43). It spares the user the moment without their draft. The supervisor
    /// stays the authority for whatever changed on the way.
    ///
    /// A prompt of ours on its way counts as work until Escape has asked to stop it. After that only the supervisor
    /// knows: its answer can have been lost (R-1RGP7), and a prompt nothing settles would block every `/clear` for
    /// good.
    fn clear_obstacle(&self) -> Option<ClearObstacle> {
        let waiting = !self.transcript.held().is_empty();
        let change = self.unanswered.as_ref().map(|asked| asked.change.kind);
        if let Some(PendingKind::Clear { can_give_up }) = change {
            return Some(if can_give_up {
                ClearObstacle::Clearing
            } else {
                ClearObstacle::SettingUp {
                    restart: self.exit == Exit::Restart,
                    waiting,
                }
            });
        }
        let sending = self
            .sending_newest()
            .is_some_and(|ours| !self.asked_to_stop(ours));
        if self.transcript.ask().is_some() {
            Some(ClearObstacle::Permission)
        } else if self.question_waits() {
            Some(ClearObstacle::Question)
        } else if self.transcript.turn().is_some()
            || self.turn_pending.is_some()
            || self.transcript.settling_startup_prompt()
            || sending
        {
            Some(ClearObstacle::Working)
        } else if change.is_some() {
            Some(ClearObstacle::Setting)
        } else {
            waiting.then_some(ClearObstacle::Working)
        }
    }

    /// Give a refused `/clear` back: into the editor if it holds no text, or else to the prompt history, where Up finds
    /// it as a command the user typed.
    ///
    /// Unlike [`Self::put_back`] it may land beside chips, since `/clear` never takes them (R-QHC43). It gets no record
    /// of a name Farhelm wrote ([`slash::Completed`]), which would make Enter send it to the agent as a prompt.
    fn put_clear_back(
        &mut self,
        state: &TextInputState,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let command = format!("/{}", slash::Builtin::Clear.name());
        if self.history.is_some() || !state.text(cx).is_empty() {
            self.cleared.push(Kept::Draft(command, None));
            return;
        }
        // The chips stay, and with them which of them are recordings.
        forget_instructions(&mut self.recordings);
        self.slash.completed = None;
        state.set_text(command, window, cx);
        self.keep_current_ranges(cx);
    }

    /// Hand `restore` back to the editor (see "Prompts and the queue" in the module docs): a prompt the supervisor
    /// confirmed taken back from the queue, one it refused, or one a reattach cut off unconfirmed (R-A70GF, R-ATSYP).
    ///
    /// It goes into the editor, attachments as chips, only when the editor is empty: no text, no chips, no upload
    /// under way and no history walk, since the editor then shows an entry, not the draft the walk set aside. Text
    /// landing beside files added meanwhile would go out with them on the next Enter, as one prompt the user never
    /// wrote, and anything the user started is theirs (R-RBT5F). Otherwise the editor is left as the user
    /// has it, the prompt's text goes to the prompt history, and a note names it. The prompt history keeps text alone,
    /// so none of its attachments comes back: a prompt sent with only some would silently lose the rest. The note says
    /// how many there were, and the user attaches them again. A prompt handed back with it ([`Restore::more`]) is
    /// counted the same way, and so are those of a note still up from before ([`Unsent`]).
    ///
    /// The text goes in in the editor's spelling: a prompt that ran an agent's command holds its raw name (R-TVR0D).
    /// The record says so, so that Enter sends it again as the prompt it was, raw name included, and never as one of
    /// Farhelm's own commands its text may read as (R-51AQN). `set_text` raises no change, so the slash menu stays
    /// closed, and the draft is kept as any change the view makes is (R-F8PMQ).
    fn put_back(
        &mut self,
        restore: Restore,
        state: &TextInputState,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Restore {
            text,
            attachments,
            mut recordings,
            why,
            mut more,
        } = restore;
        // A walk counts as an occupied editor: it shows an entry, not the draft it set aside, so what the editor reads
        // says nothing about that draft.
        let empty = self.history.is_none()
            && state.text(cx).is_empty()
            && self.chips.is_empty()
            && self.attachments.read(cx).outstanding() == 0;
        // In an empty editor only a prompt over the limit on its own would not fit, which nothing sent should be; it
        // goes to the prompt history like any other prompt that cannot come back whole.
        if empty && attachments.len() <= DIRECT_AGENT_MAX_ATTACHMENTS {
            let (shown, completed) = self.read_back(&text, cx);
            follow_instructions(&mut recordings, &text, &shown);
            self.recordings = recordings;
            self.slash.completed = completed;
            state.set_text(shown, window, cx);
            for (name, path) in attachments {
                self.add_chip(name, path);
            }
            self.keep_current_ranges(cx);
            if let Some(note) = &self.unsent {
                more.join(note.outside_editor());
            }
            if why != HandedBack::Retracted || more.count > 0 {
                self.unsent = Some(Unsent::Restored { why, more });
            }
            return;
        }
        self.cleared.push(Kept::Prompt(text.clone()));
        self.name_in_history(why, (text, attachments), more);
    }

    /// Put up the note asking the user to choose again, after Enter refused a pick as no longer shown (or either key
    /// a moved default), and date it against the shown frames ([`slash::Slash::note_refusal`]) so that only a frame
    /// drawn after it and shown can count as showing that row back ([`Self::refused_pick_unshown`],
    /// [`slash::Slash::in_view`]).
    fn refuse_pick_gone(&mut self) {
        self.clear_refusal = Some(PICK_GONE_TEXT.into());
        self.slash.note_refusal();
    }

    /// Whether Enter and Tab must leave the open menu's default highlight in `shown` alone because the user has not
    /// seen it there. `true` means the key was answered here and must change and send nothing.
    ///
    /// A highlight the user did not choose (the default for the draft: no arrow pick, no completion or recalled name
    /// holding it) counts only while its row is wholly in view, in the frame shown and in the one drawn for this key:
    /// the wheel scrolls the list without moving it, and an unseen target is ignored (R-G9KB0, R-51AQN). The key then
    /// brings the row into view instead, so the next one acts on a row the user can see. A row the user chose is never
    /// held here, scrolled out of view or not (R-51AQN; the arrows' case is R-P2EH0).
    ///
    /// A default that moved since the frame on screen (the agent replaced or reordered its commands, or moved a value
    /// command's current choice, and the frame the user saw highlighted another row) is a refusal the user must hear
    /// about: the key was aimed at a command that is no longer the one it would act on, and a silent no-op reads as a
    /// lost key. That gets the choose-again note, held up past the next draw by the marker
    /// ([`slash::Slash::moved_default`]). A default merely scrolled away is still the row the user saw highlighted, so
    /// bringing it back is answer enough (R-51AQN). So is the note already up when the only shown frame of the default,
    /// new or restored, is from before the refusal: the key does nothing more, and a frame drawn since and shown lets
    /// the next one act.
    ///
    /// With no row left to highlight there is no default to act on, and Enter reads the draft as typed. After such a
    /// refusal that too waits for a frame drawn since and shown: the agent can withdraw the refused row at once, and
    /// Enter would send the fragment in the editor, attached files included, while the screen still asks the user to
    /// choose again.
    ///
    /// Tab needs this as much as Enter. Its completion turns the default into the user's own pick, or into a draft no
    /// frame has shown yet, and either gets an Enter in the same frame past this check.
    fn hold_unseen_default(&mut self, shown: &Shown, cx: &mut Context<Self>) -> bool {
        if self.slash.highlighted.is_some() {
            return false;
        }
        let Some(row) = shown.selected().map(slash::row_id) else {
            let held = self.slash.moved_default_unanswered(&shown.draft, None);
            if held {
                cx.notify();
            }
            return held;
        };
        if self.slash.in_view(&shown.draft, &row) {
            return false;
        }
        if let Some(moved) = self.slash.moved_default_over(&shown.draft, &row) {
            self.slash.moved_default = Some(moved);
            self.refuse_pick_gone();
        }
        self.slash.bring_into_view(shown);
        cx.notify();
        true
    }

    /// Whether Enter and Tab must leave the open menu's pick alone over `draft` because Enter refused it as gone (the
    /// note is up over the user's highlight) and, though the agent has listed it again (`selected`: the live rows
    /// highlight it in a drawn menu), no shown frame drawn since the refusal has drawn it highlighted
    /// ([`slash::Slash::shown_again`]). GPUI draws a dirty frame before it dispatches a key (R-TS3VJ), so a relisting
    /// that lands just before the key is drawn but never seen, and the screen still says "Choose again" over a menu
    /// without the row. Acting then would send the command, and the editor's chips with it, on the strength of a row
    /// the user was not shown back (R-DT3YT; the maintainer's triage decision of 2026-12-12, R-51AQN). One helper for
    /// both keys, since Tab followed by Enter inside one frame otherwise sends the completed command around Enter's
    /// check.
    fn refused_pick_unshown(&self, draft: &str, selected: bool) -> bool {
        self.clear_refusal.as_deref() == Some(PICK_GONE_TEXT)
            && selected
            && self
                .slash
                .highlighted
                .as_ref()
                .is_some_and(|picked| !self.slash.shown_again(draft, Some(picked)))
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
        let Some(shown) = self.slash_shown_open(window, cx) else {
            return false;
        };
        // With no row highlighted (none match, or the picked one was withdrawn) there is nothing to complete, and Tab
        // moves focus as it does with the menu closed.
        let Some(entry) = shown.selected() else {
            return false;
        };
        // Like Enter, Tab acts only on a default the screen shows highlighted. It still takes the key: focus stays in
        // the editor for the next one.
        if self.hold_unseen_default(&shown, cx) {
            return true;
        }
        // Enter's gate for a relisted pick the screen has not shown back holds for Tab too: a completion closes most
        // agent commands' menus and drops the highlight, and Enter then sends what Tab wrote through the completion
        // record, which the gate never sees. Tab takes the key and does nothing, rather than moving focus, so the
        // user's next key still lands in the editor beside the note.
        if self.refused_pick_unshown(&shown.draft, true) {
            cx.notify();
            return true;
        }
        state.set_text_at_end(entry.completion(), window, cx);
        // A completed choice stays the user's pick until they edit or move the highlight: were it dropped, the agent
        // withdrawing it would let the default highlight settle on another choice the completed text still matches
        // (`/model pro` and `pro-preview`), and Enter would set that one. So does an agent's command, which leaves the
        // menu open only when it is named as a built-in ([`Entry::completion`]): the default highlight would be the
        // built-in, and Enter would run that instead of what the user completed. Any other agent command's completion
        // closes the menu below, which drops the highlight; the completion record keeps it the pick
        // ([`slash::Completed`]). A built-in's completion lists other rows (a value command's choices), so its pick
        // goes and the default highlight decides.
        self.slash.highlighted = match entry {
            Entry::Choice { .. } | Entry::Agent { .. } => Some(slash::row_id(entry)),
            Entry::Builtin(_) => None,
        };
        self.slash.unseen_pick = None;
        self.slash.moved_default = None;
        self.slash.completed = slash::Completed::of(entry);
        // The menu follows the completed draft before the draft is kept, so the kept pick is the one the live menu
        // still has. Most agent commands' completions match no row and close it; one whose name reads as Farhelm's
        // choice query (`model pro`) would match Farhelm's choices, and the record keeps it closed instead
        // ([`slash::Completed::keeps_menu_closed`]).
        self.follow_slash(false, window, cx);
        // Kept only now, with the record, so a view made again on this draft still sends what Tab completed.
        self.keep_draft(cx);
        true
    }

    // ---- Attachments -----------------------------------------------------------------------------------------------

    /// The attachment warning has its own sentence so it can show alongside an unsent prompt's explanation.
    fn refuse_attachment(&mut self, refusal: AttachmentRefusal, cx: &mut Context<Self>) {
        self.attachment_refusal = Some(refusal);
        cx.notify();
    }

    /// Losing the surface stops recording immediately and keeps what was said, with the reason `why`. A recording
    /// already in the upload queue still lands. If the user is back by then, it becomes a chip in the draft, which they
    /// send themselves.
    pub(crate) fn interrupt_voice(&mut self, why: Stopped, cx: &mut Context<Self>) {
        self.voice_generation = self.voice_generation.wrapping_add(1);
        let left = Undelivered::after_leaving(&why);
        self.attachments
            .update(cx, |attachments, _| attachments.leave(left));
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
        if let Some(closed) = self.closed() {
            return Err(closed.line().into());
        }
        if !self.is_live() || self.inert || self.composer.is_none() {
            return Err("Not connected to the agent. Try again once it reconnects.".into());
        }
        self.voice_slot(cx).map_err(Refusal::help)
    }

    /// A recording needs an attachment slot. Say so before the user dictates into a full prompt, and on a kept
    /// recording's disabled Send.
    fn voice_slot(&self, cx: &App) -> Result<(), Refusal> {
        if self.free_attachment_slots(cx) == 0 {
            return Err(Refusal::Full);
        }
        Ok(())
    }

    /// Whether a kept recording can be sent here or continued.
    pub(crate) fn voice_accepts_kept(&self, cx: &App) -> Result<(), Refusal> {
        if self.closed().is_some() {
            return Err(Refusal::AgentEnded);
        }
        if !self.is_live() || self.inert || self.composer.is_none() {
            return Err(Refusal::Disconnected);
        }
        self.voice_slot(cx)
    }

    /// Start watching for a `/clear` or a lost view, after which the prompt must not send itself. Call this as soon as
    /// the user sends, since they can already do either while the recorder delivers its last buffer.
    pub(crate) fn voice_guard(&self) -> attachments::SubmitGuard {
        attachments::SubmitGuard::Direct(self.voice_generation)
    }

    /// Queue a recording for upload once [`Self::voice_accepts_kept`] has agreed to it, which rules out every refusal
    /// `offer` has for a paste. Pass the `guard` taken at Send. At the ten-minute limit there was no Send, so `None`
    /// starts watching here.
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
    fn free_attachment_slots(&self, cx: &App) -> usize {
        DIRECT_AGENT_MAX_ATTACHMENTS
            .saturating_sub(self.chips.len())
            .saturating_sub(self.attachments.read(cx).outstanding())
    }

    /// Take over the slot `offer` counted for this upload, even if the surface cannot send right now: an agent that
    /// closed since the offer still gets the chip, drawn beside its closed line ([`Self::closed_chips`]). Keep this
    /// synchronous with the `Uploaded` event (see `Attachments::finished`). The bound here is defensive. By now the
    /// file is on the host, so a refusal must say that it was uploaded.
    ///
    /// A recording counts as delivered once the draft has it. Out of the user's sight, or without an editor to take its
    /// instruction because the agent has ended, it waits at its bar instead. Files get their chip either way.
    fn uploaded(&mut self, uploaded: &Uploaded, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = uploaded.recording() {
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
            if self.chips.len() >= DIRECT_AGENT_MAX_ATTACHMENTS {
                recordings::not_sent(id, Undelivered::Full, cx);
                return;
            }
            recordings::delivered(id, cx);
        }
        if self.chips.len() >= DIRECT_AGENT_MAX_ATTACHMENTS {
            self.refuse_attachment(
                AttachmentRefusal::Limit(format!(
                    "File uploaded but not attached. Limit {DIRECT_AGENT_MAX_ATTACHMENTS} per prompt."
                )),
                cx,
            );
            return;
        }
        self.add_chip(uploaded.name().clone(), uploaded.path().to_owned());
        // Only the existing instructions need to follow edits. The new one
        // already has its offset in the draft after the append.
        self.follow_draft_edit(cx);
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
        let (text, completed) =
            slash::put_back(preamble, slash::Sent::Typed, self.transcript.meta());
        let mut append = |draft: &mut String| {
            // A new line also prevents a preamble appended to "/model" becoming a setting change.
            if !draft.is_empty() {
                draft.push('\n');
            }
            let start = draft.len();
            draft.push_str(&text);
            record.instruction = (!text.is_empty()).then_some(start..draft.len());
        };
        if let Some(walk) = &mut self.history {
            // The editor shows a recalled entry, not the user's draft. Leave the walk on that entry and update the
            // actual draft, which Down and a remount must both recover.
            if walk.draft.is_empty() {
                walk.completed = completed;
            }
            append(&mut walk.draft);
            walk.lost = None;
            return;
        }
        if state.holds_marked_text(window, cx) {
            // Replacing Kit's text now would discard the input method's uncommitted edit.
            self.refusal = Some(ViewRefusal::Static(
                "Audio attached without a preamble. Finish typing.",
            ));
            return;
        }
        let mut draft = state.text(cx).to_string();
        let empty = draft.is_empty();
        if empty {
            self.slash.completed = completed;
        }
        append(&mut draft);
        let send = same_surface
            && self.is_live()
            && !self.inert
            && self.closed().is_none()
            && !crate::layers::focus_layer_open(window, cx)
            && empty
            && self.chips.len() == 1
            && self.attachments.read(cx).outstanding() == 0
            && self.transcript.ask().is_none()
            && !self.question_waits();
        state.set_text_at_end(draft, window, cx);
        self.follow_slash(false, window, cx);
        if send {
            self.keep_current_ranges(cx);
            self.send_prompt(text, None, &state, window, cx);
        }
    }

    /// Admit a whole drop, paste or recording at once (R-1S9PD). Uploading only what fits could leave the user thinking
    /// all the files went with the prompt. Check the path limit (R-MQ6EB) against the draft and queue as they stand
    /// when the files are known, since a clipboard read can take time.
    ///
    /// An agent that ended, failed or lost its session takes no prompt, though its attachment can stay live, so a new
    /// offer is refused before upload, in the closed line's words. What the draft already holds is a different matter:
    /// its chips, and those of uploads admitted while the agent could still take the prompt that finish after it
    /// closed, stay drawn beside the closed line, where the user can see and remove them ([`Self::closed_chips`],
    /// R-1S9PD). A starting agent still takes attachments, since the editor is there and the prompt waits for it.
    fn offer(&mut self, offered: Vec<Offered>, cx: &mut Context<Self>) {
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
        let available = self.free_attachment_slots(cx);
        let count = offered.len();
        if count > available {
            let files = if count == 1 { "file" } else { "files" };
            let mut words = format!(
                "{count} {files} couldn't be attached — only {available} of {DIRECT_AGENT_MAX_ATTACHMENTS} attachment slots left."
            );
            if self.chips.len() > DIRECT_AGENT_MAX_ATTACHMENTS {
                words.push_str(" Remove extra files.");
            }
            self.refuse_attachment(AttachmentRefusal::Limit(words), cx);
            return;
        }
        self.attachments
            .update(cx, |attachments, cx| attachments.attach(offered, cx));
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
        // too late from the start, and a note an earlier paste has earned stays.
        let cut_off = self.closed().is_some();
        if !cut_off {
            self.late_paste = false;
        }
        self.paste_window = Some(window.window_handle());
        self.waiting_paste = Some(WaitingPaste {
            target: target.clone(),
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

    /// The agent closed: the editor takes nothing more, a paste still on its way included (the module docs, "A paste
    /// that comes too late"). Whether that paste would have landed is judged before the editor turns read-only, since a
    /// read-only field takes no paste at all. Whatever the answer, the editor's own read is given up for good: a
    /// restarted run can make the editor editable again before the text arrives, and Kit then takes text the user had
    /// walked away from, since it does not remember that the field lost focus meanwhile. Read-only ends Undo in the kept
    /// draft, which is accepted for a closed session.
    ///
    /// A paste an earlier closing has already cut off keeps waiting for its text, and so for its note.
    fn close_editor(&mut self, cx: &mut Context<Self>) {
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
        if let Some(composer) = &self.composer {
            composer.state.set_read_only(true, cx);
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

    /// The surface takes prompts again (a restarted run's snapshot): the editor is back, and a note about what never
    /// reached it is history.
    fn reopen_editor(&mut self, cx: &mut Context<Self>) {
        self.late_paste = false;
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
    /// For a command name Farhelm wrote into the draft whose spelling the escaping changed, text pasted over any part
    /// of it, or holding that spelling, ends that record, as the paste makes the name the user's own: without this,
    /// pasting the name's escaped spelling over it (with arguments, or even unchanged) would leave a draft that still
    /// starts with it, and Enter would send the raw name for text the user pasted (R-3K9DF, R-51AQN). A paste after
    /// the name that does not spell it, such as an argument after Tab, keeps it, and a name the escaping left as it
    /// was keeps its record unless the paste edits it ([`slash::Completed::pasted_over`]). An old prompt's record of a
    /// stretch [`slash::put_back`] could not place hands over to its fallback instead of ending, as an edit's end of
    /// it does ([`Self::follow_slash`]). Ending the record also ends a history walk, as an edit does, and with no chips
    /// left that retires a put-back note, even for a paste that changes no text (R-A70GF). Only text handed back
    /// counts: a paste dropped, or one that finds nothing to paste, inserts nothing and ends nothing. Where the editor's
    /// own paste has to wait for another program's clipboard (Wayland), the record is settled before that text arrives,
    /// since a paste of the very text it replaces raises no change to settle it by later; a paste the editor then drops
    /// because the user moved on meanwhile has still ended it.
    ///
    /// Text that finds the agent closed, or that was on its way as the agent closed, goes nowhere, and the user is told
    /// if the paste would otherwise have landed (the module docs, "A paste that comes too late").
    fn composer_pasted(
        &mut self,
        target: &PasteTarget,
        item: &ClipboardItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let waiting = self.take_waiting_paste(target);
        let text_only = waiting.as_ref().is_some_and(|waiting| waiting.text_only);
        let pasted = match attachments::classify(item) {
            Paste::Attach(_) if text_only => return,
            Paste::Attach(offered) => return self.offer(offered, cx),
            Paste::Nothing => return,
            Paste::Text(pasted) => pasted,
        };
        let cut_off = waiting.as_ref().is_some_and(|waiting| waiting.cut_off);
        if cut_off || self.closed().is_some() {
            if cut_off {
                self.late_paste = true;
                cx.notify();
            }
            return;
        }
        // The change Kit's paste raises reaches `composer_changed` only once this update returns, so the record below
        // is settled before the menu follows the new text. Handing the paste back runs Kit's Paste handler while this
        // view is being updated; that is safe only because the editor's interceptor lets the handed-back Paste through
        // without asking this view again.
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
        let touched = self
            .slash
            .completed
            .as_ref()
            .is_some_and(|completed| completed.pasted_over(target.selection(), &pasted));
        if touched {
            // A fallback's name reads back to itself, so this paste cannot have made it the user's own text; it keeps
            // an old prompt a prompt as long as its first word stands (`slash::Completed::fallback`).
            self.slash.completed = self
                .slash
                .completed
                .take()
                .and_then(slash::Completed::fallback);
            // Kit may drop the paste or leave the text unchanged. Neither delivers an edit callback to
            // finish the walk or redraw a retired notice (R-51AQN, R-6A4K7).
            self.end_history_walk(HistoryExit::Paste, cx);
            cx.notify();
        }
    }

    /// Paste via file upload (its key or the Mac Edit menu item): files and an image upload as a paste's do, and text
    /// is uploaded as a file rather than typed (R-E2PP7). The clipboard is read asynchronously, as the terminal's paste
    /// reads it (R-4YZ96), and each waits for the one before it, ordinary pastes included ([`Self::composer_paste`]).
    fn paste_via_file_upload(&mut self, cx: &mut Context<Self>) {
        if self.retired || self.inert {
            return;
        }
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
                Paste::Text(text) => view.offer(vec![Offered::Text(text)], cx),
                Paste::Attach(offered) => view.offer(offered, cx),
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
        self.chips.push(Chip { id, name, path });
    }

    /// Remove just the chip the user saw, if still there. The upload stays on the host (R-1S9PD).
    fn remove_chip(&mut self, id: usize, cx: &mut Context<Self>) {
        if let Some(index) = self.chips.iter().position(|chip| chip.id == id) {
            self.chips.remove(index);
            // Wire indices count all chips, ordinary uploads included.
            self.recordings.retain_mut(|record| {
                if record.attachment == index {
                    return false;
                }
                if record.attachment > index {
                    record.attachment -= 1;
                }
                true
            });
            self.keep_draft(cx);
            self.retire_put_back_if_emptied(cx);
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
    pub(super) fn transcript_painted(&mut self, pointer: Point<Pixels>, cx: &mut Context<Self>) {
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
        self.links.repainted(pointer, dragging, cx);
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
        let pressed = self.links.dropped();
        let drag = self.selection.take_if(|selection| selection.dragging);
        if pressed || drag.is_some() {
            cx.notify();
        }
    }

    /// A press on row `index` starts a selection there; it selects only once it travels past [`DRAG_SLOP`].
    fn select_start(&mut self, index: usize, event: &MouseDownEvent, cx: &mut Context<Self>) {
        self.selection = Some(Selection {
            anchor: index,
            head: index,
            origin: event.position,
            dragging: true,
            moved: false,
        });
        cx.notify();
    }

    /// The pointer moved over row `index` with the button down: extend the drag to it.
    ///
    /// A pinned heading is drawn next to rows it is far above in the transcript. A drag up to the first row in view
    /// that goes a little too far ends on it, and would take in, and copy, every row in between that is out of view. So
    /// a drag from elsewhere ends at the first readable row there. One that starts on the heading starts at the
    /// heading's own place, rows out of view included, since it could not be selected at all otherwise.
    fn select_over(&mut self, index: usize, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        if event.pressed_button != Some(MouseButton::Left) {
            return;
        }
        let readable = self.tables.shown.readable_from();
        let on_heading = event.position.y < self.scroll.bounds().top() + readable;
        let first = self.geometry.first_below(readable - self.scroll.offset().y);
        let Some(selection) = &mut self.selection else {
            return;
        };
        if !selection.dragging {
            return;
        }
        let index = if on_heading && index != selection.anchor && self.geometry.top(first).is_some()
        {
            first
        } else {
            index
        };
        let travel = event.position - selection.origin;
        let moved = selection.moved
            || f32::from(travel.x).abs() > DRAG_SLOP
            || f32::from(travel.y).abs() > DRAG_SLOP;
        if moved != selection.moved || index != selection.head {
            if moved {
                self.links.dropped();
            }
            selection.moved = moved;
            selection.head = index;
            cx.notify();
        }
    }

    /// The button came up: a drag keeps its rows selected and copies them (R-D132T); a click selects nothing.
    fn select_end(&mut self, cx: &mut Context<Self>) {
        let Some(selection) = &mut self.selection else {
            return;
        };
        if !std::mem::replace(&mut selection.dragging, false) {
            return;
        }
        if selection.moved {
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
            .filter(|selection| selection.moved)
            .map(|selection| selection.rows())
    }

    /// Copy the selected rows as they read on screen (see "Selection and copy" in the module docs) through the tracked
    /// clipboard write (R-1JGRX).
    fn copy_selection(&mut self, cx: &mut Context<Self>) {
        // Rows changed since the last frame drop a selection they invalidate, so the rows are brought up to date before
        // the selection is read.
        self.refresh_rows();
        let Some(selected) = self.selected_rows() else {
            return;
        };
        let Some(cache) = &self.cache else {
            return;
        };
        let text = cache
            .rows
            .iter()
            .zip(&cache.sentences)
            .enumerate()
            .filter(|(index, _)| selected.contains(index))
            .map(|(_, (row, sentence))| {
                let mut line = sentence.shown_text();
                if let Some(stat) = &row.stat {
                    line.push_str("  ");
                    line.push_str(stat);
                }
                if let Some(text) = row.timing.and_then(|time| self.time_shown(time)) {
                    line.push_str("  ");
                    line.push_str(&text);
                }
                line
            })
            .collect::<Vec<_>>()
            .join("\n");
        write_clipboard(ClipboardItem::new_string(text), cx);
    }

    /// Lay the transcript's rows out again if the model changed since they were (see "The row cache" in the module
    /// docs). A selection survives only while its rows are what they were and still have the same indices. Any change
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
        if let (Some(selection), Some(old)) = (self.selection, &self.cache) {
            let (first, last) = selection.rows().into_inner();
            let unmoved = old.rows.len().min(rows.len()) > last
                && old.rows[first..=last] == rows[first..=last]
                && old.rows[..first]
                    .iter()
                    .zip(&rows)
                    .all(|(before, after)| before == after || only_reworded(before, after));
            if !unmoved {
                self.selection = None;
            }
        }
        let (old_rows, old_sentences) =
            self.cache.take().map_or((Vec::new(), Vec::new()), |cache| {
                (cache.rows, cache.sentences)
            });
        let clocks = Clocks::new(&rows, self.drawn_at, self.is_live());
        let unchanged = self.geometry.follow(&old_rows, &rows, &clocks);
        let mut old_sentences = old_sentences.into_iter().map(Some).collect::<Vec<_>>();
        let sentences = rows
            .iter()
            .enumerate()
            .map(|(index, row)| {
                let same = index < unchanged || {
                    tally::count(Stage::RowsCompared, 1);
                    old_rows.get(index) == Some(row)
                };
                let kept = same
                    .then(|| old_sentences.get_mut(index).and_then(Option::take))
                    .flatten();
                kept.unwrap_or_else(|| {
                    tally::count(Stage::SentencesMade, 1);
                    row_sentence(index, row)
                })
            })
            .collect();
        self.cache = Some(RowCache {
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

    /// Focus landed on the view's own handle: hand it on, through the coordinator, which leaves it where it is while a
    /// dialog holds focus. To the editor while one is drawn, or to the form in use in its place; once the agent takes no
    /// more prompts, to the transcript's scroll stop, so the scroll keys read the transcript at once (the draft's chips,
    /// drawn beside the closed line, are Tab stops after it, [`Self::closed_chips`]). An inert surface keeps none.
    fn forward_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Focus must never go to an element that is not drawn (R-8GH0R): an inert surface draws neither the editor nor
        // the stop, and a closed one no editor (`composer`).
        if self.inert {
            return;
        }
        if self.dock_engaged() {
            self.focus_dock(window, cx);
            return;
        }
        let target = if self.closed().is_some() {
            Some(self.transcript_stop.clone())
        } else {
            self.composer
                .as_ref()
                .map(|composer| composer.state.focus_handle(cx))
        };
        if let Some(target) = target {
            focus::focus_control(&target, &focus::Mark::take(cx), window, cx);
        }
    }

    /// What the surface takes from the pushed state: the frame's color, whether the agent is experimental, the agent
    /// the slash-command menu names, the text size, and the tunnel reads that are due (as the terminal's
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
        let agent = agent_origin(&self.target.session, cx);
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

/// The agent of session `session` as the slash-command menu marks and names the commands it advertises, from the
/// pushed row's launch through [`crate::harness`] (R-48XTJ); a row not listed yet claims no harness.
fn agent_origin(session: &str, cx: &App) -> slash::AgentOrigin {
    let store = session::current_store(cx);
    let row = store
        .as_ref()
        .and_then(|store| store.read(cx).collections().get::<SessionRow>(session));
    slash::AgentOrigin::of(row.map(|row| &row.info.launch))
}

/// Live elapsed time compares clocks on two machines. A host ahead of the viewer reads `0:00` until
/// the viewer catches up. A missing start or a viewer clock at or before the epoch gives no reading.
/// A finished span has both endpoints on the host, so this skew allowance doesn't apply to it.
pub(crate) fn elapsed(started_at_ms: u64, now: SystemTime) -> Option<String> {
    elapsed_duration(started_at_ms, now).map(crate::components::elapsed_clock)
}

/// The span behind [`elapsed`], with its rules for clocks that disagree or say nothing. The pinned activity line spells
/// the same span its own way ([`pinned_elapsed`]) and compares it with a threshold.
fn elapsed_duration(started_at_ms: u64, now: SystemTime) -> Option<Duration> {
    let now = now.duration_since(UNIX_EPOCH).ok()?;
    if started_at_ms == 0 || now.is_zero() {
        return None;
    }
    Some(now.saturating_sub(Duration::from_millis(started_at_ms)))
}

/// A live time as the pinned activity line spells it, in whole seconds rounded down: `59s`, `1m 5s`, `1h 0m 5s`,
/// `25h 0m 0s` (R-3WY57). Nothing is padded and the smaller units stay, so a reading never loses its seconds.
///
/// This is for that one line. Drawers and approval waits keep [`crate::components::elapsed_clock`], and settled work
/// keeps its padded compact spans.
fn pinned_elapsed(span: Duration) -> String {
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
fn stat_label(row: &Row, stat: &str) -> gpui::Stateful<gpui::Div> {
    div()
        .id(row_id("direct-agent-stat", row))
        .role(Role::Label)
        .aria_label(stat.to_owned())
        .child(stat.to_owned())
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
    let id = row_id(ROW_ID, row);
    let RowText::Cells { cells, links } = &row.text else {
        return RowSentence::one(sentence(ElementId::Name(id), index, row));
    };
    let open = row.line.as_ref().is_some_and(|(_, open)| *open);
    let heading = row.block == Block::TableHead;
    let limit = (row.line.is_some() && !open).then_some(WRAPPING);
    let mut texts = Vec::with_capacity(cells.len());
    let mut targets = Vec::new();
    let mut at = 0;
    for (column, spans) in cells.iter().enumerate() {
        let cell = HostSentence::new(ElementId::Name(format!("{id}-{column}").into()));
        let (cell, parts) = markdown_sentence(cell, spans, heading, open);
        let place = links::InCell { at, links: *links };
        let (cell, found) = links::linked(cell, index, Some(place), Some(&parts), limit, false);
        at += cell.shown_text().len() + 1;
        texts.push((cell, found.len()));
        targets.extend(found);
    }
    RowSentence { texts, targets }
}

/// How long a path may be, in characters, before a row that wraps shortens it. Most repository paths stay whole. It
/// doesn't depend on the pane's width, so resizing leaves copied text alone.
const WRAPPING: usize = 38;

/// A row's sentence, `id` its element id, with its links as transcript row `index`'s: the app's prefix and suffix
/// around the row's host text, a markdown row's spans each with its emphasis (a heading's text all strong), and every
/// host value escaped by the host-text element. What the row draws and what a copy of it holds
/// ([`HostSentence::shown_text`]) are both the sentence.
///
/// Names include full paths and expanded destinations even when the drawn and copied line only shows labels.
/// In either form, contiguous Markdown runs share escaping and link recognition across style boundaries.
fn sentence(id: ElementId, index: usize, row: &Row) -> (HostSentence, Vec<LinkTarget>) {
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
            let heading = row.block == Block::Heading;
            let (drawn, parts) = markdown_sentence(sentence, spans, heading, open);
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
        markdown.as_deref(),
        limit,
        attachment,
    )
}

/// [`markdown_line`], and the name of a closed line that hides a destination. Assistive technology gets the whole
/// address either way.
fn markdown_sentence(
    mut sentence: HostSentence,
    spans: &[Span],
    heading: bool,
    open: bool,
) -> (HostSentence, Vec<links::MarkdownPart<'_>>) {
    if !open && super::transcript::hides_target(spans) {
        let (expanded, _) = markdown_line(sentence.clone(), spans, heading, true);
        sentence = sentence.named_by_expansion(&expanded);
    }
    markdown_line(sentence, spans, heading, open)
}

/// Only app punctuation separates host values. In an open line each prose part ends with a
/// label and the next part is its complete destination, so even RTL text stays within the
/// parentheses. Keep one style entry per span for the hit regions in `links::linked`.
fn markdown_line(
    mut sentence: HostSentence,
    spans: &[Span],
    heading: bool,
    open: bool,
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
        if open && let Some(target) = &span.target {
            parts.push(links::MarkdownPart::Prose(&spans[first..=i]));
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
        parts.push(links::MarkdownPart::Prose(&spans[first..]));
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
/// hides it while the request takes no answer (`DirectAgentView::ask_bar`). With a draft (text or a completed
/// attachment, `DirectAgentView::has_draft`), only Alt with a digit answers.
fn ask_hint(options: &[PermissionOption], draft: bool) -> String {
    let count = options.len().min(9);
    let digits = match count {
        0 => None,
        1 => Some("1".to_owned()),
        n => Some(format!("1–{n}")),
    };
    if draft {
        return digits.map_or_else(String::new, |digits| {
            format!("{} answers while you type", alt_digit(digits))
        });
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
        parts.push(format!("{digits}, or ↑↓ then Enter"));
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
    /// disables every link on the row, even if the link itself fits. `stat` is the text to
    /// measure and the element that draws it, which the caller names for assistive technology
    /// where the row's own name leaves it out ([`stat_label`]). A stat that ends with how the call went
    /// takes more than its usual share when those words need it, as they do beside a long duration
    /// in a narrow pane (R-F20D9).
    fn folded_title(
        &self,
        sentence: HostSentence,
        color: Hsla,
        stat: Option<(String, gpui::Stateful<gpui::Div>)>,
        probe: Option<TextProbe>,
        underline: Option<usize>,
    ) -> AnyElement {
        let metrics = self.metrics;
        let secondary = self.secondary_size();
        canvas(
            move |bounds, window, cx| {
                let measure = |text: String| {
                    terminal_width(window, text.into(), secondary, gpui::FontWeight::NORMAL)
                };
                let wanted = stat
                    .as_ref()
                    .map_or(px(0.), |(text, _)| measure(text.clone()));
                // The cut comes from the start, so what must survive it is an ellipsis and the
                // words after the count. The title gives up the difference, but enlarged text
                // must not squeeze it out of the row.
                let status = stat
                    .as_ref()
                    .and_then(|(text, _)| text.rsplit_once(" · "))
                    .map_or(px(0.), |(_, status)| measure(format!("… {status}")));
                let gap = if stat.is_some() {
                    metrics.char_width()
                } else {
                    px(0.)
                };
                let share = |part: f32| (bounds.size.width * part).floor();
                let width = wanted.min(share(0.45).max(status.min(share(0.6))));
                let title = (bounds.size.width - gap - width).max(px(0.));
                let sentence = if width < wanted {
                    sentence
                } else {
                    probed(sentence, probe).underline_link(underline)
                };
                let mut line = div()
                    .flex()
                    .size_full()
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .font_family(TERMINAL_FONT)
                    .text_color(color)
                    .text_size(metrics.font_size())
                    .line_height(metrics.line_height())
                    .child(div().flex_none().w(title).child(sentence.folded_title(
                        title,
                        metrics.font_size(),
                        window,
                    )))
                    .when_some(stat, |line, (_, label)| {
                        line.child(
                            label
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
        self.transcript.toggle(&drawer.key, drawer.open);
        if matches!(drawer.key, super::transcript::FoldKey::WorkGroup(_))
            && self.transcript.inspecting()
        {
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

    /// One transcript row: the gutter mark, the row's sentence ([`sentence`]), and its stat and time right-aligned, on
    /// the selection's tint when selected and a faint well inside a code block, with the row's links as drawn. A press
    /// starts a row selection; a drawer's head folds or opens its drawer on a click, but not at the end of a drag and
    /// not on a link, which the click belongs to. The pointer over a link follows it ([`links`]).
    ///
    /// The row's sentence and link targets are from the cache ([`DirectAgentView::refresh_rows`]). A drawer's head has
    /// hover help saying what a click does (R-4J7VJ).
    fn row(
        &self,
        index: usize,
        row: &Row,
        RowSentence { texts, targets }: &RowSentence,
        timing: Option<(Pixels, AnyElement)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (AnyElement, Option<RowLinks>) {
        tally::count(Stage::RowsBuilt, 1);
        let (sentence, _) = &texts[0];
        // Only a link asks where the pointer is in the text.
        let probe = (!targets.is_empty()).then(TextProbe::default);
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
                title_sentence,
                color,
                row.stat
                    .as_ref()
                    .map(|stat| (stat.clone(), stat_label(row, stat))),
                probe.clone(),
                underline,
            )
        } else {
            probed(title_sentence, probe.clone())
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
        let element = if let Some((control, name)) = disclosure.cloned().zip(name) {
            self.line_control(index, row, control, name, line, window, cx)
        } else {
            match row.drawer.clone() {
                Some(drawer) => {
                    let help: SharedString = match &drawer.key {
                        super::transcript::FoldKey::Full(_) if drawer.open => format!(
                            "Show only the first {} lines",
                            super::transcript::DRAWER_LINES
                        )
                        .into(),
                        super::transcript::FoldKey::Full(_) => "Show every line".into(),
                        super::transcript::FoldKey::Group(_) => {
                            "Show or hide individual tool calls".into()
                        }
                        super::transcript::FoldKey::WorkGroup(_) => WORK_HELP.into(),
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
        let selected = self
            .selected_rows()
            .is_some_and(|selected| selected.contains(&index));
        // What open work holds hangs off its heading by a thin line that goes on through the gaps between its rows.
        // One cell is all it takes, because a narrow pane has few to spare.
        let step = self.metrics.char_width();
        div()
            .id(row_id(SELECTION_ID, row))
            .debug_selector(move || format!("{SELECTION_ID}-{index}"))
            .pt(gap)
            .when(row.nested, |line| {
                line.relative().pl(step).child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(px(PANE_PADDING) + (step / 2.).floor())
                        .w(px(1.))
                        .bg(tone_color(Tone::Dim).opacity(0.55)),
                )
            })
            .when(selected, |line| {
                line.bg(theme::color(theme::TERMINAL.ansi[4]).opacity(0.35))
            })
            .when(self.links.points_at(index, cx), |line| {
                line.cursor_pointer()
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |view, event: &MouseDownEvent, window, cx| {
                    // The last frame drawn before the scrim can still take a press. An inert surface starts no
                    // selection and no link press from it, so neither comes back after `set_inert` ended them.
                    if view.inert || !view.links.is_drawn() {
                        return;
                    }
                    view.select_start(index, event, cx);
                    view.links.pressed(index, event.position, window, cx);
                }),
            )
            .on_mouse_move(cx.listener(move |view, event: &MouseMoveEvent, _, cx| {
                // Likewise a move dispatched to that frame gives an inert surface no hover and no drag back.
                if view.inert {
                    return;
                }
                view.select_over(index, event, cx);
                view.links.moved_over_row(index, event.position, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(move |view, event: &MouseUpEvent, window, cx| {
                    view.links
                        .released(index, event.position, event.modifiers, window, cx)
                }),
            )
            .child(line)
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
                    if view.inert || !view.links.is_drawn() || view.selected_rows().is_some() {
                        return;
                    }
                    if let gpui::ClickEvent::Mouse(click) = event
                        && (view.links.disturbed()
                            || !view.links.toggles_line(index, click.down.position, open))
                    {
                        return;
                    }
                    if view.links.toggles_line(index, event.position(), open) {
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
    /// if the table is wider than the pane. Such a table is a Tab stop too. Left and Right pan it there and every other
    /// scroll key scrolls the transcript (R-2ZY9Q).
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
        if self.inert || !grid.overflows() {
            return stop.into_any_element();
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
        focus::stop_after_contents(stop, &grid.stop).into_any_element()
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
                                tools.child(
                                    Button::new(
                                        format!("{id}-copy"),
                                        "Copy table",
                                        HoverHelp::tooltip(
                                            "Copy every row, with tabs between the columns",
                                        ),
                                        Role::Button,
                                    )
                                    .tier(Tier::Ghost)
                                    .on_dark(true)
                                    .compact()
                                    .focus(&grid.copy)
                                    .on_click(cx.listener(
                                        move |view, _: &gpui::ClickEvent, _, cx| {
                                            view.copy_table(table, cx)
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
        let RowSentence { texts, targets } = &cache.sentences[index];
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
            let probe = (*count > 0).then(TextProbe::default);
            linked.extend(probe.clone().map(|probe| (probe, *count)));
            let own = underline.filter(|link| link < count);
            underline = underline.and_then(|link| link.checked_sub(*count));
            let value = text.accessible_name();
            let name = match titles.get(column) {
                Some(title) if in_grid && !heading => HostSentence::name_in_column(title, &value),
                _ => value,
            };
            let text = probed(text.clone().named_by_parent(), probe).underline_link(own);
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
        let mut arrow = |side: &str, glyph: &'static str, more: bool, help: &'static str| {
            let arrow = div()
                .id(ElementId::Name(format!("{id}-{side}").into()))
                .flex_none()
                .w(cell * 2.)
                .text_center()
                .text_color(tone_color(Tone::Dim));
            let arrow = if more {
                arrow.role(Role::Label).aria_label(help).child(glyph)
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
        let left = arrow("left", "←", grid.pan >= px(1.), "More columns to the left");
        let right = arrow(
            "right",
            "→",
            grid.most() - grid.pan >= px(1.),
            "More columns to the right",
        );
        let (view, table) = (cx.weak_entity(), grid.id);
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
    fn copy_table(&mut self, id: TableId, cx: &mut Context<Self>) {
        // As a row's press does, a click on the last frame's button does nothing once the surface is inert or hidden.
        if self.inert || !self.links.is_drawn() {
            return;
        }
        self.refresh_rows();
        let Some(cache) = &self.cache else {
            return;
        };
        let Some(table) = cache.tables.iter().find(|table| table.id == id) else {
            return;
        };
        let rows: Vec<String> = cache.sentences[table.rows.clone()]
            .iter()
            .map(RowSentence::shown_text)
            .collect();
        write_clipboard(ClipboardItem::new_string(rows.join("\n")), cx);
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
    /// An idle agent that takes prompts gets no line, not even an empty one. The prompt's lit elbow says so, and the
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
    fn activity_line(&self, activity: ActivityLine, cx: &mut Context<Self>) -> AnyElement {
        let label = |name: SharedString| {
            div()
                .id(ACTIVITY_LINE_ID)
                .debug_selector(|| ACTIVITY_LINE_ID.into())
                .role(Role::Label)
                .aria_label(name)
        };
        if activity.idle() {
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
        let line = match self.dock_controls(cx) {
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
    /// request, the running turn, `Sending`, a change the agent hasn't answered, and `Ready` before and between turns,
    /// which is not drawn. Only a running turn with nothing to answer, `Sending` and `Stopping` move, so motion always
    /// means that the agent is busy or about to be.
    ///
    /// A stop the user asked for comes ahead of all of that work, `Starting…` included, since a request or a long
    /// command could otherwise hide that the agent isn't stopping and what ends it (R-ATSYP). Only an unanswered change
    /// that the next Escape would reach comes before it ([`DirectAgentView::stop_reaches_unanswered`]).
    ///
    /// A permission request or a form can wait with no turn open (R-S4ME6), so neither needs one to show here. Any
    /// other operation does. The harness can announce a call before it starts executing. Use the drawer's action word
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
        if turn.is_none() && self.transcript.ask().is_none() && !self.question_waits() {
            return if self.prompt_on_its_way() {
                ActivityLine {
                    moves: true,
                    ..ActivityLine::state(ACTIVITY_SENDING, Tone::Prompt)
                }
            } else if let Some(line) = self.unanswered_line() {
                line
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
        let question = self.transcript.ask().is_none() && self.question_waits();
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
            Operation::Working => None,
        };
        let waiting = status != ActivityStatus::Working;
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

    /// When the user first asked to stop what the agent is doing, or is about to do, at this frame: the open turn, or a
    /// prompt whose turn hasn't started. A prompt that will only wait in the queue is no work to stop.
    fn stop_asked(&self) -> Option<Instant> {
        let open = self.transcript.turn().map(|turn| turn.turn);
        if let Some((turn, at)) = self.stopping
            && Some(turn) == open
        {
            return Some(at);
        }
        if let Some((id, at)) = &self.stopped_prompt {
            let echoed = self.turn_pending == Some(Starting::Prompt(id.clone()));
            let idle = open.is_none()
                && self.transcript.ask().is_none()
                && !self.question_waits()
                && self.transcript.held().is_empty();
            let coming = echoed
                || self.in_flight.iter().any(|ours| {
                    ours.id == *id && !ours.stale && !ours.warned && (!ours.queued || idle)
                });
            if coming {
                return Some(*at);
            }
        }
        self.cancel_on_start
    }

    /// How long ago `at` was at this frame.
    fn drawn_since(&self, at: Instant) -> Duration {
        self.drawn_instant
            .map_or(Duration::ZERO, |now| now.saturating_duration_since(at))
    }

    /// The activity line once the user has asked for a stop, until it takes effect. Only the open turn that was asked
    /// to stop can be said to still run. Before a turn starts there is nothing yet that a Restart would have to end,
    /// and beside a turn that takes prompts as it runs, a stop can have named just the newer prompt.
    fn stop_line(&self) -> Option<ActivityLine> {
        let asked = self.stop_asked()?;
        let turn = self.transcript.turn();
        let named = self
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
    /// change the agent hasn't answered. The line then names that change: the prompt's refusal can have been lost, and
    /// `Stopping` would hide what is really in the way until the next reattach (R-A70GF).
    fn stop_reaches_unanswered(&self) -> bool {
        self.transcript.turn().is_none()
            && self.transcript.ask().is_none()
            && !self.question_waits()
            && self.cancel_on_start.is_none()
            && self.stopped_prompt.as_ref().is_some_and(|(id, _)| {
                self.in_flight
                    .iter()
                    .any(|ours| ours.id == *id && !ours.stale)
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
            PendingKind::Clear { can_give_up: true } => ActivityStatus::Opening(None),
            PendingKind::Clear { can_give_up: false } => {
                let named =
                    unanswered.pressed || self.drawn_since(unanswered.since) >= STOP_OVERDUE_AFTER;
                ActivityStatus::Opening(named.then_some(self.exit))
            }
        })
    }

    /// Whether the activity line has yet to show or to change for a stop or an unanswered change, with nothing else to
    /// draw the frame that does. A turn whose time is unknown shows no count that would.
    fn line_waits_on_the_clock(&self) -> bool {
        let stop = self
            .stop_asked()
            .is_some_and(|at| self.drawn_since(at) < STOP_OVERDUE_AFTER);
        let unanswered = self.unanswered.as_ref().is_some_and(|unanswered| {
            let limit = match unanswered.change.kind {
                PendingKind::Clear { can_give_up: false } => STOP_OVERDUE_AFTER,
                PendingKind::Clear { can_give_up: true } | PendingKind::Settings => {
                    UNANSWERED_AFTER
                }
            };
            self.drawn_since(unanswered.since) < limit
        });
        self.is_live() && (stop || unanswered)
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

    /// A row's time as this frame shows it, on screen and on the clipboard alike.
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

    /// Pin the oldest waiting request above the editor (R-N40W8), showing the action exactly as the request carries
    /// it: its title, paths and body, never the call's drawer, whose copy may be cut, trimmed away or describe the
    /// call before the request changed it (R-2G0T3). Its title alone can wrap past the bottom of the pane. Scroll it
    /// together with the whole action, keeping the answers and their keys in reach.
    ///
    /// A new connection or changed request needs a fresh drawing and guard from presentation. Keep the pick
    /// across a reconnect only for the same request. Ordinary redraws keep both pick and guard (R-N40W8, R-K1HWE).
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
    /// The buttons are busy and the line of keys is hidden while [`Self::ask_ready`] refuses, so a bar that would ignore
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
        let Some(ask) = self.transcript.ask().cloned() else {
            self.rendered_ask = None;
            return None;
        };
        let same_request = self
            .rendered_ask
            .as_ref()
            .filter(|rendered| rendered.request.same_ask_content(&ask));
        if same_request.is_none_or(|rendered| rendered.connection != self.connection) {
            let pick = same_request.map_or(0, |rendered| rendered.pick);
            self.rendered_ask = Some(RenderedAsk {
                connection: self.connection,
                request: ask.clone(),
                drawing: self.next_ask_drawing,
                details: ScrollHandle::new(),
                options: ScrollHandle::new(),
                pressed: None,
                visible: Rc::new(RefCell::new(
                    ask.options.iter().map(|_| ActionFrame::default()).collect(),
                )),
                guard: AnswerGuard::default(),
                drafted: false,
                pick,
            });
            self.next_ask_drawing += 1;
        }
        // Text or a chip in the editor turns the plain keys into typing, so the hints and the keys beside the
        // options name Alt with a digit and no option stands out as Enter's pick.
        let draft = self.has_draft(cx);
        if let Some(rendered) = &mut self.rendered_ask
            && std::mem::replace(&mut rendered.drafted, draft)
            && !draft
        {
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
        let (pick, drawing) = (rendered.pick, rendered.drawing);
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
        let request = {
            // A keyboard user must be able to inspect the whole call before deciding (R-A06TZ, R-N40W8).
            let region = div()
                .id(ASK_DETAILS_ID)
                .debug_selector(|| ASK_DETAILS_ID.into())
                .flex()
                .flex_col()
                // Give up details before scrolling answers. Flex distributes the deficit in proportion to
                // scaled shrink factors. Keep the answers' share below a layout pixel until details hit
                // their floor. One line still leaves the entire action reachable at the largest text size.
                .flex_shrink(1_000_000.)
                .min_h(self.metrics.line_height())
                .max_h(self.metrics.line_height() * ASK_DETAIL_LINES)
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
        let mut occurrences = HashMap::new();
        let options = ask.options.iter().enumerate().map(|(index, option)| {
            // The key that answers with this option now: its digit with no draft, Alt with it past one. Only the digits
            // 1 to 9 answer (`ask_key`), so an option past the ninth gets no hint rather than a `10` no key types, as
            // the bar's line of keys stops at 9 too (`ask_hint`, R-N40W8, R-K1HWE).
            let key = (index < 9).then(|| {
                if draft {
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
            let width = compact_width(window, label.clone())
                + px(18.)
                + key.as_ref().map_or(px(0.), |key| {
                    compact_width(window, key.clone().into()) + px(6.)
                });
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
            let primary = index == pick && !draft;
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
            .when_some(blocked_name, Button::accessible_name)
            // The key hint is drawn beside the label and is no part of the button's name.
            .on_dark(true)
            .content(
                div()
                    .flex()
                    .flex_row()
                    .min_w_0()
                    .gap(px(6.))
                    .children(key.map(|key| {
                        div()
                            .flex_none()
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
        let hint = ask_hint(&ask.options, draft);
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
                .gap(px(4.))
                .px(px(PANE_PADDING))
                // The three pane rules share the ask bar's old padding budget at the minimum window.
                .py(px(2.))
                .when(self.clear_refusal.is_some(), |bar| bar.py(px(0.)))
                .border_t_1()
                .border_color(warning)
                .child(request)
                .child(focus::scroll_region(
                    scroll_from_controls(list, scroll),
                    scroll,
                ))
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
                        .child(div().when(busy, |keys| keys.invisible()).child(hint))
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
            let events = state.subscribe(window, cx, |view: &mut Self, event, window, cx| {
                match event {
                    // A held Enter repeats; only a fresh press sends or answers a waiting request (R-9K1CK,
                    // R-K1HWE).
                    TextInputEvent::Submitted { held: false } => view.submit(window, cx),
                    TextInputEvent::Changed => view.composer_changed(window, cx),
                    _ => {}
                }
            });
            // A view made again for the session opens on the draft the last one kept, with the agent command Tab
            // completed in it still the user's pick (R-51AQN).
            if let Some(draft) = drafts::prompt(&self.target.session, cx) {
                self.slash.completed = draft
                    .completed
                    .filter(|completed| completed.intact(&draft.text));
                // The old view's menu pick, open or already lost: this view's menu is closed and nobody dismissed the
                // old one, so it is a pick that closure lost (R-51AQN).
                self.slash.lost = draft.pick.map(|row| slash::LostPick {
                    row,
                    draft: draft.text.clone(),
                });
                state.set_text(draft.text, window, cx);
                self.recordings = draft.recordings;
                for (name, path) in draft.attachments {
                    self.add_chip(name, path);
                }
            }
            // The first draw can come after the agent closed (`close_editor`).
            state.set_read_only(self.closed().is_some(), cx);
            self.composer = Some(Composer {
                state,
                max_rows: TextInputState::COMPOSER_MAX_ROWS,
                room_for_menu: true,
                room_for_padding: false,
                _events: events,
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
        // No editor is drawn while the surface is inert or the agent takes no prompts, so nothing is put back into it
        // then: an inert surface keeps the prompt for its next draw, and a closed one drops it (`drop_unsendable`). One
        // that comes back while a form is in use waits for the editor too.
        if self.inert || self.closed().is_some() || self.dock_engaged() {
            return None;
        }
        let state = self.composer.as_ref()?.state.clone();
        if let Some(restore) = self.restore.take() {
            self.put_back(restore, &state, window, cx);
        }
        if std::mem::take(&mut self.clear_back) {
            self.put_clear_back(&state, window, cx);
        }
        let composer = self.composer.as_ref()?;
        // Under a form that opened by itself the editor takes no room but goes on taking what is typed, so that a
        // prompt begun as the form came up loses nothing (`question_dock`).
        let hidden = self.dock_open();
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
            HoverHelp::tooltip("Enter sends, Shift+Enter adds a new line"),
        )
        .monospace()
        .line_text_size(self.metrics.font_size())
        .ink(tone_color(Tone::Plain))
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
        let input = if hidden {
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

    /// Keep the draft and transcript in place during approvals whenever the fixed controls fit.
    fn use_padding(&self) -> bool {
        self.transcript.ask().is_none()
            || self.composer.as_ref().is_some_and(|c| c.room_for_padding)
    }

    /// Fit a long draft to the whole pane less any voice status. Basing the cap on the remaining transcript
    /// height would make it depend on the editor's own height. Changing it when a warning arrives could grow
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
        if self.pane_width != width {
            self.pane_width = width;
            let padded = self.use_padding();
            let fit = self
                .prompt_strip(window, cx)
                .fit(width, self.metrics, padded, window);
            if fit != self.strip_fit {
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
        // Without a request, budget 274 px for eight 17 px warning lines (see `ASK_CONTROLS`), three chip rows
        // (85 px) and the slot the upload strip and the menu share (44 px, `STRIP_ROOM`). Allow two terminal lines for
        // the activity line, plus at least one for the request's scrolling text when it is up. Those three and one for
        // the draft must fit with the strip before keeping the extra padding.
        let roomy = height >= px(ASK_CONTROLS + TURN_PADDING) + strip + line * 4.;
        if composer.room_for_padding != roomy {
            composer.room_for_padding = roomy;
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
        if composer.max_rows != max_rows {
            composer.max_rows = max_rows;
            composer.state.set_composer_max_rows(max_rows, cx);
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
    fn chip_list(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.chips.is_empty() {
            return None;
        }
        let scroll = scroll_handle(format!("{CHIPS_ID}-scroll"), window, cx);
        // Measure the escaped spelling at the compact button's text size (R-44AXK). The chip's width
        // includes both 8 px pads, the borders, the gap and the ×, which stays outside the ellipsis.
        let measure = |text| compact_width(window, text);
        let controls = px(2. * (8. + 1.) + 4.) + measure("×".into());
        let chips = self.chips.iter().map(|chip| {
            let id = chip.id;
            let label = HostSentence::new(ElementId::named_usize("direct-agent-chip-label", id))
                .host(&chip.name);
            let view = cx.weak_entity();
            let width = measure(label.accessible_name()).min(px(224.));
            let button = Button::new(
                format!("{CHIP_ID}-{id}"),
                HostSentence::new(ElementId::named_usize("direct-agent-chip-name", id))
                    .text("Remove attachment ")
                    .host(&chip.name)
                    .accessible_name(),
                HoverHelp::tooltip("Remove attachment from the next prompt"),
                Role::Button,
            )
            // Leave the × visible even at the pane's 320 px floor, with room for the gutter and button padding.
            .on_dark(true)
            .content(
                div()
                    .flex()
                    .gap(px(4.))
                    .child(
                        div()
                            .flex_none()
                            .w(width)
                            .truncate()
                            .child(label.named_by_parent()),
                    )
                    .child("×"),
            )
            .tier(Tier::Neutral)
            .compact()
            .on_click(move |_, _, cx| {
                let _ = view.update(cx, |view, cx| view.remove_chip(id, cx));
            });
            div().flex_none().w(width + controls).child(button)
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

    /// The current value's name of the first option the agent advertises in `category` (its model, its effort), or
    /// the value's ID when no advertised choice carries it or its name would show as nothing.
    fn current_setting(&self, category: ConfigCategory) -> Option<HostText> {
        let option = self
            .transcript
            .meta()
            .config_options
            .iter()
            .find(|option| option.category == category)?;
        let name = option
            .choices
            .iter()
            .find(|choice| choice.id == option.current)
            .map_or(option.current.as_str(), |choice| {
                shown_name(&choice.name, &option.current)
            });
        Some(HostText::from_host(name))
    }

    /// A reattach can replace every transcript row. Keep the clear's refusal and uncertain send beside the editor,
    /// below the upload strip, each with its own accessible name. The prompt can be arbitrarily long, so cut its
    /// preview at the edge (R-67S0N). The supervisor's own refusal of a clear is a row of the transcript instead, like
    /// its refusal of any input.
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
        [
            self.clear_refusal
                .clone()
                .map(|reason| line().child(HostSentence::new(CLEAR_REFUSAL_ID).text(reason))),
            self.uncertain_before_clear
                .clone()
                .map(|note| line().truncate().child(note)),
        ]
        .into_iter()
        .flatten()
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
                // The row's own name already ends with the status, so it gets no label here.
                Some((status.to_owned(), div().id("status").child(status))),
                None,
                None,
            ))
            .into_any_element()
    }

    /// The rows after the transcript's own: the prompts the supervisor holds, then those on their way.
    /// The warnings (an unsent prompt, a refused submission or command, attachment refusals and the clear's notes)
    /// stay by the editor instead, where scrolling the transcript cannot take them away ([`Self::prompt_warnings`]).
    fn local_rows(&self) -> Vec<AnyElement> {
        let dim = tone_color(Tone::Dim);
        let mut rows = Vec::new();
        for held in self.transcript.held() {
            rows.push(
                self.line(
                    "◌",
                    false,
                    dim,
                    // The supervisor lists a held prompt's attachments by host path alone, so a prompt of
                    // attachments alone is named after its file's last part, as a chip taken back would be.
                    self.waiting_prompt(
                        ElementId::NamedInteger(HELD_ID.into(), held.id),
                        HELD_SUFFIX,
                        &held.text,
                        &held.attachments,
                        &held.recordings,
                        held.attachments
                            .iter()
                            .map(|path| HostText::from_host(chip_name(path))),
                    ),
                    None,
                )
                .into_any_element(),
            );
        }
        for in_flight in &self.in_flight {
            rows.push(
                self.line(
                    Mark::Prompt.glyph(),
                    false,
                    dim,
                    self.waiting_prompt(
                        ElementId::NamedInteger(SENDING_ID.into(), in_flight.label_id),
                        "  sending…",
                        &in_flight.text,
                        &in_flight.attachments,
                        &in_flight.recordings,
                        in_flight.names.iter().cloned(),
                    ),
                    None,
                )
                .into_any_element(),
            );
        }
        rows
    }

    /// No warning can replace another or scroll away with the transcript (R-1S9PD, R-A70GF): the note about a prompt
    /// that may not have gone, the editor's refusal of a submission or command, an attachment refusal and a paste that
    /// came too late each get a row of their own, in that order above the editor. A quoted prompt or typed value can fill
    /// the pane, so limit those previews to two wrapped lines while keeping the whole line that names the prompt
    /// ([`with_prompt`]) in the sentence's escaped accessible name. What a note says beside the quote comes before it, so
    /// a long quote can't push it past the cut ([`before_quote`]). The attachment count always gets its full row.
    fn prompt_warnings(&self) -> Vec<AnyElement> {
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
            .line_height(px(17.))
            .px(px(PANE_PADDING))
        };
        let mut rows = Vec::new();
        let closed = self.closed().is_some();
        if let Some(unsent) = &self.unsent {
            let sentence = HostSentence::new(NOTE_ID);
            let sentence = match unsent {
                Unsent::Restored { why, more } => {
                    let sentence = sentence.text(match why {
                        HandedBack::Retracted => RETRACTED_TEXT,
                        HandedBack::Refused => REFUSED_TEXT,
                        HandedBack::CutOff => UNSENT_TEXT,
                    });
                    if more.count == 0 {
                        sentence
                    } else {
                        sentence.text(more_unsent_text(*why, *more, closed))
                    }
                }
                Unsent::Others(more) => sentence.text(others_unsent_text(*more, closed)),
                Unsent::Named { why, prompt, more } => {
                    let lead = Lead::HandedBack(*why);
                    let words = before_quote(lead, prompt, *more, closed);
                    named_prompt(sentence.text(words), prompt)
                }
                Unsent::Dropped {
                    closed,
                    prompt,
                    others,
                } => named_prompt(sentence.text(closed.unsent(*others)), prompt),
                Unsent::Replaced {
                    waiting,
                    prompt,
                    more,
                    ..
                } => {
                    let lead = Lead::Restarted { waiting: *waiting };
                    let words = before_quote(lead, prompt, *more, closed);
                    named_prompt(sentence.text(words), prompt)
                }
            };
            rows.push(
                warning(NOTE_ROW_ID, sentence)
                    .when(
                        !matches!(unsent, Unsent::Restored { .. } | Unsent::Others(_)),
                        |row| row.line_clamp(2).text_ellipsis(),
                    )
                    .into_any_element(),
            );
        }
        if let Some(refusal) = &self.refusal {
            rows.push(
                warning(REFUSAL_ROW_ID, refusal.sentence())
                    .line_clamp(2)
                    .text_ellipsis()
                    .into_any_element(),
            );
        }
        let attachment_words = match &self.attachment_refusal {
            Some(AttachmentRefusal::Closed) => self
                .closed()
                .map(|reason| SharedString::from(reason.line())),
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

    /// Decide whether to follow the newest rows and count the rows appended since the reader last saw the bottom.
    /// Otherwise return a surviving visible row to anchor the next layout. A snapshot replaces the old positions,
    /// so even a first ready snapshot hiding notices leaves the offset alone (R-Q76YA).
    ///
    /// While the user reads work they opened, finding them at the bottom doesn't start following. They have to go
    /// there.
    ///
    /// While following it scrolls to the bottom on every frame, not only when rows were added: a reply streaming into
    /// its last row grows that row by wrapping, which adds no row, and would otherwise slide below the view.
    fn follow_tail(&mut self, rows: usize) -> Tail {
        // Compared as plain numbers: GPUI orders `Pixels` totally, which puts -0 below +0, and its clamp leaves -0 at
        // the top of a transcript that cannot scroll, so a +0 there would read as a scroll up of nothing.
        //
        // GPUI's wheel handler moves the offset unclamped and clamps it only at the next layout, so an upward wheel
        // over a transcript shorter than the pane leaves a positive offset here though nothing moved. Clamped, it is
        // the top, where the last frame left it.
        let offset = f32::from(self.scroll.offset().y).min(0.);
        let last = f32::from(self.drawn_offset.get());
        let bottom = -f32::from(self.scroll.max_offset().y);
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
        let anchor = self.cache.as_ref().and_then(|cache| {
            let previous = self.transcript.mark_drawn(cache.positions.clone());
            if self.following {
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
        if self.following {
            tally::count(Stage::ScrollsSet, 1);
            self.scroll.scroll_to_bottom();
            self.seen_end = self.appended(rows);
        }
        let new_lines = self.unread(rows);
        // Not following at the bottom means that the user is reading work there.
        let in_sight = !self.following && offset <= bottom && new_lines > 0;
        Tail {
            new_lines: if in_sight { 0 } else { new_lines },
            anchor,
            unsettled: in_sight.then(|| self.appended(rows)),
        }
    }

    /// The rows this frame has to draw, given what of the reader's it holds in place.
    ///
    /// Assistive technology reads what is out of view too, and in GPUI only what is drawn can be read (R-PW8TS,
    /// R-R6TZG). So every row is drawn from the frame on in which some connects, which GPUI draws the window for.
    fn reach(&self, anchor: Option<&ReaderAnchor>, window: &Window) -> Reach {
        let whole = match self.rendering {
            Rendering::InReach => window.driver_enabled(),
            Rendering::Whole => true,
            Rendering::InReachForDriver => false,
        };
        let look = match anchor {
            _ if whole || window.is_a11y_active() => Look::All,
            _ if self.following => Look::End,
            // GPUI takes back a scroll beyond the top.
            Some(anchor) => Look::Row {
                row: anchor.row,
                at: anchor.top + self.scroll.offset().y.min(px(0.)),
            },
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
    /// here, among the rows its trims dropped, or folded away since. The "Earlier transcript not shown" marker is none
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
pub(super) fn with_prompt(
    sentence: HostSentence,
    text: &str,
    mut names: impl ExactSizeIterator<Item = HostText>,
) -> HostSentence {
    if let Some(line) = super::transcript::first_prompt_line(text) {
        return sentence.host(&HostText::from_host(line));
    }
    match names.len() {
        0 => sentence,
        1 => match names.next() {
            Some(name) => sentence.host(&name),
            None => sentence,
        },
        count => sentence.text(format!("{count} attachments")),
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
/// exact names ([`InFlight::names`]). A path with no last part shows whole.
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
        self.hidden = false;
        if self.focus_in.is_none() {
            self.focus_in = Some(cx.on_focus(&self.focus, window, Self::forward_focus));
            self._uploaded = Some(cx.subscribe_in(
                &self.attachments,
                window,
                |view, _, uploaded, window, cx| {
                    view.uploaded(uploaded, window, cx);
                },
            ));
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
        let spins = card && active;
        if spins != self.spinner.is_some() {
            self.spinner = spins.then(|| Spinner::start(window, cx));
        }
        let moves = activity.moves && !self.inert && active;
        if moves != self.dots.is_some() {
            self.dots = moves.then(|| ticker::pulse(window, cx));
        }
        let card = self.recovery.clone().filter(|_| card).map(|recovery| {
            let step = self.spinner.as_ref().map_or(0, |spinner| spinner.step(cx));
            let view = cx.weak_entity();
            chrome::reconnect_card(
                step,
                &recovery,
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
        let mut cadence = (activity.counts() || wait.is_some() || self.line_waits_on_the_clock())
            .then_some(Cadence::Seconds);
        // As `Transcript::counted_rows` counts them.
        let row_count = self
            .cache
            .as_ref()
            .map_or(0, |cache| cache.rows.len() - usize::from(cache.pending));
        let Tail {
            new_lines,
            anchor,
            unsettled,
        } = self.follow_tail(row_count);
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
        let live = self.is_live();
        if let Some(cache) = &mut self.cache {
            let changed = cache.clocks.follow(self.drawn_at, live);
            self.geometry
                .begin(window, self.metrics, &grids, &cache.clocks, &changed);
            cadence = cadence.max(cache.clocks.cadence());
        }
        let reach = self.reach(anchor.as_ref(), window);
        let mut rows: Vec<AnyElement> = Vec::new();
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
        // Under the veil there is no hover to follow or display to place: going inert dropped the hover, and the
        // scrim keeps the pointer from finding another (see `set_inert`). These calls then only close a display and
        // withdraw a file check left from before the veil, which is why they are not skipped while inert.
        self.links.follow_hover(cx);
        let pressing = self.selection.is_some_and(|selection| selection.dragging);
        let disclosure_anchor = self.links.place_disclosure(pressing, window, cx);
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
        if self.conversation_uncovered() {
            let shown = self.stoppable_drawn(naming_unanswered);
            self.escape_frame.capture(shown, self.connection, window);
        } else {
            self.escape_frame.clear();
        }
        self.note_conversation(window, cx);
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
                view.links
                    .capture_press(event.button, event.position, window, cx)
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
                cx.listener(|view, _, _, cx| {
                    view.select_end(cx);
                    view.links.dropped();
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|view, _, _, cx| {
                    view.select_end(cx);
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
            focus::stop_after_contents(transcript, &self.transcript_stop)
        };
        // The pill is a button, so drawn under the veil it would be a Tab stop behind the unavailable card (R-40VYY).
        // The count goes on, and the pill comes back with it when the veil goes.
        let pill = (!self.inert && new_lines > 0).then(|| {
            let view = cx.weak_entity();
            div()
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
                )
        });
        // The calm line where the editor was, once the agent takes no more prompts (R-0HQSX). It is a status, so a screen
        // reader announces why the editor went (R-R6TZG). Its words are the app's own, with nothing from the host in its
        // name to escape.
        let ended = self.closed().map(|closed| {
            div()
                .id(ENDED_ID)
                .debug_selector(|| ENDED_ID.into())
                .role(Role::Status)
                .aria_label(closed.line())
                .flex_none()
                .px(px(PANE_PADDING))
                .py(px(6.))
                .border_t_1()
                .border_color(tone_color(Tone::Dim).opacity(0.3))
                .text_color(tone_color(Tone::Dim))
                .child(closed.line())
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
                    // The rows are made before the pane is laid out, so the tables were given the last frame's width.
                    if has_tables && scroll.bounds().size.width != room {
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
        // A menu that closed with the editor (the surface went inert, its pane was not shown) or on a press outside it
        // was not dismissed: keep the row it showed highlighted, the user's arrow pick or the default, as a pick Enter
        // must not read the draft in place of until the user edits it (R-51AQN). A click on another session or a shell
        // tab presses outside first and leaves on the release, so this draw can be the last one before the view goes.
        // Either way the kept draft follows: a dismissal ends the pick it carried, so a view made again does not take
        // it for one closure lost.
        match self.slash.follow(window, cx) {
            Some(slash::Closed::WithoutDismissal) => {
                let pick = self.shown_pick(cx);
                let draft = self
                    .composer
                    .as_ref()
                    .map(|composer| composer.state.text(cx).to_string())
                    .unwrap_or_default();
                self.slash.lose(pick, draft);
                self.keep_draft(cx);
            }
            Some(slash::Closed::ByEscape) => self.keep_draft(cx),
            None => {}
        }
        // An arrow pick is refused once withdrawn only while no frame that went up has drawn it highlighted
        // (R-51AQN). Settle that here, on every draw, against the frame the user last saw: a draw comes before the
        // callback that admits its own frame as shown, so a frame that showed the pick is still the one compared when
        // the next frame (perhaps one without the row) is drawn. From then on the pick is an ordinary one.
        let text = self
            .composer
            .as_ref()
            .map(|composer| composer.state.text(cx).to_string())
            .unwrap_or_default();
        self.slash.note_seen(&text);
        // A frame that had no room for the menu recorded nothing about it. Note it before this frame draws the menu, so
        // that a click on a menu now back waits until the screen shows it again (R-51AQN).
        self.slash.note_undrawn();
        // The agent advertising again a command Tab completed, named like one of Farhelm's choice queries, makes Enter
        // send it once more while the menu (opened by an edit after the agent withdrew it) lists Farhelm's choices: close
        // the menu as an edit would have kept it closed ([`slash::Completed::keeps_menu_closed`]). No edit comes through
        // `follow_slash` for a change to the agent's rows, so it is noticed here, and the close waits for the window
        // after this draw.
        if self.slash.opened()
            && self.slash.completed.as_ref().is_some_and(|completed| {
                completed.intact(&text)
                    && completed.keeps_menu_closed(&text, self.transcript.meta())
            })
        {
            cx.defer_in(window, |view, window, cx| {
                view.follow_slash(false, window, cx)
            });
        }
        // A resize or a change to the advertised rows can bring the pick back without an edit. Retire
        // the warning as soon as Enter would run that row again: the menu's pick shown again, and a
        // completed agent command advertised again, and a lost pick no longer in conflict (the agent
        // advertising Tab's command again, which Enter then sends).
        //
        // A refused moved default ([`slash::Slash::moved_default`]) holds no pick of the user's, so "nothing
        // highlighted" would retire its note at once, in the frame meant to show it. While its marker stands the note
        // stays, until the live default is the row the user saw again (or no row again, if they saw none) and a frame
        // drawn after the refusal, and shown, drew it so (the menu asks for the draw that sees this once it admits that
        // frame, [`slash::SlashMenu::recorder`]). The marker lives only beside its note: whatever else replaced or
        // cleared the note (a command run, an edit, an arrow) takes it too.
        if self.clear_refusal.as_deref() == Some(PICK_GONE_TEXT) {
            let shown_open = self.slash_shown_open(window, cx);
            let live_default = shown_open
                .as_ref()
                .and_then(|shown| shown.selected().map(slash::row_id));
            // A menu hidden for want of room takes Enter as closed (R-51AQN), reading the draft as typed, so a note
            // asking for a choice in it would be false: the hidden menu ends a moved default's note as a close does.
            let moved_held =
                shown_open.is_some() && self.slash.moved_default_held(&text, live_default.as_ref());
            if !moved_held {
                self.slash.moved_default = None;
            }
            // The user's pick is back only once the live rows list it again and a frame drawn after the refusal and
            // shown has drawn it highlighted: until then `submit` refuses it again (the maintainer's triage decision of
            // 2026-12-12, R-51AQN, R-TS3VJ), and retiring the note on the live rows alone would leave Enter refusing
            // beside no note. The frame that first draws the row back still carries the note; the draw after it goes up
            // drops it, which the menu asks for when it admits that frame ([`slash::SlashMenu::recorder`]).
            let open_pick_back = !moved_held
                && self.slash.highlighted.as_ref().is_none_or(|picked| {
                    shown_open
                        .as_ref()
                        .is_some_and(|shown| shown.selected().is_some())
                        && self.slash.shown_again(&text, Some(picked))
                });
            let completion_back = self.slash.completed.as_ref().is_none_or(|completed| {
                !completed.intact(&text) || completed.run(&text, self.transcript.meta()).is_some()
            });
            let lost_pick_back = !self.lost_pick_conflicts(&text);
            if open_pick_back && completion_back && lost_pick_back {
                self.clear_refusal = None;
            }
        } else {
            self.slash.moved_default = None;
        }
        // The strip goes on the editor. Where a form or nothing at all is in the editor's place, it stands by itself at
        // the bottom of the pane.
        // Prepare the strip first. Only while its help waits or shows does the protected row need to
        // record its bounds. That row prepaints before the strip, including when a form puts it last.
        self.context_clearance = (self.transcript.meta().context.is_some()
            && (self.transcript.ask().is_some() || self.question_waits()))
        .then(Rc::default);
        let settings = self.prompt_strip(window, cx);
        let padded = self.use_padding();
        let fit = settings.fit(self.pane_width, self.metrics, padded, window);
        self.strip_fit.replace(fit, window, cx);
        let has_settings = settings.has_settings();
        let settings = settings.draw(
            &self.strip_fit,
            self.strip_fit.height(padded),
            self.gutter(),
            window,
            cx,
        );
        let (attached, standalone) = if composer.is_some() && !self.dock_open() {
            (Some((settings, has_settings)), None)
        } else {
            let gap = px(if padded {
                prompt_strip::STANDALONE_PADDING
            } else {
                0.
            });
            (None, Some(div().flex_none().py(gap).child(settings)))
        };
        let warnings = self.prompt_warnings();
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
        let kept = (voice.is_none() && !self.inert)
            .then(|| crate::voice::recordings::kept(&self.target.session, cx))
            .flatten();
        // Keep the activity line and the recording inside the slash menu's anchor so the menu can't cover either.
        // Like the draft it stays in full view while the transcript and permission details shrink.
        // A tap can replace the hint with buttons without changing the recording phase.
        let voice_room = match (&voice, &kept) {
            (Some(status), _) => crate::voice::overlay::composer_room(status, asking),
            (None, Some(_)) => crate::voice::overlay::kept_room(asking),
            (None, None) => 0.,
        };
        let prompt_area = div()
            // The same id with and without an editor. A click on an open question form can be what takes the editor
            // away, and GPUI pairs a press with its release by the ids above the control: if one of them came or went
            // in between, the click that took up the form would be lost.
            .id(slash::ANCHOR_ID)
            .flex()
            .flex_col()
            .min_h_0()
            .child(self.activity_line(activity, cx))
            .children(voice.map(|status| {
                crate::voice::overlay::indicator(
                    status,
                    crate::voice::overlay::Placement::AboveComposer {
                        // A listening recording made the view hold the one-second clock above. Lend only
                        // that one: the 30-second age clock would leave the recording's count stale.
                        clock: self
                            .clock
                            .as_ref()
                            .filter(|(period, _)| *period == Cadence::Seconds)
                            .map(|(_, clock)| clock),
                        asking,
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
                    &crate::voice::overlay::Placement::AboveComposer {
                        clock: None,
                        asking,
                    },
                    cx,
                )
                .line_height(px(17.))
            }))
            .children(self.ask_bar(wait, window, cx))
            .children(self.question_dock(window, cx))
            .children(warnings)
            .children(self.clear_notes());
        let prompt_area = if let Some(composer) = composer {
            prompt_area
                .debug_selector(|| slash::ANCHOR_ID.into())
                .relative()
                .child(self.slash.track_anchor(window, cx))
                .child(self.attach_strip(composer, attached, window, cx))
                .into_any_element()
        } else {
            prompt_area
                .children(self.closed_chips(window, cx))
                .into_any_element()
        };
        // The upload strip is a row of its own between the transcript and the prompt area, never an overlay on the
        // transcript as it is on a terminal: there it would cover the newest rows, which scrolling never uncovers, and
        // the last can be why the supervisor refused a prompt or a `/clear` (R-QHC43). It takes room only while it
        // shows, and never more than its slot in the editor's budgets (`STRIP_ROOM`); a reader following the newest
        // rows keeps them in view as it comes and goes (R-Q76YA). Past its slot it scrolls, so it is a scroll stop
        // (R-7Q1B1), drawn after the transcript's and before the prompt area's; an inert surface draws no stop
        // (R-40VYY), so under the veil it is the same status without one.
        let strip = self
            .attachments
            .read(cx)
            .strip_in_flow(px(STRIP_ROOM), !self.inert);
        let view = cx.weak_entity();
        // Fit the editor and the set's hidden tabs after the frame. Kit's notify must land outside
        // layout (R-6A4K7).
        let measure = canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                let scale = window.scale_factor();
                window.defer(cx, move |window, cx| {
                    let measured = view
                        .update(cx, |view, cx| {
                            let height = bounds.size.height - px(voice_room);
                            view.fit_composer(bounds.size.width, height, window, cx);
                            view.measured.clone()
                        })
                        .ok()
                        .flatten();
                    if let Some(measured) = measured {
                        measured(bounds, scale, cx);
                    }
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
                    // Plain Tab completes the open slash-command menu's highlighted row instead of moving focus
                    // (R-Y35VV's exception for the menu). Caught on its way down, before the root's focus step;
                    // Shift+Tab is another action and goes on untouched, so the transcript stays reachable backwards
                    // (R-7Q1B1).
                    .capture_action(cx.listener(|view, _: &actions::FocusNext, window, cx| {
                        if view.complete_slash(window, cx) || view.dock_tab(window, cx) {
                            cx.stop_propagation();
                        }
                    }))
                    // Escape in a form, or on the buttons beside its line, comes before the window's own uses of it.
                    .capture_action(cx.listener(|view, _: &actions::Dismiss, window, cx| {
                        if view.dock_escape(window, cx) || view.controls_escape(window, cx) {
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
                            .children(self.links.message_guard())
                            .children(link_message)
                            .children(pill),
                    )
                    .children(strip),
            )
            .child(prompt_area)
            .children(ended)
            .children(standalone)
            .children(card)
            .children(self.inert.then(|| chrome::inert_scrim(cx)))
            .child(measure)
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
        let (draft, completed) =
            slash::put_back("/clear", slash::Sent::Command("clear"), &Default::default());
        assert!(completed.is_some());
        Browse {
            index: 0,
            lost: Some(slash::LostPick {
                row: "pick".into(),
                draft: draft.clone(),
            }),
            draft,
            completed,
        }
    }

    /// A vanished last entry must offer the same way home as Down past newest, including
    /// the pick that keeps Enter from silently substituting another command.
    #[test]
    fn arrows_restore_the_whole_draft() {
        for (older, entries) in [
            (false, vec![("old".to_owned(), None)]),
            (false, vec![]),
            (true, vec![]),
        ] {
            let mut slash = Slash::default();
            let draft = walk();
            let expected = draft.kept();
            let (text, history) = draft.step(older, 0).show(&entries, &mut slash);
            assert!(history.is_none());
            assert_eq!(
                (text, slash.completed, slash.lost.map(|pick| pick.row)),
                expected
            );
        }
    }

    /// Ctrl+C must make both versions reachable in order even when only their command
    /// records distinguish them. A later edit must not save the displaced draft twice.
    #[test]
    fn interrupt_keeps_shown_then_displaced() {
        let mut draft = walk();
        let mut kept = vec![];
        let mut slash = Slash::default();
        slash.completed = draft.completed.take();
        let mut history = Some(draft);
        HistoryExit::Interrupt("/clear".into()).apply(
            &mut history,
            &mut kept,
            &mut None,
            &mut slash,
            false,
            true,
        );
        HistoryExit::Edit.apply(&mut history, &mut kept, &mut None, &mut slash, false, false);
        assert!(matches!(kept.as_slice(),
            [Kept::Draft(a, Some(name)), Kept::Draft(b, None)] if a == b && name.intact(a)));
    }

    /// Outside history, replacing all text in a single edit never empties the editor.
    /// Keep that exception even when the replacement no longer resembles the returned prompt.
    #[test]
    fn outside_a_walk_only_emptying_the_editor_retires_the_note() {
        let mut note = Some(Unsent::Restored {
            why: HandedBack::Refused,
            more: More::default(),
        });
        let mut kept = vec![];
        let mut slash = Slash::default();
        for exit in [HistoryExit::Paste, HistoryExit::Edit] {
            exit.apply(&mut None, &mut kept, &mut note, &mut slash, false, false);
            assert!(matches!(note, Some(Unsent::Restored { .. })));
        }
        HistoryExit::Edit.apply(&mut None, &mut kept, &mut note, &mut slash, false, true);
        assert!(note.is_none());
        assert!(kept.is_empty());
    }

    /// At paste handoff the notice can already be stale even if no edit callback follows.
    /// Only a chip can keep it accurate. A setting leaves that chip in place, whereas
    /// /clear gives it to the next prompt. Counts for other prompts survive either way.
    #[test]
    fn only_the_part_of_the_notice_about_the_editor_retires() {
        let more = More {
            count: 2,
            with_text: 2,
            files: 3,
            why: None,
        };
        for chips in [false, true] {
            for exit in [
                HistoryExit::Edit,
                HistoryExit::Paste,
                HistoryExit::Setting,
                HistoryExit::Interrupt("old".into()),
                HistoryExit::Clear,
            ] {
                let retains = chips && !matches!(exit, HistoryExit::Clear);
                let empty = !chips && !matches!(exit, HistoryExit::Edit | HistoryExit::Paste);
                let mut note = Some(Unsent::Restored {
                    why: HandedBack::Refused,
                    more,
                });
                let mut history = Some(walk());
                let mut kept = vec![];
                exit.apply(
                    &mut history,
                    &mut kept,
                    &mut note,
                    &mut Slash::default(),
                    chips,
                    empty,
                );
                assert!(history.is_none());
                assert!(
                    matches!(kept.last(), Some(Kept::Draft(text, Some(name))) if name.intact(text))
                );
                if retains {
                    assert!(matches!(note, Some(Unsent::Restored {more: m, ..}) if m == more));
                } else {
                    assert!(matches!(note, Some(Unsent::Others(m)) if m == more));
                }
            }
        }
    }

    /// Sending replaces the previous notice. An empty draft adds no blank history entry,
    /// and a stale completion cannot make edited text act as an agent command later.
    #[test]
    fn send_keeps_only_nonempty_text_with_valid_identity() {
        for text in ["", "/changed"] {
            let mut draft = walk();
            draft.draft = text.into();
            let mut kept = vec![];
            let mut note = Some(Unsent::Restored {
                why: HandedBack::CutOff,
                more: More::default(),
            });
            HistoryExit::Sent.apply(
                &mut Some(draft),
                &mut kept,
                &mut note,
                &mut Slash::default(),
                false,
                true,
            );
            assert!(note.is_none());
            if text.is_empty() {
                assert!(kept.is_empty());
            } else {
                assert!(matches!(kept.as_slice(), [Kept::Draft(saved, None)] if saved == text));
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

    /// Hidden destinations open for the whole row at once, and copying a closed one must not add what it hides.
    /// Specified: a closed row shows labels and shortened paths, each a control for the row, and names every destination
    /// for assistive technology. An open one shows and links them in their cells. A line that was too long to look for
    /// printed links in has none, however short its cells are, but its labels still open and close it.
    #[test]
    fn a_table_row_discloses_in_its_cells() {
        let cells = [
            "[#421](https://example.com/421)",
            "/workspace/inbox/recordings/voice-1.wav",
        ];
        let closed = row_sentence(0, &table_row(&cells, false));
        assert_eq!(closed.shown_text(), "#421\t/workspace/inbox/…/voice-1.wav");
        assert_eq!(closed.targets, [LinkTarget::Label, LinkTarget::Label]);
        let name = closed.texts[0].0.accessible_name();
        assert!(name.contains("https://example.com/421"), "{name}");
        assert!(closed.texts[1].0.accessible_name().contains(cells[1]));
        let mut row = table_row(&cells, true);
        let open = row_sentence(0, &row);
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
