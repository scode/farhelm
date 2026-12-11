+++
summary = "A directly integrated agent's surface: the transcript view a session's terminal set shows in place of its main terminal, its own direct-agent stream, the prompt editor and local queue, the ask bar, and the escaping of everything the agent wrote."
depends = ["crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/direct_agent","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/gui/farhelm-grid-model","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/store","crates/gui/farhelm-gui/src/terminal","crates/gui/farhelm-input-mapping"]
wire_depends = ["crates/farhelm-helm/src/sessions","crates/farhelm-supervisor/src/direct_agent"]
implements = ["direct-agents","security","session-view","attachments","keyboard-focus","desktop-chrome-and-ui","file-links","terminal-links","open-url-and-tunnels","helm-connection","notifications-alerts","terminal-core","templates-quick-launch","harness-antigravity"]

[[owns]]
path = "crates/gui/farhelm-gui/src/direct_agent.rs"
tag = "permanent"
reason = "module file beside its directory"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "13 rules across queue, transcript, focus, slash menu, keys, attachments, drafts, copy and links; the slash menu's lifecycle (R-51AQN), its mechanism moved to slash.rs, the two link paths (web addresses with their tunnel gesture, and checked file paths), and a prompt gate whose rules differ for agents that take a prompt mid-turn each need their own reasoning, which takes it past 20 KB; splitting the file would separate the gate from the queue and transcript state it reads"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "R-51AQN's summary carries the obligations its detail adds (built-ins never queue, /clear keeps the chips, the highlight held by row), which takes the summary just past 3 KB"
+++

# Direct-agent surface: contract

What the terminal set and the session pane may rely on from a directly integrated agent's surface, and what it promises
about the stream behind it. The product promises (what the surface shows, the ask bar, the queue) are the direct-agents
part's; how the surface keeps them is in `INTERNALS.md`.

## Summary

- R-CZFGC: The surface opens its own direct-agent stream at creation through the opener the set hands it, and the set
  treats it as it treats an attached terminal: home focus, held notices, the inert veil, Reconnect now, pane measurement
  and the session's tunnels.
- R-A70GF: No prompt is ever resent: one cut off by a reattach is settled against the next snapshot and, when the
  snapshot neither shows it sent nor holds it in the supervisor's queue, handed back to the user in the editor (accepted
  gap in detail).
- R-48NJ4: Each attachment's catch-up starts with its one snapshot; a breach is a protocol fault the surface restarts on
  the terminal's fault ladder, ending on a red "Agent stream error" band.
- R-67S0N: Every string the agent or host supplied reaches the screen and the accessibility tree only through the
  host-text element, prose and diffs included; a command or choice completed into the prompt editor goes there only in
  its escaped spelling.
- R-MVNCQ: The experimental notice and `· exp` come only from the session's launch harness being experimental, never
  from a harness's name.
- R-P8XKC: In the prompt editor Enter sends the prompt, runs the open slash-command menu's highlighted command or a
  built-in command typed with the menu closed, and in an empty editor answers a waiting request with the picked option;
  Shift+Enter breaks the line.
- R-F20D9: Running and failed tool calls show open, finished read, search, fetch and think calls fold to their header
  and stats, other finished calls stay open, an agent's thought starts folded to a dim preview, and an open drawer shows
  at most 12 lines; an answered permission request leaves one record line; a prompt queued during a turn shows as queued
  until it is sent.
- R-XJGTX: The transcript and the prompt editor draw at the shared terminal text size and step with it, and while the
  surface is open the text size shortcut works, with or without a shell tab (R-Q52B9).
- R-99F5K: In the Mac app, a loopback address in a remote session's transcript shows the terminal's tunnel hover naming
  its host and port, an open hover taking new words when the tunnels are read again; once that hover has been visible,
  Cmd-click opens it through a localhost tunnel and any other click opens it on this Mac as printed; a failed tunnel
  read, open or close shows in the terminal's tunnel notice, not drawn while the surface is inert.

