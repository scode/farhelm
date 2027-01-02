# Let typing start immediately in a new terminal tab

You are the agent executing this plan, unattended. Everything you need is here or in the files named here.

## The checkout

This goal runs inside a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or
jj workspace containing the session's working directory (a `.git` file counts as well as a `.git` directory). Your first
action is to confirm that one of its remotes points at `scode/farhelm`, comparing host, owner and name (SSH and HTTPS
URLs match, with or without `.git`). If it doesn't, stop, write nothing (the log included) and tell the user to start
the goal from a checkout of the project. Don't try an enclosing checkout. Every project path below is relative to the
checkout's root. Read the state of `main` and the plan's own PRs when you start; nothing here records it.

## The goal

When someone opens a terminal tab with the `+` button or its shortcut, they can start typing at once. Farhelm holds what
they type until the new shell is ready and then sends it to that shell, in order, Enter included. Today it goes nowhere,
and the tab says so.

The work is done when all of this holds:

- Keys, committed text and input-method text entered from the moment New terminal is pressed reach the new shell in the
  order typed, as soon as its terminal takes input. Anything typed after that follows. Nothing is lost or reordered
  where the opening tab gives way to the real one.
- A one-line text paste keeps its place among the keys.
- Held input never reaches the agent, another tab, another session or a later connection. If any of it was dropped while
  waiting, none of it is sent. It is never sent twice. If the connection drops during the send, the shell may have
  received only the beginning, as with ordinary typing, and nothing is resent.
- If the user chooses another tab of the same session, or opens another new terminal there, before the shell is ready,
  what they typed is still sent when it is, without moving them. If they come back first, the opening tab is still
  waiting and takes more typing.
- If the user goes to another session first, closes the new tab, the open or the first connection fails, or something is
  entered that can't wait, what they typed is discarded.
- Every discard is reported: on the opening tab while it is shown, and otherwise in a window notice that names the
  session. That includes the recovery card taking the tab's place and a session that goes away. The exceptions are a
  discard the user made themselves (closing the new tab, Dismiss), a window reset, another window taking over, and Quit.
- While the user is still on the opening tab, app shortcuts, dictation and input methods behave as in any shell tab.
- Reconnects, tabs that were already open, restored tabs, the agent's own terminal and direct agents behave as they do
  today.
- The rules, their history, the tests, the changelog fragment and the TODO entry agree with the new behavior.

## The request

The TODO entry, word for word:

> **Let typing start immediately in a new tab.** Make it so when you create a new tab (e.g. you're in an agent session
> and click + to open a terminal tab) you can immediately start typing and keystrokes are queued up, instead of the
> current behavior, which seems to be intentionally different.

The current behavior is intentional. On 2026-12-26 the maintainer chose to select the opening tab at once, discard early
typing and explain it. The product council had looked at the same problem
(`product-council/decisions/2026-12-26-input-destination.md`); the maintainer's answer to its editable draft was:

> Adding a bunch of mechanics to keeping drafts around, etc., is just too much complexity for this rare edge case.

That decision also ruled out sending early input later: the triage outcome `typing-after-new-terminal-goes-to-agent.md`
says not to "retain a draft or replay them later". This request replaces the discarding for a newly opened tab and
overrides that part too. The rest stands: the opening tab is selected at once, input never reaches the previous tab, and
there is no draft, Retry or Copy.

## Decisions already made

Don't silently reverse these. The maintainer has answered the planning questions about 2, 4 and 10 and about the notice
in 7.

1. **Everything typed is sent, Enter included.** That is what queued keystrokes means, and it is what happens when you
   type ahead in any other terminal.
2. **Another tab of the same session doesn't discard; another session does.** The maintainer first chose "Send it
   anyway" and then narrowed it to "Only within the same session". So typing is still sent after the user chose another
   tab of the session or opened another new terminal there, and that includes the side effect on the alert and the
   blocked mark (R-Q43TG, R-KAMR0). Nothing about the delivery moves the user or takes focus. If they open another
   session before the shell is ready, it is discarded and a notice says so. The maintainer also chose no limit on how
   long typing may wait behind another tab. If the host never lists the tab, because its shell exited at once, the
   typing waits, without a word, until one of the other reasons below ends it. On a very slow host it can be sent late.
   The limit on the host's reply to the open is a different one and stays (5).
3. **Closing the new tab and pressing Dismiss discard.** They are how a user calls a command off. A close counts from
   when it starts: after its question, or at once if questions are skipped. An input-method composition that isn't
   finished when the user leaves is abandoned, as in any terminal. It was never entered.
4. **Ending the session discards.** As soon as the user starts a Stop, Stop and suspend, Delete or Replace of this
   session in this window, the held input is discarded, as it is when they close the tab. An action starts when its
   request goes out or joins a queue, whichever is first. A Stop and suspend that asks nothing about the Stop starts at
   the press, before it checks the host's activity, even if that check then asks and the user cancels. A Replace with
   starts when a press of Launch is accepted, also while it waits for a setting. An edit or closing the launcher can
   still take that press back, but the typing stays discarded. A press that opens a question at once starts the Replace
   only once that is answered. A bulk action counts for every session it covers. Nothing is held afterwards, so how long
   the action takes doesn't matter. An open question is different, because cancelling it must change nothing: if any of
   Farhelm's own questions is on screen when the shell becomes ready, the input is discarded instead of sent. Otherwise
   a command could start under a question that never mentioned it, or in a session the user has agreed to end. R-7KJS4
   accepts closing a tab the question didn't count because nothing typed early could start there, and that has to stay
   true. Restart and Restart with leave terminal tabs alone (R-RS0C3) and a plain Suspend freezes them, so those don't
   discard. Neither does a Stop, Delete or Replace that an agent asked for: it can run without a card, and the window
   isn't told when it starts. The maintainer accepted that.
5. **Failure, an unconfirmed open and the 20-second limit on the host's reply discard.** In the last two cases no reply
   will ever say which tab is the one the user asked for. Keeping the text for a retry is the draft the maintainer
   turned down.
6. **The first connection only.** If the new terminal stops waiting without becoming ready, the input is discarded.
   Reconnects keep dropping what is typed during them.
7. **All or nothing.** Once anything meant for the tab has been dropped, everything held goes, and the opening tab takes
   no more typing. It says so and stays until the user acts, as it does after a failed open, even if the shell becomes
   ready meanwhile. A command with a piece missing can do something other than what was typed, and a tab that switched
   by itself could hide the message or pass the rest of a command to the shell. If the opening tab isn't shown, a notice
   says it instead and the opening tab is over. Coming back shows the real tab. The same goes for a new tab the user
   picks from the strip before Farhelm knows that it is the one they asked for: keys typed there may already have been
   sent or dropped.
8. **What can't wait.** A paste with a line break, because a shell that is still starting can't have asked for bracketed
   paste, so the lines would run one by one unseen. Files, images and Paste via file upload, because their path needs a
   live terminal. More than roughly 1,000 bytes, because until a shell starts reading keys itself the terminal keeps its
   input in a line buffer (4,096 bytes on Linux, 1,024 on macOS) and drops what doesn't fit. Only a paste or a key held
   down gets there, a held arrow key included. Check both figures against the platforms' documentation before you write
   them into a comment.
9. **An unfinished paste discards at delivery.** If a paste's clipboard read hasn't finished when the shell becomes
   ready, everything held is discarded, so Enter can't run without the pasted text. Waiting for the read instead could
   keep the tab waiting on a program that never answers. An empty clipboard changes nothing. A failed read discards if
   other input is held, since that input would run without the paste. With nothing else held it is silent, like any
   clipboard failure (R-3FK26).
10. **The tab doesn't show the typed characters.** The shell draws them when they arrive. Showing them earlier means
    imitating the shell's editing for Backspace, arrows and Ctrl keys. The maintainer settled this: one fixed message.
11. **No new timer.** The reply limit, the connection's own states and the unavailable card already end most waits, and
    the user can close or dismiss the tab, or leave the session.
