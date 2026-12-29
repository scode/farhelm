# History: crates/gui/farhelm-gui/src/focus

Read before changing or removing a cited rule; nothing here is a current rule.

## Decisions

- 2026-12-29 (R-RW94D) Returning focus cancels pending moves even before first draw because the layer remembers where
  focus started. See `trailing-early-tunnel-expiry-leave-enter.md`.

- 2026-12-26 (R-AMSNJ) The maintainer chose to let the user start typing in an empty chat without risking a permission
  grant. Plain letter and digit shortcuts belong to the answers once focused. See R-N40W8 in the root history.

- 2026-12-26 (R-MC09V) The decision on `mac-tab-keeps-delete-chosen.md` made destructive questions an exception to the
  Mac default of skipping buttons. See R-HHRNV in the root history.

- 2026-11-13 (R-MC09V): which controls Tab reaches per platform (macOS following the system Keyboard navigation setting,
  read on every press; Linux reaching every control) was settled for the GPUI migration; source: I0091.7.
- 2026-12-08 (R-60DWB): decided that closing a dialog or menu opened from a button returns focus to where it was before
  the opening, the button only if it held focus then, settling the open question between P0392.1 and I0094.10; the code
  still focuses the named button even when it never held focus (on macOS); source: resolved on the maintainer's behalf
  2026-12-08, at their request, as a question needing no product judgment
- 2026-12-08 (R-C6Q1P): decided that Welcome's Start a session is home with no terminal on screen and an empty fleet,
  settling the open question between P0385.1 and I0095.3; the code already does this, and only the focus module's docs
  still say New; source: resolved on the maintainer's behalf 2026-12-08, at their request, as a question needing no
  product judgment
- 2026-12-12 (R-17VXP): the rule's detail now says the actions module's list is for actions that ignore repeat wherever
  their binding wins, and that a key ignoring repeat for one owner in some states (an agent composer's empty-editor
  Escape and unselected Ctrl+C, R-DBDAA) is checked in that owner's hook through `focus::key_held`, since listing Kit's
  Escape or Copy would drop their repeats in every text field; an executor decision; source: PR 5 of the
  `queued-prompt-delivery` plan, from its spec-compliance review.
- 2026-12-12 (R-7H6BW): added so that a key binding's action can tell a held repeat from a fresh press. The direct-agent
  composer's arrows need it to leave a waiting permission request's highlighted answer alone (R-K1HWE), and GPUI runs
  their binding before any key listener sees the key-down. The rule names `focus::key_held`, the one helper the
  `queued-prompt-delivery` plan had added for the composer's Escape and Ctrl+C (R-17VXP), which the plan's rebase
  adopted in place of a second, equivalent one, so it reads the latest key-down's flag until a click; source: plan
  permission-request-integrity, PR 4.
- 2026-12-15 (R-VDCN9): a directly integrated agent's prompt editor now counts as composing only while it is drawn,
  holds focus and has marked text, as a terminal already counted only with focus. Kit keeps marked text through blur and
  the editor's state outlives its drawing, so marked text left behind when focus moved away, or when the surface went
  inert or its run closed, held back the session shortcuts and the tab chords for as long as the surface lived; the
  summary's wording, which had also left out focus for terminals, changed with it; source: review finding
  `trailing-direct-agent-ime-and-escape-focus-bugs.md`, executed by plan direct-agent-surface-and-composer, PR 4.
- 2026-12-24 (R-TJPYT, R-DYCFS): the maintainer decided that a held key counts only where it was first pressed, as part
  of "Ignore stray input everywhere". The guard used to be armed only by a layer that closed and a few other explicit
  callers, so Enter held on a session's row went on into that session's agent. It now covers every move of focus, by
  comparing what holds focus with what held it as the key went down. The keys that walk through controls are excepted
  outside an agent's terminal or text field. That exception, and running the check after the physical-key rows so that a
  held tab chord still walks across tabs, are the planner's. Source: triage outcome
  `held-enter-on-session-row-types-into-agent.md`, plan `held-keys-stay-put`.
- 2026-12-25 (R-895Y0, R-FZ5CF, R-RQADB, R-MGT79): their texts were corrected to match the code. They described every
  move as `focus::focus_in_layer` makes it, though on the page `focus::focus_control` has always moved focus at once,
  also to a control not drawn yet, and then scrolled nothing. No behavior changed, and the maintainer decided nothing
  about them; source: the `approval-cards-tell-everything` plan.
- 2026-12-25 (R-X3YRT, R-TJPYT): keys an input method takes count as moving on, through the event the vendored platform
  code already sent on macOS for the dictation gesture. The vendored Wayland client sends the same event, a planner's
  choice: the triage outcome named the places that receive the text, but GPUI Kit owns the text fields' receiver, which
  Farhelm doesn't patch, and those places also get the text of ordinary keys, held ones included. Source: triage outcome
  `input-method-typing-not-counted-as-moving-on.md`, plan `keyboards-type-their-letters`.
- 2026-12-26 (R-XBPQ5): undoing a stray focus request used to pick the closest control in the dialog when the approval
  card that had focus was gone. That could put the keyboard on Delete. The same safe return now applies whether or not a
  screen reader asked to move focus as the card went away (R-EN4P4). Source: plan `approval-card-focus-and-shortcut`.
- 2026-12-26 (R-B6QNX): Escape leaving a card can put the keyboard back in a terminal, so the same half-second guard
  applies as after closing the last dialog. Over a dialog a fresh second Escape still dismisses it. Source: plan
  `approval-card-focus-and-shortcut`.

## Findings

- undated (R-TQE7R): desktop-integration testing found the dead keys (focus on an undrawn home, where Tab, Escape and
  every binding stopped working) with New as home; source: I0090.3.
- undated (R-RP3S2): in the GPUI prototype, the Mac Edit-menu work made GPUI Kit Root's `ctrl-c` binding active, and it
  swallowed Ctrl+C on Linux, so programs never got ^C; source: I0211.2.
- undated (R-WXCAY): the old spec filed the help-below-the-fold gap under the GPUI traps, though it is a Farhelm gap;
  source: I0205.1.
- undated (R-RQADB): the old spec said no way to scroll a layer's start into view existed; by the frozen revision the
  select's list already revealed its own start through `focus::reveal_control`, so the rule names that mechanism and
  keeps the archive confirmation as the open shortfall; source: I0094.4.

## How the port compared with the old app

- undated (R-WXCAY): the old app had nothing that made a control and its help one block to scroll to: the switch was the
  focused `<input>` inside its label, the help a sibling paragraph tied to it only by `aria-describedby` (the old
  Settings source at the reference commit), and the stylesheet set `scroll-margin` only on the answers of two scrolling
  questions (the launch notices' YOLO buttons and the global trash confirmation's answer row). What showed the help
  there was probably WebKit's own focus scroll, which, as far as is known, centers a control that lies wholly out of
  view instead of moving it the least distance, and so takes a last control's body to its end; that has not been checked
  in WebKit; source: I0205.2.
- undated (R-QA2VK, R-HS3P1): the focus ring follows the old app's `:focus-visible`, whose ring stayed through pointer
  movement; the old scripted menu focus matched `:focus-visible`, and the old tooltip script told that focus apart
  (`menu-focus.js` and `tooltip.js` at `24bc0580`); source: I0093.1, I0093.4.
- undated (R-WRNKE, R-QCGPR, R-R9P8N): on macOS no click focuses a button, as in WebKit; on Linux only a primary press
  does, the app's own decision since no old app shipped there; the old terminal focused itself on every mousedown; a
  click on a web page's background left nothing focused; source: I0091.2, I0091.3, I0091.6.
