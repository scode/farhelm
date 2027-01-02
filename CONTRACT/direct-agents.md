+++
kind = "area"
scope = "Experimental directly integrated agents (Antigravity (Farhelm), Claude (Farhelm) and Codex (Farhelm)): experimental marking (prominent in the launcher, quiet in open sessions), the terminal-styled direct-agent surface and its ask bar, startup and readiness, prompt queue and copy, escaping, host-side durability, the bounded journal and its gap notice, the transcript after exit, shell tabs beside it"
+++

# Directly integrated agents

For Antigravity (Farhelm), Claude (Farhelm) and Codex (Farhelm), Farhelm speaks the agent's protocol and draws a
terminal-styled transcript with a local prompt editor. All three are experimental. Their launch choices are in the
harness-antigravity, harness-claude and harness-codex parts. Raw terminal mode stays the primary way to run every agent
(R-B9WN9). The launch-agent-options, session-creation and agent-cli-launch parts cover launching them. Their alerts are
in notifications-alerts.

## Summary

**Experimental, and marked as such**

- R-X7A0R: Directly integrated agents are experimental and marked so: prominently in the launcher (an Experimental badge
  — amber at rest, inverse contrast on accent-filled selected chips or highlighted rows — wherever the user chooses the
  agent and on Restart with's held agent, with "Experimental" in each badged place's accessible name, plus a
  non-focusable amber warning callout note below the agent chips or held agent when selected; exclusions and wording in
  detail), quietly in open sessions (the Agent tab's exp chip and a dim first-line notice), and on their own Settings →
  Agents page; the agent CLI listing gains no field (R-WF3TF).
- R-GB343: A directly integrated session's main surface is the direct-agent surface, not a terminal; its shell tabs are
  ordinary terminals in the session's directory.

**The surface**

- R-P2FZ3: The surface is local and terminal-styled: flat monospace rows in the terminal palette, a conversation shorter
  than the pane standing right above the prompt with the spare space above it (gone once it fills the pane, detail), a
  2-cell status gutter, each sent prompt on a full-width tinted band, collapsible tool, thought and recording rows
  (R-MQKCY) that take one line while folded, and one activity line pinned above the prompt showing the agent's state
  with the open turn's elapsed time beside it (labeled `turn` while a request or a form waits), the current operation,
  the selected unfinished tool call's elapsed time beside its title after five seconds, and plan progress (`plan n/m`),
  and gone while a ready agent is idle (R-0STE1). Once the conversation overflows, offer a scrollbar and a button to the
  newest rows, and hold the reader's place during selection (detail). Show reasoning from Codex and Claude only as
  summaries they supply. Pin live subagents above the activity line, with an overflow count. Claude's rows can include
  reported progress. Name Codex's by task path when available, without one leading `/root/` and keeping nested names.
  Hover shows a row's name and any known assignment or progress, except while a request or form waits. Between turns
  show work continuing in the background without a turn clock. A rounded elbow, green once the agent is ready, joins the
  draft to the settings on the editor's top edge (R-QHC43), and the caret is a steady green block (detail). The activity
  line's spinner moves while the agent works, hasn't picked a prompt up yet or is stopping, or a prompt is on its way to
  an idle agent, and a steady mark stands in while the line says that a request or a form waits, once a turn runs on
  after a stop, and while a setting change or `/clear` goes unanswered (when nothing moves is in detail). Each
  uninterrupted stretch of thoughts and tool calls in a turn folds into one initially closed work-group row; inside an
  open work group, consecutive successful reads and searches fold together. Manual folds stay put for retained thoughts,
  calls, outer and inner groups, and recordings, even after a group loses its first members on reattach. Replies and
  thoughts keep their identity through corrections. A steer closes the work group and leaves the turn open. Say quietly
  under a message what it still waits for, and until Claude picks a prompt up say so in place of `Working` (detail). A
  turn starts without a divider. On a normal end, when the turn duration is known, a single uncut work group settles to
  `Worked for <compact duration>` and split or cut-start work shows `Turn <compact duration>` on the last group
  (otherwise counts or `Thinking details` remain); a plain reply with no work leaves no completion row, and a normal
  stop known to have had neither work nor reply leaves a quiet `Turn complete` row (with compact duration when known,
  e.g. `Turn complete · 4s`) unless a prompt comes right after it. Manual compaction leaves no turn row (R-KYVNC). An
  overtaken turn leaves no completion row, keeps neutral counts (or `Thinking details`) with no duration, keeps tools
  still running from it active rather than `unfinished`, and updates them in place as results arrive, across reconnects
  too. A prompt that a Claude hook blocked says so with the hook's reason and leaves no completion row. Cancelled,
  refused, limited or failed turns and a lost connection say what happened.
- R-Z2PG9: Withhold the whole Codex (Farhelm) answer, questions included, for `hide`, `block` or an unrecognized
  moderation directive. Show it only for version 1 `show`, absent moderation metadata or an explicit report of no
  moderation without a directive. Withdraw any preview in the same update, including from copy, search and assistive
  technology. Apply the same rule on replay.
- R-MQKCY: A recording dictated into a prompt shows in the transcript as one line,
  `Voice prompt · <file name> · <m:ss>`. Opening it shows the instruction Farhelm inserted and the file's full path.
  Fold only an instruction Farhelm recorded inserting and the user left unedited. Everything else in the prompt stays
  visible there. A prompt on its way or queued keeps one row, which names the user's own text first (detail).
- R-3WY57: Age a visible reply block from its latest text, corrections included, with that instant in the viewer's local
  time on hover. Later work never makes an earlier reply younger. Show elapsed turn, tool, subagent and pending approval
  time separately, freezing each known span when it ends. Turn time includes waits and counts overlapping work once.
  Keep times the host retained on reattachment (checkpoint limits in detail), omit unknown times and never date old
  output by replay, recovery or display time. Use the session age buckets for replies and for the row a settled form
  leaves, compact spans (zero-padded seconds under 1 hour and seconds omitted at 1 hour and above: `0s`, `48s`,
  `1m 00s`, `1m 03s`, `1h 02m`) for frozen turn durations on settled work-group headers (`Worked for …`, `Turn …`) and
  quiet empty-turn completion rows (`Turn complete · …`), whole seconds rounded down in unpadded units with none dropped
  (`0s`, `59s`, `1m 5s`, `1h 0m 0s`, `25h 0m 0s`) for the pinned activity line's turn time and its tool call time, which
  shows from 6 seconds, and for a message's wait, and `m:ss` or `h:mm:ss` for tool drawers, approval waits, and abnormal
  stop rows. Outer work groups carry the turn's frozen elapsed time (never summed tool time); inner exploration groups
  have no group timer and expanded drawers show each tool's own time. Expose current values and exact reply times on
  demand to assistive technology without announcing each tick. Omit the turn span of an overtaken turn, and spans with
  lost continuity, unavailable starts, inverted completion times or tools first seen complete. Trimming a row alone
  never invalidates a retained start. Clock skew and unusable clocks are covered in detail.
- R-0STE1: The surface shows connecting, starting, ready, or failed-to-start status with a distinct ready transition
  (`/clear` and lost connection in detail). Manual compaction counts as work even without a prompt turn.
- R-N40W8: A pending permission request pins above the editor or open form showing the exact untruncated action and
  options (details the agent puts only in its private fields are not shown; accepted, detail). Keys and clicks that
  answer act only on the shown request and option on the current connection after a 400 ms guard measured from an
  uncovered, visible presentation in an active window, except that Escape's stop, which can only refuse, acts on the
  request shown without it (R-ATSYP), though between turns not while an approval card waits, and they require fresh
  keypresses and ignore the second and later clicks of a double-click. Restart the guard whenever the editor empties.
  Plain letters and digits type in chat. Enter there never answers. Tab focuses the first answer without selecting one.
  Enter answers only on the option selected with Up or Down while it still has focus. Clear the selection on a draft
  edit or send, loss of button focus, window deactivation, covering or hiding the bar, a reconnect or a changed request.
  Direct shortcuts need no selection. Escape returns to the active form field or draft. Alt or Option plus a digit still
  answers from the editor. The answers are dimmed and the line of answer keys is blank while the bar takes no answer,
  except that the line says why while an approval card holds it back (detail). Copy takes the full request shown, with
  the agent's text raw, and warns on hover about hidden characters. It works while answers are held back. An inert
  surface has no Copy. An answer key consumed by dictation (R-6VHWT) neither answers nor selects an option. A permission
  request, including one from a linked subagent, takes precedence over a form on the activity line without taking focus.
  Each offered form action that sends an answer waits for the same guard and ignores later clicks of a double-click
  (R-YC4WY). While these actions cannot run, their buttons dim and the footer key hint goes blank without moving the
  buttons. On a live form with no answer on its way, a waiting approval card is explained there, in hover help and in
  spoken names, leaving validation errors in place.
- R-YC4WY: An agent can ask the user to fill in a form. The form takes the prompt editor's place, as escaped plain text
  without links, warns against secrets where it takes text, and offers only the actions that request supports. A
  nonblocking form stays put away until opened and never causes Waiting or holds up ordinary input. Any outstanding form
  prevents manual compaction. A blocking form opens by itself only over an empty editor that Replace hasn't made
  read-only (R-DEXZZ). It opens the first time it is in view, uncovered, while focus is in that editor and the user has
  left it alone for 400 ms, or at once on switching to a session whose form already waits and whose editor is empty and
  editable. What the user types before taking it up stays their prompt. Otherwise the activity line offers Answer. While
  a permission request waits, a closed form stays closed without Answer and any automatic opening decision waits. A
  permission request leaves an open form visible and editable. Say how many lines remain below without moving the
  buttons. Each time the form opens or changes step, bring an option already selected there into view once. Name only
  the keys that act where focus is. Hide the hint when focus leaves a form the user has taken up. Tab reaches the
  permission answers. Escape there or answering returns to the same field if still current, keeping newer edits. A
  choice with an independent optional text can send both. A write-in alternative replaces a listed choice. A form that
  could grant access requires explicit selection, review of the full scope and a separate Submit. Nothing is sent
  without an explicit action after R-N40W8's guard. One row that opens keeps what was asked and answered. Keep partial
  answers across session switches while the same form waits. When a form's text box opens with text in it, the agent's
  suggestion included, put the caret at the end. If quitting would discard those answers, name their sessions and allow
  cancellation (R-WP6AH). Chat stays chat (detail).
- R-ATSYP: While Antigravity (Farhelm) changes permissions, refuse new prompts before queueing, explain the wait and
  keep the draft, files and recordings without automatic submission. The host refuses new prompts while 64 or more sent
  prompts have no sign of a read (R-ACCKR). Prompts typed in a connected session go straight to the host's single prompt
  queue, except during manual compaction (refuse sends, steering and Queue, R-KYVNC) or while `/clear` opens a
  conversation. In the latter case the app holds them for that conversation or gives them back (closing the app loses
  them). The host's queue survives session switches, app restarts, disconnects and supervisor restarts. Say under a
  message what it waits for: an answer to the main agent's permission request, the end of the turn, the agent's current
  step, or a sign that the agent picked it up, including after reconnect (R-P2FZ3). Show a slow take-back as pending
  until settled. Once the agent is ready or the turn ends, the host gives it everything waiting at once, in order and as
  one turn, so that it reads all of it before acting on any (Claude's split by sender and Antigravity's own commands in
  detail). During a turn Enter never waits for it to end. Antigravity (Farhelm) takes the message at once and ends its
  open turn (R-7SXR6). Codex (Farhelm) and Claude (Farhelm) add it to the open turn, while Queue or Ctrl+Enter waits for
  a new one (R-H7VBZ). Claude reads it within moments, since running commands and subagents make way by going to the
  background. A message for Codex's open turn comes back if that turn ends before it goes out. One that Claude didn't
  get to opens its next turn. From a focused permission answer Escape only returns to the active form field or draft
  (R-N40W8). Otherwise Escape takes back the newest queued prompt shown, with its available attachments, into an empty
  editable editor or otherwise into prompt history. A newer prompt of the user's own still on its way comes first.
  Escape takes it back if waiting and stops its turn if running. Skip prompts already asked for on this attachment. With
  none, Escape stops the agent, whatever the editor holds and also while a form waits, one action per fresh press
  (`Ctrl+C` and edge cases in detail). Interrupting Claude (Farhelm) can stop background agents but can leave commands
  running. Use Stop to end the session. A stop or take-back interrupted by a reconnect leaves a note if the refreshed
  session doesn't show that it worked. The note stays until the user acts or the session shows otherwise. Nothing is
  retried (exceptions in R-A70GF). When Escape or Ctrl+C tries to stop work while disconnected, say this press did not
  stop the agent. Send nothing and never retry it. Keep any separate note about an earlier stop. The built-in `/clear`
  refuses a nonempty queue (R-QHC43). These key actions apply only to presses and repeats that dictation has not
  consumed under R-6VHWT. While a blocking form waits (R-YC4WY), Enter keeps the draft and says why and Ctrl+C doesn't
  stop the turn. Escape puts an open form away first. A child permission alone leaves root messages free to go out.
  Restart starts with an empty queue. The host warns about each prompt the agent did not get or may not have got and
  keeps its text for Up, even across Restart, until a new conversation opens or the oldest entries give way with a
  warning (128 prompts, 1 MiB encoded, exceptions in detail). While a sent or returned message remains in history, Up
  restores its available files and recordings, even files alone. It sets the draft and its files aside and sends
  nothing. Recalled and returned messages start with the caret at the end. Up and Down move through wrapped rows before
  stepping through history, except that consecutive history steps keep browsing until the user edits or moves the caret
  or selection. Stepping back out restores the draft's caret and selection. Name each known missing file and count the
  rest. After a host reboot the app keeps the last queue it saw in memory for copying, with delivery marked unknown when
  the host cannot settle it. While Replace holds the editor read-only (R-DEXZZ), Up and Down skip history. Copy a
  selection with Ctrl+C on Linux or Cmd+C on Mac. With no selection, Ctrl+C does nothing over draft text and keeps its
  usual stop behavior in an empty editor unless a blocking form waits.
- R-85GG7: Drag to select displayed text by character in either direction across wraps, paragraphs and cells.
  Double-click a word. Terminal word separators end it, so hyphens stay inside. Double-clicking a separator selects only
  that character. Whitespace selects nothing. Triple-click a logical line or table cell. Keep grapheme clusters and
  visible escapes whole. Dragging from a double- or triple-click extends by that unit and keeps the first unit.
  Switching tabs or sessions or losing window focus cancels an unfinished gesture. Finish a nonempty selection to copy
  it once and keep it highlighted for Copy. A drag never acts as a click. A click that acts on a control or link takes
  precedence and later clicks in that series select nothing. Preserve the selected text through reflow and output
  appended after it. Drop it on replacement, withdrawal, clipping away selected text or changes to rows above it except
  a new work-group summary. Also drop it on folding, unfolding, address reveal, a replacement snapshot or the pane going
  inert. Never copy stale text. Keep the selection on an append to its last row only if the item, displayed prefix
  through the selection, cell boundaries and both character boundaries stay intact. See R-Z6HX9 for folded rows and
  tables.
- R-Z6HX9: Replies render as styled monospace markdown with clickable web links and file paths (never touching a visible
  escape, R-TVR0D), subject to destination disclosure (R-99F5K) and Mac Cmd-click tunneling (R-EAST9), whatever the
  terminals' web link choice. Style reply heading levels 1 to 3 distinctly and levels 4 to 6 alike. Thoughts style only
  emphasis and inline code (detail). Of labels that differ from their targets, only qualifying Markdown web labels
  (R-NFHM0) open directly after full hover disclosure. A valid early click or one whose panel cannot fit reveals just
  that occurrence's address and never opens it. Right-click offers the same disclosure and eligible routes in a menu.
  Only Copy link copies the serialized URL independently of visible row text, including with a visible warning when the
  destination cannot fit. Other differing labels and shortened paths toggle the full line (the drawer for a tool title),
  leaving qualifying labels alone. Name the full path or target to assistive technology even when closed. A link moved
  under the pointer by a reveal or toggle, or by opening or closing any other drawer, a work group or an inner
  exploration group, waits for pointer movement (whole-target and fold rules in detail). Keep an unfinished or
  unsupported inline `[label](target)` literal, including the path. While a folded row doesn't fit, its counts and
  status included, its links do nothing. Only fully visible table targets act. A link moved under the pointer by table
  layout or panning waits for pointer movement too. Retire stale links and selections on a rewrite. Copying gives the
  selected part of what the surface shows. Select displayed text in a folded row by character. Omit the clipped tail and
  the pane's cut mark. Keep shortened paths as shown. Work-group headings select and copy as one full summary. Never
  include hidden bodies. Select and copy the displayed text without separate status or time labels, including on settled
  forms. Work-group counts remain part of the summary. In a table (R-PW8TS), copy the selected portions of the first and
  last cells and all explicit cells between them in reading order, including those outside the viewport. Inside one cell
  copy only the selected text. Separate explicit cells with tabs and rows with newlines. Keep explicit empties, omit
  implicit trailing cells, syntax, padding and wraps, and treat a surplus line as escaped literal text. Copy table takes
  the completed table including headings without reply metadata. Neither includes a destination hidden behind a closed
  label. Keep the selection on an append within its last row only if the item, displayed prefix through the selection,
  cell boundaries and both character boundaries stay intact. Drop it on other edits through that row except a reworded
  work-group heading above it. Apply R-85GG7's clipping, fold, reveal, snapshot and inert surface rules too.
- R-PW8TS: Only assistant replies render pipe tables. Require a complete matching header and delimiter in one quote
  context outside code, never joining across blocks or gaps. A table indented by four or more columns needs the same
  indentation on every line, and is drawn that far in (limit in detail). Keep streaming tails visible, absent trailing
  values empty and surplus rows literal. A completed pipe-free line ends the table. Keep aligned columns at every width,
  wrapping within cells first. Start column widths from the header and first complete rows and refine them as later
  complete valid rows arrive, using spare space first, moving live only for a material height improvement without
  introducing horizontal pan from a late long value alone (a genuinely wider unbroken glyph still bypasses the live-move
  gate and cooldown), pausing automatic moves across all tables in the transcript during a selection drag or link press
  and on that table during a scrollbar drag or table pan (including momentum) until end, cancellation or focus loss
  (explicit pane resize or text-size changes refit immediately, holding the active allocation strategy across an
  oscillating resize drag until rest), and solving once when the table closes (never on silence or across a gap) so live
  streaming and replay match at the same settled width. Size rewritten tables afresh. Pan each table by horizontal
  gesture, Shift+wheel, draggable scrollbar, a click on a side arrow or keyboard. Show where more remains. Vertical
  input always scrolls the transcript as over prose, even over the rail. What is left of a table's pan never moves
  another table or the transcript (when a pan ends is in detail). Keep one accessible and selectable header, with values
  in reading order and column context even outside the view. Pin it to the top of the view while the table's rows scroll
  by, unless it is taller than a quarter of the view. It yields to the table end without taking space, hiding actions or
  changing how far the wheel moves the transcript. The page keys go less far where they have to, so that no row passes
  behind it or the scrollbar unseen, and a drag onto it from elsewhere selects only to the start of the first readable
  row below it.
- R-TVR0D: Every piece of host or agent text in the surface, controls and transcript alike, is escaped (R-07RYQ). The
  host first removes terminal color and cursor codes, and progress text a carriage return overwrote, from the agent's
  stderr and from command output, never from permission requests, their drawers, pending calls or diffs. For ACP this
  requires a known execute call and an explicit running or finished status (see detail for redraws and adoption).
- R-Q52B9: A directly integrated agent's transcript and prompt editor draw at the terminal text size and step with it.
  Transcript times, stats, quiet notices and the values on the prompt strip are one point smaller, down to the smallest
  terminal size (in a pane too short beside a request, values under their labels are at most control size, detail).
  Labels and controls keep the size of the app's controls (detail). The surface counts as an open terminal for the text
  size shortcut.
- R-QHC43: When a clear would change permissions, name the restored setting in the built-in row. If unseen, Enter
  reveals it and only a fresh Enter proceeds. Name it again on opening. Keep Skip permissions visible beside
  Antigravity's mode and on every row, even without a current mode. Typing `/` at the start of a single-line prompt
  opens a non-focusing menu above the editor and ask bar with built-ins (`/model`, `/effort`, `/permission`, `/clear`
  and, where supported, `/compact`) and agent commands (excluded names, Escape, fragment reopening and setting choices
  in detail). For Claude (Farhelm), omit unavailable `/model` and `/effort` rows but reserve both names. On a typed
  attempt explain Restart with… and send nothing. When Clear comes first, leave a bare `/` unselected. Keep commands
  visibly and accessibly distinguished by origin (Farhelm's mark vs. the session's harness mark, quiet section headers,
  truncation-safe origin labels, and screen-reader origin prefixes); on duplicate names such as `/clear`, Farhelm's
  built-in always lists first and takes precedence on a typed name plus Enter, subject to the presentation guards in
  R-G9FHQ, unless an agent command was explicitly picked, completed or recalled. A picked agent command or choice the
  agent isn't listing is refused, never replaced. A nonblocking form leaves slash commands available except for Compact
  (R-KYVNC). Farhelm's `/clear` starts a fresh conversation only when the agent is ready, no turn, permission request,
  blocking form or waiting message stands in the way and the connected conversation has been on screen. Opening one
  removes the old conversation's undelivered messages from Up (R-ATSYP). Otherwise it changes nothing, keeps the draft
  where the app can tell, and says what is in the way. When the app refuses `/clear` because of work, a message, a
  permission request, a question, a setting change or another clear, remove that explanation once its reason changes or
  ends, even if something else still blocks the command. Leave other warnings alone and never retry the command.
  Background work alone allows `/clear`. Warn in the new conversation what keeps running and how to end it with Restart
  or, when unavailable, Stop. A `/clear` or setting change interrupted by a reconnect leaves a note if the refreshed
  session shows it neither done nor pending. The note stays until the user acts or the session shows otherwise. Nothing
  is retried (exceptions in R-A70GF). The app can ask for a clear after Escape targeted a message on its way (the host
  still checks). If a reconnect leaves delivery uncertain, say so and keep the text under Up (R-A70GF). The prompt strip
  shows a pill naming a pick when the menu isn't drawn. After any pill, lead with the session's short agent name when
  known, even before settings arrive. Keep that identity accessible once in full even if hidden (mark and fit in
  detail). Show reported settings only, except that Codex (Farhelm) shows the host-accepted Model and Effort together
  immediately. Show a staged Codex permission with `Next turn` even while idle. Distinguish acceptance from a settings
  report (R-072SE). Hover Model, Effort or available Permissions to preview choices, or click or use the keyboard to
  choose without disturbing the draft. Leave a known unsent idle Model or Effort pick unqualified. Show other pending
  and unconfirmed picks with a muted status where it fits (detail). Keep confirmed values available during work, explain
  when idle picks expire and give retry advice once if verification fails. Refuse `/clear` while checking a switch after
  a turn (timing in detail).
- R-KYVNC: Offer Compact only with live support. Require an explicit choice presented for this draft and an idle
  conversation. Keep editing, Stop and answers available. Show one accessible result beside the editor with a safe next
  step on failure or uncertainty. Preserve drafts and the conversation, pause submissions through resolution, and never
  retry automatically (guards and recovery in detail).
- R-3VV6W: While connected, ready and still open, Antigravity (Farhelm), Claude (Farhelm) and Codex (Farhelm) show the
  last available context reading for this run, conversation and model on the prompt strip, even when idle or waiting for
  an answer (resets and size limits in detail). Use spare space only, dropping the eight segments before the percentage
  (rounding in detail). Use dim fill and text, amber from 75% and red from 90%. Give exact counts on hover unless that
  would cover a request or form, and to assistive technology even when the reading doesn't fit. Keep the hover fixed
  while open. Add no Tab stop or announcements. Infer no token totals or compaction threshold. Codex shows the latest
  call's token count as a proxy for context used. Mark Codex manual compaction and Claude estimates. Withdraw even
  frozen help at compaction start. Hide usage during compaction and after uncertainty until a fresh report. By
  successful completion show fresh usage or say it is unavailable. Keep a valid reading through supervisor updates when
  it fits, subject to the usual reset and size limits.

**Durability and the transcript**

- R-RRTQ6: The agent runs on the session's host in a process of Farhelm's own, so a turn continues through supervisor
  restarts and while the desktop app is closed or disconnected.
- R-VVYHG: The host keeps a bounded transcript in memory only; output lost past its bound shows as an output-gap notice.
- R-0HQSX: After the agent exits, is stopped, or fails to open or keep its protocol session, its transcript stays
  viewable in the session and a calm status line replaces the prompt editor. When a ready agent that has no Error yet
  ends with a nonzero exit code or a signal, and no Stop, Restart or Delete caused it, the transcript shows the last
  error output it wrote since becoming ready, if any, just before the exit. Keep unsent draft text copyable in memory on
  that session, retain the draft on Restart and warn before a Replace the user starts strands text covered by R-WP6AH.
  While a Replace the user started runs, has timed out waiting for the host or waits for inline YOLO confirmation, keep
  the live editor mounted and read-only with the draft copyable and a short note explaining why. While YOLO confirmation
  waits, offer Cancel beside the box (busy while an answer is in flight, R-GYPW2).

## Rules

### R-X7A0R: Experimental marking

The launcher is where a user chooses the agent, so its marking is prominent. The places where the user chooses the agent
are the agent's chip, its search results in the wide and narrow layouts (the agent type, its catalog and past-launch
models, and templates that choose it), the model list's rows that name it, and recent setups that ran it; Restart with
also badges its held agent. On an accent-filled selected chip or highlighted row, the Experimental badge uses inverse
contrast styling instead of amber so it stays readable against the selection fill (R-QXVGM). Post-selection text that
names the agent (the initial prompt's placeholder and note, the model field's hint, More options, the YOLO question, the
main action's name) carries no badge, since the form already marks the choice on the chip (or held agent) and in the
callout below it (even when a tall scrolling body scrolls them above the pinned footer). Because the badge is a warning,
each badged place also says "Experimental" in its accessible name (R-R6TZG). In Restart with the held agent stands where
the agent chips stand, so the callout sits below it. The callout says the integration is early, not yet expected to give
a good experience and may change or break between releases, and points to an agent in terminal mode for everyday work;
it is a note rather than an alert, since it says nothing new after it appears, and takes no Tab stop (R-E3V4R). Its
words name no agent, since what is experimental comes from the agent type alone (R-48XTJ).

In an open session the marking stays quiet: it costs no steady-state height in the session view (R-HD5JQ) and keeps its
top row's fit (R-57121). The empty-fleet Welcome pane leaves experimental agents out (R-TSY1J). The agent CLI identifies
these integrations by display name alone (`Antigravity (Farhelm)`, `Claude (Farhelm)` or `Codex (Farhelm)`). Its listing
gains no field (R-WF3TF).

enforced_by: test:crates/farhelm-proto/src/launch.rs::antigravity_acp_borrows_antigravity_models_and_is_experimental,
test:crates/farhelm-proto/src/session_launch.rs::codex_direct_has_a_separate_launch_identity,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_direct_agents_main_surface_is_its_transcript_and_its_tabs_stay_terminals,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::an_experimental_agents_tab_help_names_no_agent,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::an_experimental_agent_is_badged_and_warned_right_under_the_agent_choices,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::an_experimental_agents_result_is_badged_wide_and_narrow,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::an_experimental_agents_models_are_badged_wide_and_narrow,
test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::an_experimental_agents_recent_setup_is_badged_wide_and_narrow,
test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::an_experimental_recent_setups_folder_has_its_own_line_when_narrow,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::a_direct_agents_held_harness_is_badged_and_warned,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::experimental_rows_are_flagged_named_and_explained,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::an_experimental_template_is_badged_in_the_start_column_and_results,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::an_experimental_agents_model_list_rows_are_badged,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::a_direct_agents_clone_and_replace_with_warn_right_under_the_agent_choice,
review

### R-GB343: The main surface and its shell tabs

The session's agent decides which surface it has; a viewer never chooses. Shell tabs open in the session's working
directory and behave as in any other session.

enforced_by: test:crates/farhelm-proto/src/lib.rs::only_directly_integrated_kinds_stream_as_direct_agents,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_shell_tab_runs_beside_a_direct_agent_and_survives_its_restart, review

### R-P2FZ3: A local, terminal-styled surface

Rendering, scrolling, selection, copying, folding and prompt editing happen in the desktop app, so none of them waits on
the host. What the agent does between two things worth reading takes one row: every uninterrupted stretch of thoughts
and tool calls folds into a work group that starts closed, so the prompt and the answer stay close together. Anything
else ends the stretch and stays where it happened: a prompt, a reply (including a short one in the middle of a turn,
since nothing marks it as progress), an answered permission request, a settled form (R-YC4WY), a notice, lost output, a
Restart, and a turn's start or end. The one exception is the notice that the host refused something the user just sent:
a reply or a thought that is still arriving goes on as one piece, and the notice stays below it. A request that still
waits is never inside a group. A failure shows on the closed row as an amber count. It neither opens the group nor turns
the row red.

Opening a work group shows its thoughts and calls in the order they happened, on the transcript's own scrollbar. Only
there do consecutive successful reads and searches within one turn fold together. Opening that inner group shows each
call with its own drawer. A fold the user changes stays as they left it, and closing the outer row changes nothing
inside it. That includes both group folds for surviving members even if the start of the group drops out of the
transcript, locally or on reattach (R-W4Y0S). Identify replies and thoughts by the host's IDs (R-5B6V2), even when the
start of a turn is missing. A newer revision can add text, replace the item in place or withdraw it. Recompute the work
groups and their counts from what remains. Keep the reader's place on surviving content.

A message that joins the open turn in Codex (Farhelm) or Claude (Farhelm) ends the stretch of work above it without
ending the turn. For Codex (Farhelm) and Claude (Farhelm), show reasoning only when the agent supplies an identifiable
summary (R-ZE9PQ). Show a command's exit code when reported. A proposed file change can be revised before it succeeds or
fails. Show the paths and patch with its current status, without counting the turn's cumulative diff as another change.

A folded thought, tool, group or recording takes one line at every pane width. A line too long for the pane is cut at
its edge and wraps in full once the row is open. A work group's row stays one line even then, shortened so that a
failure stays readable (R-F20D9). No row marks where a turn starts. After a normal end the work's own row carries the
turn's duration (R-3WY57), so there is no second row to say it is over. An answer that took no work needs none either.
Manual compaction shows `Compacting…` in the activity area without a prompt, bullet or completion row. A turn that ends
normally with neither work nor a reply leaves a quiet `Turn complete`, unless output was lost or its start is cut away,
since what is missing may be what it did. It leaves none either when the next thing in the conversation, apart from a
refusal of something the user sent, is another prompt, so older transcripts recorded before overtaken turns had their
own end never show a false `Turn complete` there (an empty normal turn followed by a prompt loses its row as well). An
overtaken turn (R-7SXR6) leaves no completion row at all, keeps neutral work counts (or `Thinking details`) with no
completion duration, keeps tools still running from that earlier turn shown as active rather than labeled `unfinished`,
and updates those tool rows in place as results arrive, including across reconnects. One saved before overtaken turns
had an end of their own was recorded as a normal end and still reads as one, with its time. A cancelled, refused,
limited or failed turn and a lost connection each say so in their own words.

A message that the agent hasn't taken says why on a dim line right under it. A message sent to Codex or Claude during a
turn stays dim at the end of the conversation until the agent adds it there, with `Waiting for the current step · 12s`.
One that waits for a new turn shows as queued with `Waiting for the turn to end · 12s`. Both lines start after 3
seconds. A prompt that opened Claude's turn but shows no sign of being read says `Not picked up yet · 1m 20s` after 10
seconds. A message sent to Antigravity during a turn says `Sent, can't confirm pickup` after 3 seconds, without a time,
since Antigravity doesn't report reads. Each goes when its wait ends and leaves nothing in the conversation. Farhelm
never concludes from the wait alone that a prompt was lost, and never adds a warning about it to the conversation.

When a Claude hook blocks a prompt, a line right under it says `Blocked by a Claude hook:` with the hook's reason,
without the copy of the prompt that Claude adds, on one paragraph cut after 300 characters. It stays. If Claude gives no
reason, only the first words show. A message blocked in the middle of a turn gets the line too, and the turn goes on. In
a session started before messages could join a turn, Claude reports nothing for a message that a hook drops there.

A short conversation sits at the bottom of the pane, right above the prompt area, so the newest answer, the work under
way and the draft stay together in a tall window too. All the spare space is above it. New output takes from that space
and moves the earlier text up, never the prompt down. The space is blank and part of no row, and it changes at once,
with no animation. Once the conversation fills the pane the space is gone and it scrolls as usual, from its first line
to its last.

An overflowing conversation has a scrollbar like a terminal's. It shows while the pointer is over the conversation,
while the user drags the scrollbar and for a moment after the user scrolls. While the user drags a selection, output
arriving below it leaves the text under the pointer in place. When reading back, a button jumps to the newest rows and
counts new lines if there are any (R-Q76YA). An inert surface shows neither control.

The prompt editor has no rule and no mark of its own. The prompt strip is its top edge, and a rounded elbow, two pixels
thick, goes from the strip's left end down into the status gutter and across to the draft's first line. It says that the
settings belong to the draft. It is dim until the agent is ready and green from then on (R-0STE1), and it stays in place
when a long draft scrolls. The caret is a steady green block in the shape of the one in Farhelm's wordmark, solid where
nothing follows it on its row and see-through over a character, which stays readable. It shows that typing goes into the
draft, whether or not the agent takes prompts yet, and is never drawn outside the editor. Without focus there is none. A
selection, several carets and text an input method is still composing look as in any other text field. Where there is no
editor, under an open form or once the agent takes no more prompts, there is neither elbow nor block. No other field has
a block caret.

The activity line sits outside the transcript, directly above the recording status, the permission request or form, the
warnings, the draft's chips, the prompt strip (R-QHC43) and the editor. While a ready agent is idle it is not shown and
takes no room (R-0STE1). The transcript gives up that room when the line comes and gets it back when it goes, so the
draft stays where it is. The pane has no other status header or turn clock. Once the user has asked to stop the open
turn, the line says so ahead of everything else, and after ten seconds that the turn is still running and that Restart
ends it, or Stop where Restart isn't offered (R-3XDE5) (R-ATSYP). Otherwise, for a ready agent a pending permission
request comes first, whether or not a turn is open, and then a blocking or open form (R-YC4WY). With an open turn the
line then shows what the harness reports: the latest known unfinished tool action, then thinking if that is the current
activity, and otherwise `Working` alone. Until Claude shows a sign of reading the prompt, `Waiting for Claude` stands in
for `Working`. With no open turn it shows a prompt on its way to the agent (below), and then a setting change or
`/clear` unanswered for a second. Next comes `Working` with the count of confirmed background work (R-D2MYX) and no turn
clock. A nonblocking form put away leaves Answer on the line even between turns unless a permission request waits.

Pin up to three linked subagents above the activity line, outside the scrolling transcript. Show each one's state, name,
assignment when known and elapsed time when available. A running Claude subagent's row can include its latest progress
after any known assignment. The last tool it reported may already have finished. For Codex use the task path as the name
when available (R-ZE9PQ). Remove one leading `/root/` and keep nested names. Hovering over a row shows its name and any
supplied assignment or progress without opening the child. It shows nothing while a request or form waits. Count
additional rows and say when the list may be incomplete. Hide the rows on disconnect. On reattachment use the host's
current list, never the delegation calls in the transcript.

The turn's elapsed time comes right after the status, where the user already looks for the spinner: `Working (1m 5s)`,
then `Working (1m 5s) · run cargo test` or `Working (1m 5s) · Thinking`. When it is unknown the action follows `Working`
directly. A waiting request says what the time is of, `Waiting for your answer · turn 1m 42s`, since the ask bar shows
how long the request itself has waited. An open form is named instead, `Question`, `Questions` when it has several
screens, or `Review answers`, each with the agent's name and the turn's time. One that is put away reads
`Waiting for your answer` too if it blocks, and with several permission requests and blocking forms waiting the line
says how many. Without a known time, or between turns, `turn` goes too. No second turn clock stands at the right edge. A
tool call that has been open for six seconds or more shows its own time after its title, `run cargo test (38s)`, so a
slow command stands out. In a pane too narrow for all of it the line shortens, and can leave the tool time out
(R-F20D9). The line never times sending, thinking, working or silence. The last three have no reliable start to measure
from. The time beside `Waiting for Claude` is the turn's. A permission request or a blocking or open form takes the
place of the tool action and its time.

A prompt submitted to an idle agent shows `Sending`, with no elapsed time, from the next frame until its turn starts, a
permission request arrives, the host queues or refuses it, or the agent or the connection stops (R-F20D9). The spinner
keeps moving through quiet stretches. It also moves while the agent is stopping. A steady mark replaces it while the
line says that a request or a form waits, or that a turn still runs after a stop, and while it shows an unanswered
setting change or `/clear`. The spinner stands still under reduced motion (R-XNP4W) and while the window is unfocused or
hidden (R-4WW0S), and goes when work ends or the connection drops. Farhelm generates no summaries and carries no claim
of current activity across missing output (R-F20D9).

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests/waits.rs::a_listed_message_says_what_it_waits_for_after_three_seconds,
test:crates/gui/farhelm-gui/src/direct_agent/tests/waits.rs::a_prompt_claude_has_not_read_says_so_until_it_does,
test:crates/gui/farhelm-gui/src/direct_agent/tests/waits.rs::each_unconfirmed_message_has_its_own_line,
test:crates/gui/farhelm-gui/src/direct_agent/tests/waits.rs::waiting_for_the_agent_gives_way_to_all_that_says_more,
test:crates/gui/farhelm-gui/src/direct_agent/tests/pinned_time.rs::a_reattach_replaces_the_pinned_rows,
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::a_turn_that_does_not_stop_says_so_and_names_the_way_out,
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::a_change_shows_and_can_be_given_up_after_a_second,
test:crates/gui/farhelm-gui/src/direct_agent/tests/bottom.rs::a_short_conversation_stands_on_the_prompt_until_it_fills_the_pane,
test:crates/gui/farhelm-gui/src/direct_agent/tests/bottom.rs::a_short_conversation_stays_on_the_prompt_through_resizes,
test:crates/gui/farhelm-gui/src/direct_agent/tests/bottom.rs::transcript_scrollbar_tracks_user_scrolling_without_taking_focus,
test:crates/gui/farhelm-gui/src/direct_agent/tests/bottom.rs::a_one_line_transcript_can_drag_back_to_the_end,
test:crates/gui/farhelm-gui/src/direct_agent/tests/bottom.rs::the_scrollbar_uses_the_new_extent_on_the_frame_that_grew,
test:crates/gui/farhelm-gui/src/direct_agent/tests/bottom.rs::the_scrollbar_leaves_the_right_edge_of_a_row_clickable,
test:crates/gui/farhelm-gui/src/direct_agent/tests/bottom.rs::activating_latest_returns_focus_to_the_editor,
test:crates/gui/farhelm-gui/src/direct_agent/tests/reach.rs::a_drag_keeps_the_selected_rows_drawn_until_release,
test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::the_elbow_stays_at_the_drafts_first_line,
test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::reading_back_while_the_agent_writes_leaves_the_draft_alone,
test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::the_block_caret_shows_only_where_typing_goes,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::the_block_caret_stands_on_kits_own,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::the_block_caret_follows_kits_own_over_every_wrap,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::the_block_caret_leaves_kits_other_feedback_alone,
test:crates/gui/farhelm-gui/src/direct_agent/transcript/work.rs::the_approved_examples_get_the_headings_they_were_approved_with,
test:crates/gui/farhelm-gui/src/direct_agent/transcript/work.rs::everything_but_work_divides_it,
test:crates/gui/farhelm-gui/src/direct_agent/transcript/work.rs::only_a_turn_with_neither_work_nor_reply_ends_empty,
test:crates/gui/farhelm-gui/src/direct_agent/transcript/work.rs::a_prompt_takes_the_row_of_an_empty_turn_right_before_it,
test:crates/gui/farhelm-gui/src/direct_agent/transcript/work.rs::supersession_adds_no_row_or_duration,
test:crates/gui/farhelm-gui/src/direct_agent/transcript/work.rs::superseded_work_keeps_its_live_tools_across_reattach,
test:crates/gui/farhelm-gui/src/direct_agent/transcript/work.rs::a_blocked_prompt_leaves_only_its_warning,
test:crates/farhelm-supervisor/src/direct_agent/claude/blocked.rs::the_line_has_only_the_hooks_words,
test:crates/gui/farhelm-gui/src/direct_agent/tests/work.rs::choices_made_during_the_retry_outlast_the_turn_a_reattach_and_the_outer_row,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_drawer_the_user_folded_stays_folded_when_its_call_finishes,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::recordings_keep_their_folds_and_scroll_anchors,
test:crates/gui/farhelm-gui/src/direct_agent/tests/pinned_time.rs::one_turn_reads_as_the_approved_frames,
test:crates/gui/farhelm-gui/src/direct_agent/tests/pinned_time.rs::a_waiting_request_labels_the_turns_time,
test:crates/gui/farhelm-gui/src/direct_agent/tests/pinned_time.rs::a_narrow_line_keeps_the_time_the_counts_and_the_plan,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_activity_line_reserves_room_for_the_count_clock_and_plan,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_activity_line_stays_directly_above_the_prompt_controls,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_prompt_to_an_idle_agent_reads_sending_until_its_turn_starts,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_waiting_request_stands_still_and_motion_resumes_with_the_turn,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_dots_go_round_through_a_quiet_stretch_and_move_nothing_else,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::motion_stops_with_the_stream_and_a_reconnect_does_not_bring_it_back,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_cut_drawer_copies_only_visible_text_and_offers_no_links,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_cut_stat_disables_a_fully_visible_link,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_resolved_hour_long_wait_fits_at_maximum_zoom,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::folded_running_call_leaves_the_clock_visible_at_maximum_zoom,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::turn_boundaries_only_draw_an_empty_or_an_exceptional_end,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::exploration_stops_at_every_non_member,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::a_refusal_leaves_an_arriving_reply_whole,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::a_refusal_leaves_an_arriving_thought_whole,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::appended_members_remember_their_group_across_a_snapshot_cut,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::a_thought_keeps_its_choice_by_id_across_cuts,
test:crates/gui/farhelm-gui/src/direct_agent/transcript/work.rs::a_choice_follows_a_thought_after_a_cut,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::a_revision_changes_only_the_named_item,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::a_withdrawal_rejoins_work,
test:crates/farhelm-supervisor/src/direct_agent/codex/children.rs::only_one_root_prefix_leaves_a_task_path,
test:crates/gui/farhelm-gui/src/direct_agent/tests/pinned_time.rs::hovering_a_subagent_shows_all_of_its_words,
test:crates/gui/farhelm-gui/src/direct_agent/tests/pinned_time.rs::subagent_help_makes_way_for_requests_and_forms,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::a_command_exposes_its_observed_exit_code,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::a_patch_retains_its_paths_hunks_and_status,
test:crates/farhelm-supervisor/src/direct_agent/codex/projection/tests.rs::only_summary_parts_become_thoughts,
test:crates/farhelm-supervisor/src/direct_agent/claude-v1.test.mjs::only reply text crosses the partial message stream,
test:crates/farhelm-supervisor/src/direct_agent/claude-v1.test.mjs::completed replies omit thinking, signatures and
redacted data, test:crates/farhelm-supervisor/src/direct_agent/claude/tasks.rs::progress_belongs_to_one_run,
test:crates/farhelm-supervisor/src/direct_agent/claude/tasks.rs::progress_without_an_assignment,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_activity_line_names_the_latest_action_across_prompts,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_request_waiting_between_turns_shows_on_the_activity_line,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::the_latest_unfinished_call_needs_evidence_after_a_gap,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_prompt_caret_and_text_start_two_cells_in_beside_the_elbow,
review

### R-Z2PG9: When Codex withholds an answer

Honor `moderation.display` on the entire Codex (Farhelm) answer, questions included. Withhold it for `hide`, `block` or
an unrecognized directive. Show it for version 1 `show`, when Codex supplies no moderation metadata, or when it reports
no moderation and gives no directive.

Codex can send a preview before it supplies that instruction. As soon as the restriction arrives, withdraw the preview
in the same update, without showing the restricted text even for one frame. Leave nothing of that answer in the
transcript, copy, search or accessible text, even offscreen. Later fragments, reattachment and loading history must not
bring it back. This cannot undo a copy the user made before Codex restricted the answer.

enforced_by:
test:crates/farhelm-supervisor/src/direct_agent/codex/projection/tests.rs::display_restrictions_withdraw_previews_and_suppress_later_text,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_rewritten_table_and_a_withdrawal_match_a_fresh_view,
review

### R-MQKCY: Sent recordings

Text the user wrote shows as an ordinary prompt with a line below it for each recording. If the user changed a
recording's instruction, the changed instruction stays visible and the line holds only the path. The same line stands
for a recording attached without its instruction. A recording whose chip was removed has no line. The file name is the
last part of the host path, and the length comes from the captured sample count.

A prompt on its way or queued has one row, which doesn't open. The first line the user wrote names it, or the first line
of an instruction the user changed. With no such line, a lone recording shows its line there, and several attachments
show their count.

This survives reattaching, a supervisor restart, and a prompt that comes back into the editor with its chips and is sent
again. A recalled prompt keeps the recordings and intact instruction ranges available for that message (R-A70GF).
Without the ranges its text shows in full. Prompts from earlier versions and prompts the agent replays show in full,
since nothing says where their text came from. Farhelm never guesses from a file name or matching words. The agent
receives the same text and files either way.

enforced_by: test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_recording_copies_only_what_it_discloses,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::waiting_recordings_name_the_users_text_first,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_cut_off_recording_survives_handback_and_remount,
test:crates/gui/farhelm-gui/src/voice/tests.rs::wav_duration_counts_complete_milliseconds, review

### R-3WY57: Reply age and elapsed work

Show each reply block's age as soon as it has a visible row, even while text is streaming or a tool keeps the turn open.
The latest text in that block determines both the age and the exact local time on hover (R-SAQ39). More text updates
both for that block alone. As elsewhere, an already open tooltip keeps its time until reopened (R-KYSGE). If the latest
chunk or correction is undated, omit both even if the preceding chunk had a time. Confirming the same text adds no time.
Steering keeps the original turn start. On normal completion show the total only once, on the last work group if there
is work.

Use the session list's age buckets (R-ECEWD) only for replies and for the row of a settled form (R-YC4WY), which ages
from the time it was settled, with that time on hover. Under ten seconds reads `now`, ten through 59 seconds reads
`<1m`, then whole minutes, hours or days rounded down. A future reply reads `now` and keeps its instant on hover.

Measure a turn from its start to its end, including time waiting for an answer. Two tools running for the same ten
seconds add ten seconds to the turn. Measure each tool from its first start to its first finish. A repeated report of a
running call doesn't restart it. A call first reported complete has no measured duration. The time beside the pinned
activity line's current tool call is that call's own, from 6,000 ms on: an older call carried into a newer turn shows
its real age, not the turn's, and calls that run at the same time are never summed. When a newer report puts another
call on the line, the time changes with it. Expanding a group shows each call's own time so a pause between reads
doesn't count as time spent reading. The header of a finished turn's work says how long the turn took, waits included,
and never how long the agent thought or its tools ran. An overtaken turn (R-7SXR6) carries no frozen completion
duration; tools still running from that turn keep their own live and frozen times. Measure a permission wait from the
request to its resolution. A gap can cause Farhelm to withdraw a request without the user answering it. Show that as a
withdrawal. A waiting form shows no wait of its own, only the turn's time. A message's wait counts from when the host
took it, or for a prompt given to Claude from the start of its turn. Leave the time out when it is unknown.

A pinned subagent's clock measures its own current interval of work, including a wait within it. The main turn ending
doesn't stop that clock. Another assignment after the child went idle starts a new interval. Omit the clock when the
start or continuity is unknown.

Use live supervisor observations (R-MG4R6). On reattach, including after a supervisor restart, keep the times the host
retained. Observations outside the last checkpoint can be lost. Neither loading history nor catching up on old output
supplies missing times. A continuous active turn and a pending request keep their known starts even when the transcript
drops the original rows. Tool times depend on the bounded history. If the start is gone on reattach, omit the duration.
Once lost output makes a turn uncertain, omit its time through completion even if the gap notice itself has since
disappeared.

A zero start (`started_at_ms == 0`) is unknown. A live start ahead of the viewer's clock reads `0:00` (or `0s` on the
pinned activity line, where a future tool start stays below the five-second threshold and omits its time, and a
message's wait that starts in the future counts as `0s` and so shows no line yet). If the viewer's clock is unusable (at
or before the Unix epoch), omit reply ages and their hovers and all live counts. Frozen spans are independent of the
viewer's clock. Omit them if either endpoint is missing or the end precedes the start. Equal known endpoints give
`0:00`, or `0s` where the span is compact.

For each time, assistive technology can read what it measures and the current displayed value on demand (R-R6TZG). This
includes live waits and elapsed work, frozen durations, relative reply ages and exact local reply times.

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests/waits.rs::a_reattached_view_shows_the_whole_wait_at_once,
test:crates/gui/farhelm-gui/src/direct_agent/waits.rs::an_unknown_start_has_no_time_and_a_future_one_no_line,
test:crates/gui/farhelm-gui/src/direct_agent/transcript/work.rs::a_settled_time_is_short_and_padded,
test:crates/gui/farhelm-gui/src/direct_agent/tests/pinned_time.rs::a_child_counts_time_across_the_end_of_the_turn,
test:crates/gui/farhelm-gui/src/direct_agent/transcript/work.rs::a_turns_time_goes_to_its_own_work_or_nowhere,
test:crates/gui/farhelm-gui/src/direct_agent/transcript/work.rs::supersession_adds_no_row_or_duration,
test:crates/gui/farhelm-gui/src/direct_agent/transcript/work.rs::superseded_work_keeps_its_live_tools_across_reattach,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::a_reply_ages_from_its_latest_chunk_even_during_the_turn,
test:crates/farhelm-supervisor/src/direct_agent/codex/projection/tests.rs::interleaved_replies_keep_identity_and_only_new_text_changes_age,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::a_refusal_leaves_the_reply_age_alone,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::the_same_cut_history_can_have_a_continuous_or_an_uncertain_turn,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::a_running_tool_keeps_its_first_start_and_first_finish,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::a_withdrawn_approval_can_time_the_wait_across_a_cut,
test:crates/gui/farhelm-gui/src/direct_agent/tests/pinned_time.rs::the_turns_time_keeps_every_unit_unpadded,
test:crates/gui/farhelm-gui/src/direct_agent/tests/pinned_time.rs::a_tool_calls_time_starts_at_six_whole_seconds,
test:crates/gui/farhelm-gui/src/direct_agent/tests/pinned_time.rs::only_a_usable_start_counts,
test:crates/gui/farhelm-gui/src/direct_agent/tests/pinned_time.rs::the_time_follows_the_call_the_line_names,
test:crates/gui/farhelm-gui/src/direct_agent/tests/pinned_time.rs::lost_output_takes_the_times_until_a_new_start,
test:crates/gui/farhelm-gui/src/direct_agent/tests/pinned_time.rs::time_away_is_part_of_both_times,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_latest_reply_ages_while_a_tool_keeps_the_turn_open,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::elapsed_work_and_reply_age_are_readable_without_announcing_ticks,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::only_disclosed_reads_show_their_durations, review

### R-0STE1: Startup and readiness

An agent takes a while to start: a managed checkout may be cloned or updated first, and the agent itself has to set up
its protocol session. The activity line says where that stands. It reads `Connecting…` until the desktop app has the
session's transcript, `Not connected` once the connection has stopped and only the user can restart it, if anyone can
(an ended, failed or lost agent keeps its own words), `◐ Starting…` in amber while the agent sets up, and a red line
when its setup failed. A ready agent is idle here when no turn, manual compaction or confirmed background work is
running, no permission request or form waits, no prompt is on its way to it (`Sending`, R-P2FZ3), and no setting change
or `/clear` has gone unanswered for a second (R-ATSYP). Then there is no activity line and no gap where it was, before
and after turns alike. The elbow between the prompt strip and the draft says that the agent is ready (R-P2FZ3): it is
dim until then and green from then on. Assistive technology still reads the status as `Ready` (R-R6TZG). The move from
starting to ready is the visible transition: `◐ Starting…` goes and the elbow lights up. When a launch prompt's turn
already runs at that move, the activity line shows that turn instead. After a Restart the new run starts again from
`◐ Starting…`.

In Antigravity (Farhelm), a Guarded `/clear` that had already left the old conversation when Farhelm was updated can
still fail the run during setup (R-AE47K). It reads as failed in the same words, which say that the setup failed rather
than naming startup. A failed agent keeps its transcript and takes no prompts (R-0HQSX). An agent that had set up its
protocol session reads as having lost its connection, in red, and not as a failed start, when its protocol stream ends
or Farhelm gives up on the session (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, R-FW5K0) while its process
still runs. Once the agent exits, the activity line reads `Ended` whatever its startup did.

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::a_change_shows_and_can_be_given_up_after_a_second,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_activity_line_and_elbow_show_the_agent_starting_then_ready,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_activity_line_is_gone_before_and_after_a_turn,
test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::a_form_that_waits_between_turns_is_not_idle,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_request_waiting_between_turns_shows_on_the_activity_line,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_stopped_stream_reads_not_connected_until_the_user_reconnects,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_closed_agent_keeps_its_own_words_after_the_stream_stops,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_restart_starts_again_without_the_earlier_runs_startup_notices,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_loads_replay_leaves_the_activity_line_ready,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_launch_turn_before_ready_is_a_turn_of_this_run,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_failed_setup_replaces_the_editor_and_keeps_the_waiting_prompts,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::the_phase_follows_the_stream_and_a_restart_starts_over,
review

### R-N40W8: The ask bar

The ask bar shows the exact command, path or diff the agent asks about, untruncated, and the choice acts on the option
the bar showed, never on a position the agent may since have reordered. Accepted gap: a detail the agent puts only in
its private protocol fields (`rawInput` or `_meta`), and not in the title, paths or content, is not shown, and nothing
on the bar says so (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, R-2G0T3). If Farhelm never saw the action
start, it ignores separate updates to that action, so a request it can still show includes only its own details.

Copy beside the request puts the full title, paths and content on the clipboard, with the bar's change marks and labels.
Copy the agent's text raw, preserving even the characters the bar spells out. Warn on hover when the text contains those
characters. Copy answers nothing, so it works during the guard and while an approval card waits. An inert surface has no
Copy.

Keys and clicks that answer apply only to the displayed request and option on the same connection. An ambiguous or stale
choice does nothing. The 400 ms guard applies to both ways of answering. Escape's stop refuses the request shown without
it (R-ATSYP), but with no turn open it does nothing while an agent approval card waits (R-WSGMQ). Neither the guard nor
the check that an option has been shown in full starts while the ask bar is covered (by a reconnect card, an inert
dimmed surface, an open agent approval card, or a focus-taking dialog, menu or popover), while the window is inactive,
or while the surface is hidden behind another tab or parked out of view. Returning to an uncovered, active view restarts
the guard and requires each option to be shown again. The guard also starts again when the request is presented on a new
connection or a new request, changed action, changed details or changed or reordered answers appear. Restart the guard
whenever the editor empties (no text or completed attachments), however it happens. Typing stays in the focused field.
Otherwise an unchanged uncovered redraw in an active window leaves the guard alone.

While the request takes no answer, the 400 ms guard included, its answer buttons are dimmed and the line naming the
answer keys is blank, its room kept. This goes by the request as a whole: an option scrolled partly out of view, or one
whose ID another option shares, keeps its ordinary look while the request takes answers. While an agent approval card
waits, the line says to answer the approval above first instead of being blank. Each answer button's hover text says the
same, and so does its spoken name, after the option's own name. The editor and form keep their keys meanwhile.

A request doesn't take focus. Plain letters and digits type in the prompt editor even when empty. With the ask bar
uncovered, the slash-command menu closed and no composition in progress, Tab from the editor or active form field
visibly focuses the first answer, including on macOS. No answer starts selected. Moving focus alone never selects one.
While an answer has focus, a fresh `y`, `a`, `n` or digit from 1 to 9 chooses the corresponding offered option even with
a draft. Escape returns focus to the active form field or draft without answering, closing the form, taking back a
prompt or stopping a turn. Moving focus is possible during the 400 ms guard and never shortens it.

Enter in chat never answers a permission request, even after the guard expires with the editor empty. In the answers,
use Up or Down to select an option and Enter to answer while that option still has focus. Editing or sending a draft,
leaving the selected button, covering or hiding the bar, deactivating the window, reconnecting or changing the request
clears the selection. The direct shortcuts, Space on a focused button and clicks need no arrow selection. Alt or Option
plus a digit still answers from the editor with or without a draft. An answer key consumed by dictation (R-6VHWT)
neither answers nor selects an option.

Answering by keyboard requires a fresh keypress, including for Alt plus a digit. Holding a key never selects an answer.
The second and later clicks of a double-click never answer a permission request (even past the 400 ms guard, since
macOS's default double-click interval and slower accessibility settings outlast it) and never move focus onto an option
button.

A permission request takes precedence over a form on the activity line, which counts both if the form blocks. Identify a
request from a linked subagent as such. It needs the same guard and counts as Waiting even though it leaves the main
agent free to take messages (R-ATSYP).

Keep an open form (R-YC4WY) visible and editable when a request arrives or changes. A key acts only on the form or
permission answer that has focus. The empty editor still passes form keys to an automatically opened form as in R-YC4WY.
On Escape from the permission answers or after answering the request, return focus to the same field if it is still
current on the same form. Keep the latest edits. Never restore an older copy or move focus back after the user has moved
on.

Submitting, declining or cancelling a form can't be taken back, so each waits for the form's own 400 ms guard, needs a
fresh press or a whole click after it, and ignores the second and later clicks of a double-click (leaving step
navigation such as Next, Back and Skip fast). For a form the guard also starts again when its review comes up. An app
clock's tick leaves both alone.

While those actions cannot run (during the 400 ms guard, in an inactive or covered window, while an approval card waits,
while sending or while disconnected), Submit or Submit answers, Decline and Cancel question, where offered, are dimmed.
They brighten automatically when the guard ends and nothing else holds them back. Minimize stays available throughout.
On a live form that isn't sending, the guard, inactivity and covers (including a waiting approval card) leave picking
options, changing steps and typing available (R-YC4WY).

The footer keeps the key hint's room while the actions are dimmed. On a live form that isn't sending, a waiting approval
card puts “Answer the approval above first” there without moving the buttons or displacing validation errors. Each
button says the same in its hover help and after its label in its spoken name. Otherwise the hint stays blank until the
actions are available again. The count of lines below (R-YC4WY) stays visible throughout.

enforced_by: test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::permission_copy_preserves_raw_diff_and_patch_text,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::permission_copy_warns_for_hidden_request_text,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::permission_copy_works_while_answers_are_blocked,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::form_marks_remaining_lines_even_while_busy,
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::escape_leaves_a_request_that_was_not_on_screen_yet,
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::escape_leaves_a_request_behind_an_approval_card,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::form_actions_brighten_without_input,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_cover_cancels_a_form_still_waiting_for_presentation,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_waiting_approval_explains_blocked_form_actions,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::an_approval_does_not_mask_sending_or_disconnect,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_live_form_can_change_steps_and_type_under_an_approval,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_permission_request_keeps_the_open_form,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_cover_restarts_the_forms_guard,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::what_ends_the_wait_needs_a_whole_click_after_the_guard,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_double_click_never_submits_declines_or_cancels_a_form_but_steps_stay_fast,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_ask_bar_shows_escaped_choices_and_answers_with_the_option_it_showed,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_double_click_never_answers_a_permission_request,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::ask_keys_wait_out_the_guard_and_a_draft_takes_only_alt_digits,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_guard_starts_over_when_the_reconnect_card_goes,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_guard_starts_over_when_an_inert_surface_comes_back,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_guard_starts_over_when_a_dialog_closes,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_guard_starts_over_when_the_window_is_active_again,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_guard_starts_over_when_a_hidden_surface_returns,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_guard_starts_over_when_an_approval_card_goes,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::an_approval_card_that_comes_and_goes_without_a_redraw_still_restarts_the_guard,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::an_approval_card_cancels_a_press_on_an_answer,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_click_or_key_on_the_frame_before_an_approval_card_draws_answers_nothing,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::an_approval_card_resets_per_option_visibility,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_ask_bar_offers_no_answers_while_an_approval_card_waits,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_held_back_answers_name_keeps_its_label_escaped,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_new_request_looks_answerable_only_once_its_guard_is_over,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_guard_cut_short_does_not_end_the_next_ones_dimmed_look,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::chat_enter_never_answers_even_after_the_pause,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::an_emptied_editor_pauses_the_answers,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_pause_after_a_message_holds_clicks_and_alt_digits_and_lets_typing_through,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::nothing_moves_when_the_ask_bars_look_changes,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_late_answer_notice_alone_leaves_the_guard_alone,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_parked_surfaces_waiting_request_gets_a_new_guard_on_return,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_cancel_precedes_permission_answers,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::tab_to_answers_enables_shortcuts_and_escape_returns_to_chat,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::permission_shortcuts_type_in_an_empty_editor,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_ask_bar_shows_the_whole_call_it_asks_about,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_before_its_calls_start_names_the_call_the_start_joins,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_after_its_call_ended_names_a_call_of_its_own,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_ask_bar_shows_the_requests_own_details_never_a_drawers,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_about_a_running_call_shows_its_whole_action,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_pending_request_keeps_the_action_it_was_asked_with,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_small_edit_to_a_large_file_is_asked_about_and_a_large_one_is_not,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_retitling_its_call_still_shows_the_calls_own_title,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::enter_sends_an_attachment_only_draft_rather_than_answering,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::an_attachment_makes_the_plain_answer_keys_type_and_alt_digits_answer,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_held_key_never_answers_across_a_click_and_a_fresh_press_does,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::an_input_method_commit_types_rather_than_answering,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_reconnect_that_reorders_a_requests_answers_restarts_the_guard_and_keys_follow,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_changed_request_restarts_the_guard_and_an_unchanged_redraw_does_not,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::ambiguous_requests_and_answers_send_nothing,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_waiting_request_keeps_its_whole_action_past_the_item_bound,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_waiting_request_keeps_its_whole_action_past_the_byte_bound,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_request_resolved_and_asked_again_in_one_delivery_is_a_new_request,
review

### R-YC4WY: Forms the agent asks the user to fill in

Some agents can ask a structured question: a message with a list of fields, each with a title and a kind of answer
(`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, R-FW5K0). Only such a request makes a form. A question in a
reply is chat, and the user answers it with a prompt. Farhelm adds nothing the request doesn't say: two fields are never
paired by their names, and no choice is marked as recommended because its label says so. Farhelm never runs a command,
opens a page or fetches anything for a form. An answer can authorize the agent to act (R-ADNGT). Everything in it is the
agent's untrusted text, shown whole and escaped (R-TVR0D), and none of it is a link. A text box holds the raw answer, so
while that has characters R-07RYQ spells out, the agent's suggestion included, the answer is also shown escaped above
the box. A line above the form's buttons says so, and stays in view with them.

A form that recognizably asks for a credential is refused before anyone sees it. That check can miss one, so a form with
a text field also says not to enter passwords or other secrets.

The form stands where the prompt editor is, never in a window over the session. The transcript above it scrolls on its
own and part of it stays in view. In the smallest window and at the largest text size only the form's own text scrolls,
and its buttons stay in reach. Offer blocking forms before nonblocking ones, oldest first within each group. Keep
answers in progress when a form gives way. A permission request takes precedence on the activity line but leaves an open
form in place. The activity line names a blocking wait, the turn's time and how many permission requests and blocking
forms wait when there are several. While a permission request waits, a closed form of either kind stays closed. Omit
Answer and defer any decision to open automatically until no permission request waits.

A nonblocking form opens only through Answer, even on switching sessions. It never puts the session in Waiting. An
outstanding form prevents starting manual compaction. A form or child request arriving during compaction remains
actionable without enabling sends. Whether a blocking form opens by itself is decided once, the first time its pane
shows it in the open in an active window, and again when the user comes back to the session, unless they took the form
up or put it away with Escape or Minimize before leaving. It opens if focus is in the prompt editor, the editor holds
nothing, and the user has left it alone for 400 ms. A session the user switches to while its blocking form already waits
opens it at once if its editor is empty. Neither case opens the form while Replace holds the editor read-only (R-DEXZZ).
Leave it waiting on the activity line. Attachments, uploads, an open voice recording, marked text, a history walk and an
open command menu all count as the editor holding something. A kept recording (R-3J7J9) does not. In every other case
the form waits on the activity line with an Answer button, and nothing the user clears or finishes while they stay in
the session opens it.

Opening automatically takes no focus. Tab goes to uncovered permission answers first. Until the user acts on the form,
with an arrow, Tab into the form, a click, or Enter, Space or a number once the guard is over, what they type, paste or
drop goes to the editor and puts the form away. Digits typed within the guard do too. So a prompt begun just as a form
arrives stays that prompt, whole. Minimize and Escape put the form away and keep what was entered. The draft comes back
with its attachments, cursor and place in the history.

When a permission request waits, Tab from the active field reaches its answers without submitting the form. Escape there
or answering the request returns to that field with the latest partial answer if it is still current (R-N40W8). Keep the
form's steps and controls reachable by keyboard throughout.

When part of the form is out of view below, say how many lines remain without moving the buttons. Each time the form
opens or changes step, scroll an option already selected there into view once, whether the agent or the user selected
it. The line of keys names only what the keys do where focus is, and is blank while focus is outside a form the user has
taken up.

In the list of options, Up and Down move the highlight. Space, a number from 1 to 9 or a click picks, and picking sends
nothing. Enter goes on to the next question, or submits a form that is one screen. In a text field, digits and letters
are text. Escape leaves the text field first and puts the form away next. A further press is the editor's (R-ATSYP).

For ordinary questions, one field, or one choice and one independent optional text, make a single screen with one
Submit. When both hold an answer, it says `Both answers will be sent`. Any other form shows one field at a time, with
named steps, Back and Next, Skip for an optional field, and Review now once every required field is answered. The review
lists each field with exactly what will be sent for it, or that it is skipped, and only its Submit answers sends the
form. What is wrong with an answer is said above the buttons, which stay in view, and its field is marked. A form with
nothing filled in is not submitted: the user can decline or cancel it only where the request offers those actions.
Minimize never sends anything.

A write-in alternative belongs to the choice itself. Typing an answer replaces the selection, and selecting a listed
option replaces the text. Never send both. For any question that could grant access, including one whose origin doesn't
rule out connector consent, require an explicit answer with no preselected grant and a separate review, even for one
field. Show the full question and all options with their descriptions alongside the answer. Focus the review body and
require the user to activate Submit answers itself. No single key can pick and submit. Refuse a request whose effects
can't be shown unambiguously.

Decline tells the agent that the user won't answer. Cancel question dismisses the question without saying so. What the
agent makes of either is its own business, and the turn goes on. Stop turn ends the turn, which withdraws its forms.

An answer on its way locks the form until the host settles it. If the host refuses it, the form unlocks with the reason
and everything entered, also when the user learns of it only on coming back to the session. If the connection drops
first, the form says that the answer may not have arrived. The next snapshot settles that: the form is gone, or it still
waits and can be sent again. Keep unsent answers while that same form waits, including across session switches. When a
form's text box opens with text in it, the agent's suggestion included, put the caret at the end. Unsent answers go on
quit or a reset of the connection to the helm (R-KD04V). Before Quit, window close or restart for an update would lose
them, name their sessions and offer cancellation (R-WP6AH).

A settled form leaves one row outside the work groups: the question and its answer, or the answers alone when there are
several, with its age (R-3WY57). Opened, it shows all that was asked and offered, and what was sent or skipped. A form
that was declined, cancelled or withdrawn says so with its message, and shows nothing of what had been entered, since
the agent never got it. The agent's own tool call for the question has no row of its own if the host matched the two
(R-5B6V2) and the call completed with nothing to say. With output, a failure or a cancellation it keeps its row. Nothing
is ever left out for looking alike. Going back over history never brings a form back.

enforced_by: test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::form_keys_follow_focus,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::typing_continues_a_suggested_answer,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::typing_continues_the_answer_after_a_session_switch,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::reopening_reveals_the_end_of_a_tall_answer,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::review_and_submit_use_the_trimmed_email,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::form_marks_remaining_lines_even_while_busy,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_selected_option_is_revealed_once_per_step,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::reopening_during_replace_reveals_the_retained_choice,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::reopening_after_replace_reveals_the_retained_choice,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_question_is_answered_in_the_editors_place,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::replace_leaves_a_blocking_form_on_the_activity_line,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::enter_takes_up_an_open_form_during_replace,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_permission_request_keeps_the_open_form,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_permission_request_keeps_the_composing_field,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::permission_navigation_preserves_edits_across_requests,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::consent_requires_a_choice_and_an_explicit_submit,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_write_in_replaces_one_option_and_survives_a_blocking_question,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::an_optional_question_between_turns_keeps_answer_in_reach,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_form_that_would_interrupt_stays_a_strip_until_it_is_opened,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_prompt_begun_as_a_form_arrives_stays_that_prompt,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::whatever_fills_the_editor_puts_the_form_away,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_form_found_on_coming_back_opens_at_once,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::another_tab_does_not_open_a_form_that_stayed_a_strip,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_form_taken_up_by_a_click_is_still_in_use_on_coming_back,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_parked_surface_decides_again_whether_its_form_opens,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_form_put_away_before_parking_stays_put_away,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_form_taken_up_by_a_click_is_open_after_parking,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_form_taken_up_by_a_refused_submit_is_open_after_parking,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_batch_is_answered_by_keyboard_and_reviewed_before_it_goes,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::both_answers_are_announced_before_both_go,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_form_shows_the_agents_words_escaped_and_whole,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_suggested_answer_with_hidden_characters_is_also_shown_escaped,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_form_always_says_that_its_answer_has_hidden_characters,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::the_first_click_on_a_form_counts,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::the_buttons_stay_in_view_whatever_the_form_holds,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::the_current_step_is_in_view_in_a_narrow_pane,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::the_next_form_follows_the_one_just_answered,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::turning_one_form_down_leaves_the_next_alone,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_refused_answer_can_be_corrected_and_sent_again,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_dropped_connection_is_settled_by_the_next_snapshot,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::what_became_of_an_answer_outlives_the_view,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_reopened_session_keeps_the_answers_of_the_same_form_only,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_form_goes_with_its_agent,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_settled_form_leaves_one_row_that_says_what_came_of_it,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::an_opened_row_shows_all_that_was_asked_and_sent,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::only_the_empty_call_that_asked_is_left_out,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::history_never_brings_a_form_back,
test:crates/farhelm/tests/e2e/direct_agents.rs::an_agents_forms_take_an_answer_a_decline_and_a_cancel,
test:crates/farhelm/tests/e2e/direct_agents.rs::stopping_a_turn_withdraws_its_form,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_form_survives_a_viewer_disconnect_and_takes_one_answer,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_form_survives_a_supervisor_restart, review

### R-ATSYP: The prompt queue

These key actions apply only to presses and repeats that dictation has not consumed under R-6VHWT.

A directly integrated session has one prompt queue, on the session's host (R-ACCKR). During manual compaction keep
editing available but refuse desktop sends, steering and Queue before submission. Explain the wait and retain drafts,
files and recordings. Except during that pause, while waiting on a blocking form or for a `/clear` to open a new
conversation (below), Enter in an editable prompt box sends the prompt at once. The host gives it to the agent or holds
it. The queue keeps the order prompts came in and holds at most 16 prompts and 128 KiB. A message sent to Codex or
Claude during a turn counts toward both until the agent adds it to the conversation, even while it doesn't show as
queued. A prompt past either bound is refused. The app checks those bounds first. On refusal it keeps the draft and its
attachments and says why. It does the same while disconnected. The host also refuses new prompts while 64 or more sent
prompts have no sign of a read (R-ACCKR). A prompt on its way to the host shows as `sending…` and one the host holds as
queued. Say under a message what it waits for: an answer to the main agent's permission request, the end of the turn,
the agent's current step, or a sign that the agent picked it up, including after reconnect (R-P2FZ3). Show a slow
take-back as pending until settled. Since the queue lives on the host, it outlives the desktop app, disconnects and
supervisor restarts, and every viewer of the session sees the same one. Restart starts the new run with an empty queue.
A prompt still on its way from the app never goes to the replacement run. The app gives it back or keeps its text under
Up with a note if delivery is uncertain (R-A70GF).

When a run ends, fails, loses its session or is restarted, Farhelm warns about each message the agent didn't get or may
not have got, including a launch's first message and any held for a clear. Each warning identifies the message and
counts its files. Only files missing on recall need adding again. Several messages get one more line with both totals.
Up recalls their full text, even after switching sessions, closing the app or restarting the supervisor. Nothing is
resent. A successful `/clear` removes these messages (R-QHC43). Past 128 messages or 1 MiB encoded, the oldest go with a
warning. See R-ACCKR for the limits on what counts as read, what text can be kept and what survives losing the
supervisor or the host. A reboot can leave the host unable to name a message (R-8D35C). While the current UI session
lasts (R-KD04V), keep the last queue the app saw for that session and run in memory. After a host reboot show the count
and copyable text on the interrupted session, marking delivery unknown wherever the host cannot settle it. Tell the user
to copy before restarting or replacing the session. Never resend from this copy. A message with only files counts in the
warnings and is recallable while its paths survive. A count alone gives no entry.

A prompt waits while the agent starts, a permission request from the main agent waits or a blocking form waits. A linked
child's permission request alone leaves steering, Queue and new turns available. Otherwise a message sent during a turn
goes to the agent at once, unless it was sent with Queue or Ctrl+Enter or comes from another agent and has to open a
turn of its own in Claude (Farhelm) or Codex (Farhelm). Antigravity (Farhelm) ends its open turn at that point
(R-7SXR6). In Codex (Farhelm), a message for the running turn can pass queued starts. It joins that turn or comes back,
even if it had to wait, unless Codex accepted it and never added it (below) (R-H7VBZ). Within each destination the host
keeps arrival order.

In Claude (Farhelm) a message sent with Enter joins the open turn. Claude reads it between two steps and takes it into
account from there on. So that this takes moments and not as long as a build, the commands and subagents it waits for
move to the background, where they keep running, show as background work and report to Claude when they end. Claude Code
stops a moved command after 30 minutes. What can't move, such as a file edit or an MCP tool, holds the message up until
it ends. The turn, its reply and everything Claude asked the user go on. Once Claude has the message it can't be taken
back, and it stays dim with what it waits for until Claude reads it. If the turn ends first, by itself or with Escape,
Claude reads the message next, which shows as a new turn. A further Escape stops that one. A session started before
Farhelm could do this keeps every message queued until the turn ends. Restart brings it up to date.

When a turn can start, the agent gets every message waiting for it at once, in one turn with one reply (R-ACCKR). This
includes a launch's first message with those sent while the agent started, and messages held for `/clear`. Each keeps
its own row, files and place under Up. Claude (Farhelm) takes the user's messages and those another agent sent in
separate turns, so that it always knows whose words it reads. Antigravity (Farhelm) gets a message starting with one of
its own commands by itself. The messages behind it wait for that turn to end, or for the user's next message, which ends
it (R-7SXR6).

When the agent's protocol rejects a message, or the turn it was meant for ends before the agent accepts it, return the
message to the app that sent it as a refusal by ID (R-A70GF). If that attachment is gone, keep it as undelivered for Up
instead, even if another viewer has taken over. Losing the answer alone leaves delivery uncertain. So does a turn that
ends with a message Codex accepted but never added to the conversation, and a session that ends before Claude read a
message it was given.

With focus on a permission answer, Escape returns to the active form field or draft and does nothing else (R-N40W8). The
following rules describe Escape in the editor.

Escape skips prompts already asked for on this attachment. It retracts the newest queued prompt shown that remains, if
it is still the newest such prompt shown when pressed and still queued when the host gets the request. Its text and
attachments come back in the editor, and a `/command` stays a prompt without opening a menu. It comes back into the
editor only while the editor is editable and empty (no text, attachments, upload or history walk under way). Otherwise
what the user started is neither overwritten nor joined, and the prompt is named beside it and kept with its files and
recordings in the prompt history (Up). Name any missing file where known and count the rest. If the prompt shown queued
already went to the agent, the press does nothing and never cancels the turn. A prompt the host refuses comes back the
same way at once.

Place the caret at the end of the message shown. When the editor has the arrows, Up steps into history from the first
displayed row. After a history step, either arrow can step again from any row until the user edits or moves the caret or
selection. Moving alone keeps the walk open. Then Up steps back only from the first displayed row and Down steps forward
only from the last. Stepping out restores the draft with its original selection, including direction (R-F8PMQ).

Escape names the user's newest prompt still on its way and takes it back if it waits by then. In an empty editor Ctrl+C
names the prompt on its way to the agent first, ahead of one expected to wait behind it. Either key stops the turn of
the prompt it names if it runs, including the turn an accepted steer joined. Ctrl+C leaves a waiting prompt alone and
stops the turn shown if it is still open. A second press while the same prompt still shows as on its way goes on to what
else is shown. When stopping work, both keys target the displayed manual compaction before any overlapping turn,
permission request or pending change (R-KYVNC). Otherwise, with no prompt to take back, Escape stops the turn shown,
never a later one. With no turn it refuses the permission request shown, or gives up on a setting change or a `/clear`
that the app shows as unanswered when the agent allows cancellation (R-QHC43). The draft stays as it is throughout.
Holding `Esc` or Ctrl+C in the editor acts once: each prompt taken back, draft cleared or turn cancelled needs a press
of its own, while copying and typing keep their repeats.

In Claude (Farhelm), interrupting a turn also asks Claude to stop background work. Claude can stop background agents and
workflows while leaving a Bash command running. Keep showing work Claude still reports, even after the turn ends. There
is no separate stop button for each task. To end the session and its commands, use Stop.

The built-in `/clear` leaves the queue alone (R-QHC43). While it waits for a new conversation, the app holds the user's
messages, shown as `sending…`. Escape can take them back here too. They go to the new conversation in order or come
back, never to the old one. Closing the app loses them. Antigravity (Farhelm) opens the new conversation only once its
model and effort are settled and, in a Guarded session, its permission mode is confirmed. In Claude (Farhelm) messages
can wait on the host while setup goes on after the switch. A prompt from another agent waits on the host throughout and
goes to whichever conversation the clear leaves. Claude (Farhelm) returns those waiting prompts for recall on timeout or
reset. If Claude resets the conversation independently of the requested clear, the app gives back the prompts it held
for that request.

While a blocking form waits (R-YC4WY), open or put away, Enter keeps the draft and says to answer the question first.
`/clear` is refused the same way (R-QHC43). Prompts the host already holds stay held. Escape puts an open form away,
then takes back what is queued, then stops the turn, which withdraws the question. Ctrl+C clears editable draft text and
otherwise does nothing. A permission request that waits alone leaves the editor's Escape and Ctrl+C behavior unchanged.
A nonblocking form leaves Enter, Queue, Escape and Ctrl+C in the editor unchanged too. Once opened, either kind of form
takes its own keys until put away (R-Y35VV), except while focus is in the permission answers (R-N40W8).

While Replace holds the editor read-only (R-DEXZZ), Up and Down don't walk prompt history. Ctrl+C on Linux or Cmd+C on
Mac still copies a selection. With draft text and no selection Ctrl+C neither clears the text nor stops the turn. In an
empty editor it can still stop the turn unless a blocking form waits.

After a stop the activity line says that the agent is stopping, and once the same turn has run ten seconds more, that it
has not stopped and that Restart ends it, or Stop where Restart isn't offered (R-3XDE5).

When a reconnect cuts off a stop or a take-back before its outcome is known, and the refreshed session doesn't show that
it took effect, a note outside the transcript says the stop may not have gone through, quotes a refusal that arrived, or
says whether the message is still queued or has already gone to the agent. If Escape was pressed on a message still on
its way and that message's turn still runs, the note also says that stopping it may not have gone through. The note
stays until the user acts in the chat again or the session shows otherwise (R-A70GF). Nothing is retried. A take-back
cut off by a reconnect never turns into a stop.

When Escape or Ctrl+C tries to stop work while disconnected, say this press did not stop the agent. Send nothing and
never retry it. Keep any separate note about an earlier stop.

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests/waits.rs::a_listed_message_says_what_it_waits_for_after_three_seconds,
test:crates/gui/farhelm-gui/src/direct_agent/tests/waits.rs::a_permission_request_takes_the_lines_place_while_it_waits,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::reboot_queue_survives_leaving_the_session,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::replace_allows_stopping_from_an_empty_editor,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::replace_keeps_the_draft_copyable_without_sending_or_stopping,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::replace_restores_the_draft_set_aside_for_history,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::isolated_claude_driver,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::wrapped_rows_take_the_arrows_after_moving_or_editing_a_recalled_prompt,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::consecutive_history_steps_restore_the_drafts_directional_selections,
test:crates/gui/farhelm-gui/src/direct_agent/tests/action_notes.rs::offline_stop_is_separate_from_a_stop_in_flight,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::queue_is_a_busy_turn_action,
test:crates/gui/farhelm-gui/src/direct_agent/tests/action_notes.rs::a_stop_follows_a_steer_past_a_later_send,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_saved_steer_can_come_back_beside_a_newer_draft,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::tab_to_answers_enables_shortcuts_and_escape_returns_to_chat,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::reboot_queue_follows_reconnect_and_an_empty_update,
test:crates/farhelm/tests/e2e/direct_agents.rs::taking_back_and_stopping_clears_the_way_for_a_clear,
test:crates/gui/farhelm-gui/src/direct_agent/tests/action_notes.rs::stops_follow_the_target_across_both_kinds_of_break,
test:crates/gui/farhelm-gui/src/direct_agent/tests/action_notes.rs::a_take_back_reports_delivery_without_stopping_again,
test:crates/gui/farhelm-gui/src/direct_agent/tests/action_notes.rs::prompt_stops_use_the_newest_sent_record,
test:crates/gui/farhelm-gui/src/direct_agent/tests/action_notes.rs::a_queue_report_does_not_settle_a_prompt_stop,
test:crates/gui/farhelm-gui/src/direct_agent/tests/action_notes.rs::a_retraction_does_not_settle_the_older_turns_stop,
test:crates/gui/farhelm-gui/src/direct_agent/tests/action_notes.rs::the_replacement_can_report_delivery,
test:crates/gui/farhelm-gui/src/direct_agent/tests/action_notes.rs::several_take_backs_share_one_note,
test:crates/gui/farhelm-gui/src/direct_agent/tests/undelivered.rs::up_recalls_undelivered_prompts_in_place_until_clear,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::undelivered_prompts_age_out_in_order_with_a_warning,
test:crates/gui/farhelm-gui/src/direct_agent/tests/clear_hold.rs::a_clear_releases_messages_only_into_the_new_conversation,
test:crates/gui/farhelm-gui/src/direct_agent/tests/clear_hold.rs::a_refused_or_failed_clear_returns_the_message_and_allows_another_send,
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::escape_reaches_idle_with_nothing_typed,
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::a_queued_message_keeps_its_reason_across_reconnect_but_not_its_stop_clock,
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::a_permission_wait_follows_the_main_agents_request_across_reattach,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_pending_permission_request_holds_a_mid_turn_prompt,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_pending_permission_request_holds_a_prompt_with_no_turn_running,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_prompt_one_byte_over_the_limit_keeps_the_draft_and_shows_the_file_shortcut,
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::slow_take_backs_follow_each_message_until_the_host_answers,
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::escape_reaches_idle_over_a_typed_draft,
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::escape_reaches_idle_during_an_upload,
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::ctrl_c_stops_only_turns,
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::a_turn_that_does_not_stop_says_so_and_names_the_way_out,
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::a_change_shows_and_can_be_given_up_after_a_second,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::escape_stops_a_turn_that_waits_on_a_form_and_ctrl_c_never_does,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_waiting_form_holds_back_a_prompt_and_a_clear,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::an_optional_form_leaves_steering_and_queue_available,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::an_optional_question_leaves_stop_keys_alone,
test:crates/farhelm-supervisor/src/direct_agent/codex/requests/tests.rs::a_child_does_not_hold_the_root,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_prompt_typed_during_a_turn_waits_and_goes_when_the_turn_ends,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_prompt_during_a_turn_goes_at_once_to_an_agent_that_takes_one,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::enter_sends_at_once_while_starting_working_or_waiting_on_a_question,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::prompts_typed_while_the_agent_starts_go_to_the_host_at_once,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::enter_while_disconnected_is_refused_and_keeps_the_draft_and_chips,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_full_host_queue_refuses_the_prompt_and_keeps_the_draft,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::prompts_queue_behind_the_running_turn,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::the_prompt_queue_has_a_byte_budget,
test:crates/farhelm-proto/src/direct_agent/tests.rs::a_held_prompt_is_measured_as_the_checkpoint_encodes_it,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_prompt_held_behind_a_turn_is_in_the_snapshot_until_it_is_sent,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_restart_carries_the_prompts_still_held,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_names_each_prompt_its_run_still_held,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::escape_retracts_the_newest_queued_prompt_before_it_cancels_the_turn,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::escape_aimed_at_a_queued_prompt_that_went_meanwhile_does_not_interrupt,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::escape_takes_back_only_the_newest_prompt_on_screen,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::escape_names_a_prompt_on_its_way_and_then_takes_it_back,
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::escape_reaches_idle_over_a_chip,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_retracted_prompt_returns_with_its_attachments,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_retracted_command_prompt_comes_back_escaped_and_stays_a_prompt,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_retraction_meets_a_draft_typed_meanwhile,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_retraction_beside_a_draft_keeps_the_files_in_order,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::files_added_meanwhile_keep_a_retraction_out_of_the_editor,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_later_queue_listing_does_not_refuse_an_earlier_prompt,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_prompt_still_on_its_way_holds_no_second_stop_back,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_refused_prompt_comes_back_at_once,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_clear_with_something_in_the_way_keeps_the_draft,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_missing_send_before_clear_comes_back_from_a_recent_record,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_prompt_waiting_at_a_refused_clear_still_goes_to_the_agent,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::ctrl_c_clears_a_draft_and_then_cancels_the_turn,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_cancel_precedes_editor_keys,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_snapshot_names_its_run_through_reattaches_and_a_new_one_after_restart,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_prompt_on_its_way_settles_while_another_session_is_open,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_held_escape_takes_back_one_prompt_per_press,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_held_ctrl_c_clears_the_draft_and_interrupts_only_on_fresh_presses,
test:crates/farhelm/tests/e2e/direct_agents.rs::queued_prompts_outlive_their_viewer_and_a_supervisor_restart,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_retraction_takes_back_the_newest_prompt_and_a_stale_one_changes_nothing,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::held_keys_still_copy_a_selection_and_close_the_menu, review

### R-85GG7: Selecting transcript text

Drag either way across prompts, replies, thoughts, code, quotes, visible tool output, notices and settled forms.
Highlight just the selected text as the pointer moves, even within a styled word or a wrapped line. Use the nearest
boundary between user-perceived characters. Keep a visible escape whole. A drag across paragraphs takes the suffix of
the first, everything between and the prefix of the last, in reading order. Keep spaces, hard breaks and blank lines.
Wrapping adds nothing. The same applies across a table edge (R-Z6HX9). A pinned heading can start a selection. Dragging
onto it from elsewhere stops at the start of the first readable row below it (R-PW8TS).

Clamp a drag beyond the text to the corresponding end, including the start of the first row in the space above a short
conversation. A press there starts nothing. A click in empty space selects nothing. Returning to the starting boundary
empties an ordinary drag. Once the pointer crosses the 4 px drag threshold the gesture stays a drag, even on returning
or losing the selection. Dragging on a link or control's text never opens, reveals, toggles, tunnels or invokes a menu.

Use the platform's click count on ordinary text. Double-click selects a word up to a terminal word separator, hard break
or cell edge. In `feature-sized` a double-click on `sized` takes the whole word. Double-clicking whitespace takes
nothing and double-clicking another separator takes that character alone. Triple-click selects one logical line, even
when it wraps, or one table cell. Dragging after either extends by the same unit and keeps the first unit selected. Link
and disclosure clicks still act at once under R-Z6HX9. Judge each file click independently (R-M5XPE). Later clicks
select only on the same text in the same place. After a click acts on a link or control, dismisses something or moves or
reveals text, later clicks in that series start no selection or selection copy. A Mac activation click and the rest of
its series do nothing in the transcript (R-RXA7R).

On each release that completes a nonempty selection, copy it once to the system clipboard, even if the text is identical
to the last copy. A triple-click can therefore copy a word on the second release and a line on the third. Keep the
highlight for another Copy (Cmd+C or Edit → Copy on Mac, Ctrl+Shift+C on Linux). A focused editor's own selection takes
priority on Mac. Ctrl+C keeps its editor and stop behavior (R-ATSYP). Empty, cancelled or stale selections leave the
clipboard alone.

During a drag and after release, keep the same span through reflow, panning, clock updates and output appended below
unless a folded title's cut moves into it. An append to the last selected row preserves the span if item identity,
displayed text through the end, cell boundaries and both character boundaries remain intact. Never grow it. Drop it if
Markdown changes the selected spelling or a new character joins one across an endpoint. Otherwise an edit through the
last selected row drops it, even replacement with identical text or withdrawal. A reworded work-group heading strictly
above the selection is the exception. Folding, unfolding, revealing an address, replacing the snapshot or going inert
also drops it. Switching tabs or sessions or losing window focus cancels an unfinished gesture (R-NFHM0).

enforced_by: test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::drag_copies_only_the_highlighted_characters,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_selection_copies_partial_cells,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_drag_onto_a_pinned_heading_ends_below_it,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_replacement_retires_link_presses_and_copy_ranges,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_cmd_press_dragged_off_the_rows_and_back_opens_nothing,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_selection_goes_when_the_view_goes_inert, review

### R-Z6HX9: Markdown and copy

A replacement changes the rendered Markdown, row heights and accessible text together, even outside the viewport. A
replacement or withdrawal retires stale link targets, including a press awaiting release, and selections that could copy
the old text. The same holds on reattach.

Headings (levels 1 to 3 each their own way and 4 to 6 alike), emphasis, quotes and code blocks are styled within the
monospace grid, and web links and file paths are clickable. While the pane cuts a folded row, its counts or its status,
or leaves some of them out (R-F20D9), its links do nothing. They work once the row is open. An edit marked `shortened`
or `partial` keeps its links as long as the row itself fits.

In a reply, `*word*` and `_word_` give italics at word boundaries. Inside square brackets that start no link, a lone `*`
or `_` is text, since it is often part of an address or a subscript. Bold and code there still format. A quiet rule
replaces the leading `>` markers of a block quote, including nested quotes. A simple Markdown link, `[label](target)`,
shows just its label. If the label is the target itself, it works like the same text printed directly. Other link syntax
and unfinished links show as written.

Thoughts show bold, italics and inline code the same way, in the folded preview too, except inside a fenced code block,
whose lines show as written. Their Markdown links show as written.

When a differing label qualifies as a web link (R-NFHM0), show the full browser destination and any warnings beside the
pointer on hover. Keep just the blue label in the reply. Once the disclosure has appeared in full (R-99F5K), the label
takes the same primary click as the address. A valid click before the disclosure appears, or when it cannot fit, shows
the address once after that label alone, even among identical links. It opens nothing, even if the disclosure appears
before release. The label stays live. The displayed address takes a separate click under the printed address rules.

Right-clicking a qualifying web label (including Control-click on a Mac) opens its menu without requiring prior hover.
Neither the press nor its release opens the address, copies it or toggles the line. The menu shows the same disclosure
and offers **Copy link** first. Include **Open in browser** and **Tunnel and open** only for eligible routes (R-99F5K).
Copy link copies only the complete serialized browser URL, without Markdown or a tunnel rewrite. If the destination
cannot fit, allow only Copy link, with a visible warning that the full URL isn't shown. If even the warning and command
cannot fit, allow no action. Neither the hover nor the menu changes selection or what a row or table copies.

Clicking any other differing label with or without modifiers opens the line, showing each such target after its label.
This leaves qualifying web labels and any addresses already revealed beside them alone. Clicking the line again anywhere
but on a live link closes it, subject to the clipping rules below. The line stays open through updates and reattachment.
A growing line takes the fold of its new text, closed by default. Revealing an address or toggling a line, drawer
(including its `… N more lines` or `… N earlier lines`, with or without a `shortened` or `partial` label) or group can
bring a link under the pointer. That link waits for pointer movement before a click can act. The same goes for a link
that a table's layout or panning moved there. In a table, only links, labels and shortened paths that are fully visible
act. Clicking a link that is cut off there, including a qualifying web label, does nothing, not even close its line. A
cut-off label or shortened path doesn't open its line, but a click on a cut-off toggle label still closes an open one.
Assistive technology gets the full target once with the label, even before a reveal or hover. A web address or path
shown in full follows the rules below. A `file://` address never opens, and Farhelm never treats it as the same file as
a path.

A long path in a reply, attachment row or folded tool title keeps its start and its whole file name, with `…` in the
middle. Resizing the pane leaves that spelling alone. Clicking it with or without modifiers reveals the full line just
as clicking a toggle label does. In a tool title it opens the drawer. Assistive technology gets the full path even when
the path is shortened. Leave paths intact everywhere else, including fenced code, open tool output, prompts, the path
inside an opened recording (R-MQKCY), thoughts, notices, permission requests (R-N40W8), the line an answered request
leaves, and forms with the rows they leave (R-YC4WY). Never shorten a path that contains or touches a visible escape.
Use the same printed paths the terminal recognizes, including within a label. An attachment is one path even when it
contains spaces. A line past the terminal's length limit (R-1A6GH) gets neither links nor shortening.

Links are found by the terminal's own rules for printed web addresses and paths (`CONTRACT/terminal-links.md`,
`CONTRACT/file-links.md`). A web address opens on this machine on a plain click with no confirmation, subject to hover
disclosure (R-99F5K), whatever Settings' web link choice, which is about PTY terminals (R-VSRPH): there is no program
here to pass a click to. In the Mac app, a Cmd-click on a remote session's loopback address opens it through a localhost
tunnel instead, as in a terminal (R-EAST9), asking R-Z0J91's first-tunnel consent. A file path shown in full is checked
on the session's host and disclosed, clicked, refused, saved and copied exactly as a printed path in a terminal is. Only
text drawn as the agent wrote it links: an address or path that contains or touches a visible escape (R-TVR0D) stays
plain text.

Copying gives the selected part of what the surface shows (R-85GG7), escaped (R-07RYQ). Select displayed text in a
folded row by character. Omit the clipped tail and the pane's cut mark. Keep shortened paths as shown. Work-group
headings select and copy as one full summary. Never include hidden bodies. An open row copies just the selected text.
Only the outer heading is one unit, even when narrowed. Select an inner exploration heading by character.

Select and copy the displayed text without separate status or time labels, including on settled forms. Work-group counts
remain part of the summary. Leave out separate line and edit counts, status, approval waits, tool and turn times, reply
and form ages, the gutter, added bullets, disclosure marks, quote rules and padding. Keep words and times in the text
itself, including a recording's duration, `Turn complete · 4s` and the full summary `3 reads · 1 failed · Turn 48s`.

In a table (R-PW8TS), copy the selected portions of the first and last cells and all explicit cells between them in
reading order, including those outside the viewport. Inside one cell copy only the selected text. Separate explicit
cells with tabs and rows with newlines. Keep explicit empties, omit missing trailing cells, syntax, padding and wraps,
and select a surplus line as escaped literal text. Add no separator for an untouched neighbour. Copy table independently
takes the completed table including headings once without reply metadata. Neither includes a destination hidden behind a
closed label.

For tables and prose alike, keep the span on an append within its last row only under R-85GG7's identity, prefix, cell
and character boundary checks. Drop it on other edits through that row except a reworded work-group heading above it.
Clipping away selected text, folding, unfolding, revealing an address, a replacement snapshot or going inert also ends
the selection.

enforced_by: test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::heading_levels_survive_without_the_markers,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::drag_copies_only_the_highlighted_characters,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_selection_copies_partial_cells,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::thought_markup_starts_at_the_first_visible_line,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::thought_fences_keep_code_literal,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::heading_spacing_and_copy_preserve_the_reply_structure,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::thought_selection_keeps_the_fence_and_literal_link,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_table_at_the_start_of_a_reply_copies_without_its_age,
test:crates/gui/farhelm-gui/src/direct_agent/tests/work.rs::opening_earlier_lines_holds_back_the_link_under_the_pointer,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::markdown_spans_are_drawn_without_markers_and_still_escaped,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_replacement_retires_link_presses_and_copy_ranges,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::brackets_without_a_destination_keep_their_formatting,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::a_stray_marker_leaves_later_italics_alone,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::longer_backtick_runs_quote_code_with_backticks,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::an_unclosed_link_leaves_the_rest_of_the_line_alone,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::only_fence_lines_are_left_out_of_a_reply,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::quoted_tilde_code_draws_and_copies_verbatim,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::a_tilde_fence_keeps_blank_lines_and_pipe_tables_literal,
test:crates/gui/farhelm-gui/src/direct_agent/view.rs::a_label_right_after_another_shortens_its_path,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_drag_across_rows_copies_what_they_show,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_cut_drawer_copies_only_visible_text_and_offers_no_links,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_printed_web_address_opens_on_click,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::web_label_pending_locality_reveals_only_the_pressed_occurrence,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::web_label_tunnels_only_after_consent,
test:crates/gui/farhelm-gui/src/direct_agent/tests/web_menu.rs::warned_copy_supersedes_file_copy,
test:crates/gui/farhelm-gui/src/direct_agent/tests/web_menu.rs::early_enter_opens_once,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_hovered_path_shows_the_file_display_once_the_host_vouches_for_it,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_click_on_a_checked_path_saves_the_disclosed_file,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_link_inside_escaped_text_stays_escaped_and_plain,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_cmd_click_asks_the_warning_then_opens_the_tunnel_through_the_helm,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_cmd_press_dragged_off_the_rows_and_back_opens_nothing,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::a_replys_markdown_loses_its_markers_and_keeps_its_text,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::reply_quotes_emphasis_and_unfinished_links_keep_literal_text,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::a_link_line_stays_open_across_replay_until_it_grows,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::italics_leave_printed_addresses_and_paths_intact,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::styled_labels_compare_their_drawn_text_with_the_target,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::emphasis_skips_markers_inside_bold_code_and_links,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::leaving_a_quote_ends_its_code_block,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_printed_url_keeps_its_underscores_on_click,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_label_discloses_its_escaped_target_without_opening_it,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::opening_and_closing_a_line_hold_back_the_link_under_the_pointer,
test:crates/gui/farhelm-gui/src/direct_agent/tests/work.rs::toggling_a_group_holds_back_the_link_it_moves,
test:crates/gui/farhelm-gui/src/direct_agent/tests/work.rs::showing_every_line_holds_back_the_link_that_takes_its_place,
test:crates/gui/farhelm-gui/src/direct_agent/tests/bottom.rs::opening_a_thought_holds_back_the_link_it_lifts,
test:crates/gui/farhelm-gui/src/direct_agent/tests/work.rs::a_narrow_heading_keeps_its_failures_and_copies_everything,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_shortened_path_discloses_before_its_first_check,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::approvals_and_literal_rows_keep_paths_exact,
test:crates/gui/farhelm-gui/src/direct_agent/view.rs::shortening_respects_the_recognizers_limit_and_keeps_the_filename,
test:crates/gui/farhelm-gui/src/direct_agent/view.rs::literal_links_keep_long_destinations_as_typed,
test:crates/gui/farhelm-gui/src/direct_agent/view.rs::an_opened_recording_keeps_its_whole_path,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::only_whole_disclosed_targets_link,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::copy_table_copies_what_every_cell_shows,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_panned_link_waits_for_the_pointer,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_link_moved_by_a_heading_waits_for_the_pointer, review

### R-PW8TS: Tables in replies

Only assistant replies render pipe tables. A table starts with a header line that has a pipe outside its cells and a
delimiter line that has one too and as many cells, each of one or more hyphens with an optional colon at either end for
the column's alignment. Both need to be complete, in the same quote context and outside code. Up to three spaces before
a line mean nothing. With four or more, or with a tab among them, as in a list item, the header, the delimiter and every
row need exactly the same indentation, and a line with another one ends the table. Such a table is drawn that far in, a
row with too many cells included, but the indentation never takes more than half of the pane's room for text. It is no
part of any row, so a copy leaves it out (R-Z6HX9). Never join a table across reply blocks, a tool call or an output
gap. While a reply is still arriving, keep its last lines visible as they come, and turn them into a table once the
delimiter is complete. A blank line, the start of another block or a completed line without a pipe ends the table. A
row's missing trailing values are empty. A row with more cells than the header stays as the agent wrote it, apart from
an indented table's indentation (above), over the whole width that leaves in the pane, and the table goes on after it.

Keep the columns aligned at every pane width. Values wrap within their cells first. When a reply is replaced, size its
tables from the new text alone, even if a table starts at exactly the same place in both versions.

The header and the first three complete body rows decide what kind of column each one is: how narrow it can get and how
much of the spare room it takes. Later complete rows refine the widths. A last line that is still arriving, a cell the
row leaves out and a surplus row say nothing about them. Use room that no column needs first. While rows can still come,
move the columns only for a clearly shorter table or new row, ever more rarely as the table grows, and once for rows
that arrive together. A late long value alone never makes a table wider than the pane. A wider character that can't be
broken still widens its column at once, however recently the columns moved.

Hold these moves back while the user holds on to something: in every table while text is being selected or a link is
pressed, and in a table while its scrollbar is dragged or it is being panned, momentum included. Make up for them when
that ends, is cancelled or the window loses focus, if the table is still there, at the width it has by then. A resized
pane or another text size refits the columns at once and keeps the pan within the table. While an edge is dragged back
and forth, share the room the same way throughout and settle once it rests. A complete table has the same columns each
time the pane settles at the same width.

Once a table can't grow any more, choose its columns once more from all its rows, whatever they were before, so that a
reply that streamed in and the same reply replayed look the same. That includes a last row without a line break at the
end of the reply, on cancellation or before an output gap, also when the turn goes on. A pause in the output completes
nothing.

Once the columns can't get any narrower, pan all of them together, each table on its own. A deliberate horizontal
gesture, Shift+wheel, a draggable scrollbar, a click on the arrow at a side where more remains and the keyboard
(R-W4PPP) all pan it, and the arrows show on which side that is. Vertical input always scrolls the transcript as it does
over prose, even over the scrollbar. What is left of a table's pan never pans another table and never scrolls the
transcript. A pause, a moved pointer, a turn up or down or the start of a new gesture (where the system reports it) ends
the pan, and what comes after counts as a new gesture. A sideways gesture that began outside a wide table isn't told
apart from a new one either.

A table has one header, which assistive technology and the selection both see once. Each value is read in reading order
with its column's title, also while it is outside the view. While rows of the table are in view, its header is pinned to
the top of the view once it reaches it, unless it is taller than a quarter of the view. A pinned header yields to the
end of the table. It takes no space, hides no action and doesn't change how far the wheel moves the transcript. What it
covers can't be clicked, and a selection dragged onto it from elsewhere ends at the start of the first readable row
below it. The page keys go less far where they have to, so that no row passes behind the header or the scrollbar unseen.
Copying is in R-Z6HX9.

enforced_by: test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_reply_table_reads_as_columns,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::table_arrows_pan_without_taking_focus,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_rewritten_table_and_a_withdrawal_match_a_fresh_view,
test:crates/gui/farhelm-gui/src/direct_agent/tests/reach.rs::a_screen_reader_that_connects_late_gets_every_row,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::vertical_turns_over_a_table_scroll_as_over_prose,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_sideways_swipe_pans_one_table,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_wheel_turned_with_shift_pans_the_table,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_new_gesture_or_a_moved_pointer_lets_go_of_a_table,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::the_keyboard_reaches_and_pans_a_wide_table,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_table_forms_when_its_delimiter_completes,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_tall_tables_scrollbar_stays_in_view,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::the_heading_stays_until_its_table_ends,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_long_scroll_across_tables_matches_plain_lines,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_tall_heading_scrolls_away,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_link_behind_the_heading_cannot_be_clicked,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::paging_skips_no_row_behind_a_heading_or_scrollbar,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_drag_onto_a_pinned_heading_ends_below_it,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::the_first_rows_settle_the_columns,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_column_of_later_long_names_gets_its_room,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::rows_are_as_tall_as_they_were_counted,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_complete_table_looks_the_same_however_it_came,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::columns_hold_still_under_a_press,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::columns_hold_still_while_their_table_pans,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_drag_holds_the_columns_until_it_ends,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_dragged_pane_edge_settles_at_rest,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_changed_text_size_or_width_leaves_no_old_layout_behind,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::a_shrinking_table_disturbs_nothing_below,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::only_what_a_row_says_sizes_its_columns,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::a_table_is_open_until_its_reply_is_over,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::a_tilde_fence_keeps_blank_lines_and_pipe_tables_literal,
test:crates/gui/farhelm-gui/src/direct_agent/table.rs::a_header_and_its_delimiter_start_a_table,
test:crates/gui/farhelm-gui/src/direct_agent/table.rs::an_indented_table_keeps_one_indentation,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::a_tables_indentation_is_in_none_of_its_rows,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::an_indented_table_is_drawn_further_in,
test:crates/gui/farhelm-gui/src/direct_agent/table.rs::a_near_miss_stays_prose,
test:crates/gui/farhelm-gui/src/direct_agent/table.rs::a_table_ends_where_another_block_begins,
test:crates/gui/farhelm-gui/src/direct_agent/table.rs::a_row_reports_the_cells_it_has,
test:crates/gui/farhelm-gui/src/direct_agent/table.rs::every_prefix_of_a_reply_reads_like_its_start,
test:crates/gui/farhelm-gui/src/direct_agent/table.rs::the_last_line_counts_once_the_reply_has_ended,
test:crates/gui/farhelm-gui/src/direct_agent/columns.rs::the_columns_share_a_pane_as_in_the_approved_study,
test:crates/gui/farhelm-gui/src/direct_agent/columns.rs::repeated_long_names_get_their_room,
test:crates/gui/farhelm-gui/src/direct_agent/columns.rs::a_complete_table_is_never_taller_than_its_first_fit,
test:crates/gui/farhelm-gui/src/direct_agent/columns.rs::a_few_long_values_leave_the_others_readable,
test:crates/gui/farhelm-gui/src/direct_agent/columns.rs::a_growing_table_moves_ever_more_rarely,
test:crates/gui/farhelm-gui/src/direct_agent/columns.rs::a_wide_character_never_waits,
test:crates/gui/farhelm-gui/src/direct_agent/pan.rs::scrolling_past_a_table_never_pans_it,
test:crates/gui/farhelm-gui/src/direct_agent/pan.rs::momentum_stays_with_its_table, review

### R-TVR0D: Escaping

This covers permission prompts and their options, forms (R-YC4WY: message, titles, descriptions, choices, the answers
shown back and the row they leave), subagent labels and assignments, tool headers, slash commands, plan entries, notices
and accessible names, and the transcript's prose and diffs. The activity line's current operation and its accessible
name use the same escaped host sentence, taking only the first layout line of a tool title (R-67S0N).

Before a directly integrated agent's stderr (startup notices, crash notices and error excerpts), output from a Codex
command or a completed Claude Bash call, or the text parts of an ACP `execute` call reach the app, the host removes
complete CSI sequences that set color or text style, move, save, restore, show or hide the cursor, or erase text at it,
turns `\r\n` into `\n`, and keeps only what follows the last carriage return in a line (or the last non-empty piece when
the line ends in one). For ACP this applies only to text from a `tool_call` or `tool_call_update` that itself says the
call is running or finished. Text overwritten before a carriage return is removed without a mark (accepted). Where the
host cannot tell, the text stays as sent and the app shows the codes (accepted): an ACP message that gives no status, or
a call taken over after a supervisor restart until the agent names its kind again. Permission requests and the drawers
they fill, also when a later message redraws such a drawer without new content, calls still pending, non-`execute` ACP
tools, command lines, titles, diffs, patches, forms and prompts are left as sent, and so is every other control
sequence, incomplete sequence and invisible or direction-changing character.

enforced_by: test:crates/farhelm-supervisor/src/direct_agent/ansi.rs::progress_keeps_the_last_visible_segment,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::execute_requires_kind_and_explicit_status,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::execute_drawers_keep_the_approval_raw,
test:crates/farhelm-supervisor/src/direct_agent/codex/projection/tools.rs::command_output_survives_split_progress_and_style,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_form_shows_the_agents_words_escaped_and_whole,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::prompts_prose_and_diffs_are_drawn_escaped,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_activity_line_names_the_latest_action_across_prompts,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::markdown_spans_are_drawn_without_markers_and_still_escaped,
test:crates/gui/farhelm-gui/src/direct_agent/tests/draft_kind.rs::a_returned_draft_discloses_hidden_arguments, review

### R-Q52B9: The surface follows the terminal text size

The transcript and the prompt editor are terminal-styled, so they follow the shared terminal text size (R-0VDWM) and
change with every terminal (R-1G35Z). A directly integrated agent's session counts as having a terminal open for the
text size shortcut (R-WQ1JJ) even with no shell tab.

Secondary text stays on whole points (R-WNZFC). Warnings pinned above the editor, an approval's waiting time and key
line, the voice controls and the prompt strip's labels and selection qualifiers keep the size of the app's controls, so
large terminal text doesn't crowd out the draft (R-F20D9). The strip's queued count has the size of its values, or that
of the app's controls where a narrow pane needs the room. While a permission request waits in a pane too short for the
usual spacing, the values under their labels and any queued count beside them are at most that size too, so that the
answers and the draft fit.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_text_size_shortcut_steps_a_direct_agent_session_with_no_shell_tab,
review

### R-QHC43: The slash-command menu

Offer bare /compact as a separate action where supported. Run it only on an explicit interactive choice. Leave ordinary
prompts literal. Follow R-KYVNC, including for an outstanding nonblocking form.

Reserve `/permission` before `/clear`, even when changes are unavailable. List it when supported or when distinguishing
an agent command of that name. A deliberate agent command stays a prompt. A bare built-in opens the available choices.
Filter by the trimmed remainder as one display name, retaining interior spaces and punctuation. Accept only a unique
whole label ignoring ASCII case or an explicit choice by identity. Never infer an ID from a label. Tab completes a sole
result or explicit pick without applying it.

When available, Permissions shares the strip stop with Model and Effort. Both menus show the same ordered native
choices, current and pending marks, explanations where known, Farhelm risk estimates and scope including persistence.
Warn on unknown risk. Attribute evidence separately and keep a launch bypass visible. A fresh selection authorizes that
change alone (R-YA7TT). An early Enter or one with any part of the choice hidden only reveals it or explains why it
cannot. Require a fresh press after presentation, including after an arrow, paste, dismissal or reconnect. Reject stale
choices. Keep text and attachments on refusal. On acknowledgment consume only the unchanged built-in draft. Never put
the change in chat, prompt history or the queue.

While the agent starts, has an open turn, waits on a permission request or blocking form or holds messages, while a
message is on its way (except one Escape already asked to stop, R-51AQN), while a setting change is unanswered, while
another clear or manual compaction is under way, while the app is not connected, or, after each connect or reconnect,
until the conversation has been on screen uncovered (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, R-51AQN),
Farhelm's `/clear` is refused. Nothing is lost, and a line says what is in the way. When the app refuses `/clear`
because of work, a message, a permission request, a question, a setting change or another clear, remove that explanation
once its reason changes or ends, even if something else still blocks the command. Leave other warnings alone and never
retry the command. Escape ends a turn, takes back a waiting message, refuses a request, puts away a form, and gives up
on an unanswered setting change or on a clear when the agent allows it (R-ATSYP). Escape shows how to stop the session
instead during a Claude (Farhelm) clear. In Codex (Farhelm) also refuse `/clear` while checking a model or effort switch
after a turn. Ask the user to try again shortly. Escape cannot cancel that check. It can hold a waiting start for at
most two seconds (R-H7VBZ). Without a waiting start, `/clear` can remain unavailable until the settings read times out
after 60 seconds. Otherwise the running agent is asked for a fresh conversation. Only once it names a valid new one,
which Antigravity (Farhelm) must also have finished setting up, does Farhelm clear the transcript and update the
conversation Restart resumes when the agent supports continuing. Opening a new conversation also removes from Up the
messages the old conversation's agent didn't get or may not have got (R-ATSYP). A refused or failed clear that opens
nothing removes none. Farhelm never retries the command on a guess. Uploaded files stay on the host, and chips still in
the editor stay there. If a reconnect leaves a message's fate unknown, the app says so and keeps its text under Up
(R-A70GF).

Background work alone does not prevent `/clear`. The new conversation opens with a warning that names what keeps running
and says that Restart ends it, or Stop where Restart isn't offered. In Codex (Farhelm, R-FWH6F) and Antigravity
(Farhelm) only the committed switch counts as opening a new conversation.

When a reconnect cuts off a `/clear` or a setting change before its outcome is known, and the refreshed session shows it
neither done nor pending, a note outside the transcript says that it may not have gone through, or gives the refusal
that arrived. Except for explicit next-turn choices (R-H7VBZ), a setting change sent during a turn isn't shown as
pending until that turn ends, so its note can appear while the change still waits. The note goes once the change shows
as made or pending, or when the user acts in the chat again (R-A70GF). A late refusal of a permission change, or of a
`/clear` that restores permissions, replaces it. A new conversation settles any earlier permission choice, and so does a
later one whose confirmation arrives before a reconnect.

An agent command whose name holds a space, a control character or an invisible or direction-changing character isn't
listed. It can still be typed, as far as its characters can be (accepted gap).

A bare `/` highlights `/model` when offered. In Claude (Farhelm), omit `/model` and `/effort` where the agent offers no
live choices. Keep their names reserved and explain Restart with… on typed attempts. If Clear comes first, leave the
bare slash without a highlight so Enter alone cannot clear the conversation. A complete name takes precedence over a
longer one starting the same way. The menu keeps its rows and their order while open. Typing filters them, and late
agent commands can fill an empty section once without moving the highlight (R-51AQN).

In the menu, Up and Down move the highlight, Tab completes the highlighted command or choice into the editor, and Enter
runs it, subject to R-51AQN's presentation and availability checks. Esc closes the menu without clearing the draft or
cancelling a turn. Esc gives up a pick only if Tab didn't write it into the draft. Any other close keeps the pick, even
when the draft is brought back later. If the agent isn't listing the picked agent command or choice, Enter says so and
sends nothing. During voice dictation, Esc cancels dictation and leaves the menu open (R-Y35VV).

While the draft is a picked command and the menu isn't drawn, the strip on the editor's top edge starts with a pill
naming the command and whose it is. After any pill show the session's short launch agent name when known, with its mark
where available and space permits, then **Model**, **Effort** and **Permissions**. Keep the full known name accessible
once even when shortened or hidden (R-F20D9). Use the settings the agent reports except for a Codex (Farhelm) selection
as described below. In Claude (Farhelm) show the effort Claude says it uses, before the first turn too. Follow each
later report at once, including a level that a skill sets for one turn. Leave it out when Claude hasn't said or its last
report may no longer hold: on another model, in a new conversation and after losing output. Omit absent settings with
their separators. What the launch asked for never stands in for it, and the permissions are never inferred from the
session's shield. The agent's mode counts as **Permissions** only where its modes are about permissions. A harness whose
modes mean something else has to say what they are through its adapter. The agent name and mark take no input.

Model, Effort and available Permissions share one Tab stop just before Transcript, including on macOS with Keyboard
navigation off. Left and Right switch settings. Hover a label or its value for about 300 ms to preview choices without
taking focus. Allow the same time to cross to the preview. Switching previews is immediate. Click a choice directly or
click the setting or press Enter to open the keyboard menu at the pick, current choice or first available row. Up and
Down move and reveal the highlight. Escape returns to the previous focus. A successful pick focuses the editor without
changing its contents, selection, history, files or voice input. The reply takes no focus.

Offer the same live choices as the slash commands, preserving their order and disambiguating identical labels. Never
query the launch catalog. Explain missing choices, pointing to Restart with… in Claude (Farhelm). Keep the menu above
the prompt controls and inside the pane. Do not show it over a request, during a drag or while another menu is open.
Reject a press spanning a move, replacement or withdrawal. Close on loss of the setting or eligibility (R-2805S).

For Codex permissions, keep the current value visible in the menu while the strip shows the staged choice with
`Next turn`. Explain that the choice persists for subsequent turns from all senders. After the turn is accepted, name
the accepted setting separately from any actual report (R-072SE).

In Codex (Farhelm), show the Model and Effort pick on the strip as soon as the host accepts it. A newer pending pick
wins over an unverified attempt, which wins over the reported pair. Take Model and Effort together. Never borrow a
missing effort from the previous model. Where it fits (R-F20D9), show a muted `Next turn` inside each changed setting
for an unsent pick during work. Compare IDs against the same snapshot. Where the change is uncertain, show one cue on
the last setting in the pair. Show a single `Checking` for a sent switch awaiting confirmation, `Unconfirmed` if
verification failed or `Pending` if the host gives no phase for a pending pick. Leave confirmed settings and an idle
pick with a known phase unqualified. During work also give the confirmed values in the menu and the strip's accessible
description. Keep the menu's current marks on the reported settings. Mark the pick distinctly. Explain in both places
that an idle pick applies to the next new turn and is discarded on Restart or successful `/clear`. If verification
fails, say once that the choice may have applied and choosing again retries it. A choice for the next turn counts as
accepted for persistence below only once Codex confirms it (R-H7VBZ). Queue never runs a built-in command.

On one row each label stands before its value. In a pane 430 px wide or less, or where the complete strip excluding
optional context doesn't fit on one row, each label goes above its value, in the same order. A label is never cut, since
`Default` alone doesn't say which setting is at its default. A value can be, and assistive technology always gets all of
it. Where an open form has the editor's place, or the agent takes no more prompts, the same strip stands once at the
bottom of the pane instead.

`/model` and `/effort` change the session's advertised configuration options. While a blocking form waits for the user,
they and a mode change are refused with that reason: the agent could drop what it was doing and leave the user answering
nobody. An unrecognized `/command` submitted with `Enter` goes to the agent as a normal prompt, except that Enter over a
typed part of a command whose menu went away without Escape reopens it where there is room and no blocking form waits
(R-51AQN). An accepted `/model` or `/effort` choice persists for that session across `/clear` and plain Restart
(including after a host reboot, where no live agent process remains) while the new or restarted conversation still
offers that choice; if it does not, Farhelm warns, leaves the agent's own setting in place, and updates the persisted
choice to what the agent kept. Replace, Replace with, Clone, and launcher defaults still use the session's original
launch settings, never mid-session `/model` or `/effort` choices. Restart with opens on the session's launch settings
and, when submitted, clears any persisted `/model` or `/effort` choices.

The command menu separates Farhelm's built-in commands from commands the agent advertises with quiet section headers,
Farhelm's mark versus the session's harness mark, truncation-safe origin pills that stay visible even when long command
descriptions clip, and screen-reader origin prefixes. When an agent advertises a command sharing a built-in's name (such
as `/clear`), Farhelm's built-in always lists first and is highlighted by default, so a typed name and Enter choose
Farhelm's built-in, subject to R-G9FHQ even with the menu closed. Picking the agent's command runs only that command. A
submitted prompt that comes back stays a message until its first word is edited (R-51AQN).

enforced_by: test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::compact_is_not_a_default_on_a_fragment,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::claude_launch_settings_stay_out_of_the_live_menu,
test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::claude_shows_settings_it_cannot_switch,
test:crates/farhelm-supervisor/src/direct_agent/claude/compact.rs::the_strip_names_the_model_claude_reports,
test:crates/farhelm-supervisor/src/direct_agent/claude/compact.rs::an_unreliable_model_stays_off_the_strip,
test:crates/farhelm-supervisor/src/direct_agent/claude/compact.rs::the_strip_follows_every_effort_report,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::permission_waits_for_the_helm,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::only_a_refusal_settles_a_permission_change_across_a_reconnect,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::a_refused_clear_leaves_an_earlier_one_in_doubt,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::a_newer_choice_or_conversation_settles_an_earlier_one,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::permission_clear_refreshes_after_work_ends,
test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::hovering_and_picking_a_model_keeps_the_editor,
test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::the_settings_share_a_stop_before_transcript,
test:crates/farhelm/tests/e2e/direct_agents.rs::taking_back_and_stopping_clears_the_way_for_a_clear,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::the_menu_distinguishes_the_pick_from_the_current_choice,
test:crates/gui/farhelm-gui/src/direct_agent/tests/action_notes.rs::commands_are_checked_against_the_new_session,
test:crates/farhelm-supervisor/src/direct_agent/codex/settings.rs::only_a_confirmed_switch_replaces_the_saved_pair,
test:crates/gui/farhelm-gui/src/direct_agent/tests/action_notes.rs::a_change_during_a_turn_can_still_be_pending,
test:crates/gui/farhelm-gui/src/direct_agent/tests/action_notes.rs::refusal_text_survives_the_rebuilt_transcript,
test:crates/gui/farhelm-gui/src/direct_agent/tests/action_notes.rs::starting_another_turn_does_not_answer_a_setting,
test:crates/gui/farhelm-gui/src/direct_agent/tests/action_notes.rs::a_live_refusal_does_not_leave_a_spurious_warning,
test:crates/gui/farhelm-gui/src/direct_agent/tests/undelivered.rs::up_recalls_undelivered_prompts_in_place_until_clear,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_clear_steps_over_a_prompt_already_asked_to_stop,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_clear_refusal_does_not_carry_over_to_the_next_permission,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_clear_refusal_survives_the_step_between_two_turns,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_clear_refusal_ends_with_a_message_that_never_went,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_clear_refusal_tracks_the_first_of_two_permissions,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_new_conversation_retires_the_second_clear_refusal,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_clear_refusal_waits_for_complete_catch_up,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_waiting_form_holds_back_a_prompt_and_a_clear,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::typing_a_slash_lists_the_built_in_commands_first_and_filters_as_you_type,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::late_commands_fill_the_section_once,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::the_whole_command_wins_over_a_longer_name,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::a_withdrawn_default_keeps_the_fragment_and_files,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::agent_names_with_spaces_or_hidden_characters_are_not_listed,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_arrows_move_the_menus_highlight_and_enter_or_a_click_runs_it,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::clear_asks_for_a_new_conversation_and_keeps_the_attachments,
test:crates/gui/farhelm-gui/src/direct_agent/tests/draft_kind.rs::a_pick_waits_for_the_agent_to_list_it_again,
test:crates/gui/farhelm-gui/src/direct_agent/tests/draft_kind.rs::enter_reopens_a_partial_command_after_an_outside_press,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_clear_the_host_refuses_comes_back,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::an_agent_clear_described_as_farhelms_is_told_apart_by_its_origin,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_typed_clear_runs_farhelms_clear_whatever_the_agent_advertises,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_long_description_never_cuts_the_origin_pill,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::every_command_row_is_named_with_its_origin,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::an_uncertain_send_stays_visible_beside_an_upload_failure,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_clear_with_something_in_the_way_keeps_the_draft,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_refused_clear_keeps_the_draft_and_the_upload_warning,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::enter_on_clear_over_a_reconnect_in_an_unshown_frame_runs_nothing,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_hidden_agent_clear_never_runs_the_builtin,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_withdrawn_agent_clear_never_runs_the_builtin,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_clear_is_refused_unless_the_session_is_idle_and_ready,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_refused_clear_changes_nothing_and_asks_for_no_checkpoint,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_published_clear_survives_a_reconnect_whose_journal_lost_the_answer,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_lost_clear_is_not_offered_for_a_blind_retry,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::model_and_effort_drill_down_in_place_and_set_the_advertised_option,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_value_command_the_agent_does_not_offer_is_refused_with_a_note,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::an_unknown_slash_command_and_an_agent_command_go_out_as_prompts,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::escape_closes_the_menu_and_keeps_the_draft_and_the_turn,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_escape_leaves_the_slash_menu_open,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_menu_opens_above_the_editor_and_any_waiting_request,
test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::the_strip_shows_only_what_the_agent_reports,
test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::everything_on_the_strip_fits_at_any_width,
test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::only_a_value_without_room_is_cut,
test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::the_strip_stands_alone_where_there_is_no_editor,
test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::the_strip_keeps_transcript_next_to_the_editor,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_busy_clear_is_refused_and_keeps_the_waiting_prompt,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_restart_keeps_the_viewers_model_and_effort,
test:crates/farhelm/tests/e2e/direct_agents.rs::restart_after_reboot_keeps_the_viewers_model_and_effort,
test:crates/farhelm/tests/e2e/direct_agents.rs::restart_and_clear_forget_an_unavailable_effort_after_warning_once,
test:crates/farhelm/tests/e2e/direct_agents.rs::agent_restart_keeps_the_choices_but_new_sessions_use_the_launch, review

### R-KYVNC: Compact the current conversation

Offer Compact with “Summarize this conversation to free context.” only where the connected agent supports it. The
summary can cost tokens. Keep the same conversation, history, resume target and permissions. Keep Antigravity's agent
command and ordinary usage reports. Never ask the model another question to measure context.

Require an idle conversation without pending settings, requests, forms, messages, attachments, recording or other work.
Accept an explicit pick or Enter on exactly /compact after the choice is visible. No trailing spaces. Do not run
automatically. A click or an arrow pick followed by Enter can choose the displayed action. Tab fills and Escape
dismisses. A partial match alone never activates it. Require the same presentation after a paste. Keep returned,
recalled, retracted and dictated messages literal until a first-word edit (R-51AQN). Never substitute the action for a
picked agent command, a submitted prompt or a replay, or send an unavailable pick as text.

Check readiness and the current run and conversation again on the host. Include minimized forms, pending uploads, staged
next-turn choices, unconfirmed changes and background work in the checks where known. Explain what prevents the action,
including how to use a pending choice first. Keep the draft on refusal. On acceptance consume only the unchanged command
in the requesting editor. Keep later edits and other viewers' drafts.

From submission until resolution refuse another Compact, Clear, setting changes, sends, steering and Queue in this
conversation. Keep editing, Stop and real requests available. Hide Queue and steering hints. Recheck dictation before
sending and keep a recording that cannot go out. Never schedule a send for later. Do not affect other conversations or
exchanges between an agent and its subagents.

Show one accessible outcome near the editor even when scrolled up. Distinguish success without a reading from failure.
Explain the next safe step. If the outcome is uncertain say it may have compacted. Reconnect to the current operation
and never replay the action. A missing answer must have a bounded wait.

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::compact_arrow_waits_for_a_visible_highlight,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::compact_recovery_without_messages_or_a_meter,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::compact_stop_precedes_an_overlapping_turn,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::compact_explains_a_disconnected_enter,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::compact_advice_belongs_to_one_conversation,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::compact_reconnect_matches_the_submission,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::compact_retires_automatic_dictation_send,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::compact_requires_a_presented_draft,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::compact_keeps_edits_and_correlates_refusals,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::compact_blocks_submissions_and_keeps_stop,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::compact_refuses_pending_settings_and_uploads,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::compact_requires_the_idle_target_and_a_saved_admission,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::saved_metadata_cannot_enable_compaction_on_acp

### R-3VV6W: Context beside the prompt

Codex shows the latest call's token count as a proxy for context used. After a verified manual compaction Codex can show
its reported estimate. Claude can show the SDK estimate against its effective window. Mark these readings as estimates.
Keep a valid reading through supervisor updates when it fits, subject to the usual reset and size limits. The count
includes instructions and can lag the conversation.

Show how much of the context window the agent last reported using, as `Context 42%`. Divide tokens used by the reported
capacity and round the percentage down. Show eight segments to its left at every level that fits (R-F20D9). Round the
displayed percentage to the nearest eighth, ties up, filling none at 0%, all at 100% and one to seven otherwise. Empty
segments take the rule's color. The filled segments and text are dim below 75%, amber from 75% and red from 90%. Change
back as soon as the reading drops.

Hovering over the group shows the exact counts with thousands separators, e.g. `Context · 442,500 of 1,048,576 tokens`.
Keep that reading fixed while the help is open. Withhold or dismiss the help if it would obscure a request or form.
Expose the current counts on demand through the strip even where only assistive technology can read them. Add no Tab
stop or announcements.

Show an estimate as `Context ~13%`. On hover and for assistive technology use “Estimated context · 34,498 of 258,400
tokens” with the actual counts. For Claude add “Based on Claude’s effective context window.” Apply the same treatment on
later Claude readings. Keep the old reading until compaction starts, then withdraw even frozen help. On success show the
new reading by completion or say “Conversation compacted. Context usage unavailable.” Leave the meter absent after
uncertainty until a fresh report. A refused start leaves it alone.

Hide the reading while disconnected, starting, compacting or closed. On reconnect wait for the new attachment's snapshot
or a later update. A new run (including Restart), a new conversation, a change of active model (or one the user gave up
waiting for, which the agent may still have made) or lost output requires a fresh reading. Leave it out when
unavailable, including when other data needs the space in the session metadata (R-MG4R6). Omit input and output totals
and the compaction marker.

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::context_estimates_keep_the_source_with_the_frozen_counts,
test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::compacting_withdraws_even_frozen_context_help,
test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::context_uses_only_the_space_left_on_the_strip,
test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::codex_context_survives_reattach_and_idle,
test:crates/farhelm-supervisor/src/direct_agent/codex/tests.rs::context_reports_the_latest_call_only,
test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::context_keeps_its_eight_segments_through_changes_of_level,
test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::context_help_freezes_until_the_next_hover,
test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::context_yields_to_requests_and_forms,
test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::context_belongs_to_the_live_attachment

### R-RRTQ6: Host-side durability

Updating or restarting the supervisor does not interrupt a live turn; the supervisor takes the agent's output from the
host process again once it is back.

enforced_by: test:crates/farhelm/tests/e2e/direct_agents.rs::a_pending_permission_survives_a_supervisor_restart,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_pending_permission_survives_a_viewer_disconnect, review

### R-VVYHG: The bounded transcript and its gaps

The transcript does not survive the host machine rebooting or the host process ending.

enforced_by: test:crates/farhelm-proto/src/direct_agent/tests.rs::every_output_variant_round_trips,
test:crates/farhelm/tests/e2e/direct_agents.rs::an_output_gap_while_no_supervisor_reads_is_recovered, review

### R-0HQSX: The transcript after exit

How the status line words each of the three cases is the desktop app's (R-F20D9), what happens to prompts still waiting
is the supervisor's (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, R-ACCKR), and what happens to one still
on its way from the app is R-A70GF's. Copying the unsent draft needs neither a running agent nor an available Restart.
Restart restores it to the editor without sending it. How much error output is kept, which exits count as asked for, and
what a run that already has an Error shows are the supervisor's
(`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, R-8SQ2T).

A Replace the user starts locks the source chat's live editor as soon as they confirm it, including Replace with and
bulk Replace (R-DEXZZ). Leave the draft selectable and copyable in the dimmed editor with a muted caret. Show a calm
status note directly above it, visible even when a form takes its place. Say whether Replace is running, has timed out
waiting for the host (R-FYHV7) or is waiting for YOLO confirmation (R-1QBY8). Only in that last case, put a compact
Cancel button on the same line to cancel the question and unlock editing. Keep it busy while the host saves a permanent
answer (R-GYPW2). Switching sessions and coming back preserves the lock and note. If Replace fails, is cancelled or
otherwise settles without removing the source, restore editing at once with the draft intact.

An agent's Replace never locks the editor, even after the user allows its card.

enforced_by:
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_ready_crash_quotes_only_post_handshake_output,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_closed_ready_stream_reports_its_tail_only_once,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::only_a_committed_stop_suppresses_the_crash_notice,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_recorded_direct_launch_error_remains_deletable_after_its_host_is_gone,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_definitive_failed_restart_removes_its_spec_and_records_the_previous_exit,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_whose_undo_cannot_be_saved_leaves_the_session_usable,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::adopted_stops_do_not_look_like_crashes,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::replace_yolo_cancel_from_chat,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::replace_yolo_busy_cancel,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::replace_keeps_the_draft_copyable_without_sending_or_stopping,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::replace_locks_only_its_chat_across_switches_until_a_late_failure,
test:crates/gui/farhelm-gui/src/direct_agent/tests/draft_kind.rs::an_ended_draft_scrolls_and_copies_the_original_text,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::an_ended_draft_keeps_the_card_and_header_asking_even_with_skip,
test:crates/farhelm/tests/e2e/direct_agents.rs::stop_leaves_the_final_transcript_viewable,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::output_after_the_exit_is_passed_over,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::an_agent_that_exited_leaves_its_transcript_and_a_calm_ended_line,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_failed_setup_replaces_the_editor_and_keeps_the_waiting_prompts,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_closed_reattach_keeps_a_prompt_on_its_way_in_history, review