12. **Nothing about the wire or how the helm and the supervisor behave changes.** The supervisor turns key messages into
    bytes using the program's modes when they arrive, so the app can hold messages without knowing those modes. One
    comment in the helm changes (see the docs list below).

## What the tab says

Exact text. `…` and `’` are the characters in the current strings. The user-facing text review before delivery may
improve the wording without changing what it promises.

| When                       | Text                                                                                                                                                                                                                                                                                           |
| -------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Waiting                    | Opening terminal… You can start typing. What you type is sent when it’s ready.                                                                                                                                                                                                                 |
| Opened, but not listed yet | Waiting for the terminal to appear. It may have closed already. What you type is sent if it appears.                                                                                                                                                                                           |
| Failed                     | Couldn't open the terminal. Nothing you typed was sent. Typing here has no effect. Dismiss this message or choose another tab.                                                                                                                                                                 |
| Unconfirmed                | The terminal may not have opened. If it did, it appears as a separate tab. Nothing you typed was sent. Typing here has no effect. Dismiss this message or choose another tab.                                                                                                                  |
| Past the limit             | The host didn't confirm the new terminal in time to switch to it. If it opened or opens later, it appears as a separate tab. Check Notifications if opening it fails or can't be confirmed. Nothing you typed was sent. Typing here has no effect. Dismiss this message or choose another tab. |
| Discarded                  | What you entered couldn't be sent to the new terminal, so it was discarded. If the terminal opens or is already open, it appears as a separate tab, where you can enter it again. Typing here has no effect. Dismiss this message or choose another tab.                                       |

"Waiting" covers the whole wait, including the connection to a listed tab. "Discarded" covers every discard that isn't
one of the three failures above it or the user closing or dismissing the tab: something that can't wait, a session that
became unavailable, a first connection that failed, a tab that went away or has no terminal, an open question, a Stop,
Delete or Replace the user started, or an unfinished paste. If the open itself fails later, is unconfirmed or passes the
limit, that text takes over. With nothing held, the end of the wait shows the real tab at once, as today, with its own
reconnect card, error or notice. The strip label for "Discarded" is the existing "Open problem", with the help "Couldn't
send what you entered to the new terminal tab".

Dismiss appears where it does today and with "Discarded". "Discarded" and the three failure texts are announced politely
to a screen reader by a live setting; the status role alone is silent (R-EDBS2, R-2ZY9Q). The waiting texts aren't
announced. A shell tab that isn't the one being opened keeps today's "Connecting to the terminal… Anything you type
before it’s ready is discarded."

If the opening tab isn't shown when its typing is discarded, for any of these reasons or because the user opened another
session, or if the recovery card takes its place or the session goes away, a window notice says it: "What you entered in
a new terminal tab in \<session title\> couldn't be sent, so it was discarded. If that terminal is open, you can enter
it again there." Without a title, leave out "in" and the title. It stays until dismissed, as the notice for a refused
close does, and shows no typed text. A failed open still gets its own report on the session's row.

## Implementation outline

This is a proposal. The request and the repository's rules bind you; the shape below is the planner's choice.

**What exists.** `crates/gui/farhelm-gui/src/terminal/set.rs` has `Opening`, the local placeholder selected from the
press on. Its element tracks focus and has no key or text handler, so keys vanish. `open_tab` sends the request and
learns the tab's id from the reply. `choose_in` swaps in the real tab as soon as the row lists it. That tab's
`AttachedTerminal` (`crates/gui/farhelm-gui/src/terminal/attached.rs`) then attaches and replays, and drops input until
it is live.

**One holder.** Keep `Opening` until the named tab's terminal takes input, then send. `Opening` is the only thing that
ever holds input, and the terminal's own key, paste, composition, hiding and inert code doesn't change. It is usually
selected. When the user chooses another tab it moves, with its list, to a second field for the openings that aren't
shown. The code allows it:

- _Sizing._ A terminal opens its stream at its first measured size, and today a hidden tab gets that from the shown
  terminal (`measured`, `fit_hidden`). Nothing measures while the placeholder is drawn. `beside_card` already solves
  this with a canvas over the same area; share that canvas, or the new terminal never attaches. Behind another tab
  nothing more is needed: every listed tab attaches while hidden.
- _Attach limit._ A tab past `MAX_ATTACHED_TABS` has no terminal. The wait ends at once.
- _Recovery card._ `set_card` and `follow_tabs` already drop `Opening` when no shell is listed, and `agent_ended` drops
  the set. All openings then end with the notice, shown or not. Beside another shell tab the opening stays selected, and
  so does its input.
- _The tab goes away first._ Today the chosen tab's fallback covers this. Now the wait has to end explicitly in
  `follow_tabs`.

**PR 1, `01-terminal-input-intake`, `refactor`.** Let the placeholder use the terminal's input handling: the composition
and marked-text state, and a platform input handler that isn't tied to `AttachedTerminal` (`TerminalInputHandler`). Keep
the handler a small entity with a weak owner (R-R92HH). `program_input`, `terminal_key_owner` and `key_capture_armed`
are already free functions. Leave paste and upload code alone. If this is only a few lines, fold it into PR 2 and log a
DECISION.

**PR 2, `02-hold-early-typing`, `feat`.**

- _Holding._ `Opening` gets a list of `GridInput` groups in order. A paste reserves its place when the user pastes and
  fills it when the read finishes; an empty result removes it. Count text, pastes and keys that type one character (no
  Ctrl, Alt or Cmd) by their UTF-8 bytes, and every other key as 8, which is at least what it encodes to (the longest in
  `crates/farhelm-supervisor/src/grid_input.rs` is a function key with every modifier, `ESC[24;16~`). The list is in
  memory only and never logged. Dismiss, a close of the tab and dropping the set on a reset drop the list with no
  further code. So does choosing anything else with nothing held: then everything is as today. Every other discard goes
  through one function. If the opening tab isn't on screen afterwards, because it is out of sight or something takes its
  place, it ends the opening and, if something was held, posts the notice. Otherwise it sets one new `OpeningProgress`
  value, which holds nothing, takes nothing and no longer waits for the tab, though it keeps a listed tab's id (see "The
  remembered tab"). `set_inert` does that only if input is held. The three existing unsuccessful values drop the list
  and can replace the new one.
- _Choosing another tab with something held._ A reserved paste counts as held. `choose` and a second New terminal move
  `opening` to the openings that aren't shown. There can be several, each with its own input and tab, but only the
  newest can still lack an id: a second New terminal is refused until the first one's reply, or until the reply limit,
  which discards. The reply therefore looks for its opening by mark in both places. The placeholder's handlers take
  nothing after the user has left. If a paste's read leaves an opening that isn't shown with nothing held, end that
  opening without a notice.
- _A tab that is never listed._ Nothing ends this wait by itself (decision 2). Keep these openings out of `opening`, so
  that every test of it goes on meaning "the placeholder is shown": New terminal, the close and tab shortcuts, carried
  notices and questions then work as if the wait weren't there. They go with the set, and the discards below reach them
  like any other.
- _Choosing another session with something held._ `SessionPane::park` calls the set's `park` before it decides whether
  to drop the set or, for a Farhelm-drawn agent, to keep it (`Parked::Protected`). Let `park` discard every opening
  there, shown or not, with the notice. It then doesn't matter what becomes of the set, and a late reply finds no
  opening. `agent_ended` and a session that is gone reach the same `park`, and nothing there tells them apart. `park`
  also posts it for a shown opening that was discarded under the unavailable card and is still covered by it, since that
  message couldn't be read. Coming back shows what it shows today: the new tab if it was the one on screen and had been
  listed, otherwise the tab the user was on, and the new tab in the strip once it is listed. Nothing typed comes back.
- _The notice._ A new `Notice` kind in `crates/gui/farhelm-gui/src/notices.rs`, with its arms in
  `crates/gui/farhelm-gui/src/main_view.rs`: a banner with Dismiss in the red alert style, like `TabCloseRefused`. Give
  each discard its own occurrence, as `RefusedTabClose` has, or two in the same words would merge. One notice per tab.
  Carry the title as `HostText` and take it at the press (`session::title`), because the row can be gone by the time of
  the discard.
