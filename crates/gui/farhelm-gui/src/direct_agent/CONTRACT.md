+++
summary = "A directly integrated agent's surface: the transcript view a session's terminal set shows in place of its main terminal, its own direct-agent stream, the prompt editor and what it shows of the host's prompt queue, the ask bar, and the escaping of everything the agent wrote."
depends = ["crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/direct_agent","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/gui/farhelm-grid-model","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/desktop","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/harness","crates/gui/farhelm-gui/src/launcher","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/session_list","crates/gui/farhelm-gui/src/store","crates/gui/farhelm-gui/src/terminal","crates/gui/farhelm-input-mapping","crates/gui/farhelm-gui/src/voice"]
wire_depends = ["crates/farhelm-helm/src/sessions","crates/farhelm-supervisor/src/direct_agent","crates/farhelm-supervisor/src/service"]
implements = ["direct-agents","security","session-view","attachments","keyboard-focus","desktop-chrome-and-ui","file-links","terminal-links","open-url-and-tunnels","helm-connection","notifications-alerts","session-status-row","terminal-core","templates-quick-launch","harness-antigravity","harness-codex","checkouts","sessions-restart"]
implements_rules = ["R-JWFRY","R-SD8RV", "R-DKAHM", "R-M0DN7", "R-6VHWT", "R-EF4P7", "R-2P4J5", "R-3J7J9", "R-MC1DX", "R-27FD6", "R-WSGMQ", "R-B37QE","R-P62NG","R-1ZYR9","R-MSEN9","R-CR7XB","R-R5MY8","R-YA7TT","R-QJB3P","R-DEXZZ","R-FYHV7","R-1QBY8","R-2TJWS"]

[[owns]]
path = "crates/gui/farhelm-gui/src/direct_agent.rs"
tag = "permanent"
reason = "module file beside its directory"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "Nine rules cover the set, stream, escaping, queue, transcript defaults, text size and tunnels. R-F20D9 also covers startup and R-99F5K the tunnel hover. Their details, the recovery and command exceptions for /clear and the enforcing tests take the file to about 55 KB."

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "R-A70GF's summary distinguishes when notes about prompts and interrupted actions retire, beside how a prompt in flight settles. With the other eight rule summaries this exceeds the 2.5 KB cap."

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "15 rules across queue, transcript, focus, slash menu, keys, attachments, drafts, copy and links. The slash menu's lifecycle, the two link paths, taking a queued prompt back and when an interrupt can go out before a turn's start each need their own reasoning. With the enforcing tests they take the file to about 130 KB. Splitting the file would separate the send, retraction and interrupt rules from the transcript state they read."

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "R-NFHM0's summary names the held-back display and the raised refusal as well as cross-style recognition and the undisturbed press; with the other 14 rule summaries it comes to about 11.5 KB, over the 3.0 KB cap; left for summary maintenance"
+++

# Direct-agent surface: contract

What the terminal set and the session pane may rely on from a directly integrated agent's surface, and what it promises
about the stream behind it. The product promises (what the surface shows, the ask bar, the queue) are the direct-agents
part's; how the surface keeps them is in `INTERNALS.md`.

## Summary

