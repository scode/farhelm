+++
kind = "area"
scope = "The real TUI as the primary surface (an experimental directly integrated agent's is drawn by Farhelm, R-G77EW): fidelity, frame color, input routing and Shift+Enter, text size, host-side scrollback, terminal host across supervisor restarts, output journal gaps, one viewer per session, flow control, reconnect, terminal hosts not an interface"
+++

# Terminal core

The promises of a session's terminal itself: that it is the interface, how faithful it is, what the program sees in its
environment, the keys Farhelm keeps or passes on, text size and the host frame, what the terminal keeps and for how
long, what a gap in its output loses, and how viewers attach, fall behind and recover. Shell tabs are the terminal-tabs
part; links, selection and the clipboard the terminal-links part; the session view around the terminal (top row, bottom
bar, the replay floor) the session-view part; Restart's terminal the sessions-restart part.

## Summary

**The terminal is the interface**

- R-G77EW: In v1 the agent's real TUI is the primary interaction surface: typing goes straight to its terminal, and what
  it renders is what the user sees. An experimental directly integrated agent's session is drawn by Farhelm instead
  (R-GB343).
- R-E29QB: A terminal session has no composer, no message abstraction and no send button (Send on the toggle-to-talk
  voice pill and on a kept recording aside); only an experimental directly integrated agent's surface has a prompt
  editor (R-P2FZ3).
- R-6GBV1: Terminal hosts and agent hosts (the processes that keep terminals and directly integrated agents) and their
  sockets are an implementation detail, not an interface, kept out of the user's way as far as practical.
- R-EQ4P1: Interacting with a terminal host or agent host directly (talking to it, signalling it, removing its socket)
  is unsupported and outside every guarantee; no code is added to cope with it.
- R-X38E6: Farhelm's own operations survive their own objects (terminal hosts, agent hosts, sockets) going missing
  without crashing, and the helm and GUI handle the resulting remote failures safely.
- R-H9Y9G: Long-lived input, output and paste paths have health checks, so "typing goes nowhere" is detected and
  reported rather than left for the user to infer.

**Fidelity and environment**

- R-CAP7W: The terminal has full fidelity (colors, cursor movement, alternate screens, resize): what works over plain
  SSH must work here, within the limits of R-PT2FR.
- R-PT2FR: Fidelity targets what common agent CLIs and shells use; the terminal need not match xterm in a listed set of
  rare modes and edge cases (list in detail).
- R-J1KKS: The terminal's default palette, foreground and background are Ghostty's defaults.
- R-GC548: The cursor keeps the theme's two colors even when a program sets its own. It uses the darker cursor accent
  over light cell backgrounds.
- R-D454N: Terminal programs always get `TERM_PROGRAM=farhelm`, `TERM_PROGRAM_VERSION`, `TERM=xterm-256color` and
  `COLORTERM=truecolor`, whatever the supervisor's environment holds, and no `TMUX` or `TMUX_PANE` (container sessions
  too).
- R-VTF8S: At launch `TERM_PROGRAM_VERSION` matches the terminal's version reply; after a supervisor update a surviving
  program keeps its environment while the new emulator answers version queries, so the two can differ.
- R-SQK2W: Agents, terminal tabs and shells agents start run without `TMUX` and `TMUX_PANE`, so tmux commands in a
  session behave as over SSH.

**The host frame**

- R-64VZZ: Settings' **Color terminal frames by host** switch starts off; when on, every session's thin terminal frame
  takes its host icon's color.
- R-VBCAF: Beyond R-64VZZ (the frame-coloring switch, off by default), the setting is shared by every device.
- R-X4C6X: With frame coloring on, a default-color host uses the ordinary foreground color; other hosts use their chosen
  icon color at full strength.
- R-Y77ME: Host color changes update open session frames via the hosts feed, and the switch applies immediately from
  whichever surface changed it.
- R-8DYB5: Frame coloring does not change the terminal background, text palette or size.

**Keys**

- R-QHKAV: Beyond R-WTM2M, the quick switcher and template list chords never reach the terminal program when Farhelm
  accepts them, and plain Ctrl+K off macOS stays the program's.
- R-869QJ: Unless consumed by dictation (R-6VHWT), Shift+Enter (the exact chord, no other modifier, outside IME
  composition) sends one ESC CR input in every terminal tab and starts a new line in a directly integrated agent's
  prompt editor.
- R-PTGV1: The terminal host offers ESC CR to the pty together in its first write; a short write may split it, and the
  program decides how its reads divide the bytes.
- R-69Y1W: Delivered whole, ESC CR is the newline binding Claude Code and Codex honor in place of submit.
- R-3X53C: Other programs get the same ESC CR bytes and interpret them per their own line editing, as under a reference
  terminal (Ghostty) that encodes the chord identically.

**Text size**

- R-1G35Z: Terminal text size steps with Cmd+Shift +/− (macOS), Ctrl+Shift elsewhere, or the top row's −/+ buttons. All
  open terminals change text size together within a fixed range. At each limit the corresponding button becomes
  unavailable and says why. Resize each terminal unless it still shows an ended program's full-screen frame. In that
  case only the viewport resizes (R-7BF1B).
- R-H6KZ6: A fixed-width, display-only readout between the buttons shows the size in points, follows every change and
  adds no tab stop.