- _Coming back to the tab._ It can be chosen again once it is listed. `show_tab` is where every choice and fallback ends
  up, so let it put a tab's waiting opening back as the placeholder instead of showing the connecting terminal, which
  would discard typing. It does that only while no other placeholder is up (see "The remembered tab"), so `choose` and
  Dismiss have to take the current one away before they call it. Today `choose` clears `opening` afterwards. Take a new
  mark then: the one from the press would say that the user has moved on. Until the tab is listed there is nothing to
  return to. Don't add a strip entry for that.
- _Chosen before the reply._ The row usually arrives just before the reply (R-6XCCZ), so the user can choose the new tab
  before its opening has an id. That shows the ordinary terminal. If the reply then names a tab the user has already
  been on, discard what was held, with the notice, since later keys may already have been dropped or sent. One flag on
  the strip's `Tab`, set where `show_tab` shows its terminal, is enough, also if they have moved on again by then.
- _Following the tab._ Keep the id from the reply in its `Opening` until the wait ends; the set has one `opened` today,
  taken once. Judge each waiting opening's terminal when its row lists it, when the reply names a tab already listed,
  and on each change `follow_tabs` observes. Don't use `initial_tab_attach`: it calls a reconnecting first attach
  pending and settles before the replay. The states are:
  - _ready_: `unready()` is `None` (live, not inert, program still running);
  - _waiting_: what `AttachedTerminal::render` tests for its own connecting line (no status line, not reconnecting, no
    screen yet, not retired);
  - _over_: anything else, no terminal at all, or the tab gone.
- _The remembered tab._ Today choosing the tab when it is listed also records it in `ShownTerminals`. Record it at that
  moment still, without choosing it, so a reset restores it. Only record it if its opening is shown. `park` then also
  makes it the set's chosen tab, because `returned` goes by that and not by the record. While the placeholder is up,
  `chosen` is still the previous tab. Dismiss returns to it, or to R-F9MX6's fallback if it is gone, and puts the record
  back to match. If the new tab goes with nothing held, R-F9MX6's fallback applies. If the previous tab is the one that
  goes, its fallback must not overwrite the record or arm the close shortcut's guard (`takeover`), since that tab wasn't
  on screen, nor bring back a waiting opening: while a placeholder is shown, a fallback changes only `chosen`, and
  Dismiss later shows that tab, with its placeholder if it is still waiting. Starting another new terminal first makes a
  listed waiting tab the chosen one, so Dismiss on the second returns to the first, still waiting if it is. After a
  discard keep the listed tab's id for `park` alone, so leaving the session and a reset agree. Dismiss still returns to
  the previous tab and puts the record back. Before the tab is listed, leaving the session returns to the previous tab,
  as today.
- _Closing the tab._ When a close of a waiting tab starts (`close_tab`, for the ×, All tabs and the shortcut alike),
  drop its input without a notice and, if its opening is shown, make it the set's chosen tab. From there it is an
  ordinary connecting tab: today's text, today's fallback and focus once the close is confirmed, and today's line if it
  is refused. Opening the close question alone changes nothing. The same applies when the tab a discarded placeholder
  stood for is closed: the placeholder ends and that tab becomes the chosen one first.
- _Delivering._ If the opening isn't shown, take the list and send it as one group through `send_user` to the tab's
  hidden terminal. Choose nothing and move no focus. If it is shown, when ready, in one update of the window: take the
  list, then choose the tab, then send the list as one group through `send_user`. Hand over any composition under way
  (the marked text and a pending dead key). `choose` can return early when the tab has just gone, so check before
  sending. Keys, pastes and commits that still reach the placeholder's handlers after delivery but before the next frame
  go to the terminal that received the held input. After any other end of the wait they are dropped.
- _Not delivering._ If input is held and the wait is over, or the terminal is ready but a question is open or a paste is
  unfinished, discard it as above. With nothing held and the opening shown, choose the tab. A tab that went away with
  nothing held ends like a chosen tab that went away today, including the fallback and the guard on the next Cmd+W
  (`replace_gone_choice`, R-F9MX6, R-X3S14).
- _An open question._ Ask one thing: is any of Farhelm's own questions open? Answer it in
  `crates/gui/farhelm-gui/src/layers.rs`. Mark a question's layer as such where `crates/gui/farhelm-gui/src/prompt.rs`
  opens it; `question_or_menu` won't do, since menus set it too. Every inline question already registers there through
  `register_inline_question`. That keeps only its Cancel handle, and an owner can keep a question that has been
  answered, so register whether it is still open as well (`Inline::is_open`). A question whose answer is still being
  sent is open: the environment's Delete in Hosts relies on that (below). A question its owner keeps without showing it
  must not count, or it would discard typing for as long as it is kept. Don't work out which session or tab a question
  is about, although the user can now be at another tab, doing something else. A question's layer keeps only a test for
  when to close, not the sessions it covers, and the session it was opened from isn't enough: one about a sandbox or
  container opens from one session's row and can end others. Every question would have to name what it covers, and one
  that got it wrong would let a command start under it. The cost of not telling them apart is small: a question has to
  be on screen at the moment the shell becomes ready, and a notice then says what happened. A question cancelled before
  the shell is ready changes nothing. Two things aren't questions here. An agent's approval card never holds the
  keyboard, and the user can already type into a new tab beside it. The Replace with and Restart with forms warn from
  the live tab list, and nothing is sent before the tab is listed, so their warning already counts it (R-2PHC8).
- _The session being ended._ Keep one count per session in `Operations` (`crates/gui/farhelm-gui/src/operations.rs`):
  how many session-ending actions have started. `Opening` notes the count at the press. Whenever it is about to hold or
  send something, and whenever the operation store notifies, a different count means discard. A count only grows, so an
  action that starts and settles between two notifications, which GPUI can merge, is still seen.
  - _In the store._ `Operations::start` and `hold_work` raise it when they take a session's key for `Stop`,
    `StopAndSuspend`, `Delete`, `EnvironmentDelete` or `Replace`. Every such request passes there: bulk queues
    (`hold_queued`), a goal check before a Replace, and Replace with, which runs as its source's `Replace`. `start`
    already singles out a session's Restart there, for its drafts. Make the list of kinds an exhaustive match. Raising
    the count twice for one action is harmless.
  - _Before the store._ Three starts come earlier, and the action is known at each. A Stop and suspend that asks nothing
    about the Stop raises it beside `set_reading` in `begin_shown` (`session_list/environment.rs`) and, for each
    eligible row, in `bulk_environment` (`session_list/bulk_environment.rs`). In bulk the whole batch decides: raise it
    at the press only when `DrawnEnvAction::rows_ask` is false, since otherwise one question covers every row. If a
    question about the Stop is certain, its confirmation raises it instead. A Replace with that has to wake the host
    raises it for its source in `start` of `launcher/launch/wake.rs`, once the wake is sent. A Launch press in a Replace
    with form while the agent's setup setting is still being read is kept and sent later (R-P8CTX). `press_during_read`
    in `launcher/view/hook_question.rs` raises the count for the source when it keeps such a press. A refused press
    isn't kept and raises nothing, and Restart with never raises it. Don't read `environment::reading` or
    `wake_owns_source`: Suspend and Restart with set them too.
  - _Observing._ The set doesn't observe the operation store today. Add that, so the message appears when the action
    starts and not at the next key.
  - _Already under way at the press._ New terminal is refused while the window holds one of these (`menu::refused`), so
    there is nothing to catch. Past the 20-second limit on a host's reply it is allowed again, and that tab was opened
    after the action started. R-7KJS4's accepted gap covers it.
  - _The environment's Delete from another row or from Hosts_ runs under another key and needs nothing of its own. Hosts
    always asks, and its question stays on screen until the helm answers, which discards. The host's change arrives
    before that answer (R-6XCCZ). From another row, and in bulk, the whole environment's Delete is offered only while
    the host isn't connected. In both cases the session is then unavailable, and `SessionPane` makes the set inert
    (`set_inert`), which discards too, openings that aren't shown included.