- R-CZFGC: The surface opens one direct-agent stream through the terminal set. Recent visits retain the surface and its
  lease (R-SXBM3). Independently, the pane parks the whole set while the attachment can settle submitted work or a note
  names or counts returned prompts outside the editor (a closed run's note until the user returns). The note about
  actions a reconnect cut off (R-A70GF) never parks the set. An answer to a form (R-YC4WY) counts until its outcome is
  known. Protection also ends when a terminal agent takes over the session. When protection ends only a recent hidden
  surface stays attached.
- R-5NGMH: A different agent ID means a new agent. Follow the list and stream even without a Replace reply. Between
  chats keep the draft and messages the old agent didn't get or may not have got. Settle the app's copies against the
  new snapshot and never send them.
- R-A70GF: Beyond R-PXT0D, nothing is resent. The app keeps a copy of each prompt until the supervisor says it is saved,
  refused or taken back. With `Steer`, saved starts and steers still need an answer. Keep the last observed queue
  separately for reboot recovery (R-F20D9). A take-back waits for its own answer. For a saved prompt listed as
  undelivered or uncertain, use the host's text under Up, keeping local text if the host omitted it and only while
  listed. During a `/clear`, hold prompts for the next conversation only. Require exactly one advance in the same known
  run, return held prompts on unexpected resets and explain a skipped conversation when giving them back. Give them back
  as unsent if another Farhelm installation takes over the host. Send only when live and able to send to that
  conversation, otherwise give them back as detailed below. On reattach, settle by ID from the whole prompt record and
  undelivered list (table in detail). A prompt that never arrived goes back into an empty, editable box on an open
  surface, otherwise to history. One that may have arrived goes to history as possibly delivered. One note names the
  first and counts the others. Give missing files their own unclamped reminder directly below it, even under an open
  form. While closed, count them in the note instead. Offer Up for recallable returns in history, even for one unsent
  message after a disconnect. While a slash menu takes the arrows or a permission request waits over an empty editor,
  name history without Up. Hide Up while a form replaces the editor (R-YC4WY). Restore the hint when available. A
  put-back note retires when the editor empties (no text or chips), when the closed status line replaces the editor, on
  `/clear`, or when leaving a walk displaces that draft into history (keep the count of the others). Refused setting
  changes and ones leaving that draft's chips keep it. Setting changes leave every other note about prompts intact. Give
  any count of others before the quote. While closed offer neither Up nor re-attaching. Up can recall files alone while
  their paths survive. Keep available labels and recordings with the matching prompt even after settlement. Name known
  missing files and count the rest (closed case above). Unsaved copies go with the UI session (replay and editing gaps
  in detail). After a reconnect, use one separate note for unresolved stops, setting changes, `/clear` and take-backs.
  Quote refusals the reconnect would erase without guessing what they answered. Never retry. See detail for pending
  changes, delivery, dismissal and run changes. Apply the same draft retirement rule to an acknowledged `/permission`.
  While Replace holds the editor read-only (R-DEXZZ), put returns and refused `/clear` commands in history and omit the
  Up hint.
- R-48NJ4: An undecodable binary frame, a repeated ID in the undelivered list or a catch-up shape breach (one snapshot,
  then the complete prompt record and list before any live event or replay marker) is a protocol fault the surface
  restarts on the terminal's fault ladder, ending on a red "Agent stream error" band. If no snapshot arrives within 60 s
  the attempt fails and the stream reconnects. Quiet after the snapshot is no fault, but the surface never goes live
  without the whole record and list.
- R-67S0N: Beyond R-TVR0D, all agent/host text renders via the host-text element. Tab escapes a permission label or a
  Model or Effort ID. Returned messages follow R-3K9DF. Show an escaped copy beside any draft with hidden characters.
  Table content escapes tabs too.
- R-MVNCQ: The experimental notice comes only from the session's launch harness being experimental, never from a
  harness's name.
- R-P8XKC: During manual compaction keep editing available but refuse desktop sends, steering and Queue before
  submission. Explain the wait and retain drafts, files and recordings. Otherwise in the editor Enter sends the prompt
  (completed attachments alone count) or runs a picked row or a typed built-in. It never answers a permission request.
  Tab into the answers selects nothing. Enter there requires an arrow choice (R-N40W8). With the menu open Enter runs
  its highlight only when R-51AQN's presentation and availability checks pass. A still-matching typed fragment reopens
  the menu on Enter only after a close without Escape, with room and no blocking form waiting. Once R-51AQN's
  presentation checks leave Enter to the draft, outside a history walk, Enter on typed bare `/model` or `/effort`,
  trailing spaces included, opens choices even after Escape or explains what prevents it, sending nothing. Shift+Enter
  breaks the line unless dictation takes it (R-6VHWT). A drawn menu replaces the strip's ordinary hint with its own in a
  fixed foot wherever it fits with a whole row (R-51AQN), even with settings or queued prompts. It names Enter and Tab
  only with a highlight, otherwise just Esc. The permission menu has only its own key line while a mode can be chosen.
  Dictation hides the ordinary and menu hints, not the steering hint, until the user sends or cancels or something
  interrupts it. A blocking form (R-YC4WY) prevents prompt sends and hides the send hint. Refuse `/clear`, `/model` and
  `/effort` locally during that wait, even with a value. Keep the draft and explain that the question comes first. A
  minimized optional form leaves sending and its hint alone, including voice auto-send. With the form open Enter is the
  form's unless focus is in the permission answers (R-N40W8). Require review and explicit Submit for consequential
  answers. During a steerable turn, show and announce that Enter steers and Ctrl+Enter queues, alongside a Queue button,
  even when settings fill the strip. With `Steer`, keep the draft if the shown destination changed and require confirmed
  audio support before recording and again before auto-send. Keep the recording for manual submission if the voice
  checks below fail. A child permission request alone blocks voice auto-send but leaves manual starts, steering and
  Queue available. Reserve the single-line `/permission` built-in and require the disclosed choice (R-51AQN). While
  Replace holds the editor read-only (R-DEXZZ, R-0HQSX), Enter, Ctrl+Enter and Queue neither send nor run commands. Hide
  Queue and all send, steering and menu hints. On hover explain that the draft can still be copied. When neither Replace
  nor a blocking form intervenes, Claude (Farhelm) without live choices keeps typed `/model` and `/effort` attempts with
  or without a value, keeps their files and points to Restart with… without sending anything.
- R-F20D9: Fold each uninterrupted stretch of thoughts and tool calls in a turn into one initially closed work-group row
  showing live counts (or `Thinking` / `Tool details`) and an inline amber failure count, settling on a matching normal
  turn end with a known duration to `Worked for <compact>` for a single uncut group or `Turn <compact>` on the last
  group of a split or cut-start turn (keeping counts or `Thinking details` when duration is unknown or thought-only is
  no longer current, `N unfinished` when a call remains open without lost continuity, and `partial` on a cut leading
  segment), with narrow-width degradation (total -> ellipsize -> `N failed`); an overtaken (`Superseded`) turn leaves no
  completion row, keeps counts (or `Thinking details`) with no duration, keeps still-running carried calls active rather
  than adding `N unfinished`, and updates them in place live and across reconnects. Inside an open work group, group
  consecutive successful reads and searches (manually opened calls break the group, R-W4Y0S); start running and
  completed drawers (including commands, edits, and generic tools) closed and start confirmed failures, documented
  nonzero exits, user-rejected tools (both commands and non-command tools), and cancelled commands open (with refusal
  precedence over Failed and exclusion from failure count while rejection evidence survives). Thoughts start folded to a
  preview of their first line with visible text. Recordings in prompts (R-MQKCY) start folded. A completed command
  without a documented exit status says `exit unknown` and never suggests success. Show reported exit codes. Show each
  patch's status, operation, paths and supplied changes, including hunk context. Count changed lines. Click to expand or
  collapse a 12-line preview, of the last lines for a command that has no result yet, failed or was cancelled and of the
  first for everything else, refused commands included. A folded row takes one line, cut with `…`, and shows its whole
  first title line once open. An open tool drawer with nothing visible in it says so (detail). A tool call marked as cut
  for length or as missing something Farhelm can't show, such as an image (R-BGGMT, R-PS4ZX) says so wherever its counts
  show. It says `shortened` beside an edit's `+/−` totals from before the cut, `partial` when it lacks those totals, and
  how many parts were left out. A narrow folded row gives up the counts before it would show them without that word (gap
  for older saved calls in detail). A turn's start draws no row. Plain replies without work leave no normal footer; a
  normal stop known to have had neither work nor reply leaves a quiet `Turn complete` row (with compact duration when
  known) unless a prompt comes right after it. Answered asks leave one line, queued/`sending…` rows show host-queued and
  in-flight prompts. Say under a message what it waits for (the main agent's permission request, the turn, the current
  step or pickup), including on reattach (words and delays in detail). Only the ready main agent's request counts, even
  between turns. Omit these during a blocking form or `/clear`. Mark slow take-backs in progress without implying a
  return or displacing the activity line. A refusal of the user's own input stays below a reply or thought still
  arriving and never splits it. Update replies and thoughts in place by item ID. An empty replacement withdraws the item
  from every surface. Startup notices hide on ready/lost, and closed surfaces replace the editor with a calm status line
  and leave the draft available to copy. On loss say Farhelm can't reconnect and suggest Restart if offered, otherwise
  Replace. Promise no way back on exit or failed setup. After a reboot show the last known waiting messages with Copy
  and mark uncertain delivery. While connected, the activity line above the editor shows what became of the user's stop
  while its turn or manual compaction is outstanding, else a ready agent's waiting request, else its blocking or open
  form, else `Compacting…` during manual compaction (R-KYVNC), else a turn's current operation, else `Sending` for a
  prompt on its way to an idle agent, else a setting change or `/clear` unanswered for a second, on one line, with the
  open turn's time beside its status and a selected tool call's time after five seconds (detail). For an idle, ready
  agent with none of these it is not drawn, and the lit elbow and an accessible `Ready` say so. Show a pending or
  unverified pair on the strip. Follow R-QHC43 for its qualifier, keeping the status accessible even where only the pair
  fits. Lead the permanent ribbon with the known launch agent, after any picked command. Use bold prompt green on dark
  green for the name, with its decorative mark where available and space permits. Keep the full name accessible once
  even when hidden. Give Model, Effort and Permissions the same normal terminal foreground and weight and keep supplied
  spelling. Stack labels above values before cutting the pill and then values. Drop the logo before shortening or hiding
  the name last (detail). Allow for the estimate sign. Fit context only in spare rule space, dropping its gauge first,
  then the whole reading (R-3VV6W). Shrink permission details before scrolling options to keep the draft or open form
  visible. For R-3WY57's reply ages and live and frozen turn, tool, subagent and approval times, use one shared clock at
  a time and expose values on demand (detail). Pin subagents above the line on a live, open surface. Show the escaped
  name and any assignment inline, on passive hover and in full to assistive technology. Give these rows no hover help
  while the surface is inert or a permission request or form waits, and drop a row's help with the row (detail). Show
  confirmed background work on an otherwise idle agent. An optional form keeps Answer on the line even between turns
  unless a permission request waits. Each undelivered prompt's warning quotes its start where available, says whether it
  might have reached the agent and counts the prompt's files. For a lasting refusal (R-48MNQ) the card holds no pulse or
  spinner handle and draws no spinner even under reduced motion. Inset each work summary and its expanded contents
  together where space permits. Keep reply bullets aligned and preserve the narrow-pane failure indication.
- R-XJGTX: Desktop side of R-Q52B9: transcript and editor follow shared terminal text size and its shortcut never
  reaches the editor.
- R-99F5K: On every platform opening a qualifying web label with a primary click requires full, presented, uncovered
  disclosure of its browser destination and applicable warnings at press. Keep the same occurrence, route and disclosure
  through release. An early or oversized reveal under R-Z6HX9 opens nothing. On macOS, remote loopback links (R-EAST9,
  R-47Y29), tunnelable or not, require the remote-host hover presented, visible and uncovered at press (a click without
  it is refused with the terminal's explanation), Cmd-click tunnels with consent or is refused when no tunnel can carry
  the link, other admitted primary clicks open locally, and tunnel failures show in the terminal's notice unless inert
  (local/non-Mac exclusions in detail). A separate menu command may use the menu's own presented disclosure instead.
  Offer navigation only when the route is known and shown. A copy-only menu gains no later command.

## Rules

### R-CZFGC: The set's main surface for a direct agent

When the stream kind calls for a direct-agent surface (R-GB343), the terminal set reuses the session's retained
`DirectAgentView` or creates one. The set drives it through `MainSurface` in
`crates/gui/farhelm-gui/src/terminal/set.rs` as it drives a main terminal. The view's focus handle is the session's home
for the focus coordinator. The view holds back its own notices as the session view asks (`hold_notices`), draws dimmed
and sends nothing while inert, skips a reconnect wait on Reconnect now and shares the session's tunnels with the tabs.
The current set subscribes to the size the surface reports after layout (R-0M22M) so hidden shell tabs fit. A
measurement from an earlier mount cannot size them.

The surface opens one stream at once. Recent visits independently retain the direct surface and its lease (R-SXBM3).
When recency alone keeps the surface, the strip and shell viewers go on departure. The shells keep running. On return a
new set takes that same surface and lease without opening another direct-agent stream. It restores the chosen tab under
the ordinary rules (R-5H8MK, R-7HFD2).

Only protection keeps the whole set. The pane parks it while an outbox entry can still settle on this attachment
(including a take-back or a returned prompt awaiting placement), a submitted Compact still awaits acceptance or refusal
(R-KYVNC), an answer to a form is on its way (R-YC4WY), or a note names or counts returned prompts outside the editor.
The history and the outbox outlive the surface (R-F8PMQ, R-A70GF), so it can work out the note again. On a run that can
take prompts the note stays until the user's next send and parks the set on every switch until then. A run that takes
none (ended, failed to set up, or lost its protocol session) refuses every send, so its note keeps a set already parked
until the user returns but doesn't park it on a later switch. Losing a place among the five never ends protection.
Returning while protected reuses the whole set, including its attached shell tabs. When protection ends out of view,
release the rest of the set and keep the surface only if still recent. A late settlement callback can release only the
parked owner it watched.

The note about actions that a reconnect cut off (R-A70GF) doesn't park the set, even when it names a message, and
neither does anything kept only for that note. It is kept outside the surface (R-F8PMQ) and checked again when the
session is opened.

Both forms of parking end on reset, displacement, proven removal, retirement, recovery (R-S4T8H) or a known change to a
terminal. While parked the surface stays attached and non-inert. It takes bounded updates as a hidden tab does, without
drawing, ticking visible clocks, accepting new input, marking anything read or generating attention. Returning requires
fresh presentation for guarded input (R-K1HWE). Actions already accepted can finish, including a startup interrupt. A
download or a Cmd-click save goes on whether or not anything is parked. A contents copy goes on, and then writes the
clipboard, for as long as its owner is kept: the surface for one started in the chat, the whole set for one started in a
shell tab. A copy still reading when its owner is dropped is cancelled. A download that finishes or fails while the chat
isn't shown, or a contents copy that fails or is cancelled then, reports in a notice (R-9XT34, R-NY7J3). A mouse press
still held on a link or a text selection does not carry on, in a shell tab or in the transcript: it is abandoned, as on
a tab switch (R-DVRZ1, R-NFHM0). An open voice recording stops too, and what was said is kept (R-2P4J5).

enforced_by: test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::leaving_the_session_cancels_a_shell_tabs_link_press,
test:tests/action_notes.rs::a_take_back_reports_delivery_without_stopping_again,
test:tests/action_notes.rs::a_switch_preserves_only_interrupted_actions,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::an_answer_on_its_way_settles_while_another_session_is_open,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_direct_agents_main_surface_is_its_transcript_and_its_tabs_stay_terminals,
test:tests.rs::a_prompt_typed_during_a_turn_waits_and_goes_when_the_turn_ends,
test:tests.rs::a_cmd_press_pending_when_the_view_goes_inert_opens_nothing,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_prompt_on_its_way_settles_while_another_session_is_open,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_parked_chat_cancels_its_copy_when_the_prompt_settles,
test:tests.rs::a_copy_that_fails_in_a_parked_chat_reports_in_a_notice,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::returning_before_the_agent_is_ready_reuses_the_surface_and_its_stream,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_recent_conversation_restores_its_shell_with_a_fresh_grid,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::settling_a_recent_send_releases_only_the_shell,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::switching_back_during_a_send_settles_it_without_resending,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_parked_surface_settles_after_a_reconnect_to_the_same_run,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_pending_retraction_keeps_the_parked_surface_until_it_settles,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_reset_retires_a_parked_surface,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_parked_surface_waits_behind_the_unavailable_card_and_returns_when_the_host_answers,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_parked_surface_goes_when_its_session_does,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_note_naming_a_recovered_prompt_parks_the_surface_until_the_next_send,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_note_on_an_agent_that_ended_parks_the_surface_only_until_the_user_returns,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_note_naming_a_prompt_taken_back_beside_a_draft_keeps_the_surface,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::an_uncertain_send_before_clear_keeps_the_parked_surface,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_parked_surface_goes_when_its_session_shows_the_recovery_card,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::leaving_a_session_in_its_recovery_card_parks_nothing,
test:tests.rs::a_save_that_ends_in_a_parked_chat_reports_in_a_notice, review

### R-5NGMH: Another agent in the same session

Another client can replace the agent, and even this window's answer can get lost. Follow the listed agent, including
while hidden (R-75PZX). The stream must agree before the view can use it (R-GTBE3). Restart keeps the agent ID.

Between chats return prompts held for a `/clear` as unsent. Forget delivered prompts even if the echo wasn't saved. The
new agent can't roll back to the old checkpoint. Keep outstanding sends, including those still awaiting acceptance, and
settle them by ID against the new snapshot (R-A70GF). Keep any recovery copy of an earlier launch message with its own
delivery status. Even if the new launch uses exactly the same words, only its own copy can be settled by the new stream.
Never send a recovery copy.

enforced_by: test:outbox.rs::replacement_keeps_only_unconfirmed_or_unsent_prompts,
test:tests/undelivered.rs::a_listed_replacement_separates_launch_copies_and_keeps_the_chat_draft, review

### R-A70GF: A prompt is never resent

Beyond R-PXT0D, a prompt goes out once, stamped for the live attachment. Several can be on their way at once. The outbox
keeps each by ID (R-QEZRK), with its text, attachments, chip names and recordings. An echo, queue listing or entry in
the undelivered list changes how it is drawn (R-F20D9). None proves that the host saved it. A saved notice for that ID
lets the app drop its outbox copy unless it asked for the prompt back, awaits acceptance or needs to supply missing text
(below). With `Steer`, a saved start or steer can still be refused after the write. Keep it until its echo, a listing
that says the agent accepted it, its refusal, a confirmed take-back or a listing as undelivered or uncertain. An
accepted steer can't be refused any more. Drop its copy once it is saved. It no longer counts as unfinished input
(R-WP6AH). For a refused steer say that the message couldn't join the turn. Keep the last observed waiting messages
separately in desktop memory for recovery after a host reboot (R-F20D9). A refusal naming a prompt gives it back at
once. No answer to a later prompt settles an earlier one. A full refusal backlog ends the attachment (R-1RGP7).

A take-back keeps its own copy until confirmed, even if the original send was saved. Use the queue listing if the outbox
no longer has the prompt. A queue update confirming the take-back gives it back only to a viewer that asked. An echo
ends the request, and so does a listing that says the agent accepted the prompt. If the connection breaks, the next
attachment settles it by ID too (R-DBDAA).

On each send remember the record's ID and how many prompts the supervisor had accepted at last report. A take-back made
from a queue listing lacks the count at send. At reattach wait for the entire record and undelivered list (R-48NJ4),
even on a new run. A lower count after a rebuild counts as no new acceptances. All open prompts and the 64 most recently
accepted settled ones are in the record (R-ACCKR), so only within that window of the same record does a missing ID rule
out delivery. An ID still on the list can outlive the record's entry. Treat it as listed even then. Missing below means
absent from both.

Keep each prompt's available files and recordings in history. Dropping a settled copy below ends tracking for delivery.
Carry its chip names and recordings alongside the matching ID and ordered paths while the queue, transcript or
undelivered list still holds that prompt, including across a move between them. Use instruction ranges only with the
text they describe. A local fallback for an omitted list field expires with that list entry.

| What the record says about this ID                         | What the app does                                                                   |
| ---------------------------------------------------------- | ----------------------------------------------------------------------------------- |
| `Steer` policy, saved waiting or unread send, not accepted | Keep the copy. The agent can still refuse it.                                       |
| Other waiting or sent, saved                               | Drop the copy. The note below says what became of a cut-off take-back.              |
| Refused, saved                                             | Give it back.                                                                       |
| Any state, unsaved                                         | Keep the copy and wait. Show the text once under Up, by ID.                         |
| Taken back, saved                                          | Give it back if this app asked for it, otherwise drop the copy.                     |
| Undelivered or uncertain, saved, listed with text          | Drop the copy. Up uses the host's text.                                             |
| Same, listed without text                                  | Keep the local text under Up for as long as the ID stays on the list.               |
| Same, no longer listed                                     | Drop the copy. A clear removed the entry or the list filled up and the host warned. |
| Missing, same record, at most 64 accepted since the send   | Give it back.                                                                       |
| Missing otherwise, including an unknown count at send      | Keep its text in history and say it may have been delivered.                        |
| No further answer because the run closed                   | Keep as possibly delivered in history. Settle by ID after Restart or Replace.       |

The app holds prompts from the moment it asks for a `/clear` and while the supervisor reports a clear that has not
switched to its new conversation yet (`named` is false, R-6A50T). They show as `sending…`. Escape can take one back
locally. Only a snapshot with exactly one advance in the same known run and no unexpected reset identifies the new
conversation. If a reset doesn't match the requested clear, give the held prompts back even on a single advance. If the
number skips ahead, give the prompts back as unsent and explain that the conversation changed again. Send the held
prompts to it in order once the surface is live and no longer inert, even during setup. Give them back instead if
another Farhelm installation takes over the host (leaving ordinary network disconnects holding them), if the run closes,
if the run or conversation changes again, if another clear is already waiting for a conversation or starts before they
go out, or if manual compaction is outstanding when they would go out (R-KYVNC). Prompts typed during that setup go
straight to the host too. Keep them held on the same run and number while the clear still waits. Give them back in every
other case, including a refused clear or one that ends without a new snapshot. A prompt the host has no room for comes
back too.

Giving prompts back puts the oldest into the open surface's empty, editable box, including its chips under the names
they showed and its recordings (R-Q6JN1). For a take-back from a queue listing, use the retained chip names for the
matching prompt ID and ordered paths. Where a name is unavailable use the last component of that host path. Never
overwrite or join a draft, even chips alone, an upload or a history walk. Whatever cannot go into the editor goes into
the session's prompt history with its own available chips and recordings (R-F8PMQ). A returned `/command` stays a prompt
(R-51AQN).

While Replace holds the editor read-only (R-DEXZZ), even an empty editor takes no returns. Keep them in history,
including a refused `/clear` (R-51AQN). Name history without `(Up)` until the editor unlocks and the arrows are free.

Work out one note from the entries, naming the first and counting the others, even when the prompts come back one at a
time. A message with only files counts and Up can recall its chips. Give the count of others before the quote so a long
prompt cannot hide it in the two lines shown. In a narrow pane the quote itself may then fit only in the accessible
name. For files that cannot be restored, name each known file and count any unnamed ones in a separate unclamped
reminder row directly below the note, even when there is no quote. Show every name while the pane has room. Otherwise
the row scrolls and shows that there is more (R-7Q1B1). Keep both below an open form (R-P2FZ3). Offer Up for recallable
returns in history, even for one unsent message after a disconnect. While a slash menu takes the arrows or a permission
request waits over an empty editor, name history without Up. Hide Up while a form replaces the editor (R-YC4WY). Restore
the hint when available. While closed, count the missing files in the note instead, with no reminder row or Up hint. A
later refusal and the note stay independently readable beside the editor even with the transcript scrolled away.

The note saying a prompt is back in the editor (cut off, refused, or retracted alongside other returned prompts) retires
once the editor holds neither text nor attachment chips (by editing, Ctrl+C, removing the last chip, or dispatching
`/model` or `/effort` or consuming an acknowledged `/permission` draft. During a history walk count the text and chips
of the draft set aside, R-F8PMQ), when `/clear` is dispatched (even if attachment chips remain, since they belong to the
next prompt, R-QHC43), or when leaving a history walk saves the put-back draft to history, including on Ctrl+C, a chip
edit, an unchanged paste or a dispatched setting (leaving the set-aside draft out of the editor, R-F8PMQ; stepping back
out of a walk with `Down` keeps the note). Uploads still under way do not hold the note. The note also retires when the
closed status line replaces the editor (R-F20D9), even with a kept draft or visible chips. When that note also counted
other prompts handed back, retiring it keeps that standalone count (and its lost-attachment count) rather than clearing
the note. On a closed surface the standalone count omits the Up hint.

A setting change sends no prompt and settles none. A refusal leaves every note about prompts alone. Dispatching the
change can retire a put-back note only as above. A note naming a prompt beside a draft, one naming a possibly delivered
prompt and a count of other returned prompts all stay.

A stop, a setting change, a `/clear` or a take-back is cut off when the stream ends by itself before its outcome is
known. Leaving the chat isn't a reconnect. A cut-off action is never sent again. Once the next snapshot and its prompts'
record are in, the app checks each against them. One that took effect, that is still pending or whose target is gone
leaves nothing. One note, apart from the notes about prompts, covers the others. A stop, a setting change or a `/clear`
may not have gone through, and a message being taken back is still queued or has already gone to the agent. For Escape
on a message that was still on its way, one that has gone to the agent is noted only while its turn is open, with the
stop that may not have gone through. A setting can still be waiting while a turn hides it (R-ZE9PQ), even across several
turns with no wait shown in between. Show the note until the value or a pending change shows up. A refusal that arrived
before the reconnect is quoted instead, until the user's next action, and tied to an action only if it names one
(R-MG4R6). With several possible recipients, including an unanswered permission request, quote the refusal separately
and keep checking the actions. An answer to a permission request alone leaves no note. Any other outcome that the
conversation already showed leaves no note at a later reconnect.

What the note says is checked again with every snapshot and live event, and each part goes once it is no longer true.
Sending a message, a `/clear`, a stop, a take-back or a Restart from this app clears the whole note. A setting change
that was sent clears only what the note says about that setting, and a command the app refused itself clears nothing. If
the run is replaced any other way, or the session closes, only a message that has already gone to the agent is still
noted. If another agent took its place, drop the whole note. The note outlives a session switch and ends with the UI
session (R-F8PMQ).

Accepted gap: a `session/load` replay has no prompt IDs. A possibly delivered prompt that did arrive can then be under
Up twice.

Accepted gap: closing the app or resetting the window's connection to the helm (R-KD04V) loses a prompt that the host
has not saved.

Accepted gap: outside a history walk, replacing the entire put-back prompt's text with non-empty text in one edit or
paste (such as Select All followed by typing or pasting) never empties the editor, so the put-back note stays until the
editor empties, a prompt or command clears the note, or the closed status line replaces the editor.

enforced_by: test:tests/accepted.rs::a_saved_accepted_steer_is_not_unfinished_work,
test:outbox.rs::acceptance_settles_a_steer_before_its_echo,
test:crates/gui/farhelm-gui/src/direct_agent/tests/clear_hold.rs::takeover_finds_hidden_outboxes_only_in_the_current_ui,
test:crates/gui/farhelm-gui/src/direct_agent/tests/clear_hold.rs::a_network_outage_keeps_the_clear_hold,
test:crates/gui/farhelm-gui/src/direct_agent/tests/clear_hold.rs::takeover_returns_even_ready_prompts_before_the_veil_lifts,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::reboot_queue_follows_reconnect_and_an_empty_update,
test:tests.rs::replace_sends_a_refused_prompt_to_history, test:tests.rs::replace_sends_a_refused_clear_to_history,
test:tests.rs::a_prompt_cut_off_by_a_reconnect_returns_to_the_editor_and_is_not_resent,
test:tests.rs::a_cut_off_prompt_offers_up_except_while_the_menu_takes_it,
test:tests.rs::a_returned_prompts_hint_follows_the_request_and_the_draft,
test:tests.rs::a_blank_return_does_not_offer_up_for_unrelated_history,
test:tests/action_notes.rs::stops_follow_the_target_across_both_kinds_of_break,
test:tests/action_notes.rs::an_early_compact_stop_waits_for_its_own_request,
test:tests/action_notes.rs::a_take_back_reports_delivery_without_stopping_again,
test:tests/action_notes.rs::prompt_stops_use_the_newest_sent_record,
test:tests/action_notes.rs::a_prompt_stop_can_still_name_the_older_turn,
test:tests/action_notes.rs::a_queue_report_does_not_settle_a_prompt_stop,
test:tests/action_notes.rs::a_retraction_does_not_settle_the_older_turns_stop,
test:tests/action_notes.rs::commands_are_checked_against_the_new_session,
test:tests/action_notes.rs::a_change_during_a_turn_can_still_be_pending,
test:tests/action_notes.rs::a_live_outcome_ends_tracking,
test:tests/action_notes.rs::a_switch_preserves_only_interrupted_actions,
test:tests/action_notes.rs::refusal_text_survives_the_rebuilt_transcript,
test:tests/action_notes.rs::only_a_sent_change_of_the_same_setting_replaces_it,
test:tests/action_notes.rs::a_delivered_message_outlives_the_run,
test:tests/action_notes.rs::another_send_dismisses_the_note_at_once,
test:tests/action_notes.rs::starting_another_turn_does_not_answer_a_setting,
test:tests/action_notes.rs::a_setting_can_outrun_the_prompt_echo,
test:tests/action_notes.rs::a_previous_pending_setting_cannot_answer_a_new_one,
test:tests/action_notes.rs::a_later_effort_wait_does_not_answer_a_lost_model_change,
test:tests/action_notes.rs::switching_back_before_the_first_model_reply_can_be_interrupted,
test:tests/action_notes.rs::switching_back_while_the_turn_hides_the_first_change,
test:tests/action_notes.rs::a_wait_hidden_by_a_turn_cannot_answer_a_new_setting,
test:tests/action_notes.rs::a_refusal_may_answer_a_permission,
test:tests/action_notes.rs::a_live_refusal_does_not_leave_a_spurious_warning,
test:tests/action_notes.rs::a_second_drop_during_catch_up_survives_switching,
test:tests/action_notes.rs::the_replacement_can_report_delivery,
test:tests/action_notes.rs::stopping_the_same_prompt_twice_says_it_once,
test:tests/action_notes.rs::several_take_backs_share_one_note,
test:outbox.rs::a_snapshot_accounts_for_each_id_even_after_close,
test:outbox.rs::saved_list_needs_text_to_replace_the_local_copy,
test:outbox.rs::a_saved_start_or_steer_survives_until_its_answer,
test:outbox.rs::a_refused_queued_start_outlives_an_older_listing, test:tests.rs::a_saved_start_can_still_be_refused,
test:tests.rs::a_saved_steer_can_come_back_beside_a_newer_draft,
test:outbox.rs::the_window_starts_at_the_individual_send, test:outbox.rs::saving_the_send_cannot_swallow_a_take_back,
test:outbox.rs::an_old_queue_listing_has_no_send_count, test:outbox.rs::a_saved_queue_entry_can_be_taken_back_again,
test:tests/undelivered.rs::a_live_list_uses_local_text_only_while_its_id_survives,
test:tests/clear_hold.rs::a_clear_releases_messages_only_into_the_new_conversation,
test:tests/clear_hold.rs::a_reattach_past_the_intended_conversation_returns_both_messages,
test:tests/clear_hold.rs::a_replacement_clear_at_the_same_number_starts_a_new_batch,
test:tests/clear_hold.rs::a_skipped_conversation_leaves_the_count_visible,
test:tests/clear_hold.rs::another_clear_under_the_veil_returns_a_message_ready_to_send,
test:outbox.rs::a_hold_needs_a_known_run_and_a_representable_successor,
test:tests/clear_hold.rs::a_clear_without_a_new_conversation_on_this_run_returns_the_message,
test:tests/clear_hold.rs::a_refused_or_failed_clear_returns_the_message_and_allows_another_send,
test:tests/clear_hold.rs::giving_up_or_losing_the_clear_returns_even_a_late_message,
test:tests/clear_hold.rs::messages_held_for_clear_use_only_the_room_left_in_the_new_queue,
test:tests.rs::a_cut_off_recording_survives_handback_and_remount,
test:tests.rs::retracted_recording_follows_the_escaped_command_name,
test:tests.rs::a_replacement_run_keeps_unconfirmed_prompts_beside_a_draft,
test:tests.rs::a_replacement_run_puts_back_a_prompt_its_record_rules_out,
test:tests.rs::a_replacement_run_keeps_a_prompt_still_waiting_to_be_put_back,
test:tests.rs::a_later_queue_listing_does_not_refuse_an_earlier_prompt,
test:tests.rs::a_prompt_still_on_its_way_holds_no_second_stop_back, test:tests.rs::a_refused_prompt_comes_back_at_once,
test:tests.rs::refusals_arriving_one_by_one_are_all_accounted_for,
test:tests.rs::a_note_offers_up_for_file_only_returns, test:tests/questions.rs::a_form_hides_only_the_recall_hint,
test:tests.rs::a_later_prompts_refusal_leaves_an_earlier_one_sending,
test:tests.rs::a_refusal_names_the_right_one_of_two_identical_prompts,
test:tests.rs::another_windows_identical_prompt_settles_nothing,
test:tests.rs::a_lost_prompt_matching_earlier_history_comes_back, test:tests.rs::a_cut_off_retraction_settles_by_id,
test:tests.rs::a_replacement_run_accounts_for_each_cut_off_prompt_by_id,
test:tests.rs::no_notice_ends_sending_for_an_unsettled_prompt,
test:tests.rs::a_cut_off_retraction_that_may_have_gone_is_named_not_put_back,
test:tests.rs::a_cut_off_retraction_and_prompt_come_back_under_one_note,
test:tests.rs::a_closed_replacement_names_the_prompt_the_restart_left_unsent,
test:tests.rs::an_unknown_run_is_never_taken_for_the_queues_run,
test:tests.rs::a_reattach_to_the_same_run_settles_prompts_the_host_holds,
test:tests.rs::a_send_before_clear_that_a_reconnect_finds_held_is_settled,
test:tests.rs::a_missing_send_before_clear_comes_back_from_a_recent_record,
test:tests.rs::a_prompt_delivered_while_away_is_not_put_back,
test:tests.rs::a_prompt_the_supervisor_holds_shows_as_queued,
test:tests.rs::held_prompts_leave_the_pane_when_the_session_is_lost,
test:transcript.rs::held_prompts_leave_when_the_run_fails_or_loses_its_session,
test:tests.rs::a_refused_setting_leaves_the_note_about_a_prompt_that_may_not_have_gone,
test:tests.rs::the_note_and_a_long_refusal_both_fit_beside_the_editor_and_outlast_a_setting_change,
test:tests.rs::a_setting_change_keeps_the_note_about_a_send_before_clear,
test:tests.rs::the_agent_ending_keeps_unconfirmed_prompts_and_counts_them,
test:tests.rs::the_count_on_exit_includes_prompts_already_in_history,
test:tests.rs::a_note_quoting_a_prompt_offers_up_only_while_there_is_an_editor,
test:tests.rs::every_note_shows_its_count_however_long_the_quoted_prompt_is,
test:tests.rs::a_delivered_prompt_is_not_named_unsent_when_the_catch_up_ends_late,
test:tests.rs::a_failed_setup_replaces_the_editor_and_keeps_the_waiting_prompts,
test:tests.rs::a_closed_reattach_keeps_a_prompt_on_its_way_in_history,
test:tests.rs::a_connection_lost_before_the_next_draw_keeps_the_prompt_waiting_to_be_put_back,
test:tests.rs::a_ready_reattach_settles_prompts_on_their_way_once_its_replay_ends,
test:tests.rs::a_queue_update_listing_a_prompt_settles_its_sending_row,
test:tests.rs::an_older_held_prompts_dispatch_does_not_settle_a_newer_send_with_its_text,
test:tests.rs::several_prompts_cut_off_by_a_reconnect_settle_against_the_snapshot,
test:tests.rs::a_replayed_prompt_does_not_settle_a_held_prompt_with_its_text,
test:tests.rs::a_cut_off_prompt_comes_back_with_its_chips_under_the_names_they_showed,
test:tests.rs::missing_file_names_wrap_until_the_pane_is_full,
test:tests.rs::an_attachment_only_prompt_cut_off_is_never_taken_for_an_earlier_one,
test:tests.rs::an_attachment_only_prompt_cut_off_is_never_taken_for_a_held_one,
test:tests.rs::a_restart_hands_back_the_matching_file_by_prompt_id,
test:tests.rs::the_editors_refusals_show_beside_the_note_about_a_prompt_put_back,
test:tests.rs::emptying_the_editor_retires_the_note_that_a_prompt_is_back_in_it,
test:tests.rs::the_note_over_a_put_back_prompt_goes_with_its_last_chip,
test:tests.rs::an_exit_retires_the_put_back_note_and_keeps_the_draft,
test:tests.rs::a_failed_setup_retires_the_put_back_note_even_with_a_chip,
test:tests.rs::a_closed_snapshot_keeps_the_history_count_without_up_even_before_replay_ends,
test:tests.rs::an_exit_counts_unconfirmed_and_refused_prompts_together,
test:tests.rs::clear_retires_the_note_that_a_prompt_is_back_in_the_editor,
test:tests.rs::clearing_the_editor_leaves_the_notes_naming_prompts_never_put_back,
test:tests.rs::emptying_the_editor_keeps_the_count_of_prompts_left_in_the_history,
test:tests.rs::an_edit_to_a_walked_entry_retires_the_note_over_a_put_back_prompt,
test:tests.rs::a_walk_keeps_the_note_and_chips_with_the_put_back_draft,
test:tests.rs::removing_the_last_recalled_chip_ends_the_walk_and_rearms_the_guard,
test:tests.rs::an_upload_under_way_does_not_hold_the_note_over_a_cleared_prompt,
test:tests.rs::a_dispatched_setting_change_retires_the_note_over_a_put_back_prompt,
test:tests.rs::a_setting_change_that_empties_the_editor_keeps_the_count_of_prompts_left_in_the_history,
test:tests.rs::a_setting_change_keeps_the_note_over_a_put_back_prompts_chips,
test:tests.rs::a_refused_setting_change_keeps_the_note_over_a_put_back_prompt,
test:tests.rs::a_setting_recalled_mid_walk_retires_the_note_over_a_put_back_prompt,
test:tests.rs::a_recalled_setting_leaves_the_put_back_file_in_history,
test:tests.rs::an_unchanged_paste_over_a_walked_command_name_retires_the_note_over_a_put_back_prompt,
test:tests.rs::an_unchanged_paste_over_a_walked_command_name_keeps_the_count_of_prompts_left_in_the_history,
test:tests.rs::a_changed_paste_over_a_walked_command_name_retires_the_note_over_a_put_back_prompt,
test:tests.rs::a_changed_paste_over_a_walked_command_name_keeps_the_count_of_prompts_left_in_the_history,
test:tests.rs::a_paste_over_a_recalled_command_leaves_the_put_back_file_in_history,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_names_each_prompt_its_run_still_held,
test:crates/farhelm-helm-client/src/terminal/tests/direct_agent.rs::a_prompt_reaches_only_the_attachment_it_was_stamped_for

### R-48NJ4: The catch-up's shape is enforced

The client checks the agent ID control before catch-up (R-GTBE3). It isn't a stream message.

Beyond R-6A50T, each attachment starts with one snapshot followed by the prompt record and undelivered list, through the
message marked `last`. An undecodable binary frame, a second snapshot, any message before the snapshot, a live event or
end-of-replay marker before the complete record and list, or a repeated ID in the list (even in a live update) is a
protocol fault (R-13JEK, R-MGAHC). The surface restarts on R-MGAHC's six rungs, forgets the count after R-QN2WF's 15 s
live, and stops on the red "Agent stream error" band with Reconnect at the seventh fault in a row. A snapshot that does
not come is not a fault. The stream waits up to 60 s for an attach's first message, longer than a terminal's 30 s,
because that message is the whole snapshot: up to about 1 MiB, which takes about 10 s at the 110 KB/s R-1ARWD gives for
a slow ssh link. With none by then the attempt failed, and the stream reconnects
(`crates/farhelm-helm-client/CONTRACT.md`, R-FCWQN). After the snapshot, record and list, 5 s of quiet (`ReplayIdle`)
lets the surface go live without the end marker. Receiving the record and list can take longer than that on the same
slow link. Quiet before its last message is no fault either. The surface then goes live when that message arrives.

enforced_by: test:tests.rs::an_event_before_the_snapshot_restarts_the_stream,
test:tests.rs::replay_idle_still_waits_for_the_whole_prompt_record,
test:tests.rs::neither_live_events_nor_replay_complete_can_overtake_the_prompt_record,
test:tests.rs::a_second_snapshot_restarts_the_stream,
test:tests.rs::an_end_marker_before_the_snapshot_restarts_the_stream,
test:tests.rs::undecodable_messages_on_live_attachments_end_in_the_red_band,
test:tests.rs::undecodable_first_messages_end_in_the_red_band,
test:crates/farhelm-helm-client/src/terminal/tests/direct_agent.rs::a_snapshot_that_takes_long_to_arrive_still_attaches,
test:crates/farhelm-helm-client/src/terminal/tests/direct_agent.rs::an_attach_that_brings_no_snapshot_climbs_the_ladder_after_the_longer_wait,
review

### R-67S0N: Agent text goes through host text

Beyond R-TVR0D and R-07RYQ: transcript rows, the ask bar's title and option labels, a form's words, its host's refusal
and its settled row (R-YC4WY), mode names, the queued and `sending…` rows, the unsent-prompt notes, the slash-command
menu's rows (the agent's command names and descriptions, its configuration choices' names and IDs) and their accessible
names, the prompt strip's picked command and settings (each in an element of its own that also carries the whole value
for assistive technology), and a command's refusal that quotes a typed value are drawn as host sentences. Split agent
text at layout line breaks. Expand layout tabs outside tables. In table content, including literal surplus lines, show
tabs as visible escapes.

Tab escapes the permission label or the Model or Effort ID and retains the raw picked identity. A prompt put back is
what went out, except for a first word R-3K9DF escapes. If any layout line of the current draft needs spelling out, show
the whole draft as escaped host sentences below the editor, including for assistive technology. Keep a cue in view while
the copy scrolls. This applies through edits, even after the user removes the slash.

Use a `HostSentence` for the activity line's operation too. Take only the tool title's first layout line. Use the
sentence's `accessible_name()` for the operation and leave the ticking seconds and the state glyph out of the line's
accessible name.

In a form (R-YC4WY) every line of the agent's text is a host sentence of its own, and so are the accessible names of its
steps, options, text field and `Edit` buttons. None goes through link detection. The user's own text goes back into the
form's field as it was typed. The settled row's lines are ordinary transcript rows, links included.

enforced_by: test:tests/questions.rs::a_form_shows_the_agents_words_escaped_and_whole,
test:tests.rs::prompts_prose_and_diffs_are_drawn_escaped,
test:tests.rs::the_activity_line_names_the_latest_action_across_prompts,
test:tests.rs::the_ask_bar_shows_escaped_choices_and_answers_with_the_option_it_showed,
test:tests.rs::the_menu_and_the_strip_draw_the_agents_names_escaped,
test:tests.rs::tab_writes_literal_command_names_and_escapes_choice_ids,
test:tests/draft_kind.rs::replay_escapes_only_the_slash_word,
test:tests/draft_kind.rs::a_hidden_argument_stays_visible_through_edits,
test:tests/draft_kind.rs::a_returned_draft_discloses_hidden_arguments,
test:tests/draft_kind.rs::the_whole_draft_is_readable_beside_a_request,
test:tests.rs::a_recalled_or_put_back_command_prompt_shows_the_agents_name_escaped,
test:tests.rs::a_recalled_prompt_shows_a_withdrawn_commands_name_escaped,
test:tests.rs::a_joined_emoji_in_replayed_history_survives_recall,
test:tests.rs::a_cleared_draft_holding_a_completed_command_is_recalled_as_it_was,
test:tests/tables.rs::copy_table_copies_what_every_cell_shows

### R-MVNCQ: The experimental notice comes from the launch harness

Beyond R-X7A0R: whether the surface shows the experimental notice is read from the session's pushed row through
`LaunchHarness::is_experimental`, the one place an integration is marked experimental. No code here names a harness.

enforced_by: test:tests.rs::an_agent_that_exited_leaves_its_transcript_and_a_calm_ended_line,
test:tests.rs::the_experimental_notice_names_no_agent, review

### R-P8XKC: Enter sends, Shift+Enter breaks the line

The editor keys below assume Replace isn't holding the editor read-only (R-DEXZZ, R-0HQSX). While it is, Enter,
Ctrl+Enter and Queue neither submit a prompt nor run a command. Hide Queue and omit send, steering and menu hints both
visibly and from assistive technology. The editor's hover help says the draft is read-only and can still be copied. A
form already open over the editor still takes Enter as described below (R-YC4WY).

Unless a blocking form waits, Enter in Claude (Farhelm) on a typed `/model` or `/effort` without live choices keeps the
text and files and points to Restart with… (R-QHC43). This applies with or without a value. Send nothing.

A permission setting never answers a permission request. A blocking form prevents a live permission change, including a
typed value. Preserve the draft and never fall through to sending it as text.

These keys reach the editor only when dictation has not taken them (R-6VHWT).

With `Steer`, Enter on a message during a turn addresses the turn shown. Keep the draft if the destination changed
before submission. Queue and Ctrl+Enter instead request a later turn. Only offer Queue during a turn, on a live
uncovered composer with no blocking or open form. Give both shortcuts their own visible and accessible hint in place of
the ordinary send hint, independent of settings and queue counts. The menu and permission answers retain their Enter
keys. With `Split` or `Wait`, keep the ordinary send keys and hints.

The prompt editor is a text field, not a terminal: R-869QJ's ESC CR applies to the session's shell tabs, and here
Shift+Enter inserts a line break while Enter sends the editor's text as one prompt (the host gives it to the agent at
once or queues it, R-ATSYP; while the app is not connected Enter refuses it and keeps the draft). When no slash-command
menu is drawn, the fallback hint on the prompt strip (there only while the strip has no setting, queued prompt or picked
command to show, never on a closed or inert surface, and not with a blocking or open form) says Enter sends, which holds
for immediate send and queueing alike. The strip shows no hint while a menu is drawn.