## Rules

### R-CZFGC: The set's main surface for a direct agent

Beyond R-GB343 (a directly integrated session's main surface is this surface, never a terminal): the terminal set makes
`DirectAgentView` from the session's agent kind's stream kind, and drives it through `MainSurface` in
`crates/gui/farhelm-gui/src/terminal/set.rs` exactly as it drives a main terminal: the view's focus handle is the
session's home for the focus coordinator, it holds back its own notices as the session view asks (`hold_notices`), draws
dimmed and sends nothing while inert, skips a reconnect wait on Reconnect now, reports its pane's size after each frame
so hidden shell tabs fit, and shares the session's tunnels with the tabs. The view opens its stream at once and closes
it when the session retires; nothing else opens a stream for it.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_direct_agents_main_surface_is_its_transcript_and_its_tabs_stay_terminals,
test:tests.rs::a_prompt_typed_during_a_turn_waits_and_goes_when_the_turn_ends,
test:tests.rs::a_cmd_press_pending_when_the_view_goes_inert_opens_nothing, review

### R-A70GF: A prompt is never resent

Beyond R-PXT0D (input is never resent): a prompt is sent once, stamped for the attachment that was live, and shows as
`sending…` until the supervisor relays it back as a `UserPrompt`. When that attachment ends first, the prompt's fate is
unknown, and only the next attachment's snapshot can settle it: if the snapshot's last prompt is that text, it was
delivered; if the snapshot lists it among the prompts the supervisor holds for the agent's next turn, it was delivered
and shows as queued at the agent until its `UserPrompt` comes; otherwise the surface puts it back in an empty editor
with a note, or names it in the note when the editor holds a draft, and the user decides whether to send it again. A
prompt still waiting when the agent ends is dropped, and the note names the first one that never went; a prompt cut off
by a reattach is first settled against the snapshot, so one the snapshot shows delivered is never named.

Accepted gap: a prompt the supervisor refuses comes back only as a warning that does not name it, so it shows `sending…`
and the local queue behind it waits until the next reattach's snapshot settles it; it is never resent (R-PXT0D).

Accepted gap: a lost prompt whose text equals the last prompt the agent did get reads as delivered.

enforced_by: test:tests.rs::a_prompt_cut_off_by_a_reconnect_returns_to_the_editor_and_is_not_resent,
test:tests.rs::a_prompt_delivered_while_away_is_not_put_back,
test:tests.rs::a_prompt_the_supervisor_holds_shows_as_queued_at_the_agent,
test:tests.rs::the_agent_ending_drops_the_queue_and_names_the_first_unsent_prompt,
test:tests.rs::a_delivered_prompt_is_not_named_unsent_when_the_catch_up_ends_late,
test:crates/farhelm-helm-client/src/terminal/tests/direct_agent.rs::a_prompt_reaches_only_the_attachment_it_was_stamped_for

### R-48NJ4: The catch-up's shape is enforced

Beyond R-6A50T (an attach's catch-up is one snapshot, then events): an event before the attachment's snapshot, a second
snapshot, or the end-of-replay marker before the snapshot would build the transcript on a stale base, so the surface
treats each as a protocol fault, as a terminal treats a message its grid model refuses (R-13JEK): it closes the stream
and restarts it on R-MGAHC's six rungs, forgets the count after R-QN2WF's 15 s live, and stops on the red "Agent stream
error" band with Reconnect at the seventh fault in a row. A quiet catch-up ended by the stream's idle bound before its
snapshot is not a fault: the attachment goes live when the snapshot comes.

enforced_by: test:tests.rs::an_event_before_the_snapshot_restarts_the_stream, review

### R-67S0N: Agent text goes through host text

Beyond R-TVR0D and R-07RYQ: transcript rows, the ask bar's title and option labels, mode names, the queued, `sending…`
and queued-at-the-agent rows, the unsent-prompt notes, the slash-command menu's rows (the agent's command names and
descriptions, its configuration choices' names and IDs) and their accessible names, the status line's mode, model and
effort, and a command's refusal that quotes a typed value are drawn as host sentences, and Tab puts a command or choice
in the editor in its escaped spelling, never raw, so the agent's text is escaped and direction-isolated and the app's
own words around it stay plain. A prompt the editor gets back (a history walk, a put-back after a reattach) shows a
leading `/word` holding an invisible or direction-changing character in that spelling too, whether or not the agent
still advertises the command (R-3K9DF's editor exception). Agent text is split at its line breaks, and its tabs
expanded, before it becomes a row, so a reply's paragraphs stay paragraphs and only characters that are not layout show
as escapes.

enforced_by: test:tests.rs::prompts_prose_and_diffs_are_drawn_escaped,
test:tests.rs::the_ask_bar_shows_escaped_choices_and_answers_with_the_option_it_showed,
test:tests.rs::the_menu_and_the_status_line_draw_the_agents_names_escaped,
test:tests.rs::tab_completes_the_agents_names_escaped_and_sending_reads_them_back,
test:tests.rs::a_recalled_or_put_back_command_prompt_shows_the_agents_name_escaped,
test:tests.rs::a_recalled_prompt_shows_a_withdrawn_commands_name_escaped,
test:tests.rs::a_cleared_draft_holding_a_completed_command_is_recalled_as_it_was

### R-MVNCQ: Experimental marks come from the launch harness

Beyond R-X7A0R: whether the surface shows the experimental notice and `· exp` is read from the session's pushed row
through `LaunchHarness::is_experimental`, the one place an integration is marked experimental. No code here names a
harness.

enforced_by: test:tests.rs::an_agent_that_exited_leaves_its_transcript_and_a_calm_ended_line, review

### R-P8XKC: Enter sends, Shift+Enter breaks the line

The prompt editor is a text field, not a terminal: R-869QJ's ESC CR applies to the session's shell tabs, and here
Shift+Enter inserts a line break while Enter sends the editor's text as one prompt (or queues it, while a turn runs and
the agent takes no prompt mid-turn, while the agent takes one mid-turn and a permission request is pending, or while an
earlier prompt is still on its way). The hint under the editor says Enter sends, which holds either way. Enter has three
other meanings, each where the user cannot mean a prompt: while the slash-command menu is open it runs the highlighted
command or choice (R-QHC43); with the menu closed, a one-line draft that starts with its slash and is exactly `/clear`,
or `/model` or `/effort` with or without a value (trailing spaces aside), runs that built-in command, while any other
`/something`, and a built-in's name with a line break (U+2028 and U+2029 included) or with spaces before its slash, is
sent as a prompt as typed; and in an empty editor it answers a waiting permission request with the option Up and Down
picked (R-N40W8).

enforced_by: test:tests.rs::enter_sends_and_shift_enter_breaks_the_line,
test:tests.rs::the_arrows_move_the_menus_highlight_and_enter_or_a_click_runs_it,
test:tests.rs::an_unknown_slash_command_and_an_agent_command_go_out_as_prompts,
test:tests.rs::an_empty_editors_single_keys_and_arrows_answer_with_the_drawn_option,
test:tests.rs::a_clear_with_a_line_break_or_leading_spaces_is_sent_as_typed,
test:tests.rs::a_choice_typed_exactly_is_highlighted_over_a_longer_active_one,
test:tests.rs::a_menu_left_empty_by_the_agent_reads_the_draft_as_typed

### R-XJGTX: The surface follows the terminal text size

This is the desktop app's side of R-Q52B9: the transcript and the prompt editor draw at the shared terminal text size
(R-0VDWM) and step with it (R-1G35Z), and in a direct agent's session with no shell tab the text size shortcut still
steps the size, the chord never reaching the prompt editor.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_text_size_shortcut_steps_a_direct_agent_session_with_no_shell_tab

### R-99F5K: A remote loopback address's hover and tunnel

The transcript's web addresses open on click (R-Z6HX9), subject to hover disclosure, and a remote session's loopback
address (R-RN9SB's set) offers the terminal's tunnel (R-EAST9). In the Mac app, the hover reads the session's tunnels
(shared with its shell tabs, R-CZFGC) and, once the helm says the session's host is remote, shows the terminal's
destination display with its tunnel hint (R-2VP7A): the host and port, Cmd-click to open it through a tunnel, and that a
plain click opens it on this Mac. A display already open takes the hint's new words when the tunnels are read again. Cmd
with no other modifier opens the address through the session's tunnel, asking R-Z0J91's first-tunnel consent; any other
click opens it as printed, on this Mac. Either happens only once that display was visible to read; a click while it was
not is refused with the terminal's explanation. A failed tunnel read, open or close shows in the terminal's tunnel
notice over the top of the transcript (R-14Z7Z), not drawn while the surface is inert. A local session's loopback
address gets no such hover and no tunnel, as R-RN9SB gives it no offer, and neither does any address outside the Mac
app.

enforced_by: test:tests.rs::a_remote_loopback_address_offers_a_tunnel_and_a_plain_click_opens_it_here,
test:tests.rs::a_cmd_click_asks_the_warning_then_opens_the_tunnel_through_the_helm,
test:tests.rs::with_consent_a_cmd_click_opens_at_once_and_a_refusal_shows_until_dismissed,
test:tests.rs::cmd_with_another_modifier_opens_the_address_as_printed,
test:tests.rs::a_remote_loopback_click_is_refused_while_its_display_is_not_visible,
test:tests.rs::a_remote_loopback_cmd_click_is_refused_while_its_display_is_not_visible,
test:tests.rs::a_link_refusal_and_the_tunnel_notice_are_drawn_together,
test:tests.rs::an_open_display_takes_the_new_hint_when_the_tunnels_are_read_again,
test:tests.rs::the_tunnel_notice_is_not_drawn_while_the_view_is_inert,
test:tests.rs::a_local_sessions_loopback_address_gets_no_hover_and_no_tunnel,
test:tests.rs::off_a_mac_a_loopback_address_reads_nothing_and_opens_as_printed,
test:tests.rs::off_a_mac_a_remote_snapshot_still_offers_no_tunnel

### R-F20D9: What the transcript shows by default

These are the surface's own choices within the product part's collapsible rows (R-P2FZ3), ask bar (R-N40W8) and local
prompt queue (R-ATSYP). A running call, or one that failed, is what the user may need to act on, so its drawer is open;
a finished read, search, fetch or think call folds to its header and stats, since its content is the agent's working
material; any other finished call (an edit, a command) stays open. An agent's thought starts folded, from its first
chunk, to a dim first-line preview with its line count, until the user opens it. An open drawer shows at most 12 lines
of its body, then a dim count of the rest. A fold the user changes keeps that state (R-W4Y0S). Once the user answers a
permission request, the ask bar goes and the transcript keeps one line recording the answer. A prompt typed while it
cannot go yet shows as queued, apart from the prompts already sent, until it goes, and one on its way shows `sending…`
until it comes back. It cannot go while an earlier prompt is on its way, nor while a turn runs, except to an agent that
takes a prompt mid-turn, which gets it at once unless a permission request waits.

enforced_by: test:transcript.rs::an_answered_ask_leaves_one_record_line,
test:transcript.rs::an_open_drawer_is_capped_and_says_what_it_hides,
test:tests.rs::a_prompt_typed_during_a_turn_waits_and_goes_when_the_turn_ends,
test:tests.rs::a_prompt_during_a_turn_goes_at_once_to_an_agent_that_takes_one, review