- _The strip._ Once the named tab is listed, the strip and All tabs draw that tab as the selected one in place of
  "Opening…", so a slow connection doesn't show both. Pressing it while it waits changes nothing. A waiting tab whose
  opening isn't shown is drawn and counted like any other tab. After a discard, the placeholder and the real tab are
  both shown, as after a late open. The tab shortcuts must not step onto the waiting tab as if it were another one. Once
  the tab is listed, they count from its own place in the strip. Before that, and after a discard, they count from the
  placeholder's place at the end, as today. Ask for the strip's reveal when the tab takes the placeholder's place, and
  not again at delivery (R-VTMCW, R-YW245). All tabs takes its starting row and scroll position from the waiting tab
  too, and a tab drawn in the placeholder's place is counted once.
- _The close shortcut._ Once the strip on screen shows the waiting tab as selected, the shortcut closes it, as it does
  today for a connecting tab. So `DrawnChoice` names it and `close_shown` acts on it instead of returning on `opening`.
  Before that, and after a failure or a discard, the shortcut stays inert. Listing the tab also ends the question for a
  revealed tab, as choosing it does today (`a_new_terminal_reply_ends_the_question_for_the_revealed_tab`).
- _Paste and drop._ The placeholder handles the terminal's paste actions and a file drop, using the existing classifier
  (`attachments::classify`). A one-line text joins the list. A line break is LF or CR. Nothing usable in the clipboard
  does nothing, for either paste (R-5VAXZ). Everything else discards. Handling the action keeps the press from the
  pane's key listener, which counts it as attention today (R-0Y33Y). Count a fresh Paste or Paste via file upload key in
  the interceptor (`crates/gui/farhelm-gui/src/actions.rs`), as it does for Copy, when the opening tab is the one that
  handles it. In a live terminal a paste counts through what it sends, as today. Shift+Insert has neither Ctrl nor Cmd,
  so the branch's modifier test must let it through. A menu Paste isn't a key press and doesn't count.
- _Composition._ `SessionPane::surface_is_composing` (`crates/gui/farhelm-gui/src/session_pane.rs`) asks the shown
  terminal, which is none while the placeholder is up. Make it ask the placeholder too, so the tab, close, Delete,
  Rename, Sessions, approval and dictation shortcuts stand aside during a composition.
- _Dictation._ `press_shortcut` (`crates/gui/farhelm-gui/src/voice/controller.rs`) finds no surface there and leaves the
  key alone, so a configured key would be held and sent. Refuse it there and consume it, with the words a shell tab
  uses. A voice message is drawn only by the surface it names, so name the terminal set and let the placeholder draw the
  existing indicator (`voice/overlay.rs`, `for_surface`). A key or a mouse press on the opening tab that joins a refused
  lone modifier clears the message (`actions::cancel_modifier_combo` for the press, as `AttachedTerminal::press` does),
  and the key is held as typing (R-6VHWT). When the shell takes the placeholder's place, retarget the message to that
  terminal and keep its remaining time, since the refusal is the same there. When the placeholder goes any other way, or
  is no longer shown, clear it as leaving a terminal does (`controller::interrupt_target`).
- _What assistive technology sees._ While the opening tab takes typing, its focused element is a multiline text input
  labelled "Terminal", as a live terminal's grid is, so a dictation program finds somewhere to paste. Keep the message a
  separate status element, so its text is still exposed (R-R6TZG). After a failure or a discard the focused element is
  no longer a text input. Update the comment in `AttachedTerminal::render` that says only a live terminal takes text.
- _Held keys._ Enter held down on the `+` button, or the shortcut itself, must add nothing. `stray_repeat` in
  `crates/gui/farhelm-gui/src/actions.rs` covers the terminal's key context (R-TJPYT); prove that it covers the
  placeholder. It also stops a key held down across the switch to the real tab. Leave that alone.
- _Everything else._ Page Up, Page Down, Select All and Copy do nothing. Register no Copy handler: with one, a press
  counts twice (R-11XY6, and the comment on the opening tab in `actions.rs`). Ctrl+C, Ctrl+D, Tab, arrows and Escape are
  ordinary keys and are held. Text committed while a quick-launch sequence has the keys is still dropped (R-TWPXK).

**Reuse.** No second key mapping or paste classifier, and no buffer in the helm client. `StreamHandle::input` already
drops a group whose attachment isn't the live one, and its contract doesn't change. The direct agent's prompt queue is a
different thing (durable, on the host, visible, per prompt).

Update the docs that become false: `Opening` (it says it has no input buffer), `OpeningProgress`, `choose_in`,
`close_shown`, `TerminalSet::park`, `SessionPane::surface_is_composing`, the module docs of `notices.rs` (they list the
banners that carry host text), "Input" in the module docs of `attached.rs`, and two places in the module docs of
`set.rs`: the local tab giving way once the shell is listed, and the opening tab staying inert. Cite R-8E0C9 rather than
repeat its list. In `crates/farhelm-helm/src/attention.rs`, the docs of `counts_as_attention` say that the counted
frames come only from the window in use. Change that sentence to: "The ntfy alerts' awareness rule counts only activity
in an active window, so the frames that count here are those a user produces only in the window they are using. The one
exception is typing held for a new shell, which arrives when the shell is ready (R-Q43TG)."

**Requirement sources.** The request asks for immediate typing and queued keystrokes. The maintainer's answers ask that
they are sent after the user has gone to another tab, and that a notice reports what isn't sent out of sight. The
repository's rules ask that input never lands elsewhere, that results don't pull the user back, that a question covers
what it said, that nothing is lost silently and that reconnects drop input. The planner added the size limit, the
line-break rule, the all-or-nothing rule and the two-PR split, for the reasons above.

### Tests

Follow `.agents/test-authoring.md`. Extend `crates/gui/farhelm-gui/src/terminal/set/tests.rs` using the fake helm and
terminal it already has. Assert the texts inside these tests, as exposed to assistive technology.

- Replace `new_terminal_discards_early_typing` with `new_terminal_sends_early_typing_once_in_order`: the button and the
  shortcut, both orders of reply and row, keys before the reply, while attaching and right after the switch. The agent
  receives nothing, and the new terminal is measured and attaches while hidden.
- Moving on within the session, as one table (`early_typing_is_sent_behind_another_tab`), before the reply and while
  attaching: another tab, in a terminal agent's session and a Farhelm-drawn one, and a second New terminal. The command
  reaches its shell once, nothing else gets a byte, and the shown tab and the focus stay as the user left them.
- Coming back to the listed tab before the shell is ready: the opening tab is there, more typing joins what was held,
  all of it arrives in order, and the terminal takes focus.
- Two new tabs at once with different text: each shell gets its own, in either order of becoming ready. Dismiss on a
  failed second returns to the first, still waiting. With a live tab between them: if it exits while the user types in
  the second placeholder, that placeholder stays and the next keys go to its shell.
- Choosing another session, as one table, before the reply and while attaching: the opening tab shown and behind another
  tab, for a terminal agent, an idle Farhelm-drawn agent and one whose submitted prompt keeps the set. One notice for
  each tab that held typing names the session and not the text, nothing is sent, and returning shows the tab described
  in the outline, without what was typed. A session deleted by something else posts it too, with the opening tab shown
  and behind another tab. So does a discard under the unavailable card that still covers the opening tab when the user
  leaves. A reset and a displaced window post none.
- `discarded_typing_posts_one_notice_per_tab`: a Stop discards two new tabs of one session that wait out of sight. Two
  notices in the same words are dismissed one by one and survive a reset. Add the notice to
  `every_window_notice_is_announced_in_its_own_words` (`crates/gui/farhelm-gui/src/main_view_tests.rs`), whose list is
  written by hand.
- Discards behind another tab, as one table: the open refused and past the limit, the first attach failing, an
  unfinished paste, an open question, a Stop confirmed, the unavailable card, the recovery card alone, the tab gone from
  the row, and the new tab listed, chosen from the strip and typed in before the reply, once with a move to another tab
  before the reply too. Nothing held is sent and one notice is posted.