A drawn menu shows its own hint in a non-scrolling foot, whatever the strip holds, where there is room for it and one
whole row (R-51AQN). It says Esc closes the menu, and only with a highlight what Enter and Tab do. The permission menu
has no foot hint. It keeps its own line of keys while a mode can be chosen.

During manual compaction hide Queue and steering hints. Keep the editor available under the usual focus and form rules.
Recheck on voice completion. Never send automatically after the wait. Otherwise Enter runs the highlighted row or holds
back as R-51AQN says. On a typed part of a command whose menu went away without Escape it opens the menu again and does
nothing else, where there is room. While a blocking form waits it says so instead (R-YC4WY). Otherwise Enter goes by
what the draft is (R-51AQN). A picked row runs. A message that came back or was dictated goes to the agent. Typed text
that is one line and exactly `/clear`, or `/model`, `/effort` or `/permission` with or without a value (trailing spaces
aside), runs that command. Exact `/compact` requires live support and a deliberate choice under R-51AQN. Send any other
text as typed, even a built-in's name with a line break (U+2028 and U+2029 included) or with spaces before its slash. A
completed attachment alone is a prompt for Enter, sent as above. Enter in the editor never answers a permission request,
even on a second press long after sending. Tab into the answers leaves none selected. Enter there requires a choice made
with Up or Down (R-N40W8).

