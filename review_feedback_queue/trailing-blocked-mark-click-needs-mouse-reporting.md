# A click in a blocked session's terminal clears the mark only when the program has mouse reporting on

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

The product spec says clicking inside a blocked session's terminal counts as attending to it and clears the red waiting
mark. A click only does that when the program in the terminal has turned on mouse reporting. In an ordinary shell, or an
agent TUI that leaves the mouse to the terminal for text selection, the user can click as much as they like and the mark
stays.

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The 2
sections below are the reviewers' records, copied from their findings logs; line numbers are against the reviewed commit
each names (the tip above unless a section says otherwise).

### R-KAMR0 promises that clicking in a blocked session's terminal clears the mark; a plain click (no mouse reporting) never does.

Reviewer record `c03/f1` (finding); location: CONTRACT/session-status-row.md:547.

Reviewer's TLDR: The product spec tells a reader that clicking inside a blocked session's terminal counts as attending
to it and clears the red waiting mark. In practice a click only clears it when the program in the terminal has turned on
mouse reporting. In an ordinary shell, or any agent TUI that leaves the mouse to the terminal for text selection, the
user can click in the terminal as much as they like and the session stays marked waiting; only typing, pasting, or
switching away and back clears it. The website's session-list page words this correctly ("until you switch to the
session or type into it"), so the defect is the spec statement a reviewer or implementer would trust.

- CONTRACT/session-status-row.md, R-KAMR0 (detail around line 547-560): "when the user types, pastes, clicks or drags in
  its terminal; the app's own focus reports, pointer motion with no button held and wheel scrolling do not count". The
  summary line (line 116) says "acts in its terminal".
- The helm clears on terminal input only for frames forwarded through the terminal WebSocket
  (crates/farhelm-helm/src/terminal.rs:670 -> crates/farhelm-helm/src/attention.rs `terminal_input` /
  `counts_as_attention`). Mouse frames reach the helm only when the program asked for mouse reporting:
  crates/gui/farhelm-input-mapping/src/pointer.rs:111 `mode_reports` returns false for every event while
  `mode == MouseMode::Off`.
- A click the GUI does not forward goes, at most, to the attention route as `SessionAttention::Interaction`
  (crates/gui/farhelm-gui/src/session_pane.rs:697-722 `interacted`/`signal`), and the helm deliberately does not clear
  the mark for an interaction (crates/farhelm-helm/src/attention.rs `attention`: `SessionAttention::Interaction => {}`;
  crates/farhelm-proto/src/lib.rs `SessionAttention::Interaction` doc: "leaves a blocked mark alone: a stray click is
  weaker evidence").
- So the module rule R-X79PX (crates/farhelm-helm/src/session_list/CONTRACT.md:484, "a mouse press, release or drag"
  frame) is accurate, while the product rule overstates it. The design is also internally odd: the same physical click
  clears the mark when the program reports the mouse and does not when it doesn't, even though the user's evidence of
  attention is identical.
- How to verify: read the three code points above; no click reaches `counts_as_attention` with mouse mode off.
- Fix: either narrow R-KAMR0 to "clicks or drags that reach the program (when it reports the mouse)" or decide that a
  click inside the open terminal is attention enough and have the GUI send a `switch` (or have the helm clear on an
  interaction that came from a click), then make R-KAMR0, R-X79PX and the `SessionAttention::Interaction` doc agree.

Reviewer's suggested bucket: other (spec/behavior mismatch with a mild UX effect; no data, security or process
consequence).

Confidence: confirmed from source (that mouse frames are gated on the program's mouse mode, and that interactions do not
clear). Whether common agent TUIs (Claude Code, Codex) run with mouse reporting off, which decides how often users meet
this, is not verified.

proposed_drop: none

possible_cover: none known

### The blocked mark is said to clear on a click in the session's terminal, but a click clears it only when the agent has turned on mouse reporting.

Reviewer record `p08/f3` (finding); location: CONTRACT/session-status-row.md:553.

Reviewer's TLDR: The spec promises that a session an agent reported as blocked stops showing the red waiting mark when
the user 'types, pastes, clicks or drags in its terminal'. In the app a plain click or drag in the terminal of a program
that has not asked for mouse reports selects text locally and sends nothing to the helm; the desktop app reports it only
as an 'interaction', which by design does not clear the mark. So the user can click into a blocked session's terminal
and the mark stays until they type or switch to it from the list.

CONTRACT/session-status-row.md:553 (R-KAMR0 detail): 'when the user types, pastes, clicks or drags in its terminal; the
app's own focus reports, pointer motion with no button held and wheel scrolling do not count'; summary line 116 says
'acts in its terminal'. The GUI sends a mouse frame only when the program's mouse mode asks for it:
crates/gui/farhelm-gui/src/terminal/attached.rs:3897-3917 (mouse_report returns early unless mode_reports(mode, kind,
button)). The helm counts only forwarded input frames: crates/farhelm-helm/src/attention.rs:122 counts_as_attention
(Key/Text/Paste, Mouse Down/Up, Move with a button). A pointer press in the pane without mouse reporting reaches the
helm only through crates/gui/farhelm-gui/src/session_pane.rs:695-722 (interacted -> SessionAttention::Interaction), and
crates/farhelm-helm/src/attention.rs:43 attention() does nothing to the mark for Interaction ('A switch clears the
session's blocked mark; an interaction does not'; crates/farhelm-helm/src/session_list/CONTRACT.md R-7MAKJ: 'only a
switch clears the blocked mark'; crates/gui/farhelm-gui/src/session_pane/CONTRACT.md R-0Y33Y). Fix: either say in
R-KAMR0 that clicks and drags count when the program receives them as mouse reports, or have the pane's active-window
press clear the mark. Which one is a product decision.

Reviewer's suggested bucket: other (a stale attention mark; no data or security consequence).

Confidence: likely. Confirmed from source that a non-reported click produces only an Interaction that does not clear;
the unverified premise is how often the agents users run leave mouse reporting off, which decides how often a user sees
it.

proposed_drop: none.

possible_cover: none.

### Triage notes

Found independently by the c03 (code) and p08 (product part) reviewers; one defect.