- A tab whose reply came but that is never listed, behind another tab: New terminal, the close shortcut on the shown
  tab, the tab shortcuts and a close question work, and a later new tab gets its own typing.
- Choosing another tab or session with nothing typed is as today, and no notice is posted.
- Calling it off, as one table: Dismiss, and closing the waiting tab with its ×, from All tabs and with the shortcut,
  and with its × after choosing another tab. Each close is tried with its question and with questions skipped, the
  terminal becomes ready before the close's reply, and one is refused. Nothing is sent, also not by a late commit
  through the placeholder or by choosing the new tab afterwards, and no notice is posted. A confirmed close shows the
  tab to the left, without "Open problem". The same holds when the shell became ready, and so discarded the input, while
  the close question was open; cancelling that question leaves the message.
- The remembered tab: another session and back with nothing typed, and a reset, while the listed tab attaches, show the
  new tab and give the agent nothing. Leaving with nothing typed before it is listed, Dismiss, and the tab going away
  show the previous tab or the fallback. After a discard with the new tab listed, leaving and a reset both show the new
  tab, and Dismiss the previous one. Starting a second new terminal while the first is listed, then Dismiss on a failed
  second, shows the first. If the previous tab exits during the wait, the record and the close shortcut's guard stay as
  they were.
- The strip scrolled by hand after the tab is listed stays where it is when the shell takes input. Extend
  `a_close_fallback_is_scrolled_into_view_and_the_wheel_is_not_pulled_back` or add a test beside it.
- The close shortcut does nothing before the tab is listed (`the_close_chord_does_nothing_on_the_opening_tab`, kept),
  closes it once it is shown as selected, and does nothing after a discard with the tab listed.
- The recovery card with something typed and no shell listed, then the tab listed later: nothing is sent and one notice
  is posted. With nothing typed, none (extend `new_terminal_respects_the_recovery_card`).
- The opening tab stays and the input is sent after another app, a dialog opened and closed, a click elsewhere in the
  session and a press on the waiting tab.
- Discards while waiting, as one table, each after some typing and followed by more: a paste with a line break (LF, and
  a lone CR), a clearly oversized paste, an arrow key held down past the limit, an image, an upload paste, a file drop,
  a failed clipboard read and the unavailable card. Nothing is sent even once the terminal is live, the opening tab
  stays, and its text and live setting are right.
- An empty clipboard, for either paste, and a failed read with nothing else held change nothing. The same when the user
  chose another tab before the read answered: opening another session then posts no notice.
- Previous and next from a waiting tab with a tab on each side of it go to those two. Before it is listed and after a
  discard they go to the last tab and the agent's.
- Discards at the end of the wait, as one table, each with something typed: the first attach reconnecting and refused, a
  program already ended, a tab past the attach limit, a tab gone from the row, a Stop question opened between the reply
  and the row, the launcher's YOLO question over a Replace with form, the recovery card's inline Replace question (with
  another shell tab listed), and a paste still being read with Enter after it. With nothing typed, the connection cases
  show the real tab. One row opens a question about another session: it discards too.
- Session-ending actions, as one table (`ending_the_session_discards_early_typing`), each with something typed: a Stop
  confirmed, a Stop that skipped its question, a Stop refused by the host before the shell is ready, a Stop past the
  20-second limit, a Stop and suspend that asks nothing about the Stop, during its activity check and after that check
  asked and was cancelled, the same in bulk, a bulk Delete waiting for its turn, the Delete of a disposable environment,
  a Replace, and a Replace with from Launch, also while it wakes the host and while the setup setting is being read, and
  after an edit took that last press back. The message appears when the action starts, and nothing is sent once the
  shell is ready. One row starts the action before anything is typed: the first key discards. With nothing typed at all,
  the real tab is shown.
- The input is sent with a Rename, a Restart or a plain Suspend's activity check pending, after a cancelled question,
  beside an open Replace with form, after Launch there only opened a question that was then cancelled, after an agent's
  Stop was allowed on its card, and while another session keeps a YOLO question on a row that a filter hides.
- 200 typed letters are all sent.
- With assistive technology active, the opening tab's focused element is a multiline text input while it waits and isn't
  one after a discard. The message is exposed in both. Model it on `dictation_finds_the_live_terminal_before_paste`.
- Refusal, 500/504 and the 20-second limit followed by the tab appearing: nothing is sent.
- A one-line paste between keys arrives in its place.
- A composition and a dead key begun on the placeholder and finished in the terminal. During a composition there, the
  next-tab, Delete, Rename and approval shortcuts do nothing.
- A configured dictation key on the placeholder is refused and never sent, and the refusal's accessible text is there. A
  key after a refused lone modifier is held, and a mouse press on the opening tab clears the message. Once the shell
  takes over, the refusal still shows and a joining key clears it. After leaving and opening another new terminal it
  isn't shown.
- On the opening tab of a waiting session, a fresh paste key (on Linux Shift+Insert too) sends exactly one attention
  signal, also after the throttle gap. Extend `terminal_copy_reports_one_fresh_press_in_a_waiting_pane` or add a sibling
  beside it.
- Enter held down on the `+` button adds nothing.

Keep `new_terminal_failure_waits_for_dismissal`, `new_terminal_takes_input_away_from_a_permission_request`,
`new_terminal_survives_the_unavailable_card` and the two `…_preserves_agent_input_after_moving_on` tests. Tests that
expect the new tab to be chosen before it is live need updating; change what they wait for, not what they protect.

Also check once with a real shell in the GUI test bridge (`scripts/gui-agent.py`) that a command and Enter typed
straight after New terminal run once, also after choosing another tab at once, and that Tab completes. Use the
disposable setup in `.agents/validation.md`, never a running Farhelm. Some shells echo early characters twice (once by
the terminal, once at the prompt). That is ordinary terminal behavior. Report it, don't work around it. If the picture
goldens render one of the changed texts, update them as `.agents/validation.md` describes.

## How to run this plan

**Claim and resume.** Follow `plans/.agents/executing.md`. The log is the record `plan/type-ahead-in-new-tab`: after
claiming the plan, find it as `log.md` in the directory printed by
`cargo xtask records path plan/type-ahead-in-new-tab`, and invoke the `agent-resumeable` skill with that path. If the
log exists, read it and continue where it left off after checking it against the repository and the open PRs. If it
doesn't, this is a fresh start.