From when the microphone opens until the user sends or cancels, or something interrupts it, show neither the ordinary
nor the menu hint, visibly or to assistive technology: Escape then cancels the dictation (R-Y35VV). The steering hint
stays.

Farhelm inserts a voice preamble as literal prompt text (R-27FD6). When it supplies the first word the draft is a
message (R-51AQN). Automatic submission bypasses the command menu entirely, even for `/clear`. With `Steer`, require
confirmed audio support before recording and again for an immediate send. Keep the recording for manual submission if
the editor or turn changed after Send, a prompt, permission or blocking question intervened, focus is elsewhere or the
queue is occupied. An optional question leaves that decision alone. A permission request from a child still prevents
automatic voice submission, but by itself leaves manual starts, steering and Queue available. Count only permissions the
main agent is waiting on when estimating which prompts will queue.

While a blocking form waits (R-YC4WY), Enter with a draft, an attachment or a chosen agent command keeps everything and
says to answer the question first. `/clear` is refused the same way (R-QHC43). `/model` and `/effort`, with or without a
value, keep the draft and get the same explanation locally. The host still refuses a setting change that reaches it
while the form waits (R-QHC43). Over a form that opened by itself, Enter in the empty editor does nothing until the
guard is over (R-K1HWE). Then it takes the form up and goes on with a choice as it stands, or only moves into a form
that has none, since nothing on that screen shows what Enter would agree to. In the form it goes to the next step, or
submits where the screen has a Submit, except on a consequential review (R-K1HWE). With focus in the permission answers,
Enter acts only there (R-N40W8). Shift+Enter breaks a line in a plain text field or write-in. An optional question
starts minimized. While it stays there, Enter, Queue, the slash menu and its shortcuts keep their ordinary meanings.