- R-WQ1JJ: While a terminal is open (a directly integrated agent's surface counts, R-Q52B9), the text size shortcut
  works wherever focus is and never reaches the terminal's program.
- R-174A5: Cmd/Ctrl with = or − and no Shift reach a focused terminal unless taken by dictation (R-Y35VV). There is no
  interface zoom.
- R-Y5AV7: On Linux the size chord takes over Ctrl+Shift+− (Ctrl+_, undo in readline and emacs) inside the terminal
  (accepted).
- R-B0PDJ: The text size keys are the physical keys at the US-layout positions of = and −.
- R-0VDWM: Terminal text size is a helm preference shared by every client, 14 points until first changed, and a change
  applies live in the open window.
- R-7V91N: Text size changes only the terminal text (and a directly integrated agent's transcript and editor, R-Q52B9);
  the rest of the UI keeps its size.

**What a terminal keeps**

- R-GRDPD: Scrollback is whatever the host-side terminal retains, and it survives client disconnects (reconnect a day
  later and it is still there).
- R-688BZ: Farhelm avoids storing terminal output except where it directly helps the user, such as error reporting.
- R-XSS0B: An agent that never starts may get its launch's last five nonblank lines (at most 500 UTF-8 bytes after
  escaping) in its durable error, omitted when not safely attributable to that launch.
- R-WCB6F: The launch-failure excerpt is an error detail, not conversation history: a host reboot loses terminal
  contents, and recovering the conversation is the agent's job.
- R-7BF1B: A stopped or exited session's terminal stays viewable while its host is up, showing what the terminal itself
  holds. If the program left its full-screen display showing, keep the whole frame at its original dimensions across
  resizes, text size changes and reattachments. Scroll to any row or column that doesn't fit (controls in detail).
  Restart loses the frame (R-YHMHC).
- R-8W4RD: No picture of a screen is ever taken to be painted into another terminal.
- R-XSEK7: Every terminal runs in its own terminal host process on the host, and a directly integrated agent in an agent
  host of its own; either keeps its program running across supervisor restarts and updates, and its session keeps its
  state.
- R-1S5V7: A terminal keeps scrollback up to the content budget across supervisor restarts, updates and client
  disconnects, except for the losses of R-GMR3K, R-K2MDD, R-VFYDK and R-MJMRJ. Show when an update drops older output
  beyond the budget. While no supervisor reads it, the terminal host holds bounded output in memory only.
- R-6F2BJ: An attaching or reconnecting viewer gets the current screen, then the whole scrollback once (oldest first),
  then only changes: the current screen and appended lines.
- R-DQE5Y: Scrollback stays while a full-screen program shows and after it exits, but cannot be scrolled to while a
  running program shows its full-screen display; how the program ended, including a user's stop, shows below the last
  row. Terminals and chats name common signals alongside their numbers (see detail for stops on the main terminal).
  Otherwise every retained line and the lost-output notice can be scrolled to.
- R-1Q9ZE: Ordinary width, height or font size changes preserve history even in hidden tabs, up to the 1,000,000-cell
  surplus cap (R-KXZG3). Show when output or that cap displaces older content. When an append cannot show a change,
  resend all retained history once it settles, not at every step of a resize drag.
- R-SA04J: A terminal scrolled back into its history keeps its reading place across resizes, text size steps, history
  sent again, reconnects, and a switch to another session and back. Keep the logical line and the position within it if
  still in history when the resend starts. If it aged out, show the oldest line left. Follow live output if it was on
  the live screen, after a clear, supervisor restart or reconstruction, or without history coordinates. A terminal
  following live output stays at the bottom. A place in the agent's terminal is kept only while the terminal shows the
  same run of the agent. With a new run, or when the host doesn't say which run it is, a terminal attached again starts
  at the live screen. Shell tabs keep their places (R-RS0C3). After a window reset every terminal starts at the live
  screen (R-TQH4R). Scrolling, typing or otherwise moving the view cancels a pending restore. Drop selections on resize
  or history reset. Keep bounded coordinates for a bounded number of terminals in this UI session's memory only and
  never log it. See detail for ordinary appends, full-screen programs and saved place eviction.

**Gaps in a terminal's output**

- R-Z3D04: A terminal host keeps a bounded amount of output beyond the supervisor's latest checkpoint: 32 MiB by
  default.
- R-GMR3K: When more than the bound arrives with no supervisor reading, the oldest is dropped, leaving a gap; the
  program runs on unhindered.
- R-K2MDD: A gap can rarely occur while a supervisor runs: an escape sequence longer than the bound, or output faster
  than the supervisor can checkpoint (known gap).
- R-Y9ZZ1: The output dropped at a gap is everything since the latest checkpoint that does not fit, which can include
  output a supervisor already showed.
- R-RVW58: After a gap the terminal continues from its pre-gap state, the supervisor forces a redraw (one row smaller
  and back), and "Some earlier output could not be recovered" shows.
- R-32BEC: A gap cannot restore the lost scrollback lines, the screen until the program redraws it, or the modes and
  terminal settings the lost output changed (accepted; list in detail).
- R-XDFJ3: After a gap, modes can stay wrong until the program resets them or restarts, so input may be encoded for the
  wrong mode (known gap).
- R-RVCQW: A query in lost output that no supervisor answered is never answered, and a clipboard write there is not
  carried out; either may already have happened (known gap).
- R-WFZ1D: A gap never restarts a program or throws away a working terminal.
- R-VFYDK: A checkpoint over the terminal host's 16 MiB limit can leave out old title-stack entries, the oldest
  scrollback and, if that is not enough, the screen; a recovery from it shows the notice, forces a redraw, or both
  (known gap; detail).
- R-GXSPT: When the supervisor adopts the terminal again, it may recover it without the gap notice (known gap).

**Viewers**

- R-CQ5K5: The supervisor enforces one viewer per session: an attach from another view detaches the previous view's
  terminals in that session; a view's own reattach of a terminal replaces its earlier attachment of it.
- R-A2QJ0: The seat-holding window is a session's only viewer, so attachment replacement serves its own reconnects and
  seat takeovers, not a contest between viewers.
- R-S1K6J: There is no shared-input mirroring in v1.
- R-FA3JX: A slow viewer is served slowly, down to a floor below which it is detached as stalled.
- R-25MYT: No viewer can stop a session's work, slow a session it is not attached to, or slow the agent at all.
- R-4RN86: The terminal takes in all program output regardless of viewers; a lagging viewer skips intermediate screens
  but still gets every new scrollback line (or, if owed lines fell off the scrollback's far end, the whole scrollback
  again: R-1Q9ZE).
- R-X59H1: Output to a viewer pauses when a backlog builds at the helm; a viewer not caught up within the stall timeout
  (about a minute from the pause) is detached as stalled.
- R-7VNHE: A viewer that stops consuming output entirely is detached with a visible stall reason, not honored forever;
  reattach behaves like any reconnect.
- R-N4AZ5: Flow control never drops terminal output: its worst bound is the replay floor, never a silent gap; no viewer
  can cause a gap (one accepted resize exception: R-MJMRJ).
- R-MJMRJ: Extreme cumulative resizes on a quiet terminal can exhaust its recovery journal without a save, so a later
  crash or save-skipping stop can lose history (accepted).
- R-BGYHC: A window displaced from the seat shows no terminal screen and reattaches nothing until the user takes the
  seat back.
- R-QT6HH: A viewer detached for stalling keeps its last screen (not live) and the reason and does not reattach; it
  comes back only when the user asks.
- R-4KZ61: A terminal recovering on its own reattaches the ordinary way, since the seat-holding window is the session's
  only viewer.
- R-PG5C8: A just-displaced window's reconnect can briefly take a terminal from the new seat holder, which reattaches by
  itself after the usual short wait (accepted; accepted gap in detail).

**Losing the connection**

- R-F6GJV: A terminal that loses its connection, visibly or silently, recovers by itself without the session being
  closed and reopened; a silently dead connection is actively checked for (after a failed Delete, staying detached is
  also acceptable: R-69EG5).
- R-QX3VH: Terminal recovery follows the host-connection regimes: bounded retries, then periodic re-probing, so a
  terminal whose network returns overnight is there again.
- R-X2Z4P: The recovery phase shows in the terminal with a way to retry at once during scheduled waits (shown
  unavailable while an attempt is under way). A recovered terminal reattaches like any attach, landing where the session
  is now or, if it was scrolled back, at the reading place R-SA04J keeps. After a manual reconnect with a screen still
  visible, a neutral `Reconnecting…` line without a button stays over the screen until live output returns, the terminal
  stops again or the recovery card takes over. Without a screen, show the ordinary connecting message.
- R-13JEK: A stream that keeps sending messages the terminal cannot read gets the bounded retries, then stops on an
  error line with a way to retry, without re-probing.

## Rules

### R-G77EW: The real TUI is the interface

Typing goes straight to the agent's terminal; whatever the agent renders is what the user sees. Raw terminal mode stays
the primary way to run every agent (R-B9WN9); the one exception is the experimental directly integrated agent, whose
session Farhelm draws from the agent's protocol, with its shell tabs still ordinary terminals.

enforced_by: review

### R-E29QB: No composer

A raw terminal session's input is the program's own. The direct-agent surface's prompt editor is local to that surface
and never appears in a terminal or a shell tab.

The transient voice pill in toggle mode has a Send control. It ends recording and uploads `voice-<n>.wav`. The voice
delivery rule (R-D30DP) determines whether Farhelm pastes the preamble and host path into the live terminal. A kept
recording's bar (R-3J7J9) has a Send control too. It delivers the recording under the same rule. The program still owns
the input line.

enforced_by: review

### R-6GBV1: Terminal hosts are not an interface

Each terminal host, the process that keeps a terminal, each agent host, the process that keeps a directly integrated
agent, and their sockets are an implementation detail, not an interface.

enforced_by: review

### R-EQ4P1: Talking to a terminal host directly is unsupported

This holds whether the user does it by hand or a program running in a session does it. Talking to a terminal host or an
agent host, signalling it or removing its socket is outside every Farhelm guarantee, including cleanup on Stop, Restart,
Delete and tab close. Do not add code or complexity to detect, track, clean up after, or recover from that.

enforced_by: review

### R-X38E6: Missing objects never crash Farhelm

Farhelm's own operations must still handle their own objects (terminal hosts, agent hosts, sockets) going missing
without crashing, and the helm and GUI must still handle the resulting remote failures safely, even though R-EQ4P1 gives
no guarantee about the outcome.

enforced_by: test:crates/farhelm/tests/e2e/host_restarts.rs::a_killed_host_is_absent_and_its_session_recorded_as_exited,
review

### R-H9Y9G: Health checks on long-lived input and output

Covered by a test only for the terminal stream's liveness check (an unanswered ping); the input and paste paths are
review.

enforced_by: test:crates/farhelm-helm-client/src/terminal/tests.rs::an_unanswered_ping_reconnects_the_stream, review

### R-CAP7W: Full fidelity

Full fidelity means colors, cursor movement, alternate screens and resize. If it works over plain SSH it must work in
Farhelm's terminal, apart from the decided limits of R-PT2FR.

enforced_by: review

### R-PT2FR: Where fidelity stops

The terminal need not match xterm in these rare modes, decorations, chords, clipboard requests and wide-character edge
cases: only the oldest X10 mouse mode; overline via SGR 53; AltGr held with Shift+Enter; a clipboard request (OSC 52)
that names several targets, which counts by its first one only; copying across a wide character cut by a selection edge;
deleting or inserting characters starting at a wide character's spacer column (DCH or ICH); writing over a half-erased
wide character, which can blank the character written there until the program erases both halves and draws it again;
cutting a wide character at the right edge, by narrowing the terminal under a full-screen program or by inserting
characters before it, which can blank its left neighbor until the program redraws, or, if that neighbor is wide, until
the program erases there and draws it again; inserting in insert mode (IRM) with a wide character at the right edge,
which can blank the character before the cursor until the program redraws; and lines wrapped over a thousand rows. The
list is the whole set of accepted divergences, not examples.

enforced_by: review

### R-J1KKS: Ghostty's default colors

enforced_by: test:crates/farhelm-terminal-emulator/tests/queries.rs::color_and_clipboard_queries, review

### R-GC548: The theme's cursor color

The terminal ignores the program's cursor color. On a dark cell the light theme color draws the cursor and the dark one
draws the character under a block cursor. On a light cell they swap.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/tests.rs::the_cursor_and_its_block_glyph_swap_colors_over_light_cells, review

### R-D454N: The terminal's environment

Programs in a terminal are told it is Farhelm's own: `TERM_PROGRAM=farhelm` with the launch build's version as
`TERM_PROGRAM_VERSION`, `TERM=xterm-256color` and `COLORTERM=truecolor`. All four are set whatever the supervisor's own
environment holds. Nothing names tmux: no `TMUX` or `TMUX_PANE`. Container sessions use this same environment, through
the same launch path, inside the container's own supervisor.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/host_launch.rs::the_child_gets_the_supervisors_environment_in_farhelms_terminal,
test:crates/farhelm-supervisor/src/service/core/host_launch.rs::the_launch_environment_applies_under_the_terminals_variables,
test:crates/farhelm/tests/e2e/host_creates.rs::the_login_shell_starts_in_farhelms_terminal_with_no_tmux, review

### R-VTF8S: The version in the environment and in the version reply

At launch, `TERM_PROGRAM_VERSION` agrees with the terminal's XTVERSION reply. A program that survives a supervisor
update keeps its launch environment (the old version), while XTVERSION replies then come from the emulator built into
the new supervisor.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/host_launch.rs::the_version_is_the_one_the_emulator_reports, review

### R-SQK2W: No tmux variables in a session

`TMUX` and `TMUX_PANE` are the variables tmux sets in its panes. Without them, a plain `tmux new-window` or
`tmux split-window` typed in a session behaves as it would over SSH, reaching the user's own tmux server or none. A
tab's shell starts without them, so a startup file that launches tmux when `TMUX` is unset does so in a tab as it would
in an SSH login. Shells an agent starts for its own work also run without them, as they would if the agent ran in a
terminal outside tmux.

enforced_by: test:crates/farhelm/tests/e2e/host_creates.rs::the_login_shell_starts_in_farhelms_terminal_with_no_tmux,
test:crates/farhelm/tests/e2e/host_creates.rs::the_host_holds_no_credential_or_marker, review

### R-64VZZ: The frame switch

The switch sits in Settings' **Sessions** section, beside **Name sessions on quick launch**.

enforced_by: review

### R-VBCAF: Frame coloring is shared

Beyond R-64VZZ: the setting is a helm preference, so every device shares it.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::the_frame_takes_the_hosts_color_while_the_preference_is_on,
review

### R-X4C6X: Which color a frame takes

enforced_by: review

### R-Y77ME: Frame color changes apply at once

A host color change updates open session frames through the existing hosts feed, and a change of the switch applies
immediately, from whichever surface made it.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::the_frame_takes_the_hosts_color_while_the_preference_is_on,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_terminal_opened_with_the_preference_on_is_framed

### R-8DYB5: Frame coloring changes nothing else

enforced_by: review

### R-QHKAV: Switcher and template chords stay Farhelm's

R-WTM2M has the quick switcher open from a focused terminal. The chords are Cmd+K (quick switcher) and Cmd+J (template
list) on macOS, Ctrl+Shift+K and Ctrl+Shift+J elsewhere. Plain Ctrl+K off macOS keeps the terminal program's own
behavior.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::the_chord_from_a_terminal_opens_the_switcher_and_never_reaches_the_program,
review

### R-869QJ: Shift+Enter is ESC CR

It applies in every terminal tab, the agent's and shell tabs alike, unless consumed by dictation (R-6VHWT). A directly
integrated agent's session has no agent terminal: its prompt editor is a text field, where Shift+Enter breaks the line
unless dictation consumes it, and its shell tabs keep this rule.

enforced_by: test:crates/farhelm-supervisor/src/grid_input/tests.rs::shift_enter_is_esc_cr_in_one_atomic_input_frame,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_plain_enter_after_shift_enter_is_sent_without_shift

### R-PTGV1: ESC CR is offered in one write

Why: line editors that use a read boundary or a short timeout to tell Escape from the start of a longer sequence need
the bytes together.

enforced_by: test:crates/farhelm-supervisor/src/hosts/client/tests.rs::shift_enter_is_one_input,
test:crates/farhelm/tests/terminal_host_client.rs::shift_enter_bytes_reach_the_raw_program_in_order

### R-69Y1W: ESC CR delivered whole is a newline in Claude Code and Codex

When the program receives ESC CR together, Claude Code and Codex insert a newline instead of submitting. This rests on
the vendors' behavior.

enforced_by: review

### R-3X53C: Other programs and ESC CR

Stock emacs-mode zsh inserts a newline; bash's default quietly ignores the pair. Those are the outcomes the same shells
give under Ghostty.

enforced_by: review

### R-1G35Z: Stepping the text size

The buttons are the magnifier − / + at the start of the action group on the right of the session's top row. Each step
changes every open terminal's text size together, hidden tabs included, within a fixed range. A running program sees its
new rows and columns. For a full-screen frame left showing at exit (R-7BF1B), only the number of original rows and
columns that fit in the pane changes. At the smallest size the decrease button is disabled and explains the limit. The
increase button does the same at the largest size.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::the_text_size_buttons_explain_the_limits_and_reenable_after_a_step,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::the_text_size_buttons_step_the_shared_size_and_the_readout_follows,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::the_text_size_stops_at_the_ends_of_its_range,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_text_size_step_resizes_every_open_terminal,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_larger_font_scrolls_the_replayed_final_frame

### R-H6KZ6: The size readout

There is a one-pixel gap between the readout and each button. The readout follows button and shortcut changes, resets
and rebuilt session controls.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::the_text_size_buttons_step_the_shared_size_and_the_readout_follows,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::the_text_size_buttons_keep_their_places_as_the_readout_and_the_session_change,
review

### R-WQ1JJ: The text size shortcut

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::the_text_size_shortcut_steps_only_while_a_terminal_is_open,
test:crates/gui/farhelm-gui/src/actions_tests.rs::every_physical_shortcut_runs_from_a_focused_terminal_and_never_reaches_it

### R-174A5: No interface zoom

Farhelm binds none of these chords by default. Like other keys they reach the focused terminal unless dictation takes
the key (R-Y35VV).

enforced_by: review

### R-Y5AV7: Ctrl+Shift+− on Linux

Accepted gap: Ctrl+_ is undo in readline and emacs, and inside a terminal on Linux the text size shortcut takes it.

enforced_by: review

### R-B0PDJ: Physical size keys

enforced_by:
test:crates/gui/farhelm-gui/src/actions_tests.rs::every_physical_row_answers_its_own_chord_on_both_platforms

### R-0VDWM: Text size is a helm preference

Terminal text size is a helm preference rather than a per-device one.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::the_text_size_buttons_step_the_shared_size_and_the_readout_follows,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_terminal_opens_at_the_current_text_size, review

### R-7V91N: Only terminal text changes size

enforced_by: review

### R-GRDPD: Scrollback lives on the host

Detach, reconnect a day later, and the buffer is still there.

enforced_by: review

### R-688BZ: Terminal output is not stored

enforced_by: review

### R-XSS0B: A never-started launch's excerpt

When an agent never starts, its durable error may include the last five nonblank lines of the failed launch's final
screen, bounded to 500 UTF-8 bytes after presentation-unsafe characters are escaped. Farhelm omits the excerpt when it
cannot safely attribute the text to that launch. The excerpt is not a replay snapshot or a conversation history store
(R-WCB6F).

enforced_by:
test:crates/farhelm-supervisor/src/service/launch_artifacts.rs::launch_excerpt_reduction_bounds_sanitized_nonblank_lines,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_never_started_host_launch_quotes_the_emulators_screen,
review

### R-WCB6F: The excerpt is not history

Recovering the conversation is the agent's job, through resume.

Accepted gap: a host reboot loses the terminal's contents.

enforced_by: review

### R-7BF1B: An ended session's terminal stays viewable

The terminal outlives the process. If the program switches back to the ordinary screen on exit, its full-screen frame is
gone. If it dies with the full-screen display still showing, it can no longer redraw. Keep the frame as it stands,
including across supervisor restarts like the rest of the terminal's contents (recovery limits in R-32BEC and R-VFYDK).

Even when reopening the session in a smaller window, you can scroll vertically through the frame and into the earlier
scrollback (R-DQE5Y). Scroll sideways with a horizontal gesture, Shift+wheel or the Left and Right arrows (R-W4PPP).
Making the pane wide enough again shows all the original columns.

enforced_by:
test:crates/farhelm/tests/e2e/host_terminals.rs::stop_kills_a_host_agents_tree_and_leaves_the_host_showing_its_screen,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_resize_journaled_after_exit_keeps_the_final_alternate_screen,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_recovered_final_screen_keeps_its_size_until_a_descendant_restores_the_primary,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_smaller_pane_scrolls_the_final_frame_on_both_axes,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_replayed_exit_shows_its_line_with_the_screen, review

### R-8W4RD: No captured screens

This is the general rule behind Restart's R-YHMHC.

enforced_by: review

### R-XSEK7: Every terminal runs in a terminal host

The terminal host is a small process of its own on the host. Across supervisor restarts a host terminal keeps running,
and its session keeps its state. A directly integrated agent has no terminal: its agent host (`crates/agent-host`) keeps
the agent's pipes and output instead, and the session's shell tabs are ordinary host terminals (R-GB343).

enforced_by: test:crates/farhelm/tests/e2e/host_creates.rs::a_create_starts_its_agent_in_a_terminal_host,
test:crates/farhelm/tests/e2e/host_restarts.rs::an_orderly_restart_keeps_a_host_agent_running_with_its_screen,
test:crates/farhelm/tests/e2e/host_restarts.rs::a_crash_recovers_a_host_terminal_from_its_snapshot_and_tail,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_pending_permission_survives_a_supervisor_restart

### R-1S5V7: Scrollback across restarts and updates

The replay floor is the current screen and the history within R-KXZG3's content budget. The number of lines that fit
varies with their contents. On upgrade, the same budget applies to previously retained history. If it no longer fits,
show that earlier output was lost even when no new output arrived.

The terminal host holds the program's output while no supervisor reads it, up to the bound of R-Z3D04, and the next
supervisor rebuilds the terminal from it. That output is held in memory only, never on disk.

enforced_by: test:crates/farhelm/tests/terminal_host_runtime.rs::a_recovered_runtime_rebuilds_the_screen,
test:crates/farhelm-terminal-emulator/tests/snapshot.rs::an_upgrade_keeps_all_the_short_lines_that_fit,
test:crates/farhelm-terminal-emulator/tests/snapshot.rs::an_upgrade_counts_the_fixed_up_history_and_marks_loss,
test:crates/farhelm/tests/e2e/host_restarts.rs::a_crash_recovers_a_host_terminal_from_its_snapshot_and_tail, review

### R-6F2BJ: What a viewer is sent

enforced_by:
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::an_attach_during_output_sends_the_screen_then_the_history,
test:crates/farhelm-supervisor/src/grid_output/tests.rs::history_reads_append_where_the_last_ended

### R-DQE5Y: Scrollback around a full-screen program

While a running program shows its full-screen display, earlier output and the notice of lost output are kept but can be
neither scrolled to nor selected, as terminals normally do. Once the program leaves that display or ends, every retained
line can be scrolled to and selected again, including the history above a full-screen program's final frame, and the
notice can be reached by scrolling.

On the main terminal a stop annotation (R-ZKTPS) accompanies a known exit code and takes the place of a bare signal.
Otherwise both terminal and chat name common portable signals alongside their numbers and show just the number for other
signals.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_stop_explains_the_signal_and_keeps_the_exit_code,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::only_the_main_terminal_borrows_the_session_stop,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_replayed_exit_shows_its_line_with_the_screen,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::transcript_exits_explain_portable_signals_only,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_live_exit_shows_its_line,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::an_exited_alternate_screen_can_scroll_and_select_its_primary_history,
test:crates/gui/farhelm-grid-model/tests/model.rs::lifted_rows_leave_the_oldest_line_and_notice_reachable

### R-1Q9ZE: Sending the scrollback again

The viewer drops the same oldest rows as the host when output displaces them. It can do this on an append. It needs the
whole history again when a resize rewraps it, the program erases it or redefines one of the terminal's palette colors,
or lines the viewer was still owed fell off the scrollback's far end. A window dragged to a new size sends the
scrollback once, or for a long drag once during it and once when it stops.

enforced_by: test:crates/farhelm-supervisor/src/grid_output/tests.rs::a_resize_preserves_history_across_reattachment,
test:crates/farhelm-supervisor/src/grid_output/tests.rs::clearing_a_blank_screen_keeps_resize_history,
test:crates/farhelm-terminal-emulator/tests/snapshot.rs::redraws_hit_the_live_limit_before_a_full_checkpoint,
test:crates/farhelm-supervisor/src/grid_output/tests.rs::a_partial_append_drops_only_the_evicted_prefix,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_resize_drag_resets_history_once_it_settles,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::eviction_at_the_cap_resets_the_viewers_history,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::an_erasure_and_a_restore_reset_the_viewers_history,
test:crates/farhelm-supervisor/src/grid_output/tests.rs::a_palette_rewrite_resets_delivered_history

### R-SA04J: A scrolled-back terminal keeps its place

Keep the top line by number before wrapping, with the cell offset of the start of the visible row. After a rewrap show
the row containing that cell. Identical prompts can have different numbers. An offset in a partly trimmed first line can
be approximate. If the whole line aged out, keep the oldest retained line in view, including on an append.

Use the history boundary the supervisor saw when it began the attach or reset, after any resize settling delay. If the
place had moved onto the live screen then, follow output even if it scrolls into history before the next batch arrives.
If it was in history, allow several batches to reach it. Follow live output when history was cleared, the supervisor
restarted, the emulator was reconstructed or the sender omitted the coordinates.

Scrolling, typing or anything else that moves the view or returns it to the bottom cancels a restore still waiting for
history. A selection does not survive a resize or history reset. While a running program shows its full-screen display
there is no place to keep (R-DQE5Y).

Keep only bounded coordinates per terminal, in memory for the current UI session, and never log them (R-688BZ, R-PFA82,
R-KD04V). Bound the number of terminals too, so a long UI session can lose a saved place. On reattach, both the saved
place and the agent's terminal must name the same run. A refused Restart leaves the run unchanged. Restart leaves shell
tabs alone (R-RS0C3).

enforced_by:
test:crates/gui/farhelm-grid-model/tests/model.rs::viewport_keeps_history_on_relayout_and_hides_it_on_alt_screen,
test:crates/gui/farhelm-grid-model/tests/model.rs::eviction_leaves_the_oldest_text_visible_above_the_screen,
test:crates/gui/farhelm-grid-model/tests/model.rs::a_reading_place_counts_cells_across_a_rewrap,
test:crates/gui/farhelm-grid-model/tests/model.rs::a_reading_place_ignores_a_rewrapped_screen_during_capture,
test:crates/gui/farhelm-grid-model/tests/model.rs::growing_the_pane_moves_reading_place_context_onto_the_screen,
test:crates/gui/farhelm-grid-model/tests/model.rs::a_prompt_now_on_screen_wins_over_an_earlier_copy,
test:crates/gui/farhelm-grid-model/tests/model.rs::a_screen_duplicate_cannot_supply_a_wrapped_offset_between_chunks,
test:crates/gui/farhelm-grid-model/tests/model.rs::identical_prompts_use_the_cutoff_even_after_a_late_append,
test:crates/gui/farhelm-grid-model/tests/model.rs::a_reading_place_follows_after_a_clear_or_reconstruction_or_missing_origin,
test:crates/gui/farhelm-grid-model/tests/model.rs::a_reading_place_counts_skipped_and_evicted_rows,
test:crates/gui/farhelm-grid-model/tests/model.rs::an_evicted_place_clamps_to_the_oldest_retained_row,
test:crates/gui/farhelm-grid-model/tests/model.rs::repeated_rewraps_keep_the_cell_within_the_row,
test:crates/gui/farhelm-grid-model/tests/model.rs::a_trimmed_first_line_starts_at_the_first_retained_cell,
test:crates/gui/farhelm-grid-model/tests/model.rs::a_prompt_on_the_unchanged_screen_cannot_consume_a_partial_resend,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_live_resend_that_lost_the_passage_stays_live_on_reconnect,
test:crates/gui/farhelm-grid-model/tests/model.rs::the_reading_place_excludes_rows_clipped_by_the_pane,
test:crates/gui/farhelm-grid-model/tests/model.rs::a_long_line_keeps_a_fixed_size_reading_place,
test:crates/gui/farhelm-grid-model/tests/model.rs::a_reading_place_distinguishes_repeated_lines_after_eviction,
test:crates/gui/farhelm-grid-model/tests/model.rs::the_notice_line_sits_above_history_that_starts_at_line_zero,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_text_size_step_keeps_the_reading_place_across_history_chunks,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_reset_after_partial_catch_up_restores_the_original_place,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_staged_reset_cannot_extend_the_attach_cutoff,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::idle_on_a_taller_screen_waits_for_the_last_history_prompt,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_shorter_live_resend_finds_a_shifted_place_without_a_frame,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::an_intervening_reset_cannot_revive_a_live_prompt,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::staged_resets_keep_the_shortest_wrapped_prefix,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::reconnect_requires_the_same_history_generation,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::an_idle_replay_finds_its_place_in_the_first_live_batch,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::idle_before_state_keeps_history_above_an_exited_alternate_screen,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::one_batch_restores_history_and_withdraws_the_old_paint,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_live_shift_after_erasure_forgets_the_missing_place,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::scrolling_or_typing_cancels_a_pending_restore,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::reconnect_keeps_a_disconnected_wheel_turn_and_clamps_an_evicted_place,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::session_switch_keeps_both_places_through_unfinished_replays,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_resumed_shell_can_follow_again_before_reconnecting,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_window_reset_drops_saved_reading_places,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_restart_elsewhere_returns_only_the_agent_to_live_output,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_slow_restart_after_returning_reveals_the_new_run,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_missing_run_on_either_visit_leaves_only_the_agent_following,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_missing_run_on_either_attachment_keeps_reconnect_live

### R-Z3D04: The bound on unread output

32 MiB is a few minutes of an agent redrawing as fast as it can, or hours of a shell.

enforced_by: test:crates/terminal-host/tests/host_lifecycle.rs::output_beyond_the_cap_leaves_a_gap, review

### R-GMR3K: Overflow leaves a gap

No supervisor reads, for example, when one crashed and is not started again soon; the desktop app's local supervisor
returns only when the app or binary is started.

enforced_by: test:crates/terminal-host/tests/host_lifecycle.rs::output_beyond_the_cap_leaves_a_gap,
test:crates/farhelm/tests/terminal_host_runtime.rs::an_overflow_while_away_is_marked_and_redrawn

### R-K2MDD: Gaps while a supervisor runs

Output the supervisor cannot checkpoint as fast as it arrives is, for example, full scrollback colored cell by cell at
high sustained rates. Catching up and machine load can make a gap possible at lower rates.

enforced_by: test:crates/farhelm/tests/terminal_host_runtime.rs::a_sequence_longer_than_the_cap_ends_in_a_gap, review

### R-Y9ZZ1: What a gap drops

It can include output a supervisor had already shown before it crashed.

enforced_by: review

### R-RVW58: Recovering from a gap

After any gap the terminal carries on from its state before the lost output (after a supervisor restart, its latest
checkpoint) with the output kept after it. The notice shows above the scrollback for that terminal runtime's lifetime.
What the redraw cannot bring back is R-32BEC.

enforced_by: test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_gap_keeps_the_emulator_and_asks_for_a_redraw,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_recovery_across_a_gap_rebuilds_and_then_asks_for_a_redraw,
test:crates/gui/farhelm-gui/src/terminal/tests.rs::trimmed_history_shows_its_notice_above_the_oldest_line

### R-32BEC: What a gap cannot bring back

Accepted: the lines the lost output put into the scrollback; the screen, until the program redraws it (agents and other
full-screen programs redraw when their terminal is resized; a shell at its prompt does not, so its screen can show older
contents with newer output drawn over them); any mode the lost output changed, such as the alternate screen, mouse
reporting, bracketed paste or application cursor keys; and the same for the other terminal settings it made, such as the
title, redefined colors, line-drawing characters, the scroll region and the cursor's style. Nothing makes a program set
those again on `SIGWINCH`. Whether real programs resend them on a resize is unverified either way: no test covers it.

enforced_by: review

### R-XDFJ3: Wrong modes after a gap

A program sets these modes and settings again only when it chooses to, and many set their modes only when they start, so
such a setting can stay wrong until the program is restarted. Meanwhile keys, pastes and mouse input can reach the
program encoded for the wrong mode. A multi-line paste into a shell may then run line by line instead of arriving as one
block.

enforced_by: review

### R-RVCQW: Queries and clipboard writes in lost output

A query in the lost output that no supervisor had answered before the bytes were lost is never answered (the program
waits out its own timeout), and a clipboard write there is not carried out during the recovery. Either may already have
happened, if a supervisor saw that output before it crashed.

enforced_by: review

### R-WFZ1D: A gap never restarts anything

enforced_by: test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_gap_keeps_the_emulator_and_asks_for_a_redraw,
review

### R-VFYDK: An oversized checkpoint

16 MiB is far more than a full scrollback of ordinary output takes. The screen's contents are left out only if leaving
out old title-stack entries and the oldest scrollback lines is not enough. The running terminal is not affected, but a
recovery from that checkpoint rebuilds the terminal without what was left out: it shows the same notice as a gap when
scrollback was left out, which then stays until the program clears its scrollback or the scrollback has turned over, and
asks the program to redraw when the screen was left out.

enforced_by:
test:crates/farhelm-terminal-emulator/tests/snapshot.rs::history_past_the_restore_bound_is_dropped_and_marked_trimmed,
test:crates/farhelm-terminal-emulator/tests/snapshot.rs::the_trimmed_mark_ends_when_the_history_has_turned_over, review

### R-GXSPT: Re-adoption may lose the gap notice

Known gap: the notice is shown for a terminal runtime's lifetime and may not survive a re-adoption.

enforced_by: review

### R-CQ5K5: One viewer per session

Another view is another lease. Its attach detaches every terminal the previous view held in that session.

enforced_by:
test:crates/farhelm-supervisor/src/service/terminals.rs::a_different_lease_displaces_every_terminal_of_that_session_alone,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::an_attach_under_a_different_lease_takes_over_and_silences_the_loser,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::a_same_lease_reattach_to_the_same_terminal_is_an_ordinary_cutover,
test:crates/farhelm/tests/e2e/tab_lifecycle_edges.rs::a_second_lease_takes_over_both_terminals_of_one_session_only

### R-A2QJ0: Replacement is not a contest

The window holding the seat is the session's only viewer (R-JF0J0), so attachment replacement is how its own reconnects,
and a window that just took the seat, replace what was attached before.

enforced_by:
test:crates/farhelm-helm-client/src/terminal/tests.rs::every_attach_takes_the_one_route_and_a_takeover_reattaches

### R-S1K6J: No shared input

Several viewers typing into one terminal is not supported in v1.

enforced_by: review

### R-FA3JX: Slow viewers are served slowly

enforced_by:
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_paused_flood_is_withheld_and_loses_no_history_line,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_pause_past_the_stall_timeout_ends_the_stream

### R-25MYT: Viewers cannot slow work

enforced_by: test:crates/farhelm/tests/e2e/terminal_tabs.rs::a_stalled_tab_viewer_does_not_pause_the_agents_stream,
test:crates/farhelm/tests/e2e/terminal_backpressure.rs::memory_stays_flat_while_a_viewer_is_stalled, review

### R-4RN86: A lagging viewer skips screens, not lines

A viewer that falls behind is sent the screen as it is when it can take more, while every line that entered the
scrollback meanwhile is still sent, appended. When lines it was still owed fell off the scrollback's far end, it is sent
the whole scrollback again instead (R-1Q9ZE).

enforced_by:
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_paused_flood_is_withheld_and_loses_no_history_line,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_full_writer_queue_loses_no_history_line

### R-X59H1: The stall timeout

Output pauses wherever the viewer is slow, and sooner when the backlog is many small messages. The stall timeout is
counted from the moment output to the viewer paused. In practice a paused viewer must take in a full scrollback at about
50 KB/s locally, or about 110 KB/s over ssh (the figure moves with how much the link holds), and live output that falls
behind slowly at about 10 KB/s; R-1ARWD has the arithmetic.

enforced_by:
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_pause_past_the_stall_timeout_ends_the_stream,
test:crates/farhelm-helm/src/terminal.rs::a_slow_browser_pauses_and_resumes_its_grid_stream,
test:crates/farhelm-helm/src/terminal.rs::a_wedged_browser_is_torn_down_by_the_stall_detach

### R-7VNHE: A viewer that stops reading is detached

Examples are a hung window or a machine asleep past its connection's lifetime. The floors of R-FA3JX and R-X59H1 apply.

enforced_by: test:crates/farhelm-helm/src/terminal.rs::a_wedged_browser_is_torn_down_by_the_stall_detach,
test:crates/farhelm/tests/e2e/tab_lifecycle_edges.rs::a_stalled_tab_takes_the_stall_detach_alone_and_reattaches

### R-N4AZ5: Flow control never drops output

The replay floor is R-KXZG3's. Skipped screens are no exception, since the screen a viewer is sent is the program's
current one and the scrollback arrives whole. Gaps come only from the supervisor falling behind the program (R-GMR3K,
R-K2MDD), with one accepted exception: extreme cumulative applied resizes on a quiet terminal (R-MJMRJ).

enforced_by:
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_paused_flood_is_withheld_and_loses_no_history_line,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_full_writer_queue_loses_no_history_line

### R-MJMRJ: Resizes can exhaust the recovery journal

The mechanism is R-32BBS. This does not relax the slow-viewer or flow-control guarantees.

enforced_by: review

### R-BGYHC: A displaced window goes inert

The window goes wholly inert until the user takes the seat back (R-JF0J0).

enforced_by: test:crates/gui/farhelm-gui/src/session_tests.rs::a_displaced_window_waits_for_take_back_then_rebuilds,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::an_inert_terminal_draws_no_reconnect_card

### R-QT6HH: A stalled viewer waits for the user

Why: the wedge is why it was detached, and returning into the same wedge repeats it.

enforced_by:
test:crates/farhelm-helm-client/src/terminal/tests.rs::each_detach_code_stops_or_reattaches_as_the_policy_says,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_stalled_detach_attaches_again_only_when_the_user_asks

### R-4KZ61: Self-recovery reattaches normally

There is no one else to leave alone.

enforced_by:
test:crates/farhelm-helm-client/src/terminal/tests.rs::every_attach_takes_the_one_route_and_a_takeover_reattaches

### R-PG5C8: The displaced-reconnect race

A window that was just displaced can have a terminal reconnect land before the helm's notice that it was displaced,
taking that terminal from the window that now holds the seat. That window gets it back by itself, attaching again after
the same short wait as when its own attachment is replaced, with nothing for the user to do.

Accepted gap: until Displaced arrives, the two windows can take the terminal from one another one reconnect wait apart.

enforced_by:
test:crates/farhelm-helm-client/src/terminal/tests.rs::every_attach_takes_the_one_route_and_a_takeover_reattaches,
review

### R-F6GJV: Terminals recover by themselves

A sleeping laptop or a timed-out network path leaves a terminal that looks connected and carries nothing; that is
checked for rather than left for the user to discover by typing.

enforced_by: test:crates/farhelm-helm-client/src/terminal/tests.rs::an_unanswered_ping_reconnects_the_stream,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_dropped_stream_shows_the_reconnect_card_over_the_kept_screen

### R-QX3VH: Bounded retries, then re-probing

enforced_by:
test:crates/farhelm-helm-client/src/terminal/tests.rs::a_probe_past_the_retries_recovers_by_itself_and_starts_the_ladder_over,
test:crates/farhelm-helm-client/src/terminal/tests.rs::a_successful_attachment_starts_the_ladder_over

### R-X2Z4P: Recovery is visible

A recovered terminal does not scroll its history past again.

The manual reconnect line has no button. With a screen already visible, it covers stalls (R-QT6HH), detaches, refused
attaches and repeated unreadable messages (R-13JEK). Without a screen, as after a shell tab's first refused attach
(R-2VD3M), the ordinary connecting message appears instead.

`Reconnect now` is unavailable while an attempt is under way, as R-48MNQ describes.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::reconnect_after_a_stall_or_refusal_shows_progress_until_live,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::an_unreadable_replay_replaces_manual_progress_with_the_card,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::reconnect_after_the_stream_error_attaches_a_fresh_stream,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_first_attach_that_is_refused_says_so_instead_of_catching_up,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::the_phase_line_follows_the_ladder_into_probing,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::reconnect_now_sends_one_request_per_press,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_reset_after_partial_catch_up_restores_the_original_place,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_staged_reset_cannot_extend_the_attach_cutoff,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::reconnect_keeps_a_disconnected_wheel_turn_and_clamps_an_evicted_place,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::reconnect_now_tracks_attempts_and_waits,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::reconnect_now_counts_hidden_time_and_catch_up,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::reconnect_now_skips_a_restarts_wait,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::the_card_stays_through_the_reconnects_catch_up_and_goes_when_it_is_live,
review

### R-13JEK: An unreadable stream stops

Such a stream has not lost its connection, and re-probing would only replay the same break.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::repeated_protocol_faults_back_off_and_end_in_the_red_band,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::reconnect_after_the_stream_error_attaches_a_fresh_stream