**No weaker models.** Don't give any part of your own work to a weaker model or a lower effort than your own. Don't
invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`; if one is active, stop it. Sub-agents at your own
model and effort are fine when they finish the work sooner at the same quality, in separate worktrees or jj workspaces
if they could conflict. Exempt from this rule are the review gate below and the sub-agents listed in `plans/AGENTS.md`,
"Sub-agents this file requires": the resume check, the cold reads and the spec-compliance review. So is the user-facing
text review, which runs on `gemini-4-neon` at `high` through Antigravity. Use `scode-harness-shellout` for a model you
can't launch natively.

**Resource watchdog.** Right after the resume step and before the first sub-agent, start the `scripts/watchdog` script
that ships with the `scode-build-goal` skill (resolve its real path; write no watchdog of your own).

- The status file is `farhelm-plan-type-ahead-in-new-tab-watchdog.json` in the parent directory of the executing
  checkout. Run `sample` with a 60-second interval, the default alert levels, and `--path` for the checkout root, the
  home directory, `/tmp`, the status file's directory, your scratch directory and any build directory on another
  filesystem.
- In Claude Code, run `observe` and then `sample`, each under Monitor at the 30-minute maximum. When either is re-armed,
  stop the other and arm both, observer first. In Codex, run both through `skillette-codex-wake-on-exit`, the observer
  first and with `--exit-on-event`; after each callback acknowledge it and arm a new observer.
- In each session, first prove it on throwaway status files with `--interval 5`: `--synthetic-alert` delivers an
  `ALERT`, a sampler killed through its `pid` is reported as an exit, and `--stall-after 2` produces `STALE`. Stop those
  runs afterwards.
- Run `check` after arming, before every launch of a sub-agent or a heavy build, and at natural boundaries. On `ALERT`
  or `WORSE`, launch nothing, free what this run owns, and go on once `check` passes. On `STALE`, `ERROR` or a monitor
  exit, stop a hung sampler, restart monitoring and run `check` first. If a restart doesn't help, log a blocker and
  launch nothing heavy.
- If neither mechanism works, log it, run the sampler in the background and rely on `check`. Without `deno`, launches
  wait. Record handles and paths in the log, reconcile them on resume, and stop the monitors at the end.

**PRs.** A linear stack built with the `jjstack` skill on `main@origin`, or on this plan's own open PRs when resuming.
Bookmarks are `plan/type-ahead-in-new-tab/<nn>-<short-name>`. PRs stay drafts. Never mark one ready, never merge, and
don't rebase mid-run. When one needs correcting, restructure it instead of adding a correction on top. Never edit
`plans/`. Commit messages follow `AGENTS.md`, "Conventional Commits". Validation follows `AGENTS.md`, "Tests and
validation".

PR 2 also carries the spec and history edits under "Spec compliance", removes the TODO entry "Let typing start
immediately in a new tab." from `TODO.md` (`.agents/todo.md`), and adds a fragment with `kind: added` (`AGENTS.md`,
"Changelog fragments"). Don't edit the docs site. Add a note in `website/docs-notes.d/` only if you find something a
refresh would miss.

**Review gate.** Before a PR is finished, have it reviewed by one fresh-context agent on `opus` at `high` effort. This
is an explicit demand for that model and effort. Give it the checkout's root, the commit range, this file, a findings
file and this charter: "Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong
behavior against the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the
goal, and whether a simpler shape would), and idiomatic code for the languages involved. Report findings to the named
file, most severe first, each with the file, the quoted code, what is wrong and the smallest fix. Edit nothing and touch
no VCS state." Supply `.agents/test-authoring.md` word for word. Address the findings before moving on.

**Scope reassessment.** Before a substantial departure from the outline, get a fresh-context review at your own model
and effort. Give it the request, the decisions, the outline, the current diff and the departure: what changed, why it is
needed and which simpler option was ruled out. Use this charter in full:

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

A visible draft, a retry of held input, a timer, held input kept anywhere but in `Opening`, keeping a session's
terminals for it after the user has opened another session, or holding input across a reconnect would be such a
departure. Repeated corrective reviews of one component also call for this review before another round of repair.

**Decisions and blocks.** Log choices that could have gone another way as DECISION with the alternatives. Nobody reads
this conversation, so never ask the maintainer anything in it: no question, no offer of more work, no confirmation. You
decide a routine fork and log it. A material change of scope, a weaker guarantee, or a rule change that needs the
maintainer and isn't listed below is a block per `plans/.agents/executing.md`, "Executing one plan", step 10.
Independent work continues meanwhile. Things to know and possible follow-ups go in the report.

**Done.** The goal is met when every PR exists and has passed its review gate, and the latest `## Decisions` entry, if
there is one, is satisfied. Delivering the report is the closing step, not part of the goal.

## Spec compliance

Planning review: five rounds, the last on 2027-01-02 with five blind reviewers against `main` at 39030c24f. It found
nothing new for the maintainer. Its repairs were closed locally, since each follows the reviewers' texts. The maintainer
approved the wording of R-8E0C9, R-Q43TG and R-KAMR0 on 2027-01-02.

The execution-time review runs once on the whole stack per `plans/.agents/executing.md`, "Executing one plan", step 11.
Whether fixes need another pass follows `.agents/spec-compliance-review.md`, "Repeating a review". A rule change that
isn't listed here and needs the maintainer is a block.

### Must honor

- R-1AA63, R-DJG9G, R-V4P1S: opening selects the tab at once; once the user has left, a result never brings them back,
  and neither does sending what they typed.
- R-P7CB7: switching to another app isn't moving on.
- R-Y35VV, R-TJPYT, R-22S0V, R-REG31: a key first pressed elsewhere never types into the terminal through its repeats,
  and the guard after closing a dialog holds.
- R-GWJA3, R-CR7XB, R-G7ACS, R-HXPNJ, R-KZ5JW, R-N0VYH, R-BTHWQ: what closing a tab or a question does, what asks, and
  what skipping questions covers, doesn't change. A skipped question counts as an answer.
- R-NJQ00, R-WPQ75: opening another session stays possible, and a finished Replace still opens its replacement. R-CBH9A:
  Restart keeps the tabs, so it keeps the typing too.
- R-TWPXK, R-R92HH: text committed while a quick-launch sequence has the keys is dropped, and the input handler stays a
  small entity with a weak owner.
- R-M0DN7, R-DKAHM, R-SSWX3, R-54J4H, R-59R82: shortcuts ignore a composition, on the opening tab too.
- R-6VHWT, R-EF4P7, R-K1MAG: the dictation shortcut is refused visibly there, announced, and never typed, and the
  refusal survives the handover. R-QSGV2: a key that joins a refused lone modifier is held like other typing.
- R-5H8MK, R-TQH4R, R-J5DDH, R-NQFDG, R-7HFD2, R-6YTCT, R-P79B4: once the new tab is listed, returning to the session or
  a reset shows it, and carried notices wait for the tab finally shown.
- R-KGT1P, R-T9ZRX, R-VTMCW, R-YW245, R-Z8SP5, R-HGHZ2: the tab shortcuts skip the waiting tab and count from its own
  place, it is revealed once, All tabs counts it once, and its × keeps its guard after a pointer open. R-0Y33Y, R-11XY6:
  one press counts once, a paste on the opening tab included.
- R-0GZCQ: the discard text says what to do next. R-MV5XQ: the upload paste shortcut never reaches the shell as a key.
- R-C1C20, R-DEXZZ, R-HHQBD, R-453WA, R-XEHXG: when New terminal and the close shortcut act, and that they never reach a
  program. R-453WA needs no edit: the strip shows the waiting tab as selected, and the shortcut closes it as its × does.
- R-F9MX6, R-X3S14, R-X6VMT: where the user lands when the new tab goes away, and the question before the next Cmd+W
  deletes the session.
- R-DMFXM, R-FV73M, R-VE2JB: pasted text loses control characters, and a paste is written whole or not at all.
- R-5VAXZ, R-3FK26, R-5W6NH: an empty clipboard does nothing, clipboard failures aren't reported as such, and pastes
  into a live terminal behave as today.
- R-ZQQ17, R-E2PP7, R-FSQB0, R-EDBS2: a refused file or upload paste is visible and announced. On the opening tab, its
  own text does that.
- R-97RYH, R-H9Y9G, R-S4T8H: promised input that isn't sent is reported, on the opening tab or in a notice, unless the
  user called it off. That holds when the recovery card replaces the tab or the session goes away too. A window reset
  has its own notice. The one accepted gap is a tab that is never listed (R-8E0C9).
- R-48FS7, R-M97AP, R-PNXHJ, R-85PA5: only the notice center posts the new notice, it uses the red alert style, and it
  moves no focus. It isn't a bell entry. R-07RYQ: the title is host text.
- R-25WX5, R-4DZA6, R-CR6XP, R-PXT0D, R-AYC5X: input bounds, and input is never resent, even after a partial send.
- R-869QJ, R-PTGV1: a held Shift+Enter stays one input. R-QHKAV, R-WQ1JJ: app shortcuts act at once and aren't held.
- R-MSEN9, R-9BG71, R-SBZ3E: consent and its guards don't change. R-7KJS4: held input is sent only once the tab is
  listed and ready, never while one of Farhelm's own questions is on screen, and not if the user started a Stop, Delete
  or Replace of the session in this window after pressing New terminal, so the accepted gap doesn't grow. R-2PHC8,
  R-6DWQA: a Replace with form confirms at Launch. R-P8CTX: a press of Launch kept while the setup setting is read
  counts as started at the press. R-FYHV7, R-0AM7N: an action past the 20-second limit may still happen. Nothing is held
  by then.