enforced_by: test:tests/accepted.rs::accepted_steers_fill_the_host_queue,
test:tests/accepted.rs::dictation_sends_past_an_accepted_steer,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::compact_blocks_submissions_and_keeps_stop,
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::permission_reopens_before_consent,
test:tests/questions.rs::a_blocking_form_keeps_typed_setting_values,
test:tests/slash_menu.rs::a_blocking_form_preserves_the_model_pick,
test:tests/slash_menu.rs::a_full_strip_leaves_the_menus_keys_visible,
test:tests/slash_menu.rs::permission_never_repeats_the_menus_keys,
test:tests.rs::replace_keeps_the_draft_copyable_without_sending_or_stopping,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::claude_launch_settings_stay_out_of_the_live_menu,
test:tests/questions.rs::a_waiting_form_holds_back_a_prompt_and_a_clear,
test:tests/draft_kind.rs::enter_requests_choices_even_after_escape,
test:tests/slash_menu.rs::a_request_for_choices_can_be_retried,
test:tests/questions.rs::an_optional_form_leaves_steering_and_queue_available,
test:tests/questions.rs::voice_still_sends_with_an_optional_question,
test:tests/questions.rs::a_withdrawn_blocking_question_keeps_voice_in_the_draft,
test:tests.rs::a_child_permission_leaves_the_main_agent_available,
test:transcript.rs::only_a_root_permission_holds_the_main_agents_prompts, test:tests.rs::queue_is_a_busy_turn_action,
test:tests.rs::a_saved_steer_can_come_back_beside_a_newer_draft,
test:tests.rs::a_recording_cannot_steer_a_turn_that_has_ended, test:tests.rs::a_steer_requires_audio_support_at_send,
test:tests/questions.rs::a_batch_is_answered_by_keyboard_and_reviewed_before_it_goes,
test:tests/slash_menu.rs::the_key_hint_offers_only_escape_without_a_highlight,
test:tests/slash_menu.rs::enter_never_runs_a_default_that_only_just_fits,
test:tests/questions.rs::the_key_hint_goes_while_a_form_waits,
test:tests.rs::enter_sends_and_shift_enter_breaks_the_line, test:tests.rs::voice_sends_clear_as_a_prompt,
test:tests/draft_kind.rs::enter_follows_the_draft_across_edits_and_returns,
test:tests/draft_kind.rs::enter_reopens_a_partial_command_after_an_outside_press,
test:tests.rs::a_press_that_switches_away_keeps_the_menus_pick,
test:tests.rs::a_hidden_agent_clear_never_runs_the_builtin, test:tests.rs::hidden_clear_history_returns_to_the_draft,
test:tests.rs::a_pick_withdrawn_before_it_was_shown_is_refused,
test:tests.rs::a_default_the_wheel_scrolled_out_of_view_is_not_run,
test:tests.rs::a_change_of_current_model_does_not_redirect_enter,
test:tests.rs::reordering_commands_before_a_key_keeps_the_default, test:tests.rs::a_pick_survives_losing_the_link,
test:tests.rs::a_pick_over_a_fragment_survives_losing_the_link,
test:tests.rs::a_completed_agent_clear_still_goes_to_the_agent_after_reconnect,
test:tests.rs::a_view_made_again_keeps_the_menus_pick, test:tests.rs::a_withdrawn_agent_clear_never_runs_the_builtin,
test:tests.rs::a_missing_agent_clear_never_submits_the_partial_draft,
test:tests.rs::a_withdrawn_agent_command_never_falls_back_to_clear,
test:tests.rs::a_withdrawn_completed_agent_command_never_falls_back_to_clear,
test:tests.rs::tab_then_enter_on_an_agent_command_does_what_a_click_on_it_does,
test:tests.rs::a_view_made_again_keeps_what_tab_completed,
test:tests.rs::a_value_typed_after_the_agents_model_command_is_its_argument,
test:tests.rs::a_menu_reopened_over_a_completed_agent_command_keeps_it_picked,
test:tests.rs::a_hidden_menu_reopened_over_a_completed_agent_clear_sends_it,
test:tests.rs::a_pasted_argument_never_ends_the_pick_of_a_plainly_named_agent_command,
test:tests.rs::an_empty_paste_over_a_plain_agent_command_keeps_the_pick,
test:tests.rs::a_view_made_again_forgets_a_completion_the_user_replaced,
test:tests.rs::the_arrows_move_the_menus_highlight_and_enter_or_a_click_runs_it,
test:tests.rs::an_unknown_slash_command_and_an_agent_command_go_out_as_prompts,
test:tests.rs::arrows_choose_the_answer_after_a_message_that_had_only_files,
test:tests.rs::a_clear_with_a_line_break_or_leading_spaces_is_sent_as_typed,
test:tests.rs::a_choice_typed_exactly_is_highlighted_over_a_longer_active_one,
test:tests.rs::a_withdrawn_default_model_never_sends_the_draft_or_file,
test:tests.rs::chat_enter_never_answers_even_after_the_pause,
test:tests.rs::enter_sends_an_attachment_only_draft_rather_than_answering,
test:tests.rs::a_retracted_command_prompt_comes_back_escaped_and_stays_a_prompt,
test:tests.rs::a_recalled_agent_clear_stays_a_prompt,
test:tests.rs::a_typed_clear_cleared_and_recalled_still_runs_farhelms_clear,
test:tests.rs::an_agent_clear_put_back_after_a_reattach_stays_a_prompt,
test:tests.rs::typing_over_a_recalled_agent_clear_hands_it_to_farhelms_clear,
test:tests.rs::a_cut_back_old_recalled_prompt_with_a_hidden_argument_stays_a_prompt,
test:tests.rs::a_paste_into_an_old_recalled_prompts_hidden_argument_keeps_it_a_prompt,
test:tests.rs::the_key_hint_offers_escape_only_while_a_turn_runs,
test:tests.rs::the_key_hint_names_the_menus_keys_while_the_menu_is_open,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_hides_the_prompt_hint_until_escape_or_send,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_hides_the_permission_menus_escape

### R-XJGTX: The surface follows the terminal text size

This is the desktop app's side of R-Q52B9: the transcript and the prompt editor draw at the shared terminal text size
(R-0VDWM), with secondary text one point smaller (R-Q52B9), and step with it (R-1G35Z), and in a direct agent's session
with no shell tab the text size shortcut still steps the size, the chord never reaching the prompt editor.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_text_size_shortcut_steps_a_direct_agent_session_with_no_shell_tab

### R-99F5K: A remote loopback address's hover and tunnel

Printed addresses follow R-2VP7A. On every platform, hovering over a qualifying Markdown web label (R-NFHM0) underlines
it, shows a pointing hand and discloses the real host, port and full serialized browser URL beside the pointer. Include
the terminal's warnings about what the label says (R-GVP2M, R-NR8DB, R-1A5SK). Hover neither visits the address nor
changes the transcript's layout, Tab order or copied text.

Opening by primary click on the label requires that this entire disclosure, including any tunnel hint, has already been
presented fully visible and uncovered at press (R-E8249). No timer applies. Cancel if the occurrence, disclosure or
route changes before release, including a modifier change that switches between opening locally and tunneling. A valid
early click or one whose panel cannot fit reveals the address under R-Z6HX9 without opening it. Keep the Mac loopback
refusal explanation even then (R-47Y29).

In the Mac app, a remote session's loopback address (R-RN9SB's set) offers the terminal's tunnel (R-EAST9). Hovering
over a loopback link reads the session's tunnels (shared with its shell tabs, R-CZFGC) and, once the helm says the
session's host is remote, shows the terminal's destination display with its tunnel hint (R-2VP7A). It names the session
host and port and explains that Cmd-click tunnels and a plain click opens on this Mac. A display already open takes the
hint's new words when the tunnels are read again. Cmd with no other modifier opens the address through the session's
tunnel, asking R-Z0J91's first-tunnel consent. Never fall back to a local open on refusal, cancellation or failure. Any
other admitted primary click opens its parsed serialization on this Mac. Either happens only once that display was
presented on screen, fully visible and uncovered. Otherwise refuse with the terminal's explanation. An address no tunnel
can carry (over 4096 bytes, or on port 0) gets the same wait and display, whose hint says that no tunnel can open it and
Cmd-click won't, and its Cmd-click is refused with the terminal's explanation (R-47Y29, R-SZ05K). A failed tunnel read,
open or close shows in the terminal's tunnel notice over the top of the transcript (R-14Z7Z), not drawn while the
surface is inert. A local session's loopback address gets no tunnel hint or tunnel (R-RN9SB). Outside the Mac app there
is no locality lookup, tunnel hint or tunnel. The label still needs disclosure in both cases.

The label's menu replaces the hover and can supply that disclosure itself (R-Z6HX9, R-47Y29). Show the full destination,
warnings and applicable hint above the commands. On a Mac make clear that Open in browser opens a remote session's
loopback address on this Mac. Offer Tunnel and open only for a tunnelable remote loopback address in the Mac app. Use
the same admission, consent, failure and no-fallback rules as for a primary click. If locality is unknown when needed or
the whole disclosure cannot fit, the menu stays copy-only. Reopen it to get any newly available command.

enforced_by: test:tests.rs::a_remote_loopback_address_offers_a_tunnel_and_a_plain_click_opens_it_here,
test:tests.rs::web_label_needs_a_presented_disclosure, test:tests.rs::web_label_changed_route_cancels_the_click,
test:tests.rs::web_label_tunnels_only_after_consent,
test:tests.rs::web_label_pending_locality_reveals_only_the_pressed_occurrence,
test:tests/web_menu.rs::early_enter_opens_once, test:tests/web_menu.rs::menu_tunnel_asks_for_consent,
test:tests.rs::a_cmd_click_asks_the_warning_then_opens_the_tunnel_through_the_helm,
test:tests.rs::with_consent_a_cmd_click_opens_at_once_and_a_refusal_shows_until_dismissed,
test:tests.rs::a_shorter_serialization_cannot_qualify_an_overlong_link_for_a_tunnel,
test:tests.rs::cmd_with_another_modifier_opens_the_address_as_printed,
test:tests.rs::a_remote_loopback_click_is_refused_while_its_display_is_not_visible,
test:tests.rs::a_remote_loopback_cmd_click_is_refused_while_its_display_is_not_visible,
test:tests.rs::a_link_refusal_and_the_tunnel_notice_are_drawn_together,
test:tests.rs::an_open_display_takes_the_new_hint_when_the_tunnels_are_read_again,
test:tests.rs::moving_straight_to_another_copy_of_an_address_shows_its_own_display_after_the_first_was_dismissed,
test:tests.rs::the_tunnel_notice_is_not_drawn_while_the_view_is_inert,
test:tests.rs::a_local_sessions_loopback_address_gets_no_hover_and_no_tunnel,
test:tests.rs::off_a_mac_a_loopback_address_reads_nothing_and_opens_as_printed,
test:tests.rs::off_a_mac_a_remote_snapshot_still_offers_no_tunnel