- R-KAMR0, R-Q43TG, R-8XZ82, R-46MDH, R-X79PX, R-JGNN8: delivery counts as typing when it happens, with the gap listed
  under "Must change". R-ECBZT: it never clears a question Farhelm detected on the agent's screen. Add no wire
  machinery.
- R-58N4A, R-RSRBF, R-F6GJV, R-QX3VH, R-X2Z4P, R-48MNQ: reconnects are unchanged, and a failed send to a hidden terminal
  gets today's warning. R-0BN45: a hidden tab gets its real size before it attaches. R-WHJ9X: the opening tab is inert
  under the unavailable card. R-6XCCZ: the row arrives before the reply.
- R-KD04V, R-PFA82, R-BGYHC, R-30C28, R-D7EJM: a reset or a displaced window drops held input.
- R-WP6AH: Quit doesn't ask about held input. It protects drafts and messages, and this is neither.
- R-R6TZG, R-AMCX3: every text reaches assistive technology, and the discards and failures are announced. R-4YZ96: the
  clipboard read stays asynchronous.
- R-CAP7W: what works over plain SSH works here. R-4MQ7F: agent status never delays typing. R-E29QB, R-G77EW: no
  composer, draft or send control.
- R-SMCM7, R-F64VS, R-4DGJ9: this reverses a confirmed decision; the maintainer's request and planning answers authorize
  it.

### Must change

All in PR 2, whose code makes the old text false. The maintainer approved both texts of R-7KJS4 and chose the behavior
that the others describe. The maintainer approved the wording of R-8E0C9, R-Q43TG and R-KAMR0 on 2027-01-02. The rest
follows directly from the request and the answers and needs no separate approval.

**R-8E0C9**, `CONTRACT/keyboard-focus.md`, summary. Current: "New terminal selects the pending tab at the request.
Typing there before readiness gets an explanation and is discarded, never forwarded, saved or replayed." New: "New
terminal selects the pending tab at the request. What the user types there waits in memory for that shell alone, also
after they choose another tab of the same session. It is sent at most once, in order, when the terminal first takes
input, or discarded before any of it is sent, which the opening tab says, or a notice once that tab isn't shown (when,
the exceptions, a tab that is never listed and the limit on a dropped connection, in detail)." The rest of the line
stays.

Detail. Current: "New terminal takes the keyboard when the request starts. Until the shell is ready, explain that typing
is discarded. Never pass it to the previous tab, save it or replay it." New:

> New terminal takes the keyboard when the request starts. For app shortcuts, dictation and input methods the opening
> tab counts as a focused shell terminal (R-Y35VV, R-SSWX3, R-6VHWT). Until the shell is ready, keep what the user types
> in memory only, Enter included, and say that it will be sent. Send it all to that shell when its terminal first takes
> input, before anything typed later. Never send it to another terminal or agent, leave out a piece or send it twice. If
> the connection drops during the send, the shell may have received only the beginning. Nothing is resent, as for
> ordinary typing (R-PXT0D).
>
> Keep waiting, and send it, if the user chooses another tab of the same session or opens another new terminal there
> first. Sending then shows nothing and moves no focus. If they return to the tab before its shell is ready, the opening
> tab is normally still waiting and takes more typing (the exception is below). Once the host has confirmed the open,
> this wait has no time limit. (Without a reply it ends at the 20-second limit, R-Z6GFB.) Accepted gap (the maintainer,
> 2027-01-02), an exception to R-97RYH: if the shell exits before its tab is listed, nothing says that the typing is
> still waiting behind the other tab, until something below discards it or the window closes. On a very slow host it can
> be sent long after it was typed.
>
> Discard it as soon as the user opens another session, closes the new tab (from when the close starts), dismisses the
> opening tab or starts a Stop, Delete or Replace of this session in this window. Joining a queue counts as starting,
> and so does the press of a Stop and suspend that asks nothing about the Stop, even if its activity check then asks and
> the user cancels. Replace with starts when a press of Launch is accepted, also while it waits for a setting, and even
> if the user then takes it back. A press that opens a question at once starts it only once that is answered. Discard it
> too if the session becomes unavailable, if the wait ends without the terminal taking input, if the user chose the new
> tab from the strip before Farhelm knew it was the one they had asked for, or if one of Farhelm's own questions, about
> anything, is on screen when it would be sent. That way no command starts under a question that didn't count it or in a
> session the user has agreed to end (R-7KJS4). A Stop, Delete or Replace that an agent asked for doesn't discard: it
> can run without a card, and the window isn't told when it starts. Some input can't wait and discards everything held:
> a paste with a line break, a paste still being read when the terminal is ready or whose read fails while other input
> is held, a file, an image, text to upload, or more than about 1,000 bytes.
>
> After a discard the opening tab says so, takes no more typing and stays until the user acts. Announce that, and a
> failed, unconfirmed or late open, politely to a screen reader when it appears. The waiting text is only readable. If
> the opening tab isn't shown, or the unavailable card still covers it when the user opens another session, a notice
> that stays until dismissed names the session instead, never what was typed. If the recovery card takes the opening
> tab's place (R-S4T8H) or the session goes away, the notice says it. The discard is silent only if the user closed or
> dismissed the tab, the window reset, another window took over (R-D7EJM) or the app quit. Quit doesn't ask about it
> (R-WP6AH).
>
> The moved-on test below doesn't apply to this input. Typing during a later reconnect is dropped as before.
>
> Why: the user typed it for that shell, and looking at another tab doesn't take it back. A command must not run with a
> piece missing. A shell that is still starting can't ask for pasted lines to wait, so they would run one by one.

**R-V4P1S**, `CONTRACT/keyboard-focus.md`, detail. Current: "The shell replaces it once the reply names a listed tab, in
either order." New: "Once the reply names a listed tab, in either order, that tab takes its place in the strip, and the
shell replaces it when its terminal takes input or the wait ends. If typing was discarded, the opening tab stays and
says so. If the user has chosen another tab of the session or opened another new terminal there, what they typed still
goes to its shell without bringing them back. Opening another session discards it (R-8E0C9)." The summary stays. Its
`enforced_by` names `new_terminal_discards_early_typing`; name the renamed test, and add it to R-8E0C9's list too.

**R-Z6GFB**, `CONTRACT/terminal-tabs.md`, summary. Current: "The opening tab keeps the keyboard and discards typing
until the user dismisses it or moves away, without claiming that the open failed." New: "The opening tab discards what
was typed for the new shell, says so, and takes no more typing. It keeps the keyboard until the user dismisses it or
moves away, without claiming that the open failed. If it isn't shown, a notice reports the discarded typing (R-8E0C9)."

**R-5NHH8**, `CONTRACT/helm-connection.md`, summary. Current: "except that typing during a new shell's startup is
refused visibly, never forwarded, saved or replayed." New: "except that typing during a new shell's startup waits for
that shell or is discarded, and never acts anywhere else (R-8E0C9)." Detail. Current: "New terminal is an exception
(R-7KJS4). Explain and discard input until the shell is ready." New: "New terminal is an exception (R-8E0C9)."

**R-G9KB0**, `CONTRACT/helm-connection.md`, detail. Current: "except during shell startup (R-7KJS4)". New: "except
during shell startup (R-8E0C9)".

**R-M0DN7**, `CONTRACT/terminal-tabs.md`, detail. Current: "or while the focused terminal, or a focused text field of a
directly integrated agent's surface". New: "or while the focused terminal or opening tab (R-8E0C9), or a focused text
field of a directly integrated agent's surface". Current: "It also does nothing while the opening tab is shown
(R-V4P1S). There is no shell to close yet, and the Mac's `Cmd+W` does not delete the session." New: "It also does
nothing while the opening tab is shown (R-V4P1S), except while the strip shows the new shell as the selected tab. Then
it closes that shell as its close button does. Otherwise, including after a failure or a discard (R-8E0C9), there is no
selected shell to close, and the Mac's `Cmd+W` does not delete the session." Add the close shortcut's new test to its
`enforced_by`.

**R-DKAHM**, `CONTRACT/terminal-tabs.md`, summary. Current: "or marked IME text in the focused terminal, prompt editor
or form field." New: "or marked IME text in the focused terminal, opening tab, prompt editor or form field." Detail.
Current: "The IME case is marked text in the focused terminal or in a focused text field". New: "The IME case is marked
text in the focused terminal or opening tab (R-8E0C9), or in a focused text field".

**R-F9MX6**, `CONTRACT/terminal-tabs.md`, summary. Current: "shows the nearest surviving tab to its left (else the main
terminal); closing a background tab leaves the active one." New: "shows the nearest surviving tab to its left (else the
main terminal), except that a new tab that goes while typing waits for it leaves the opening tab selected (detail);
closing a background tab leaves the active one, except that closing a new tab also ends the opening tab that stands for
it (detail)." Detail. Add at the end: "If a new tab goes while typing is waiting for it, and the user didn't close it,
the opening tab, if shown, stays and says the typing was discarded (R-8E0C9). If the user closes the new tab in this
window, the opening tab ends as soon as the close starts, also when it already says the typing was discarded. The
nearest tab to the left is then shown as after any close of the active tab." Add the new test of closing the waiting and
the discarded tab to its `enforced_by`.

**R-TWPXK**, `crates/gui/farhelm-gui/src/focus/CONTRACT.md`, summary. Current: "The terminal drops input-method commits
while the capture slot is armed." New: "The terminal, the opening tab included (R-8E0C9), drops input-method commits
while the capture slot is armed." Detail. Current: "The terminal's input handler drops input-method commits". New: "The
terminal's input handler, which the opening tab shares, drops input-method commits".

**R-Q3Z6C**, `CONTRACT/attachments.md`, summary. Current: "enabled only while a terminal or a directly integrated
agent's surface has focus." New: "enabled only while a terminal, the opening tab (R-8E0C9) or a directly integrated
agent's surface has focus."

**R-Q43TG**, `CONTRACT/notifications-alerts.md`, summary. Current: "earlier attention does not." New: "earlier attention
does not, except that typing into a new shell tab before it is ready counts when it is sent (detail)." Detail, add at
the end: "Accepted gap: what the user types before a new shell is ready counts when it is sent (R-8E0C9). It can
withdraw an alert that began after they typed it, even if they have since gone to another tab or app."

**R-KAMR0**, `CONTRACT/session-status-row.md`, detail. After the existing accepted gap add: "Accepted gap: what the user
types before a new shell is ready clears the mark when it is sent (R-8E0C9), even if the mark appeared after they typed
it and they have since gone to another tab or app."

**R-7KJS4**, `CONTRACT/destructive-consent.md`, summary. Current: "The opening tab takes focus immediately and discards
early typing." New: "The opening tab takes focus immediately. Early typing reaches its shell only once the tab is listed
and ready, never while one of Farhelm's own questions is on screen, and not if the user has started a Stop, Delete or
Replace of the session in this window since pressing New terminal (detail)." Detail, last paragraph. Current: "The app
selects the opening tab immediately, but the user cannot type into it before it is listed and ready. Early typing is
discarded and explained." New: "The app selects the opening tab immediately, but nothing typed there reaches the shell
before the tab is listed and ready, or while one of Farhelm's own questions is on screen. If the user starts a Stop,
Delete or Replace of this session in this window after pressing New terminal, nothing still waiting there reaches it at
all (R-8E0C9 says what counts as starting). One that an agent asked for isn't covered: it can run without a card, and
the window isn't told when it starts." The accepted gaps and their reasons stay word for word. Its `enforced_by` becomes
`test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::ending_the_session_discards_early_typing, review`.

**R-VDCN9**, `crates/gui/farhelm-gui/src/focus/CONTRACT.md`, summary. Current: "(a terminal, or a directly integrated
agent's drawn prompt editor or the text field of its open form, R-YC4WY)". New: "(a terminal, the opening tab, or a
directly integrated agent's drawn prompt editor or the text field of its open form, R-YC4WY)". Detail. Current: "a
terminal when it holds focus and has marked text, or". New: "a terminal or the opening tab (R-8E0C9) when it holds focus
and has marked text, or".

**R-V5WP6**, `crates/gui/farhelm-gui/src/layers/CONTRACT.md`, summary. Current: "for a refused tab close, for a host
command (R-1AZV3)". New: "for a refused tab close, for typing discarded out of sight (R-8E0C9), for a host command
(R-1AZV3)". Detail. Current: "A refused tab close carries the session's title and the host's message so too." New: "A
refused tab close carries the session's title and the host's message so too. A discard of typing out of sight carries
the session's title the same way, and never the typed text."

**R-53H0K**, same file, summary. Current: "that reports in a notice, and for a refused tab close stay posted across
resets until dismissed." New: "that reports in a notice, for a refused tab close and for typing discarded out of sight
(R-8E0C9) stay posted across resets until dismissed."

**R-HNHN8**, same file, summary. Current: "that reports in a notice, and each refused tab close has its own banner
identity." New: "that reports in a notice, each refused tab close and each discard of typing out of sight (R-8E0C9) has
its own banner identity." Detail. Current: "and each refused tab close has its own banner identity, so". New: "each
refused tab close and each discard of typing out of sight has its own banner identity, so". Add
`discarded_typing_posts_one_notice_per_tab` to its `enforced_by` and R-53H0K's.

**`spec-lore/HISTORY.md`**: add a dated entry for R-8E0C9, R-V4P1S, R-Z6GFB, R-5NHH8, R-7KJS4, R-F9MX6, R-M0DN7, R-Q43TG
and R-KAMR0 beside the 2026-12-26 one, which stays. Say that the 2026-12-26 decision discarded early typing and also
ruled out sending it later (triage outcome `typing-after-new-terminal-goes-to-agent.md`), that the maintainer reversed
both for a newly opened tab, and why opening another session, an open question and starting a Stop, Delete or Replace
still discard. Say that the maintainer chose to send after a move to another tab of the same session, accepting the
attention gap, with no limit on that wait, nothing that says it is still waiting if the tab is never listed, and a
notice for what isn't sent out of sight, and that what an agent asks for doesn't discard. Selecting the tab at once and
rejecting a kept draft still stand. Name this plan as the source. Don't edit the council's decision record or the triage
archive.

### Concerns

- R-3BX7G (supervisor wire), R-6D400 (terminal and agent host wire): no. The same messages go to the same stream, later.
- R-ZM4W8 (persisted state), R-QMPWJ (running sessions): no. Held input is in the app's memory only.
- R-RDJKN (release site), R-C5698 (installer and updater): no.
- CLI surface or what an agent sees: no. Agents' terminals never hold input.
- Outbound connection, credential or trust decision: none. Held input could be a password typed early, so it stays in
  memory and out of logs (R-8E0C9).
- Destructive action: no new one, but held input touches consent, and the text of R-7KJS4 changes. The maintainer
  approved both texts.
- Per-harness or per-provider branch: none.
- Short UI operations: opening a tab selects its own tab and refuses a second one for the session while the request is
  pending. Leaving remains allowed, as R-V4P1S already requires. Several new tabs can then wait at once, each with its
  own input and shell, so they can't be confused.
- Manifests: add to `implements_rules` R-Q43TG in `crates/gui/farhelm-gui/src/terminal/CONTRACT.md`, R-8E0C9 in
  `crates/gui/farhelm-gui/src/voice/CONTRACT.md` and R-7KJS4 in `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (which
  also owns the notices and already declares R-8E0C9's part). The others this touches (session_pane, prompt, focus,
  session_list, `launcher/launch`, and store, which owns `operations.rs`) already declare the parts these rules are in.
  No `depends` entry is missing. Run `python3 -B scripts/spec-for check`.

## Release note

When you create a terminal tab next to an agent, you can now start typing immediately and keystrokes will be delivered
once the terminal opens.