### R-F20D9: What the transcript shows by default

A work group is a maximal run of adjacent thoughts and tool calls, even a single one, whatever their kind and whether or
not they finished. Every other item ends it and stays outside: a prompt (steering and recordings included), a reply
block, an answered request, a settled form, a notice (a hidden one too), a gap, a Restart separator, a turn's start or
finish and an exit. A request or a form that still waits is no item at all (R-N40W8, R-YC4WY). A call that a settled
form's row stands for is not work, so it neither counts nor makes a group. An update or a finish amends the drawer where
the call started and never moves work past an answer or a later prompt. A queued or sent prompt makes no group. The
refusal of a prompt this viewer sent, or of an input without an ID (R-MG4R6), is a notice too, but a reply or a thought
that is still arriving goes on where it was, and the refusal stays below it. No other viewer gets it and no snapshot
holds it, so the reply with its code blocks and tables, and the thought with its ID (R-W4Y0S), read the same before and
after a reattach. The refusal leaves the reply's age alone (R-3WY57).

Replies and thoughts belong to their item ID (R-5B6V2). An append can continue an earlier item even across other output.
A replacement changes the entire item in place. An empty replacement withdraws it, including its copy, links and
accessible text. No surface displays the superseded version after a replacement or withdrawal.

While it works, the header counts the distinct calls the segment retains, in this order and without zeroes: reads,
searches, commands, and everything else as tool calls (`13 reads · 2 commands`). With only thoughts it says `Thinking`
while one is the running turn's newest activity, and `Thinking details` after that. A call reported started again before
it finished is one call, counted where it first shows with its latest outcome. A segment with nothing but such repeats
says `Tool details`. IDs are matched within one run, so a Restart's repeated IDs are other calls.

Failures follow in amber, and never in color alone: `1 failed` beside counts, and beside a turn's time
`1 failed command`, or `N failed calls` unless all of them are commands. A retry that works doesn't take the failure
back. A documented nonzero exit is a failure. A refusal and a cancellation are not, and a call the user refused doesn't
count even if the harness reports that it failed.

Settle on the end that names the running turn, never on the first text or on silence. One group that holds all of the
turn's work and that no cut touched then reads `Worked for 48s`. If something divided the work, or the turn's start is
cut away, each group keeps its own counts and failures and the last one adds `Turn 48s`. Without a time that surely
belongs to the turn (R-3WY57), or when the turn didn't end normally, the counts stay as they are; an overtaken
(`Superseded`) turn draws no stop row, adds no `N unfinished`, keeps still-running carried calls active, and updates
their rows in place live and across reconnects, while any other abnormal stop row says how the turn ended. A call still
open at a normal end adds `N unfinished` until it finishes or the agent is gone, unless output may have been lost. A
first group whose beginning is cut away says `partial`. Work outside any known turn gets no time.

Inset each work summary and its expanded contents together where space permits. Keep reply bullets aligned and preserve
the narrow-pane failure indication.

In a pane too narrow for all of it, first replace several counts with one (`21 calls`), then cut that label with `…`,
then shorten the failures to `N failed`, and last cut what follows them (`N unfinished`, `Turn 48s`). The accessible
name always says everything, with whether the group is open.

Inside an open group a thought and a call each have a drawer, and only what the user would look for there starts open: a
confirmed failure, a documented nonzero exit, a call the user refused (a rejected edit as much as a rejected command)
and a cancelled command. A running or completed call starts closed whatever its kind, and so does any other cancelled
one. Cancelled calls never group.

A call counts as refused once the user answers its permission request with a reject option, whatever the harness reports
afterwards and whether the call's start came before or after the answer (R-5B6V2). On replay, if the retained transcript
no longer holds the request, the reported outcome decides. A finish missing after a gap is not completion. Without a
documented exit status the row of a completed command says `exit unknown`. Only a documented zero exit with successful
completion may show success. Show a reported code as `exit N`, with the failure or cancellation if applicable. Neither
the title nor the output is evidence of status (R-K9N6P).

When a folded command's count and status don't fit their share of the row, cut the line count first. `exit unknown` and
the duration stay readable down to a 720×560 window at the default text size.

A patch shows whether the change is proposed, applied or failed, the operation and paths (including a move's
destination) and the supplied hunks or whole added or deleted file. Keep hunk context. Never infer the rest of the file
from a patch. Include the changed lines in the edit counts (R-BGGMT).

A tool call can reach the app cut for length or, for an ACP call, without a part Farhelm can't show, such as an image, a
terminal or a malformed diff (R-BGGMT, R-PS4ZX). Such a part counts as left out, as one dropped for length does. Its row
then shows an edit's `+/−` totals from before the cut with `shortened`, as in
`+1234 −567 · shortened · 12 parts not shown · failed`. If such a call has no totals, the counts are of what is left and
the row says `partial` instead. That goes for a call with left-out parts and no edit, and for an edit saved by an older
build with the sentence that it is too long to show in full. Only a final text part that matches `CUT_DIFF_TEXT` exactly
counts as that sentence, even if the agent wrote it. Leave it out of the line count. A call with no sign of a cut shows
its counts without a word. Say `parts`, since one file can have several.

If that doesn't fit a folded row's share, leave out the counts first, then the number of parts, then the word if a
status remains. Only then cut what is left with `…`. Never drop it. A row with any of it cut or left out counts as cut
for its links (R-Z6HX9), and its accessible name keeps everything. The words that open the rest of a preview carry
`shortened` or `partial` too, because the lines they count are only those that are left.

In the open drawer, a note directly under each shortened file says that some of its changed text is missing, and a last
line says how many parts were left out. Both are the app's own words and never links. An older edit keeps its one
sentence at the end, since nothing says which of its files was cut. A call from a build that didn't yet count parts past
the 64th, or content it couldn't show, can have lost some without a word. Nothing saved tells it from a whole one, so
its counts show without `partial` (accepted gap).

Inside an open work group, put two or more adjacent completed reads and searches under one folded count of reads and
searches, without quoting targets. Any intervening item, a refused call and a manually opened call break the group. A
lone call, a fetch and a think call each keep their own row. Opening a group reveals the individual drawers with their
usual links and fold choices (R-W4Y0S).

A thought starts folded from its first chunk to a dim preview of its first line with visible text, with its line count.
A folded thought, call or group takes one line at every pane width, cut with `…` if needed. A work group's header stays
one line when it is open. Shorten long paths in a folded tool title first (R-Z6HX9). Every open drawer initially shows
up to 12 body lines. Its header wraps to show the title's whole first line. Any remaining title lines lead the body.
They and the notes about shortened content count toward the 12. Each file's note stays below that file, and the omitted
parts count comes last. A command that has no result yet (also when its agent or turn ended without one), failed or was
cancelled shows its last 12 retained lines, with `… N earlier lines` above them, since how it is going or what went
wrong is usually at the end. A command the user refused never ran, so like every other drawer it shows the first 12,
with `… N more lines` below. Either control says `line` for one and adds `(shortened)` or `(partial)` for a cut call.
Clicking it shows the whole retained body, including paths, output and the changed lines of inline edits (R-BGGMT).
`Show last 12 lines` in the same place above, or `Show first 12 lines` below, returns to the preview. Which end shows
follows the call's current state, so it changes when an open command succeeds. That is no new output and keeps the
reader's row in place (R-Q76YA). Both toggles count as folds for selection and copying (R-NZ6AQ).

An open tool drawer with nothing visible in it says `No details to show yet` while the call can still report,
`No details to show` once it has finished, and `No details received` when the agent ended, the connection was lost, a
restart separated its run or output was lost before a finish. That wording doesn't claim the tool produced nothing,
since Codex results leave out images and child messages (R-ZE9PQ) and older builds left out parts without counting them.
Empty tool calls still open, since opening shows a cut title whole and turns its links on (R-Z6HX9).

A recording starts folded to its line. The `sending…` and queued rows name a prompt as R-MQKCY says and don't open. Take
the file name from the last component of its host path in every state. Only a local copy keeps the original chip name
(R-A70GF).

At every supported text size down to a 720×560 window, keep the exact permission request above the draft or open form
(R-N40W8). Allow for chips, warnings, uploads, the voice dictation status, the prompt strip and the slash menu. Shrink
the scrollable details first so ordinary lists of answers still fit when they wrap. Only when the answers still overflow
do they scroll separately (R-7Q1B1).

Once the user answers a permission request, the ask bar goes and the transcript keeps one line recording the answer. A
prompt the host holds shows as queued, apart from the prompts already sent, until it goes or is taken back, and one on
its way shows `sending…` while the outbox holds it for a clear or still awaits its echo, queue listing, refusal or
settlement on reattach (R-A70GF). The prompt strip counts the queued ones.

Say under a message what it waits for, on a second dim line aligned with its text, including on reattach. A queued one
says `Waiting for the turn to end · 12s` from 3 seconds after the host took it. One the agent accepted for its current
step keeps the `◌` row at the end without `queued`, isn't counted on the strip and offers no take-back, and says
`Waiting for the current step · 12s` from 3 seconds. A sent prompt without a sign of a read has the line under its own
row, outside the tint: `Not picked up yet · 1m 20s` from 10 seconds after its turn started if the agent reports reads,
else `Sent, can't confirm pickup` from 3 seconds without a time. Leave out an unknown time and then show the words at
once. The words come from what the host says a prompt waits for, never from the harness. Show none of them until the
agent is live and ready, or while a blocking form or `/clear` waits. They aren't announced, count as no new line and
keep the reader's place. When the main agent awaits permission, during or between turns, say below each queued prompt
and each one accepted for the current step, at once and without a time, that it is waiting for the user's answer to the
permission request. A linked subagent's request adds no such line. Mark slow take-backs in progress without implying a
return or displacing the activity line. If a host reboot leaves their fate unknown, the recovery card shows how many
messages the app last saw waiting for that session and run, marks delivery unknown and lets the user copy their text.
Count files to add again and tell the user to copy before Restart or Replace. A complete queue replaces the previous one
even when empty, including on a new run. Leave out messages already returned by ID. Never resend automatically.

The warning for an undelivered prompt quotes its start where available, says whether the agent may have got it and
counts the prompt's files. If several prompts come back together the conversation also shows their total and the total
number of files (R-ACCKR).

Startup (R-0STE1): the activity line reads `Connecting…` while an attachment catches up, then `Ended` once the agent
exits, and otherwise says what became of a stop (below), or follows the phase: `◐ Starting…` (even while a launch
prompt's turn already runs), `✕ Setup failed`, or `✕ Agent connection lost`, and for a ready agent a waiting permission
request, else a blocking or open form, else `Compacting…` during manual compaction, else the turn's own activity while a
turn runs, else `Sending`, else a change unanswered for a second (both below), else `Working · N in background` for
confirmed background work. With no root turn there is no turn number or turn time. Otherwise the agent is idle and
ready, before and after turns alike (a queued prompt does not change it). Keep `Ready` accessible. Draw that line only
if an optional question needs its Answer button, otherwise leave no gap. The elbow is dim until the agent is ready.
Without an editor in view there is none. The current run starts after the last Restart separator. Its
checkout-preparation notices (R-20EX4) hide once the agent is ready or lost, and an earlier run's always do. While the
stream is stopped on an error band, the activity line reads `Not connected`, with no operation, plan or count, except
that an ended, failed or lost agent keeps its own words. Once it is attaching again it reads `Connecting…` for any
agent.

For manual compaction show `Stopping` from the first stop press. Use the same ten-second warning as for a turn only
while the agent confirms the operation is running. Forget the press when the operation ends or the attachment changes.

Once the user has asked to stop the open turn, or a prompt whose turn is about to start, show `Stopping`, ahead of the
agent's start, of any request or form and of the operation (R-P2FZ3). A prompt that will only wait in the queue is no
work to stop, so a stop that names one changes nothing on the line. A gap in agent output doesn't settle a stop aimed at
a prompt still on its way. When the open turn has run for ten seconds since the first press that asked to stop it or the
prompt that started it, show `Still running · Restart ends it`, or `Still running · Stop ends it` where Restart isn't
offered (R-3XDE5). The turn's time comes last: `◆ Still running · Restart ends it · 1m 42s`. Go by the press, not by
whether the stop was sent or taken, since a stop that the agent never gets is what the user has to hear about. Forget it
with its turn, when its prompt turns out queued or refused, and with the attachment. With no turn, request or form, a
stop that named only a prompt still unsettled gives way to a change unanswered for a second (below), which the next
Escape gives up.

Otherwise, for a ready agent, show the operation on one line in this order (R-P2FZ3). A permission request, a form or
manual compaction can appear without a running turn.

- A pending permission request takes precedence on the line (`Waiting for your answer`). Keep an open form visible and
  editable alongside the request (R-YC4WY).
- A blocking or open form comes next (R-YC4WY). Show `Question`, `Questions` or `Review answers` while it is open. Only
  a blocking form says `Waiting for your answer` while put away. Each includes the agent's name.
- Show `Compacting…` before any overlapping turn, without a turn time or completion row (R-KYVNC).
- Show the most recently reported unfinished tool's action and first title line. Consider the whole current run,
  including calls carried across a prompt (R-7SXR6). Take the latest report per stream ID before excluding finished
  calls, so a repeated start neither counts twice nor resurfaces after a finish. An output gap or other lost-continuity
  signal (`OutputLost`, `TurnUncertain`, R-MG4R6) invalidates earlier activity until fresh evidence arrives. Count the
  other distinct unfinished calls as `(+N more)`. A tool announcement alone establishes neither execution nor
  parallelism. The turn number is only in the accessible name.
- Show `Thinking` only while a thought is the open turn's newest activity. A reply, gap or later tool event, including
  an update or finish applied in place to an earlier row, ends that indication. Plan updates and ordinary notices don't
  interrupt a thought.
- With only the open turn known, show `Working` alone. While the open turn's prompt has no sign of a read from an agent
  that reports reads, `Waiting for` and the agent's name on the strip stand in for `Working`.

Draw a running turn's line from the left edge as status, turn time, action, tool time, `(+N more)` and `· plan n/m`,
with `Working` before every action: `⠴ Working (1m 38s) · run cargo test (38s) (+2 more) · plan 3/7`. While a request
waits it reads `◆ Waiting for your answer · turn 1m 42s · plan 3/7`, with ` · 2 waiting` at the end when several
requests and blocking forms do, and a form's line has the agent's name after the status:
`◆ Question · Antigravity (Farhelm) · turn 1m 42s`. Leave out what isn't known, with its parentheses or `· turn`, so an
unlabeled tool time never takes the turn time's place (`Working · run cargo test (6s)`). The tool time is that of the
call the line names (R-3WY57), from 6,000 ms on.

The line keeps one fixed height and everything on it stays readable down to the pane's 320 px floor and up to the
largest text size. First end a long action with `…`, keeping its first few letters, and leave out the agent's name. If
that isn't enough, give up in this order:

1. Shorten the status beside the turn's time: drop `Working` (`⠹ (1m 5s) · run …`), or shorten the request to
   `◆ Waiting · turn 1m 42s`. `Waiting for Claude` becomes `Waiting`. Keep the words when the turn's time is unknown, or
   the line would start with a stray separator. A turn still running after a stop and an unanswered change have short
   words of their own, used with or without a time: `Restart ends it` or `Stop ends it` for the turn, and for the change
   `Setting unconfirmed`, `New conversation…`, or `Restart if stuck` or `Stop if stuck` where the line names the way
   out.
2. Leave out the tool time.
3. Reduce the line's text size in whole points, down to the smallest supported.

Choose among them by measured text, with room for the widest time in the current units (`59s`, `59m 59s`, and
`9h 59m 59s` with as many hour digits as the time has), so ticking seconds don't switch the form back and forth. The
accessible name keeps the full words throughout. The status of a line about a stop or an unanswered change is announced
politely when it comes or changes, without the turn's number or the times (R-R6TZG, R-AMCX3). The line's other states
are not announced, since they would talk over the transcript.

With no turn, permission or blocking or open form, show `Sending` while a prompt sent on this attachment is on its way
to the agent rather than its queue, or a prompt's echo has arrived without its turn. Go by the outbox for sends on this
attachment that have neither queued nor been refused or settled. Lost output alone says nothing about any such send.

With none of these, show a change that the supervisor reports as pending (R-ZE9PQ) once this view has known of it for a
second: `Waiting for the agent to confirm a setting`, or `Starting a new conversation` for a `/clear`. If that `/clear`
can't be given up, add ` · Restart if stuck` or ` · Stop if stuck` after ten seconds, or at once when the user presses
Escape. All steps of a `/clear` count as one change, across a reattach to the same run too.

Show each visible reply block's age (R-3WY57) with the session list's buckets and its last text observation as hover
help via `components::with_hover_help`. Use `local_time::stamp` with whole Unix seconds and the viewer's zone read once
per draw (R-SAQ39, R-Y3VKS).

Show elapsed turn time beside the activity line's status and freeze it on the turn's work, as above. A normal end leaves
a row of its own only when the turn has neither work nor a reply to show: a quiet `Turn complete`, with the time if it
is known. A turn that lost output or whose start is cut away gets none, since what is missing may be what it did. Nor
does one that a prompt follows directly, so pre-upgrade saved transcripts where overtaken turns were recorded as normal
ends stay quiet too (R-P2FZ3). An overtaken (`Superseded`) turn leaves no completion row. Nor does a blocked one, whose
warning says why. A refusal of this viewer's own input between the two doesn't count, since it is gone after a reattach.
A cancelled, refused, limited or failed turn always leaves one, in its own words and color. A turn's start draws no row,
so it never counts as a new line (R-Q76YA). Show each tool's time on its drawer, including inside an expanded
exploration group, which has no timer. The ask bar shows `waiting` with the time since the request and the one-line
answer or withdrawal shows `waited` with the frozen duration. Use R-3WY57's compact spans on work groups and
`Turn complete`, its unpadded units for both times on the activity line and for a message's wait, and `m:ss` or
`h:mm:ss` everywhere else. Apply R-3WY57's omissions for unavailable times, backwards endpoints, lost continuity and
calls first seen complete. A trim matters only if it costs a needed observation. Ticks leave the highlighted answer and
the 400 ms guard alone (R-K1HWE).

Pin the supervisor's current subagents above the activity line, even between turns, only on a live, open surface. Show
up to three in the supplied order with state and escaped name and assignment, a count of any others and a warning when
coverage is incomplete. A narrow row shortens the name and assignment but exposes both in full to assistive technology.
Show the hover text in paragraphs, clipped only by the window's height (R-VVCRW, R-AVV1M). Give no hover help while the
surface is inert or a permission request or form waits, including a form put away. Drop pending and visible help when
one arrives, and bring it back afterwards as R-KYSGE says. When a row disappears, even on a disconnect, drop its help in
the same frame and never carry it over to another child. New text and clock ticks leave help that waits or shows alone
(R-KYSGE). Hover adds no focus stop, click action or change to scrolling or row height. Running and waiting rows with a
usable observation time show the elapsed time for this interval, independent of the root turn. Unknown, interrupted and
failed rows have no running clock. The host's background count includes work without a visible row. Neither overflow nor
incomplete coverage implies work.

Hold one `ticker::Clock` for the view (R-6JJR1, R-S3PJN). Use `every_second` while showing any running count (a
listening dictation's and a message's wait included, R-EF4P7), while a wait is still to show, and while a pending change
or a stop waits to show or to change its line or a live take-back waits to show progress, refreshing reply ages with it.
A dated call on the activity line needs it from its start, before its time shows: with the turn uncertain, the work
folded and motion reduced, nothing else draws the frame that first shows it. An unknown start doesn't. Otherwise use the
30-second `clock` while showing ages. Count running turns, tools and approval waits only while the stream is live, since
the view can't learn of their end otherwise. Reply ages go on. Hold neither clock for frozen durations alone, once
retired, or while the surface is hidden or parked. Give each time an accessible label with its kind and current value,
including the exact local time alongside a reply age. On the activity line those are `Turn elapsed 1m 5s` and
`Current tool elapsed 6s`, apart from the line's own name. Keep ticks out of live announcements (R-R6TZG).

The activity line's dots step with the shared running pulse, four a second. Hold its handle only while the line of a
live, drawn and not inert surface shows work (including background work), waits for the agent to pick a prompt up, shows
`Sending`, or says that the agent is stopping (not once it says that it still runs). The reconnect card holds its
spinner instead, never both at once. Drop either while the window is inactive. Under reduced motion draw a static `●` in
place of animation. For a lasting refusal (R-48MNQ) the card holds neither handle and draws no spinner even under
reduced motion.

Why four: that is the step of the sidebar's running pulse, so the pane is not redrawn any more often for its own dots.
It also bounds the cost of redrawing a pane that draws every row, as it does while assistive technology is active.

The prompt strip (R-QHC43) is attached to the editor, below the draft's chips. Under an open form, on a closed surface
and while the surface is inert, no editor is in view, and the strip stands once at the bottom of the pane, with no elbow
or key hint. While the draft is a picked command and the menu isn't drawn, a pill comes first, with the origin mark and
a label naming the owner, command and any choice, e.g. `Farhelm /model Pro`. The strip's accessible name keeps all of
it. Show no key hint beside a pill. The known session agent follows any pill even without settings, then the available
settings follow and a thin rule runs from them to the right edge or, when prompts are queued, to `N queued`. With no
pill, setting, queued prompt or drawn menu, the ordinary key hint (R-P8XKC) takes the settings' place.

Read Model and Effort together from session metadata, taking a pending pick first, then an unverified attempt, then
current settings. Use choice labels where available, otherwise the exact IDs. Omit Effort if the selected model has none
specified. Use the same normal terminal foreground and weight for all three values. Keep supplied spelling. Give the
short agent name bold prompt green on a dark green segment including its point, with the decorative sidebar mark in its
usual ink to the right. Align the first letter over the elbow when present without a pill. Keep the elbow in its gutter
with a pill. Keep any applicable fallback hint beside the agent. Keep timing at control size inside each changed
setting, or once in the last visible setting of the pair for an uncertain or shared status (R-QHC43). Never show a
qualifier alone. Omit the separate line below the editor and its 17 px allowance. In the strip's accessible description
keep the full status, the confirmed settings during work and the explanation of an idle pick's lifetime (R-51AQN).
Escape and direction-isolate host text throughout (R-67S0N).

Choose the strip's shape by the pane's width, never by the transcript's. Only when prompts are queued, set aside room
for `N queued` first. When something has to give way, take the spacing first, then set the count in the app's small
text. Cut the pill before cutting any values, the longest first and none to less than its label's width. If the
qualifier still won't fit, omit it. Keep all labels whole, Permissions and the queued count in place. Fit even at 320 px
and maximum text size in one row or with labels above values. When tight in a stacked strip, move the logo above the
name. After the existing cuts omit the logo, then ellipsize the name, omitting its segment if no recognizable prefix
fits. Keep the known name accessible in full. The editor's and the form's height budgets count the strip as it is drawn.
In a pane too short for all of it the padding goes before a line of the draft or an answer does, and values under their
labels, with any queued count beside them, take at most the size of the compact controls, like the pinned warnings
(R-Q52B9). A tick never changes the strip's height.

Fit the strip without context first. In the rule left over, align the reading (R-3VV6W) to the right edge or, when
prompts are queued, one cell clear of `N queued`. Measure `Context ~100%` at the strip's value size, including gaps and
the eight segments (5 by 9 px with 2 px between at reference size, then one cell before the text). Drop the segments
first and the whole reading next. Never cut a number, reflow the strip or change its height for context. Keep the exact
counts accessible even when the reading doesn't fit.

Closing (R-0HQSX): once the agent has ended, could not be set up to take prompts or lost its connection, a calm line
replaces the prompt editor and says which of the three happened, without blame. For a lost connection it also says that
Farhelm can't reconnect and names the way on: Restart where the session offers it, otherwise Replace. For an ended agent
or a failed setup it promises no way back, since what helps depends on why it stopped. Keep the unsent draft text
available to copy from this session, including on the recovery card.

While a form waits, `Stop turn` (omitted for an optional form between turns) and `Answer →` or `Minimize` end the
activity line, on a row of their own when the line would keep less than 180 px. While a permission request waits, omit
`Answer →` for a closed form but keep `Minimize` for an open one. Down to a 720×560 window and at every text size, an
open form keeps its buttons and what is wrong in view and scrolls the rest, with part of the transcript above it.

A settled form (R-YC4WY) starts folded to one line with its age: the question and its answer when there is one answer,
the answers joined with `·` for several, or `Question declined`, `Question dismissed` or
`Question withdrawn, no answer sent` with the question. Opened, it lists every field with all of its options, what was
sent and what was skipped, and for a form nobody answered only its message.

enforced_by: test:tests/waits.rs::a_listed_message_says_what_it_waits_for_after_three_seconds,
test:tests/waits.rs::a_prompt_claude_has_not_read_says_so_until_it_does,
test:tests/waits.rs::each_unconfirmed_message_has_its_own_line,
test:tests/waits.rs::a_permission_request_takes_the_lines_place_while_it_waits,
test:tests/waits.rs::waiting_for_the_agent_gives_way_to_all_that_says_more,
test:tests/waits.rs::no_line_shows_while_something_else_holds_everything,
test:tests/waits.rs::a_selection_never_takes_the_line, test:tests/waits.rs::reduced_motion_keeps_the_words_and_the_time,
test:tests/waits.rs::the_lines_fit_a_narrow_pane_and_large_text,
test:waits.rs::a_wait_shows_its_words_from_its_delay_on, test:waits.rs::only_a_counting_wait_keeps_the_clock,
test:tests/accepted.rs::an_accepted_steer_waits_below_without_being_queued,
test:transcript/work.rs::a_blocked_prompt_leaves_only_its_warning,
test:tests/strip.rs::context_uses_only_the_space_left_on_the_strip,
test:tests/work.rs::a_running_command_previews_the_latest_output_until_it_succeeds,
test:tests.rs::a_lost_connection_names_the_current_way_forward,
test:transcript.rs::empty_tool_drawers_say_whether_details_can_still_arrive,
test:transcript.rs::thought_markup_starts_at_the_first_visible_line,
test:tests/slash_menu.rs::a_full_strip_leaves_the_menus_keys_visible,
test:transcript.rs::failed_and_cancelled_commands_preview_the_end_unless_refused,
test:transcript.rs::a_command_finishing_keeps_the_body_as_the_toggle_changes_ends,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::reboot_queue_survives_leaving_the_session,
test:tests/questions.rs::a_long_permission_request_leaves_the_answer_in_view,
test:tests/pinned_time.rs::a_child_counts_time_across_the_end_of_the_turn,
test:tests/pinned_time.rs::a_reattach_replaces_the_pinned_rows,
test:tests/pinned_time.rs::hovering_a_subagent_shows_all_of_its_words,
test:tests/pinned_time.rs::a_subagents_help_goes_with_its_row,
test:tests/pinned_time.rs::a_subagents_help_never_paints_after_its_row_is_gone,
test:tests/pinned_time.rs::subagent_help_makes_way_for_requests_and_forms,
test:tests/questions.rs::an_optional_question_between_turns_keeps_answer_in_reach,
test:transcript.rs::a_revision_changes_only_the_named_item, test:transcript.rs::a_withdrawal_rejoins_work,
test:transcript.rs::a_command_exposes_its_observed_exit_code,
test:transcript.rs::a_patch_retains_its_paths_hunks_and_status,
test:tests/draft_kind.rs::an_ended_draft_scrolls_and_copies_the_original_text,
test:tests.rs::a_shortened_edit_keeps_its_cue_before_its_counts,
test:tests/action_notes.rs::refusal_text_survives_the_rebuilt_transcript,
test:tests.rs::a_shortened_drawer_marks_each_cut_file_and_the_preview,
test:tests.rs::a_partial_call_counts_only_the_output_it_kept,
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::a_turn_that_does_not_stop_says_so_and_names_the_way_out,
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::a_withdrawn_form_does_not_repeat_the_announcement,
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::a_stop_before_the_turn_starts_counts_from_the_press,
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::an_undated_turns_line_changes_by_itself,
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::a_reconnect_forgets_a_stop,
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::a_queued_message_keeps_its_reason_across_reconnect_but_not_its_stop_clock,
test:tests/stopping.rs::a_permission_wait_follows_the_main_agents_request_across_reattach,
test:tests.rs::a_pending_permission_request_holds_a_mid_turn_prompt,
test:tests.rs::a_pending_permission_request_holds_a_prompt_with_no_turn_running,
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::slow_take_backs_follow_each_message_until_the_host_answers,
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::a_change_shows_and_can_be_given_up_after_a_second,
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::a_clear_that_cannot_be_given_up_names_the_way_out,
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::a_narrow_line_keeps_the_way_out,
test:tests/questions.rs::a_settled_form_leaves_one_row_that_says_what_came_of_it,
test:tests/questions.rs::an_opened_row_shows_all_that_was_asked_and_sent,
test:tests/questions.rs::the_buttons_stay_in_view_whatever_the_form_holds,
test:tests/questions.rs::a_form_hides_only_the_recall_hint,
test:tests.rs::a_missing_file_fits_with_a_request_menu_and_recording,
test:tests/questions.rs::only_the_empty_call_that_asked_is_left_out,
test:tests/strip.rs::the_strip_names_the_pick_even_when_the_pill_is_cut,
test:tests/strip.rs::the_strip_follows_the_hosts_selection,
test:tests/strip.rs::everything_on_the_strip_fits_at_any_width,
test:tests/strip.rs::the_strip_takes_less_room_than_what_it_replaced,
test:tests/strip.rs::the_strip_stands_alone_where_there_is_no_editor,
test:tests/strip.rs::a_form_that_waits_between_turns_is_not_idle, test:tests/strip.rs::a_tick_moves_nothing,
test:transcript/work.rs::the_approved_examples_get_the_headings_they_were_approved_with,
test:transcript/work.rs::a_heading_counts_by_kind_and_names_what_failed,
test:transcript/work.rs::everything_but_work_divides_it,
test:transcript/work.rs::a_cut_turn_keeps_its_counts_and_only_a_time_it_can_prove,
test:transcript/work.rs::a_call_is_unfinished_only_while_nothing_can_have_hidden_its_end,
test:transcript/work.rs::a_call_counts_once_where_it_first_shows,
test:transcript/work.rs::a_rejected_call_is_no_failure,
test:transcript/work.rs::only_a_turn_with_neither_work_nor_reply_ends_empty,
test:transcript/work.rs::a_prompt_takes_the_row_of_an_empty_turn_right_before_it,
test:transcript/work.rs::supersession_adds_no_row_or_duration,
test:transcript/work.rs::superseded_work_keeps_its_live_tools_across_reattach,
test:transcript/work.rs::lost_output_takes_the_turns_time_and_the_thinking_with_it,
test:transcript.rs::a_refusal_leaves_an_arriving_reply_whole,
test:transcript.rs::a_refusal_leaves_an_arriving_thought_whole,
test:transcript.rs::a_refusal_leaves_the_reply_age_alone,
test:transcript/work.rs::only_what_went_wrong_starts_open_inside_open_work,
test:tests/work.rs::a_narrow_heading_keeps_its_failures_and_copies_everything,
test:tests/work.rs::work_leaves_the_reply_bullets_in_one_column,
test:tests/work.rs::an_open_group_reflows_as_one_on_resize_and_zoom,
test:tests/work.rs::a_click_on_a_visible_url_beside_a_cut_stat_opens_the_drawer,
test:tests/work.rs::the_whole_row_opens_work_and_reattach_keeps_the_reader_in_it,
test:tests/work.rs::a_heading_names_its_state_counts_and_failures,
test:transcript.rs::an_answered_ask_leaves_one_record_line, test:tests.rs::waiting_recordings_name_the_users_text_first,
test:tests.rs::a_recording_copies_only_what_it_discloses, test:tests.rs::a_shortened_tool_path_opens_its_drawer,
test:tests.rs::a_cut_drawer_copies_only_visible_text_and_offers_no_links,
test:tests.rs::a_cut_stat_disables_a_fully_visible_link, test:tests.rs::a_resolved_hour_long_wait_fits_at_maximum_zoom,
test:tests.rs::folded_running_call_leaves_the_clock_visible_at_maximum_zoom,
test:transcript.rs::turn_boundaries_only_draw_an_empty_or_an_exceptional_end,
test:tests.rs::elapsed_work_and_reply_age_are_readable_without_announcing_ticks,
test:tests.rs::an_inactive_surface_switches_between_one_clock_and_none,
test:tests.rs::a_recording_beside_reply_ages_shares_the_one_second_clock,
test:tests.rs::running_counts_stop_with_the_stream_and_reply_ages_go_on,
test:tests.rs::a_hidden_surface_holds_no_clock_or_spinner,
test:tests.rs::lasting_refusal_keeps_retries_without_a_spinner,
test:tests.rs::a_request_waiting_between_turns_shows_on_the_activity_line,
test:tests.rs::a_stopped_stream_reads_not_connected_until_the_user_reconnects,
test:tests.rs::a_closed_agent_keeps_its_own_words_after_the_stream_stops,
test:tests.rs::only_disclosed_reads_show_their_durations,
test:tests.rs::the_activity_line_names_the_latest_action_across_prompts,
test:tests/pinned_time.rs::one_turn_reads_as_the_approved_frames,
test:tests/pinned_time.rs::a_tool_calls_time_appears_after_five_seconds_by_itself,
test:tests/pinned_time.rs::only_a_usable_start_counts,
test:tests/pinned_time.rs::the_time_follows_the_call_the_line_names,
test:tests/pinned_time.rs::lost_output_takes_the_times_until_a_new_start,
test:tests/pinned_time.rs::a_waiting_request_labels_the_turns_time,
test:tests/pinned_time.rs::both_times_go_when_the_turn_or_the_stream_ends,
test:tests/pinned_time.rs::the_drawer_and_the_line_time_a_call_apart,
test:tests/pinned_time.rs::a_narrow_line_keeps_the_time_the_counts_and_the_plan,
test:tests/pinned_time.rs::a_narrow_line_without_the_turns_time_keeps_working,
test:tests/pinned_time.rs::odd_titles_leave_the_rest_of_the_line_whole,
test:tests/pinned_time.rs::ticking_never_changes_the_lines_form,
test:tests.rs::the_activity_line_reserves_room_for_the_count_clock_and_plan,
test:tests.rs::the_activity_line_stays_directly_above_the_prompt_controls,
test:tests.rs::a_prompt_to_an_idle_agent_reads_sending_until_its_turn_starts,
test:tests.rs::a_prompt_sent_mid_turn_hands_over_without_standing_still,
test:tests.rs::another_viewers_prompt_reads_sending_from_its_echo,
test:tests.rs::no_notice_ends_sending_for_an_unsettled_prompt, test:tests.rs::a_refused_prompt_comes_back_at_once,
test:tests.rs::motion_continues_after_lost_output, test:tests.rs::a_prompt_the_host_queues_stops_reading_sending,
test:tests.rs::reduced_motion_and_an_inactive_window_stand_still_while_the_clock_counts,
test:transcript.rs::thinking_tracks_the_newest_activity_even_when_a_finish_edits_an_earlier_row,
test:transcript.rs::the_latest_unfinished_call_needs_evidence_after_a_gap,
test:tests.rs::ask_details_shrink_before_wrapped_buttons_in_a_minimum_window,
test:tests.rs::ask_details_shrink_before_wrapped_buttons_while_recording,
test:tests.rs::a_roomy_pane_keeps_the_draft_in_place_during_approval,
test:tests.rs::voice_handoff_keeps_the_draft_visible_at_the_pane_floor,
test:tests.rs::a_startup_ask_fits_beside_both_draft_warnings,
test:tests.rs::a_startup_ask_fits_beside_both_draft_warnings_while_recording,
test:tests.rs::ask_oversized_answer_stays_readable_without_blocking_the_other_answers,
test:transcript.rs::a_completed_command_folds_and_says_its_exit_is_unknown,
test:transcript.rs::a_refused_call_starts_open_whatever_the_agent_reports,
test:tests.rs::a_narrow_folded_command_cuts_its_line_count_before_its_status,
test:tests.rs::a_commands_status_is_named_folded_and_open,
test:transcript.rs::a_restart_closes_the_earlier_runs_open_tool_calls,
test:transcript.rs::exploration_stops_at_every_non_member, test:tests.rs::a_group_copies_only_the_disclosed_rows,
test:tests.rs::a_command_copies_only_the_visible_body,
test:transcript.rs::a_new_runs_answer_never_names_an_earlier_runs_request_under_its_id,
test:transcript.rs::an_open_drawer_is_capped_and_says_what_it_hides,
test:transcript.rs::a_multi_line_title_heads_its_drawer_and_leads_its_body,
test:tests.rs::a_prompt_typed_during_a_turn_waits_and_goes_when_the_turn_ends,
test:tests.rs::a_clear_with_something_in_the_way_keeps_the_draft,
test:tests.rs::an_uncertain_send_stays_visible_beside_an_upload_failure,
test:tests.rs::a_prompt_the_supervisor_holds_shows_as_queued,
test:tests.rs::a_prompt_during_a_turn_goes_at_once_to_an_agent_that_takes_one,
test:tests.rs::the_activity_line_and_elbow_show_the_agent_starting_then_ready,
test:tests.rs::the_activity_line_is_gone_before_and_after_a_turn,
test:tests.rs::prompts_typed_while_the_agent_starts_go_to_the_host_at_once,
test:tests.rs::a_restart_starts_again_without_the_earlier_runs_startup_notices,
test:tests.rs::a_loads_replay_leaves_the_activity_line_ready,
test:tests.rs::a_launch_turn_before_ready_is_a_turn_of_this_run,
test:tests.rs::a_failed_setup_replaces_the_editor_and_keeps_the_waiting_prompts,
test:tests.rs::an_agent_that_exited_leaves_its_transcript_and_a_calm_ended_line,
test:tests.rs::a_closed_reattach_keeps_a_prompt_on_its_way_in_history,
test:transcript.rs::startup_notices_hide_per_run_and_once_the_agent_is_ready, review
