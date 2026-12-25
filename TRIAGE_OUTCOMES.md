# Triage outcomes

## retried-credential-removal-skips-directory-sync.md

- Outcome: `fix code`
- Assessment: Confirmed on main (`c755f4a1f`) by source inspection, not reproduced. When the credential file is already
  gone, `service/credential_files.rs` returns success without syncing the directory, so a removal whose first attempt
  was interrupted can be reported done and then undone by a power loss. R-4FXJF: "A removal fsyncs the directory, so a
  crash cannot bring back a credential the helm has recorded as withdrawn."
- Decision: Recorded without asking, as clearly settled by R-4FXJF (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item").
- Completion criteria: Removing a credential file syncs the directory also when the file is already absent, with a test.
  Size gate: over about 100 lines of diff, block and bring the item back.
- Execution: planned in `plans/queue/removed-credentials-stay-removed.md`

## close-shortcut-ends-unseen-session-tab.md

- Outcome: `fix code`
- Assessment: Confirmed on main (`c755f4a1f`) by source inspection, not reproduced. The record of the last shown tab
  (`shown_choice` in `terminal/set.rs`) is never cleared when a session is parked, so on return the close shortcut can
  act on a tab not yet on screen. R-M0DN7: the close chord does nothing "when the tab it would close was drawn but is
  not yet on screen", because "closing one the user never saw can end its processes unasked".
- Decision: Recorded without asking, as clearly settled by R-M0DN7 (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item").
- Completion criteria: Parking a session's terminal set clears that record, so the close shortcut does nothing until the
  returning tab has been shown, with a test. Size gate: over about 100 lines of diff, block and bring the item back.
- Execution: planned in `plans/queue/always-ask-before-hidden-loss.md`

## trailing-permission-switch-held-press-flips.md

- Outcome: `fix code`
- Assessment: Confirmed on main (`c755f4a1f`) by source inspection, not reproduced. `presented_switch`
  (`settings/configured.rs`) reads the value to send at mouse release, so a press begun while the switch showed on can
  turn it back on after it went off by itself.
- Decision: Not asked again. The maintainer agreed on 2026-12-23 with the council's decision on this case
  (`product-council/decisions/2026-12-23-switch-changes-while-pressed.md`): if the switch changed by itself in the
  middle of the click, Farhelm ignores the click, for every switch in Settings that saves immediately.
- Completion criteria: The shared switch helper ignores a mouse click when the shown value changed since the press
  began; keyboard and screen reader activation still work; a test covers it; the doc comment describing the old behavior
  is corrected. If it needs more than that one shared place, bring the item back.
- Execution: planned in `plans/queue/questions-need-a-fresh-click.md`

## trailing-closed-run-discards-later-in-flight-prompts.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on main (`c755f4a1f`) by source inspection. When a direct agent exits with several prompts
  unread, the app keeps the text of none of them. The count is already shown (#6074); lost attachments are not counted.
- Decision: Not asked again. On 2026-12-23 the maintainer reviewed the council's decision on this case
  (`product-council/decisions/2026-12-23-unsent-messages-when-agent-exits.md`): "Yes to getting the messages back. No to
  the limit because of the reasons we just discussed." The text is kept by the supervisor on the host, not in the open
  view, so it survives switching sessions and closing the app.
- Completion criteria: After an agent exits and restarts, Up recalls the full text of every prompt it never read, also
  after switching sessions or closing the app. Farhelm says how many it never read and whether attachments need adding
  again, and resends nothing by itself. Update R-A70GF and R-ACCKR. The `TODO.md` entry under "Plan follow-ups" about
  the host keeping undelivered prompts is the same work: schedule them as one plan and remove both.
- Execution: planned in `plans/queue/keep-typed-messages.md`

## double-click-launch-answers-its-warning.md

- Outcome: `fix spec+code`
- Assessment: You double-click Launch. A warning opens (this creates a paid sandbox, or starts an agent that acts
  without asking) with its confirm button where Launch was, and the second click accepts it unread. Confirmed for the
  sandbox warning, likely for the other. Plausible in normal use. The overlap is worked out from the layout, not
  measured. Checked on main (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 21 findings: "When a click or key lands on something other than what you aimed at,
  should Farhelm ignore it?" The maintainer chose "Ignore stray input everywhere" on 2026-12-24: Fix all 21 with a
  handful of small shared guards: a press counts only for what it began on, the second half of a double-click never
  answers a question, a menu closes if its items change, and a held key counts only where it was first pressed. About 12
  small changes, roughly 1,300 lines with tests. On the council's opinion they wrote: "As a principle, it is clearly
  correct. The only reason we would not fix something like this is if the consequences are tiny and it's a ton of
  complexity to actually make it completely correct." Rules to change: R-45WFZ.
- Completion criteria: The second click of a double-click never answers a question; about 65 lines, shared with the next
  two. Covered by a test. The rule states the behavior. If this turns out to need a lot of complexity for a tiny
  consequence, block and bring it back.
- Execution: planned in `plans/queue/questions-need-a-fresh-click.md`

## double-click-delete-session-deletes-sandbox.md

- Outcome: `fix spec+code`
- Assessment: You double-click to confirm deleting one session. Its sandbox has just disconnected, so a bigger question
  opens in the same place: delete the whole sandbox. The second click accepts it, and every session and unpushed change
  there is lost. Confirmed that nothing prevents it. Needs a disconnect while the question is open. Timing not measured.
  Checked on main (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 21 findings: "When a click or key lands on something other than what you aimed at,
  should Farhelm ignore it?" The maintainer chose "Ignore stray input everywhere" on 2026-12-24: Fix all 21 with a
  handful of small shared guards: a press counts only for what it began on, the second half of a double-click never
  answers a question, a menu closes if its items change, and a held key counts only where it was first pressed. About 12
  small changes, roughly 1,300 lines with tests. On the council's opinion they wrote: "As a principle, it is clearly
  correct. The only reason we would not fix something like this is if the consequences are tiny and it's a ton of
  complexity to actually make it completely correct." Rules to change: R-45WFZ.
- Completion criteria: The same double-click guard. Covered by a test. The rule states the behavior. If this turns out
  to need a lot of complexity for a tiny consequence, block and bring it back. Related fix: see
  `double-click-launch-answers-its-warning.md` (here or in the archive).
- Execution: planned in `plans/queue/questions-need-a-fresh-click.md`

## second-close-click-ends-next-tab.md

- Outcome: `fix spec+code`
- Assessment: With confirmations turned off, the first click closes a terminal tab, the next tab slides under the
  pointer, and the second click ends that one too. Confirmed. Needs confirmations off and a fast close, which wasn't
  timed. Checked on main (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 21 findings: "When a click or key lands on something other than what you aimed at,
  should Farhelm ignore it?" The maintainer chose "Ignore stray input everywhere" on 2026-12-24: Fix all 21 with a
  handful of small shared guards: a press counts only for what it began on, the second half of a double-click never
  answers a question, a menu closes if its items change, and a held key counts only where it was first pressed. About 12
  small changes, roughly 1,300 lines with tests. On the council's opinion they wrote: "As a principle, it is clearly
  correct. The only reason we would not fix something like this is if the consequences are tiny and it's a ton of
  complexity to actually make it completely correct." Rules to change: R-Z8SP5.
- Completion criteria: The same guard on the close button; slower deliberate clicks still close tab after tab. Covered
  by a test. The rule states the behavior. If this turns out to need a lot of complexity for a tiny consequence, block
  and bring it back. Related fix: see `double-click-launch-answers-its-warning.md` (here or in the archive).
- Execution: planned in `plans/queue/questions-need-a-fresh-click.md`

## held-enter-on-session-row-types-into-agent.md

- Outcome: `fix code`
- Assessment: You open a session from the sidebar with Enter and hold it slightly long. The repeats go to the agent's
  terminal, where they can send a half-written draft or accept a prompt. Confirmed. Plausible for keyboard users. How
  each agent reacts wasn't checked. Checked on main (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 21 findings: "When a click or key lands on something other than what you aimed at,
  should Farhelm ignore it?" The maintainer chose "Ignore stray input everywhere" on 2026-12-24: Fix all 21 with a
  handful of small shared guards: a press counts only for what it began on, the second half of a double-click never
  answers a question, a menu closes if its items change, and a held key counts only where it was first pressed. About 12
  small changes, roughly 1,300 lines with tests. On the council's opinion they wrote: "As a principle, it is clearly
  correct. The only reason we would not fix something like this is if the consequences are tiny and it's a ton of
  complexity to actually make it completely correct."
- Completion criteria: A held key counts only where it was first pressed; about 105 lines, shared with the next one.
  Covered by a test. If this turns out to need a lot of complexity for a tiny consequence, block and bring it back.
- Execution: planned in `plans/queue/held-keys-stay-put.md`

## held-enter-on-vanishing-control-types-into-agent.md

- Outcome: `fix spec+code`
- Assessment: The button disappears, focus returns to the terminal, and the held key's repeats go to the agent.
  Confirmed for the missing guard. In November you said Enter reaching the agent after answering an approval card was
  fine, held Enter included, so this would change that. Checked on main (`c755f4a1f`) by source inspection, not
  reproduced.
- Decision: One question settled 21 findings: "When a click or key lands on something other than what you aimed at,
  should Farhelm ignore it?" The maintainer chose "Ignore stray input everywhere" on 2026-12-24: Fix all 21 with a
  handful of small shared guards: a press counts only for what it began on, the second half of a double-click never
  answers a question, a menu closes if its items change, and a held key counts only where it was first pressed. About 12
  small changes, roughly 1,300 lines with tests. On the council's opinion they wrote: "As a principle, it is clearly
  correct. The only reason we would not fix something like this is if the consequences are tiny and it's a ton of
  complexity to actually make it completely correct." This supersedes the maintainer's 2026-11-18 decision for a held
  key's automatic repeats only: a new press still counts at once. Rules to change: R-S0XCJ.
- Completion criteria: The same held-key guard. It ignores only the held key's repeats; a new press still counts.
  Covered by a test. The rule states the behavior. If this turns out to need a lot of complexity for a tiny consequence,
  block and bring it back. Related fix: see `held-enter-on-session-row-types-into-agent.md` (here or in the archive).
- Execution: planned in `plans/queue/held-keys-stay-put.md`

## held-sequence-end-key-reaches-agent.md

- Outcome: `fix code`
- Assessment: You finish or cancel a quick-launch key sequence with Enter or Escape and hold it a little long. The
  repeats accept a prompt or interrupt the agent, or close New session and lose what you typed. Confirmed. Plausible.
  Your November decision covered this too, for Enter ending an empty sequence. Checked on main (`c755f4a1f`) by source
  inspection, not reproduced.
- Decision: One question settled 21 findings: "When a click or key lands on something other than what you aimed at,
  should Farhelm ignore it?" The maintainer chose "Ignore stray input everywhere" on 2026-12-24: Fix all 21 with a
  handful of small shared guards: a press counts only for what it began on, the second half of a double-click never
  answers a question, a menu closes if its items change, and a held key counts only where it was first pressed. About 12
  small changes, roughly 1,300 lines with tests. On the council's opinion they wrote: "As a principle, it is clearly
  correct. The only reason we would not fix something like this is if the consequences are tiny and it's a ton of
  complexity to actually make it completely correct." This supersedes the maintainer's 2026-11-18 decision for a held
  key's automatic repeats only: a new press still counts at once.
- Completion criteria: Use the existing held-key protection here too; about 65 lines. Covered by a test. If this turns
  out to need a lot of complexity for a tiny consequence, block and bring it back.
- Execution: planned in `plans/queue/held-keys-stay-put.md`

## second-enter-after-send-approves-request.md

- Outcome: `fix spec+code`
- Assessment: In Farhelm's chat view an agent asks permission. You type “no, use the other folder” and tap Enter twice.
  The first sends your message; the second approves the request. Confirmed. Plausible in normal use. The first answer is
  normally the one that allows, but the agent chooses the order. Checked on main (`c755f4a1f`) by source inspection, not
  reproduced.
- Decision: One question settled 21 findings: "When a click or key lands on something other than what you aimed at,
  should Farhelm ignore it?" The maintainer chose "Ignore stray input everywhere" on 2026-12-24: Fix all 21 with a
  handful of small shared guards: a press counts only for what it began on, the second half of a double-click never
  answers a question, a menu closes if its items change, and a held key counts only where it was first pressed. About 12
  small changes, roughly 1,300 lines with tests. On the council's opinion they wrote: "As a principle, it is clearly
  correct. The only reason we would not fix something like this is if the consequences are tiny and it's a ton of
  complexity to actually make it completely correct." Rules to change: R-N40W8.
- Completion criteria: Briefly pause answer keys whenever the message box empties; about 85 lines. Covered by a test.
  The rule states the behavior. If this turns out to need a lot of complexity for a tiny consequence, block and bring it
  back.
- Execution: planned in `plans/queue/held-keys-stay-put.md`

## screen-reader-press-hits-control-on-top.md

- Outcome: `fix code`
- Assessment: A screen reader user activates a button that is scrolled away or behind a dialog. Farhelm clicks that spot
  on the screen, which may be Allow, or a permanent delete. The misdirected press is confirmed. The specific harmful
  overlaps are unproven, and no screen reader was run. Checked on main (`c755f4a1f`) by source inspection, not
  reproduced.
- Decision: One question settled 21 findings: "When a click or key lands on something other than what you aimed at,
  should Farhelm ignore it?" The maintainer chose "Ignore stray input everywhere" on 2026-12-24: Fix all 21 with a
  handful of small shared guards: a press counts only for what it began on, the second half of a double-click never
  answers a question, a menu closes if its items change, and a held key counts only where it was first pressed. About 12
  small changes, roughly 1,300 lines with tests. On the council's opinion they wrote: "As a principle, it is clearly
  correct. The only reason we would not fix something like this is if the consequences are tiny and it's a ton of
  complexity to actually make it completely correct."
- Completion criteria: Press only if the chosen control is really on top; about 60–100 lines in our copy of the UI
  library. Covered by a test. If this turns out to need a lot of complexity for a tiny consequence, block and bring it
  back.
- Execution: planned in `plans/queue/card-presses-hit-their-target.md`

## replace-with-opens-other-sessions-launch.md

- Outcome: `fix spec+code`
- Assessment: A “Replace with…” on session A was refused and you moved on. Later you choose it on session B, and A's old
  form opens without naming A. Launching deletes A and leaves B. Confirmed. Ordinary steps, no timing needed, but it
  takes that earlier refusal. Checked on main (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 21 findings: "When a click or key lands on something other than what you aimed at,
  should Farhelm ignore it?" The maintainer chose "Ignore stray input everywhere" on 2026-12-24: Fix all 21 with a
  handful of small shared guards: a press counts only for what it began on, the second half of a double-click never
  answers a question, a menu closes if its items change, and a held key counts only where it was first pressed. About 12
  small changes, roughly 1,300 lines with tests. On the council's opinion they wrote: "As a principle, it is clearly
  correct. The only reason we would not fix something like this is if the consequences are tiny and it's a ton of
  complexity to actually make it completely correct." Rules to change: R-G2CDR.
- Completion criteria: Bring back a waiting form only for the same session and action; about 80–130 lines. Covered by a
  test. The rule states the behavior. If this turns out to need a lot of complexity for a tiny consequence, block and
  bring it back.
- Execution: planned in `plans/queue/menus-act-on-what-you-chose.md`

## trailing-reworded-question-held-press-confirms.md

- Outcome: `fix spec+code`
- Assessment: You press the button on “stop these sessions”. Before you let go, the question changes to say it also
  closes terminal tabs. Letting go agrees to the new version. Confirmed. Very unlikely. You agreed with the council on
  2026-12-23 that a settings switch in the same situation should ignore the click. Checked on main (`c755f4a1f`) by
  source inspection, not reproduced.
- Decision: One question settled 21 findings: "When a click or key lands on something other than what you aimed at,
  should Farhelm ignore it?" The maintainer chose "Ignore stray input everywhere" on 2026-12-24: Fix all 21 with a
  handful of small shared guards: a press counts only for what it began on, the second half of a double-click never
  answers a question, a menu closes if its items change, and a held key counts only where it was first pressed. About 12
  small changes, roughly 1,300 lines with tests. On the council's opinion they wrote: "As a principle, it is clearly
  correct. The only reason we would not fix something like this is if the consequences are tiny and it's a ton of
  complexity to actually make it completely correct." Rules to change: R-45WFZ.
- Completion criteria: Ignore the click if the wording changed since the press; about 75 lines. Covered by a test. The
  rule states the behavior. If this turns out to need a lot of complexity for a tiny consequence, block and bring it
  back.
- Execution: planned in `plans/queue/questions-need-a-fresh-click.md`

## row-menu-shift-puts-delete-under-stop-click.md

- Outcome: `fix spec+code`
- Assessment: You open a session's menu to press Stop. The agent finishes by itself, a menu line disappears, and Delete
  moves to where Stop was. An ended session is deleted without a question. Confirmed. Low but realistic. The overlap is
  calculated. The checkout goes to Trash, not away for good. Checked on main (`c755f4a1f`) by source inspection, not
  reproduced.
- Decision: One question settled 21 findings: "When a click or key lands on something other than what you aimed at,
  should Farhelm ignore it?" The maintainer chose "Ignore stray input everywhere" on 2026-12-24: Fix all 21 with a
  handful of small shared guards: a press counts only for what it began on, the second half of a double-click never
  answers a question, a menu closes if its items change, and a held key counts only where it was first pressed. About 12
  small changes, roughly 1,300 lines with tests. On the council's opinion they wrote: "As a principle, it is clearly
  correct. The only reason we would not fix something like this is if the consequences are tiny and it's a ton of
  complexity to actually make it completely correct." Rules to change: R-2805S.
- Completion criteria: Close the menu when its items change; about 95 lines, shared with the next one. Covered by a
  test. The rule states the behavior. If this turns out to need a lot of complexity for a tiny consequence, block and
  bring it back.
- Execution: planned in `plans/queue/menus-act-on-what-you-chose.md`

## group-menu-shift-puts-ungroup-under-move-down.md

- Outcome: `fix spec+code`
- Assessment: The group below disappears while you have a group's menu open, and Ungroup takes Move down's place. Your
  click dissolves the group. Confirmed. Very unlikely. Checked on main (`c755f4a1f`) by source inspection, not
  reproduced. Bucket: Looks like `other`: no session or file is lost.
- Decision: One question settled 21 findings: "When a click or key lands on something other than what you aimed at,
  should Farhelm ignore it?" The maintainer chose "Ignore stray input everywhere" on 2026-12-24: Fix all 21 with a
  handful of small shared guards: a press counts only for what it began on, the second half of a double-click never
  answers a question, a menu closes if its items change, and a held key counts only where it was first pressed. About 12
  small changes, roughly 1,300 lines with tests. On the council's opinion they wrote: "As a principle, it is clearly
  correct. The only reason we would not fix something like this is if the consequences are tiny and it's a ton of
  complexity to actually make it completely correct." Rules to change: R-2805S.
- Completion criteria: The same menu change; about 50 more lines. Covered by a test. The rule states the behavior. If
  this turns out to need a lot of complexity for a tiny consequence, block and bring it back. Related fix: see
  `row-menu-shift-puts-delete-under-stop-click.md` (here or in the archive).
- Execution: planned in `plans/queue/menus-act-on-what-you-chose.md`

## linux-card-answer-moves-focus-to-delete.md

- Outcome: `fix code`
- Assessment: A “Delete sandbox” question is open, safely starting on Cancel. An approval card appears and you click
  Deny. The keyboard silently moves to Delete, so your next Enter deletes the machine. Confirmed from source and layout
  arithmetic, not on a rendered window. Unlikely, but can't be undone. Checked on main (`c755f4a1f`) by source
  inspection, not reproduced.
- Decision: One question settled 21 findings: "When a click or key lands on something other than what you aimed at,
  should Farhelm ignore it?" The maintainer chose "Ignore stray input everywhere" on 2026-12-24: Fix all 21 with a
  handful of small shared guards: a press counts only for what it began on, the second half of a double-click never
  answers a question, a menu closes if its items change, and a held key counts only where it was first pressed. About 12
  small changes, roughly 1,300 lines with tests. On the council's opinion they wrote: "As a principle, it is clearly
  correct. The only reason we would not fix something like this is if the consequences are tiny and it's a ton of
  complexity to actually make it completely correct."
- Completion criteria: Clicking a card button leaves the keyboard where it was; about 45 lines. Covered by a test. If
  this turns out to need a lot of complexity for a tiny consequence, block and bring it back.
- Execution: planned in `plans/queue/card-presses-hit-their-target.md`

## enter-confirms-trash-delete-out-of-view.md

- Outcome: `fix code`
- Assessment: You ask to empty Trash, scroll up to read the question, and press Enter. The scrolled-away delete button
  still acts. Partly correct: needs a small window, and at the default size the button stays partly visible. Checked on
  main (`c755f4a1f`) by source inspection, not reproduced. Bucket: Doubtful: you had just asked for this deletion.
- Decision: One question settled 21 findings: "When a click or key lands on something other than what you aimed at,
  should Farhelm ignore it?" The maintainer chose "Ignore stray input everywhere" on 2026-12-24: Fix all 21 with a
  handful of small shared guards: a press counts only for what it began on, the second half of a double-click never
  answers a question, a menu closes if its items change, and a held key counts only where it was first pressed. About 12
  small changes, roughly 1,300 lines with tests. On the council's opinion they wrote: "As a principle, it is clearly
  correct. The only reason we would not fix something like this is if the consequences are tiny and it's a ton of
  complexity to actually make it completely correct."
- Completion criteria: Reuse the guard the sandbox question already has; about 70 lines. Covered by a test. If this
  turns out to need a lot of complexity for a tiny consequence, block and bring it back.
- Execution: planned in `plans/queue/questions-need-a-fresh-click.md`

## bulk-action-hits-session-just-unmarked.md

- Outcome: `fix code`
- Assessment: The window is frozen. You unmark a session and press Delete. When it catches up, the session you removed
  is deleted too. Confirmed in code. Very unlikely; shown for one Linux display system only. Checked on main
  (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 21 findings: "When a click or key lands on something other than what you aimed at,
  should Farhelm ignore it?" The maintainer chose "Ignore stray input everywhere" on 2026-12-24: Fix all 21 with a
  handful of small shared guards: a press counts only for what it began on, the second half of a double-click never
  answers a question, a menu closes if its items change, and a held key counts only where it was first pressed. About 12
  small changes, roughly 1,300 lines with tests. On the council's opinion they wrote: "As a principle, it is clearly
  correct. The only reason we would not fix something like this is if the consequences are tiny and it's a ton of
  complexity to actually make it completely correct."
- Completion criteria: Use the check other bulk actions already make; about 40–70 lines. Covered by a test. If this
  turns out to need a lot of complexity for a tiny consequence, block and bring it back.
- Execution: planned in `plans/queue/menus-act-on-what-you-chose.md`

## history-walk-blocks-permission-arrows.md

- Outcome: `fix code`
- Assessment: In the chat view you press Up onto an old message that was only a file, so the box looks empty. A
  permission request arrives. Down no longer moves between answers, and Enter sends the first one, usually Allow.
  Confirmed. Unlikely. The highlighted answer on screen is accurate. Checked on main (`c755f4a1f`) by source inspection,
  not reproduced. Bucket: `high` fits better.
- Decision: One question settled 21 findings: "When a click or key lands on something other than what you aimed at,
  should Farhelm ignore it?" The maintainer chose "Ignore stray input everywhere" on 2026-12-24: Fix all 21 with a
  handful of small shared guards: a press counts only for what it began on, the second half of a double-click never
  answers a question, a menu closes if its items change, and a held key counts only where it was first pressed. About 12
  small changes, roughly 1,300 lines with tests. On the council's opinion they wrote: "As a principle, it is clearly
  correct. The only reason we would not fix something like this is if the consequences are tiny and it's a ton of
  complexity to actually make it completely correct."
- Completion criteria: Leave file-only messages out of the Up history; about 45 lines. Covered by a test. If this turns
  out to need a lot of complexity for a tiny consequence, block and bring it back.
- Execution: planned in `plans/queue/chat-answers-match-the-screen.md`

## trailing-enter-clear-acts-on-unseen-reconnect.md

- Outcome: `fix spec+code`
- Assessment: The chat reconnects while /clear is highlighted. Enter, pressed just before the updated conversation
  appears, clears it and discards waiting messages. Confirmed; a window of about one frame. Clicking is already refused
  in this case. Checked on main (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 21 findings: "When a click or key lands on something other than what you aimed at,
  should Farhelm ignore it?" The maintainer chose "Ignore stray input everywhere" on 2026-12-24: Fix all 21 with a
  handful of small shared guards: a press counts only for what it began on, the second half of a double-click never
  answers a question, a menu closes if its items change, and a held key counts only where it was first pressed. About 12
  small changes, roughly 1,300 lines with tests. On the council's opinion they wrote: "As a principle, it is clearly
  correct. The only reason we would not fix something like this is if the consequences are tiny and it's a ton of
  complexity to actually make it completely correct." Rules to change: R-51AQN.
- Completion criteria: Run /clear only over a conversation that has been shown; about 105 lines, shared with the next
  one. Covered by a test. The rule states the behavior. If this turns out to need a lot of complexity for a tiny
  consequence, block and bring it back.
- Execution: planned in `plans/queue/chat-answers-match-the-screen.md`

## trailing-clear-click-admitted-under-reconnect-card.md

- Outcome: `fix spec+code`
- Assessment: The same loss, by a click at the moment the “reconnecting” cover goes away. Partly correct: today's rule
  is met as written. Very unlikely. Checked on main (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 21 findings: "When a click or key lands on something other than what you aimed at,
  should Farhelm ignore it?" The maintainer chose "Ignore stray input everywhere" on 2026-12-24: Fix all 21 with a
  handful of small shared guards: a press counts only for what it began on, the second half of a double-click never
  answers a question, a menu closes if its items change, and a held key counts only where it was first pressed. About 12
  small changes, roughly 1,300 lines with tests. On the council's opinion they wrote: "As a principle, it is clearly
  correct. The only reason we would not fix something like this is if the consequences are tiny and it's a ton of
  complexity to actually make it completely correct." Rules to change: R-51AQN.
- Completion criteria: The same /clear check. Covered by a test. The rule states the behavior. If this turns out to need
  a lot of complexity for a tiny consequence, block and bring it back. Related fix: see
  `trailing-enter-clear-acts-on-unseen-reconnect.md` (here or in the archive).
- Execution: planned in `plans/queue/chat-answers-match-the-screen.md`

## approval-buttons-shift-without-pause.md

- Outcome: `fix spec+code`
- Assessment: A notice above an approval card goes away, the card jumps up, and a click aimed at one button lands on
  another. Partly correct: the jump is real, but no layout was shown that puts Always allow under a click meant for
  Allow. Checked on main (`c755f4a1f`) by source inspection, not reproduced. Bucket: `other` as things stand.
- Decision: One question settled 21 findings: "When a click or key lands on something other than what you aimed at,
  should Farhelm ignore it?" The maintainer chose "Ignore stray input everywhere" on 2026-12-24: Fix all 21 with a
  handful of small shared guards: a press counts only for what it began on, the second half of a double-click never
  answers a question, a menu closes if its items change, and a held key counts only where it was first pressed. About 12
  small changes, roughly 1,300 lines with tests. On the council's opinion they wrote: "As a principle, it is clearly
  correct. The only reason we would not fix something like this is if the consequences are tiny and it's a ton of
  complexity to actually make it completely correct." Rules to change: R-6DGH0.
- Completion criteria: Restart the card's existing short pause when it moves; about 40–60 lines plus a test. Covered by
  a test. The rule states the behavior. If this turns out to need a lot of complexity for a tiny consequence, block and
  bring it back.
- Execution: planned in `plans/queue/card-presses-hit-their-target.md`

## trailing-session-switch-keeps-shell-tab-link-press.md

- Outcome: `fix code`
- Assessment: You hold the mouse on a link in a terminal tab, switch sessions with the keyboard and come back. Letting
  go still opens the link, or your clipboard is overwritten by an abandoned selection. Confirmed. Very unlikely. Checked
  on main (`c755f4a1f`) by source inspection, not reproduced. Bucket: Looks like `other`.
- Decision: One question settled 21 findings: "When a click or key lands on something other than what you aimed at,
  should Farhelm ignore it?" The maintainer chose "Ignore stray input everywhere" on 2026-12-24: Fix all 21 with a
  handful of small shared guards: a press counts only for what it began on, the second half of a double-click never
  answers a question, a menu closes if its items change, and a held key counts only where it was first pressed. About 12
  small changes, roughly 1,300 lines with tests. On the council's opinion they wrote: "As a principle, it is clearly
  correct. The only reason we would not fix something like this is if the consequences are tiny and it's a ton of
  complexity to actually make it completely correct."
- Completion criteria: Treat leaving the session like hiding the tab; about 65 lines. Covered by a test. If this turns
  out to need a lot of complexity for a tiny consequence, block and bring it back.
- Execution: planned in `plans/queue/menus-act-on-what-you-chose.md`

## stale-allow-approves-reused-request-id.md

- Outcome: `fix code`
- Assessment: Farhelm loses and regains its connection to an agent and misses a lot of output. A new permission request
  reuses the old one's number, so clicking Allow on the old one approves the new, unseen action. Confirmed that numbers
  repeat and late clicks are accepted. No agent was shown producing the whole sequence. Checked on main (`c755f4a1f`) by
  source inspection, not reproduced.
- Decision: One question settled 21 findings: "When a click or key lands on something other than what you aimed at,
  should Farhelm ignore it?" The maintainer chose "Ignore stray input everywhere" on 2026-12-24: Fix all 21 with a
  handful of small shared guards: a press counts only for what it began on, the second half of a double-click never
  answers a question, a menu closes if its items change, and a held key counts only where it was first pressed. About 12
  small changes, roughly 1,300 lines with tests. On the council's opinion they wrote: "As a principle, it is clearly
  correct. The only reason we would not fix something like this is if the consequences are tiny and it's a ton of
  complexity to actually make it completely correct."
- Completion criteria: Refuse input from before the reconnect and don't reuse numbers; about 60–100 lines. Covered by a
  test. If this turns out to need a lot of complexity for a tiny consequence, block and bring it back.
- Execution: planned in `plans/queue/chat-answers-match-the-screen.md`

## approval-text-box-hides-lines-unmarked.md

- Outcome: `fix spec+code`
- Assessment: An agent asks to start a session with a long message or command. The card shows at most six lines and
  looks complete. You allow text you never saw. Confirmed, and common: agent-written messages are often longer. That the
  cut looks like normal spacing is estimated. Checked on main (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 11 findings: "Must a question or approval show everything you're agreeing to, or say
  what it isn't showing?" The maintainer chose "Always show it or say so" on 2026-12-24: One rule for all 11: approvals
  mark hidden text (“N more lines”), and warnings name the full consequence. Host setup and the container check also say
  when your sessions may end at logout, and Farhelm offers to turn that off on a container host, but only if you choose
  it. Roughly 900 lines. On the council's opinion they wrote: "If you're getting an approval card, the whole point of it
  is to certify that what you're looking at is what you are agreeing with." Rules to change: R-NXJE0.
- Completion criteria: Say how much more there is; about 50–90 lines plus a test, shared with the next one. Covered by a
  test. The rule states the behavior.
- Execution: planned in `plans/queue/approvals-show-hidden-text.md`

## approval-card-hides-initial-prompt.md

- Outcome: `fix spec+code`
- Assessment: In a short window the card shows host, folder and commands, while the message the agent wants to send is
  below the fold with nothing to say it exists. Confirmed. Moderately likely. Heights are calculated. Checked on main
  (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 11 findings: "Must a question or approval show everything you're agreeing to, or say
  what it isn't showing?" The maintainer chose "Always show it or say so" on 2026-12-24: One rule for all 11: approvals
  mark hidden text (“N more lines”), and warnings name the full consequence. Host setup and the container check also say
  when your sessions may end at logout, and Farhelm offers to turn that off on a container host, but only if you choose
  it. Roughly 900 lines. On the council's opinion they wrote: "If you're getting an approval card, the whole point of it
  is to certify that what you're looking at is what you are agreeing with." Rules to change: R-2Q33Z.
- Completion criteria: The same marker, plus “sends a first message” in the heading. Covered by a test. The rule states
  the behavior. Related fix: see `approval-text-box-hides-lines-unmarked.md` (here or in the archive).
- Execution: planned in `plans/queue/approvals-show-hidden-text.md`

## long-title-hides-sandbox-delete-warning.md

- Outcome: `fix code`
- Assessment: You delete a session in a sandbox. Its long title squeezes the warning until the words saying the whole
  sandbox goes are scrolled out of view. Confirmed; heights are calculated. Agents can set titles. Checked on main
  (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 11 findings: "Must a question or approval show everything you're agreeing to, or say
  what it isn't showing?" The maintainer chose "Always show it or say so" on 2026-12-24: One rule for all 11: approvals
  mark hidden text (“N more lines”), and warnings name the full consequence. Host setup and the container check also say
  when your sessions may end at logout, and Farhelm offers to turn that off on a container host, but only if you choose
  it. Roughly 900 lines. On the council's opinion they wrote: "If you're getting an approval card, the whole point of it
  is to certify that what you're looking at is what you are agreeing with."
- Completion criteria: Never shrink Farhelm's own warning; about 20–40 lines. Covered by a test.
- Execution: planned in `plans/queue/warnings-name-the-loss.md`

## trailing-permission-option-off-window-counts-shown.md

- Outcome: `fix spec+code`
- Assessment: With a wide sidebar in a small window, a permission request's answers can be off-screen, yet y, n or Enter
  still answers it. Confirmed. Unlikely: needs a very wide sidebar. Checked on main (`c755f4a1f`) by source inspection,
  not reproduced.
- Decision: One question settled 11 findings: "Must a question or approval show everything you're agreeing to, or say
  what it isn't showing?" The maintainer chose "Always show it or say so" on 2026-12-24: One rule for all 11: approvals
  mark hidden text (“N more lines”), and warnings name the full consequence. Host setup and the container check also say
  when your sessions may end at logout, and Farhelm offers to turn that off on a container host, but only if you choose
  it. Roughly 900 lines. On the council's opinion they wrote: "If you're getting an approval card, the whole point of it
  is to certify that what you're looking at is what you are agreeing with." Rules to change: R-K1HWE.
- Completion criteria: Require the answer to be inside the window, and scroll it into view; about 40–60 lines. Covered
  by a test. The rule states the behavior.
- Execution: planned in `plans/queue/chat-answers-match-the-screen.md`

## invisible-characters-unescaped-in-approvals.md

- Outcome: `fix spec+code`
- Assessment: Approval cards promise to show hidden characters, but some still draw as nothing, so an agent's folder or
  command can differ from what you read. Confirmed. Needs a misbehaving agent. The omission was deliberate, to keep
  emoji intact. Checked on main (`c755f4a1f`) by source inspection, not reproduced. Bucket: Borderline: that agent
  already runs on the host.
- Decision: One question settled 11 findings: "Must a question or approval show everything you're agreeing to, or say
  what it isn't showing?" The maintainer chose "Always show it or say so" on 2026-12-24: One rule for all 11: approvals
  mark hidden text (“N more lines”), and warnings name the full consequence. Host setup and the container check also say
  when your sessions may end at logout, and Farhelm offers to turn that off on a container host, but only if you choose
  it. Roughly 900 lines. On the council's opinion they wrote: "If you're getting an approval card, the whole point of it
  is to certify that what you're looking at is what you are agreeing with." Rules to change: R-07RYQ.
- Completion criteria: Reveal them except inside real emoji; about 50–80 lines. Covered by a test. The rule states the
  behavior.
- Execution: planned in `plans/queue/approvals-show-hidden-text.md`

## approval-hides-right-to-left-prompt.md

- Outcome: `fix code`
- Assessment: An approval's Hebrew or Arabic text shows about one character per line; the rest can't be reached.
  Confirmed from source for Linux, where no app is released yet. macOS wasn't checked. Checked on main (`c755f4a1f`) by
  source inspection, not reproduced.
- Decision: One question settled 11 findings: "Must a question or approval show everything you're agreeing to, or say
  what it isn't showing?" The maintainer chose "Always show it or say so" on 2026-12-24: One rule for all 11: approvals
  mark hidden text (“N more lines”), and warnings name the full consequence. Host setup and the container check also say
  when your sessions may end at logout, and Farhelm offers to turn that off on a container host, but only if you choose
  it. Roughly 900 lines. On the council's opinion they wrote: "If you're getting an approval card, the whole point of it
  is to certify that what you're looking at is what you are agreeing with."
- Completion criteria: Make the text visible now (about 20 lines, needs a rendering check); proper right-to-left
  wrapping before a Linux release. Covered by a test.
- Execution: planned in `plans/queue/approvals-show-hidden-text.md`

## import-question-omits-trust-and-commands.md

- Outcome: `fix spec+code`
- Assessment: An imported configuration can turn on folder trust, let agents act without asking, and add commands that
  run in new checkouts. The question doesn't say so. Confirmed. Harmless for your own export; matters for someone else's
  file. Checked on main (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 11 findings: "Must a question or approval show everything you're agreeing to, or say
  what it isn't showing?" The maintainer chose "Always show it or say so" on 2026-12-24: One rule for all 11: approvals
  mark hidden text (“N more lines”), and warnings name the full consequence. Host setup and the container check also say
  when your sessions may end at logout, and Farhelm offers to turn that off on a container host, but only if you choose
  it. Roughly 900 lines. On the council's opinion they wrote: "If you're getting an approval card, the whole point of it
  is to certify that what you're looking at is what you are agreeing with." Rules to change: R-D49ES.
- Completion criteria: One fixed sentence saying so; about 15–25 lines. Covered by a test. The rule states the behavior.
- Execution: planned in `plans/queue/warnings-name-the-loss.md`

## environment-delete-discards-checkout.md

- Outcome: `fix spec+code`
- Assessment: On an ordinary host a deleted checkout goes to Trash. In a sandbox or container it is erased. The question
  says the checkout is deleted, but not that Trash is skipped. Partly correct: deliberate and described elsewhere in the
  app, just not in the question. Checked on main (`c755f4a1f`) by source inspection, not reproduced. Bucket: Looks like
  `other`.
- Decision: One question settled 11 findings: "Must a question or approval show everything you're agreeing to, or say
  what it isn't showing?" The maintainer chose "Always show it or say so" on 2026-12-24: One rule for all 11: approvals
  mark hidden text (“N more lines”), and warnings name the full consequence. Host setup and the container check also say
  when your sessions may end at logout, and Farhelm offers to turn that off on a container host, but only if you choose
  it. Roughly 900 lines. On the council's opinion they wrote: "If you're getting an approval card, the whole point of it
  is to certify that what you're looking at is what you are agreeing with." Rules to change: R-CGF1W and R-3GKXF.
- Completion criteria: Add “permanently, not to Trash”; about 15–25 lines. Covered by a test. The rule states the
  behavior.
- Execution: planned in `plans/queue/warnings-name-the-loss.md`

## offline-uninstall-ends-surviving-sessions.md

- Outcome: `fix spec+code`
- Assessment: Farhelm's service on a host is gone but agents there still run. Uninstall can't check for them and ends
  them without a warning. Confirmed for the missing check and warning. Unlikely. Checked on main (`c755f4a1f`) by source
  inspection, not reproduced.
- Decision: One question settled 11 findings: "Must a question or approval show everything you're agreeing to, or say
  what it isn't showing?" The maintainer chose "Always show it or say so" on 2026-12-24: One rule for all 11: approvals
  mark hidden text (“N more lines”), and warnings name the full consequence. Host setup and the container check also say
  when your sessions may end at logout, and Farhelm offers to turn that off on a container host, but only if you choose
  it. Roughly 900 lines. On the council's opinion they wrote: "If you're getting an approval card, the whole point of it
  is to certify that what you're looking at is what you are agreeing with." Rules to change: R-C8FF5.
- Completion criteria: Say that sessions couldn't be checked and any still running will end; about 50–80 lines. Covered
  by a test. The rule states the behavior.
- Execution: planned in `plans/queue/warnings-name-the-loss.md`

## refused-linger-setup-hides-session-loss.md

- Outcome: `fix spec+code`
- Assessment: Some Linux hosts stop your programs when your last login ends. Setup says only that Farhelm “starts at
  login, not at boot”, so closing the app can end every agent there. Partly correct: the missing warning is confirmed,
  the loss follows from standard Linux behavior but wasn't observed. Checked on main (`c755f4a1f`) by source inspection,
  not reproduced.
- Decision: One question settled 11 findings: "Must a question or approval show everything you're agreeing to, or say
  what it isn't showing?" The maintainer chose "Always show it or say so" on 2026-12-24: One rule for all 11: approvals
  mark hidden text (“N more lines”), and warnings name the full consequence. Host setup and the container check also say
  when your sessions may end at logout, and Farhelm offers to turn that off on a container host, but only if you choose
  it. Roughly 900 lines. On the council's opinion they wrote: "If you're getting an approval card, the whole point of it
  is to certify that what you're looking at is what you are agreeing with." Rules to change: R-X1JQC and R-QS055.
- Completion criteria: Say it, with the administrator's command; about 40–70 lines. Covered by a test. The rule states
  the behavior.
- Execution: planned in `plans/queue/warn-sessions-end-at-logout.md`

## container-host-without-lingering-loses-sessions.md

- Outcome: `fix spec+code`
- Assessment: Farhelm calls a host fit for containers although its containers stop when your last login ends. Partly
  correct, with the same unobserved step. Checked on main (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 11 findings: "Must a question or approval show everything you're agreeing to, or say
  what it isn't showing?" The maintainer chose "Always show it or say so" on 2026-12-24: One rule for all 11: approvals
  mark hidden text (“N more lines”), and warnings name the full consequence. Host setup and the container check also say
  when your sessions may end at logout, and Farhelm offers to turn that off on a container host, but only if you choose
  it. Roughly 900 lines. On the council's opinion they wrote: "If you're getting an approval card, the whole point of it
  is to certify that what you're looking at is what you are agreeing with." Rules to change: R-8A4M7.
- Completion criteria: Warn, and offer a button that keeps sessions running after logout. The check itself changes
  nothing, since it runs whenever you open New session; about 100–150 lines or a little more. Covered by a test. The
  rule states the behavior. Related fix: see `refused-linger-setup-hides-session-loss.md` (here or in the archive).
- Execution: planned in `plans/queue/warn-sessions-end-at-logout.md`

## trailing-bulk-replace-skipped-confirm-closes-tabs.md

- Outcome: `fix spec+code`
- Assessment: You mark several finished sessions and press Restart/Replace. Those that can't resume are replaced, and a
  dev server or build in their terminal tabs is killed. Confirmed. Plausible with the setting on. The setting's help
  does name Replace. Checked on main (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 4 findings: "With confirmations turned off, should Farhelm still ask before the most
  damaging actions?" The maintainer chose "Ask in all four" on 2026-12-24: Replace asks when tabs are open, as Delete
  does. Cmd+W asks once right after a tab vanishes. Deleting a credential asks, like deleting a recipe does. Roughly 350
  lines. On the council's opinion they wrote: "as long as the circumstances under which we still require confirmation
  are sufficiently rare, justified, not unreasonable, and not annoying, exceptions are acceptable." Rules to change:
  R-HEN3Y, R-CR7XB, R-0CP42 and R-3VXG8.
- Completion criteria: Replace with open tabs always asks; about 100–150 lines, shared with the next one. Covered by a
  test. The rule states the behavior. The added question must stay rare: ask only in the case described.
- Execution: planned in `plans/queue/always-ask-before-hidden-loss.md`

## card-replace-ends-hidden-shell-tabs.md

- Outcome: `fix spec+code`
- Assessment: A session's agent is gone but a shell tab still runs. The recovery card hides the tabs and doesn't mention
  them; Replace kills them. Confirmed. A rule says a skipped question covers only what the screen showed. Checked on
  main (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 4 findings: "With confirmations turned off, should Farhelm still ask before the most
  damaging actions?" The maintainer chose "Ask in all four" on 2026-12-24: Replace asks when tabs are open, as Delete
  does. Cmd+W asks once right after a tab vanishes. Deleting a credential asks, like deleting a recipe does. Roughly 350
  lines. On the council's opinion they wrote: "as long as the circumstances under which we still require confirmation
  are sufficiently rare, justified, not unreasonable, and not annoying, exceptions are acceptable." Rules to change:
  R-CR7XB.
- Completion criteria: The same change. Covered by a test. The rule states the behavior. The added question must stay
  rare: ask only in the case described. Related fix: see `trailing-bulk-replace-skipped-confirm-closes-tabs.md` (here or
  in the archive).
- Execution: planned in `plans/queue/always-ask-before-hidden-loss.md`

## cmd-w-after-tab-exit-deletes-session.md

- Outcome: `fix spec+code`
- Assessment: On a Mac you type exit in your last shell tab, then press Cmd+W out of habit. The tab is already gone, so
  Cmd+W deletes the whole session and ends its running agent. Confirmed. A plausible habit. Checked on main
  (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 4 findings: "With confirmations turned off, should Farhelm still ask before the most
  damaging actions?" The maintainer chose "Ask in all four" on 2026-12-24: Replace asks when tabs are open, as Delete
  does. Cmd+W asks once right after a tab vanishes. Deleting a credential asks, like deleting a recipe does. Roughly 350
  lines. On the council's opinion they wrote: "as long as the circumstances under which we still require confirmation
  are sufficiently rare, justified, not unreasonable, and not annoying, exceptions are acceptable." Rules to change:
  R-PAD9D or R-X3S14.
- Completion criteria: The next Cmd+W after a shown tab vanishes asks first; about 95 lines. Covered by a test. The rule
  states the behavior. The added question must stay rare: ask only in the case described.
- Execution: planned in `plans/queue/always-ask-before-hidden-loss.md`

## credential-delete-asks-nothing.md

- Outcome: `fix spec+code`
- Assessment: In Settings, Delete sits beside Cancel and Save. One wrong click erases a saved token, which Farhelm never
  shows again. This happens whatever the setting. Confirmed. Only unused credentials can be deleted, and most tokens can
  be reissued. Checked on main (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 4 findings: "With confirmations turned off, should Farhelm still ask before the most
  damaging actions?" The maintainer chose "Ask in all four" on 2026-12-24: Replace asks when tabs are open, as Delete
  does. Cmd+W asks once right after a tab vanishes. Deleting a credential asks, like deleting a recipe does. Roughly 350
  lines. On the council's opinion they wrote: "as long as the circumstances under which we still require confirmation
  are sufficiently rare, justified, not unreasonable, and not annoying, exceptions are acceptable." Rules to change:
  R-RW2E7.
- Completion criteria: Ask in place, starting on Cancel; about 100–150 lines. Covered by a test. The rule states the
  behavior. The added question must stay rare: ask only in the case described.
- Execution: planned in `plans/queue/always-ask-before-hidden-loss.md`

## lost-microphone-discards-dictation.md

- Outcome: `fix spec+code`
- Assessment: Your wireless microphone dies after minutes of dictation. Everything recorded on it is discarded, although
  it is still intact in the app. Confirmed. Plausible: batteries and Bluetooth. Checked on main (`c755f4a1f`) by source
  inspection, not reproduced.
- Decision: One question settled 4 findings: "What should happen to dictated speech when something interrupts it?" The
  maintainer chose "Keep it, even if you switch away or quit" on 2026-12-24: Only Escape, Cancel or Discard throws
  speech away. Switching sessions while talking stops the microphone but keeps what you said. The recording is saved
  privately on your computer until it's delivered, so quitting or a crash doesn't lose it. More than 600 lines, not
  estimated further; it would go through a plan. Rules to change: R-PPJJJ and R-2P4J5.
- Completion criteria: Keep what was recorded and offer Send; about 120–180 lines. Covered by a test. The rule states
  the behavior.
- Execution: planned in `plans/queue/keep-dictated-speech.md`

## dictation-lost-when-agent-exits.md

- Outcome: `fix spec+code`
- Assessment: The agent crashes, or the session is deleted elsewhere, while you dictate. The recording vanishes with no
  message. Confirmed for an exit; one related route is unproven. Checked on main (`c755f4a1f`) by source inspection, not
  reproduced.
- Decision: One question settled 4 findings: "What should happen to dictated speech when something interrupts it?" The
  maintainer chose "Keep it, even if you switch away or quit" on 2026-12-24: Only Escape, Cancel or Discard throws
  speech away. Switching sessions while talking stops the microphone but keeps what you said. The recording is saved
  privately on your computer until it's delivered, so quitting or a crash doesn't lose it. More than 600 lines, not
  estimated further; it would go through a plan. Rules to change: R-2P4J5.
- Completion criteria: Stop the microphone but keep the speech, to send after a restart. Covered by a test. The rule
  states the behavior.
- Execution: planned in `plans/queue/keep-dictated-speech.md`

## sent-dictation-lost-on-quick-switch.md

- Outcome: `fix spec+code`
- Assessment: You press Send and immediately open another session. If the microphone hasn't finished closing, the whole
  prompt vanishes silently. Confirmed. A common habit, but a short window that wasn't measured. Checked on main
  (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 4 findings: "What should happen to dictated speech when something interrupts it?" The
  maintainer chose "Keep it, even if you switch away or quit" on 2026-12-24: Only Escape, Cancel or Discard throws
  speech away. Switching sessions while talking stops the microphone but keeps what you said. The recording is saved
  privately on your computer until it's delivered, so quitting or a crash doesn't lose it. More than 600 lines, not
  estimated further; it would go through a plan. Rules to change: R-2P4J5.
- Completion criteria: A sent recording no longer depends on the view it came from. Covered by a test. The rule states
  the behavior.
- Execution: planned in `plans/queue/keep-dictated-speech.md`

## failed-voice-upload-loses-recording.md

- Outcome: `fix spec+code`
- Assessment: The upload fails, or you switch sessions during it. Farhelm names a recording file you have no copy of and
  offers no retry. Confirmed. Plausible with a long recording on a slow link. Checked on main (`c755f4a1f`) by source
  inspection, not reproduced.
- Decision: One question settled 4 findings: "What should happen to dictated speech when something interrupts it?" The
  maintainer chose "Keep it, even if you switch away or quit" on 2026-12-24: Only Escape, Cancel or Discard throws
  speech away. Switching sessions while talking stops the microphone but keeps what you said. The recording is saved
  privately on your computer until it's delivered, so quitting or a crash doesn't lose it. More than 600 lines, not
  estimated further; it would go through a plan. Rules to change: R-MC1DX, and R-DYVZK if needed.
- Completion criteria: Keep the recording until the host has it, with Retry and Discard. Covered by a test. The rule
  states the behavior.
- Execution: planned in `plans/queue/keep-dictated-speech.md`

## set-aside-draft-lost-on-session-switch.md

- Outcome: `fix spec+code`
- Assessment: You are writing a long message, press Up to reuse an older one and send that. Your draft is still there
  under Up, until you open another session and come back. Confirmed. The likeliest of the eight: only ordinary keys.
  Checked on main (`c755f4a1f`) by source inspection, not reproduced. Bucket: Between `highest` and `high`.
- Decision: One question settled 8 findings: "In Farhelm's chat view, should typed messages and past conversations
  survive restarts and reconnects?" The maintainer chose "Nothing typed or shown is lost silently" on 2026-12-24: Every
  message whose fate is unclear can be recalled with Up and is counted in the notice. Your unfinished draft survives
  switching sessions. A failed restart keeps the old conversation. Roughly 900 lines, best planned with the work you
  approved on 2026-12-23. On the council's opinion they wrote: "rare circumstances that are very high complexity burden
  to actually fix and that don't matter too much would be acceptable as exceptions." Not chosen: keeping unfinished
  drafts after the app closes, which the council also suggested. Rules to change: R-F8PMQ.
- Completion criteria: Keep this history per session while the app runs; about 100–180 lines. Covered by a test. The
  rule states the behavior. If this turns out to need a lot of complexity for something rare that matters little, block
  and bring it back.
- Execution: planned in `plans/queue/keep-typed-messages.md`

## trailing-bind-run-clears-retracting-on-replacement.md

- Outcome: `fix spec+code`
- Assessment: You press Escape to take back a waiting message and the agent restarts at that moment. The message is
  nowhere: not in the queue, the box, or the history. Confirmed. Unlikely. Checked on main (`c755f4a1f`) by source
  inspection, not reproduced.
- Decision: One question settled 8 findings: "In Farhelm's chat view, should typed messages and past conversations
  survive restarts and reconnects?" The maintainer chose "Nothing typed or shown is lost silently" on 2026-12-24: Every
  message whose fate is unclear can be recalled with Up and is counted in the notice. Your unfinished draft survives
  switching sessions. A failed restart keeps the old conversation. Roughly 900 lines, best planned with the work you
  approved on 2026-12-23. On the council's opinion they wrote: "rare circumstances that are very high complexity burden
  to actually fix and that don't matter too much would be acceptable as exceptions." Not chosen: keeping unfinished
  drafts after the app closes, which the council also suggested. Rules to change: R-A70GF.
- Completion criteria: Put it in the history and mention it; about 40–70 lines. Covered by a test. The rule states the
  behavior. If this turns out to need a lot of complexity for something rare that matters little, block and bring it
  back.
- Execution: planned in `plans/queue/keep-typed-messages.md`

## trailing-multiple-before-clear-in-flight-dropped.md

- Outcome: `fix spec+code`
- Assessment: You send messages, run /clear, and the connection drops. Farhelm names only the first, and Up brings back
  none. Confirmed. Unlikely, more so on a fast link. Checked on main (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 8 findings: "In Farhelm's chat view, should typed messages and past conversations
  survive restarts and reconnects?" The maintainer chose "Nothing typed or shown is lost silently" on 2026-12-24: Every
  message whose fate is unclear can be recalled with Up and is counted in the notice. Your unfinished draft survives
  switching sessions. A failed restart keeps the old conversation. Roughly 900 lines, best planned with the work you
  approved on 2026-12-23. On the council's opinion they wrote: "rare circumstances that are very high complexity burden
  to actually fix and that don't matter too much would be acceptable as exceptions." Not chosen: keeping unfinished
  drafts after the app closes, which the council also suggested. Rules to change: R-A70GF.
- Completion criteria: Keep and count every one; about 60–100 lines, done with the previous one. Covered by a test. The
  rule states the behavior. If this turns out to need a lot of complexity for something rare that matters little, block
  and bring it back. Related fix: see `trailing-bind-run-clears-retracting-on-replacement.md` (here or in the archive).
- Execution: planned in `plans/queue/keep-typed-messages.md`

## restart-unwritten-prompt-unnamed.md

- Outcome: `fix spec+code`
- Assessment: You send a message to a stuck agent, then restart it. The conversation shows the message as sent, but no
  agent got it and nothing says so. Confirmed. Low to moderate. The text usually stays readable. Checked on main
  (`c755f4a1f`) by source inspection, not reproduced. Bucket: `high` fits better.
- Decision: One question settled 8 findings: "In Farhelm's chat view, should typed messages and past conversations
  survive restarts and reconnects?" The maintainer chose "Nothing typed or shown is lost silently" on 2026-12-24: Every
  message whose fate is unclear can be recalled with Up and is counted in the notice. Your unfinished draft survives
  switching sessions. A failed restart keeps the old conversation. Roughly 900 lines, best planned with the work you
  approved on 2026-12-23. On the council's opinion they wrote: "rare circumstances that are very high complexity burden
  to actually fix and that don't matter too much would be acceptable as exceptions." Not chosen: keeping unfinished
  drafts after the app closes, which the council also suggested. Rules to change: R-ACCKR.
- Completion criteria: Warn that it may not have been delivered; about 100–160 lines. Covered by a test. The rule states
  the behavior. If this turns out to need a lot of complexity for something rare that matters little, block and bring it
  back.
- Execution: planned in `plans/queue/keep-typed-messages.md`

## trailing-reattach-snapshot-before-old-link-removed.md

- Outcome: `fix code`
- Assessment: Farhelm reconnects just as you send or take back a message. A sent one can come back as unsent and also
  run; a taken-back one can vanish. Confirmed order of events. Very unlikely. Checked on main (`c755f4a1f`) by source
  inspection, not reproduced.
- Decision: One question settled 8 findings: "In Farhelm's chat view, should typed messages and past conversations
  survive restarts and reconnects?" The maintainer chose "Nothing typed or shown is lost silently" on 2026-12-24: Every
  message whose fate is unclear can be recalled with Up and is counted in the notice. Your unfinished draft survives
  switching sessions. A failed restart keeps the old conversation. Roughly 900 lines, best planned with the work you
  approved on 2026-12-23. On the council's opinion they wrote: "rare circumstances that are very high complexity burden
  to actually fix and that don't matter too much would be acceptable as exceptions." Not chosen: keeping unfinished
  drafts after the app closes, which the council also suggested.
- Completion criteria: Close the old connection before taking stock; about 40–80 lines. Covered by a test. If this turns
  out to need a lot of complexity for something rare that matters little, block and bring it back.
- Execution: planned in `plans/queue/keep-typed-messages.md`

## trailing-ambiguous-restart-loses-transcript.md

- Outcome: `fix spec+code`
- Assessment: A restart fails and Farhelm can't confirm it cleaned up. The history disappears, and the next restart
  deletes Farhelm's copy and any waiting messages without a word. Confirmed. Rare: two failures at once. The agent keeps
  its own record. Checked on main (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 8 findings: "In Farhelm's chat view, should typed messages and past conversations
  survive restarts and reconnects?" The maintainer chose "Nothing typed or shown is lost silently" on 2026-12-24: Every
  message whose fate is unclear can be recalled with Up and is counted in the notice. Your unfinished draft survives
  switching sessions. A failed restart keeps the old conversation. Roughly 900 lines, best planned with the work you
  approved on 2026-12-23. On the council's opinion they wrote: "rare circumstances that are very high complexity burden
  to actually fix and that don't matter too much would be acceptable as exceptions." Not chosen: keeping unfinished
  drafts after the app closes, which the council also suggested. Rules to change: R-BQ832.
- Completion criteria: Read the old conversation before ending its host; about 150–250 lines, shared with the next one.
  Covered by a test. The rule states the behavior. If this turns out to need a lot of complexity for something rare that
  matters little, block and bring it back.
- Execution: planned in `plans/queue/failed-restart-keeps-conversation.md`

## refused-restart-undo-wedges-session.md

- Outcome: `fix spec+code`
- Assessment: A restart fails and Farhelm also can't save. The session refuses to open, stop or restart until Farhelm
  restarts on that host, and the old conversation is then lost. Confirmed. Very unlikely. A rule about failing disks
  accepts much of this, not clearly all. Checked on main (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 8 findings: "In Farhelm's chat view, should typed messages and past conversations
  survive restarts and reconnects?" The maintainer chose "Nothing typed or shown is lost silently" on 2026-12-24: Every
  message whose fate is unclear can be recalled with Up and is counted in the notice. Your unfinished draft survives
  switching sessions. A failed restart keeps the old conversation. Roughly 900 lines, best planned with the work you
  approved on 2026-12-23. On the council's opinion they wrote: "rare circumstances that are very high complexity burden
  to actually fix and that don't matter too much would be acceptable as exceptions." Not chosen: keeping unfinished
  drafts after the app closes, which the council also suggested. Rules to change: R-DCCV6.
- Completion criteria: After a failed restart that also can't be saved, the session can still be opened, stopped and
  restarted, and keeps its old conversation. Covered by a test. The rule states the behavior. If this turns out to need
  a lot of complexity for something rare that matters little, block and bring it back. Related fix: see
  `trailing-ambiguous-restart-loses-transcript.md` (here or in the archive).
- Execution: planned in `plans/queue/failed-restart-keeps-conversation.md`

## trailing-bulk-replace-loses-unpublished-conversation.md

- Outcome: `fix code`
- Assessment: You mark ended sessions and press Restart/Replace. One had a conversation Farhelm hadn't saved yet, so it
  is started over instead of resumed. Confirmed. Unlikely. The agent's own files aren't shown to be lost. Checked on
  main (`c755f4a1f`) by source inspection, not reproduced. Bucket: Between `highest` and `high`.
- Decision: One question settled 8 findings: "In Farhelm's chat view, should typed messages and past conversations
  survive restarts and reconnects?" The maintainer chose "Nothing typed or shown is lost silently" on 2026-12-24: Every
  message whose fate is unclear can be recalled with Up and is counted in the notice. Your unfinished draft survives
  switching sessions. A failed restart keeps the old conversation. Roughly 900 lines, best planned with the work you
  approved on 2026-12-23. On the council's opinion they wrote: "rare circumstances that are very high complexity burden
  to actually fix and that don't matter too much would be acceptable as exceptions." Not chosen: keeping unfinished
  drafts after the app closes, which the council also suggested.
- Completion criteria: Refuse when there is an unsaved conversation; about 80–130 lines. Covered by a test. If this
  turns out to need a lot of complexity for something rare that matters little, block and bring it back.
- Execution: planned in `plans/queue/failed-restart-keeps-conversation.md`

## withdrawn-github-token-stays-after-failed-gh-setup.md

- Outcome: `fix spec+code`
- Assessment: A sandbox or container gets your GitHub token, but setting up GitHub's tool there fails. You switch back
  to no token. Farhelm thinks none was installed, and agents keep getting it. Confirmed. Unlikely, but needs no unlucky
  timing. Checked on main (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 17 findings: "Should Farhelm close the rare gaps that leave a secret or permission in
  place, or destroy files and work?" The maintainer chose "Close them all" on 2026-12-24: Each gets its smallest fix.
  Two credential gaps share one change, and so do the two checkout folder ones. About 14 changes, roughly 1,400 lines.
  Rules to change: R-GEKT5 and R-0FYHC.
- Completion criteria: Mark the token's state unknown before every send; about 60–100 lines, shared with the next one.
  Covered by a test. The rule states the behavior.
- Execution: planned in `plans/queue/removed-credentials-stay-removed.md`

## lost-delivery-reply-keeps-withdrawn-credential.md

- Outcome: `fix spec+code`
- Assessment: The connection drops just after a credential reaches a sandbox or container. You change your mind and
  remove it, but Farhelm thinks it never arrived. Confirmed. One badly timed network drop. Checked on main (`c755f4a1f`)
  by source inspection, not reproduced.
- Decision: One question settled 17 findings: "Should Farhelm close the rare gaps that leave a secret or permission in
  place, or destroy files and work?" The maintainer chose "Close them all" on 2026-12-24: Each gets its smallest fix.
  Two credential gaps share one change, and so do the two checkout folder ones. About 14 changes, roughly 1,400 lines.
  Rules to change: R-0FYHC.
- Completion criteria: The same change. Covered by a test. The rule states the behavior. Related fix: see
  `withdrawn-github-token-stays-after-failed-gh-setup.md` (here or in the archive).
- Execution: planned in `plans/queue/removed-credentials-stay-removed.md`

## interrupted-delivery-leaves-token-copy.md

- Outcome: `fix code`
- Assessment: Sending a credential is interrupted and leaves a hidden private copy on the host. Removing the credential
  doesn't remove the copy. Confirmed. Agents aren't given the copy, but anything running as you there can read it.
  Checked on main (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 17 findings: "Should Farhelm close the rare gaps that leave a secret or permission in
  place, or destroy files and work?" The maintainer chose "Close them all" on 2026-12-24: Each gets its smallest fix.
  Two credential gaps share one change, and so do the two checkout folder ones. About 14 changes, roughly 1,400 lines.
- Completion criteria: Clean up copies on removal; about 80–120 lines, after the change above. Covered by a test.
  Related fix: see `withdrawn-github-token-stays-after-failed-gh-setup.md` (here or in the archive).
- Execution: planned in `plans/queue/removed-credentials-stay-removed.md`

## take-over-credential-cleanup-lost-on-restart.md

- Outcome: `fix spec+code`
- Assessment: You take a host over from another Farhelm and the app quits before replacing its credentials. After a
  restart it has forgotten, and agents keep using the other one's keys. Confirmed. Normally a window of seconds. Checked
  on main (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 17 findings: "Should Farhelm close the rare gaps that leave a secret or permission in
  place, or destroy files and work?" The maintainer chose "Close them all" on 2026-12-24: Each gets its smallest fix.
  Two credential gaps share one change, and so do the two checkout folder ones. About 14 changes, roughly 1,400 lines.
  Rules to change: R-VFXDK and R-QXX9C.
- Completion criteria: Record that cleanup is due before taking over; about 80–120 lines. Covered by a test. The rule
  states the behavior.
- Execution: planned in `plans/queue/removed-credentials-stay-removed.md`

## folder-trust-off-lost-on-power-loss.md

- Outcome: `fix spec+code`
- Assessment: You turn off automatic folder trust and the machine loses power moments later. After a restart it is on
  again. Confirmed that this setting is saved less safely than its neighbors. Very unlikely. Checked on main
  (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 17 findings: "Should Farhelm close the rare gaps that leave a secret or permission in
  place, or destroy files and work?" The maintainer chose "Close them all" on 2026-12-24: Each gets its smallest fix.
  Two credential gaps share one change, and so do the two checkout folder ones. About 14 changes, roughly 1,400 lines.
  Rules to change: R-7D4YH.
- Completion criteria: Save it the same way; about 40 lines. Covered by a test. The rule states the behavior.
- Execution: planned in `plans/queue/trust-stays-with-its-machine.md`

## guarded-replace-remembers-host-chosen-wrapper.md

- Outcome: `fix spec+code`
- Assessment: You replace a session with the safer guarded option. Farhelm then remembers that session's wrapper command
  as your default on every host, though a remote host or an agent may have written it. Confirmed. Two rules conflict.
  Wrong defaults are plausible; an attack needs a hostile host. Checked on main (`c755f4a1f`) by source inspection, not
  reproduced.
- Decision: One question settled 17 findings: "Should Farhelm close the rare gaps that leave a secret or permission in
  place, or destroy files and work?" The maintainer chose "Close them all" on 2026-12-24: Each gets its smallest fix.
  Two credential gaps share one change, and so do the two checkout folder ones. About 14 changes, roughly 1,400 lines.
  Rules to change: R-2ET33.
- Completion criteria: Remember nothing from a copied session; about 60–90 lines. Covered by a test. The rule states the
  behavior.
- Execution: planned in `plans/queue/trust-stays-with-its-machine.md`

## container-template-follows-host-to-new-machine.md

- Outcome: `fix spec+code`
- Assessment: A host entry now points at a different machine, which you accepted. A saved container template starts
  there without asking and sends its credentials along. Confirmed. Unlikely: a reinstalled host. Checked on main
  (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 17 findings: "Should Farhelm close the rare gaps that leave a secret or permission in
  place, or destroy files and work?" The maintainer chose "Close them all" on 2026-12-24: Each gets its smallest fix.
  Two credential gaps share one change, and so do the two checkout folder ones. About 14 changes, roughly 1,400 lines.
  Rules to change: R-43XN2 or R-82KPV.
- Completion criteria: Disable such templates when a new machine is accepted; about 80–120 lines. Covered by a test. The
  rule states the behavior.
- Execution: planned in `plans/queue/trust-stays-with-its-machine.md`

## tailscale-short-name-matches-self-reported-name.md

- Outcome: `fix spec+code`
- Assessment: You added a host by a short name such as dev. Another machine calls itself dev. Farhelm refuses to
  connect, or, if yours is gone, connects to the other and may send it your password. Confirmed matching. How Tailscale
  treats reported names is general knowledge, not checked. Checked on main (`c755f4a1f`) by source inspection, not
  reproduced.
- Decision: One question settled 17 findings: "Should Farhelm close the rare gaps that leave a secret or permission in
  place, or destroy files and work?" The maintainer chose "Close them all" on 2026-12-24: Each gets its smallest fix.
  Two credential gaps share one change, and so do the two checkout folder ones. About 14 changes, roughly 1,400 lines.
  Rules to change: R-8NGCK.
- Completion criteria: Prefer Tailscale's own unique name; about 30–50 lines. Hosts added by the other name would need
  their address edited. Covered by a test. The rule states the behavior.
- Execution: planned in `plans/queue/trust-stays-with-its-machine.md`

## proxy-password-special-character-unmasked.md

- Outcome: `fix code`
- Assessment: A container host's proxy password contains an unusual character. When setup fails, Farhelm shows and
  stores the password it normally hides. Partly correct: the masking gap is real, but a full leak wasn't shown. Checked
  on main (`c755f4a1f`) by source inspection, not reproduced. Bucket: Looks like `other`: it is your own password, in
  your own settings.
- Decision: One question settled 17 findings: "Should Farhelm close the rare gaps that leave a secret or permission in
  place, or destroy files and work?" The maintainer chose "Close them all" on 2026-12-24: Each gets its smallest fix.
  Two credential gaps share one change, and so do the two checkout folder ones. About 14 changes, roughly 1,400 lines.
- Completion criteria: Hide everything before the @; about 40 lines. Covered by a test.
- Execution: planned in `plans/queue/paste-flags-and-proxy-secrets.md`

## claude-custom-settings-flag-overridden.md

- Outcome: `fix spec+code`
- Assessment: You start Claude with your own settings file of deny rules. Farhelm adds a second one of its own. If
  Claude honors only the last, your rules silently stop applying. Partly correct: Farhelm does add it, but which one
  Claude honors wasn't confirmed. Refusing the flag is safe either way. Checked on main (`c755f4a1f`) by source
  inspection, not reproduced. Bucket: Provisional until Claude's behavior is checked.
- Decision: One question settled 17 findings: "Should Farhelm close the rare gaps that leave a secret or permission in
  place, or destroy files and work?" The maintainer chose "Close them all" on 2026-12-24: Each gets its smallest fix.
  Two credential gaps share one change, and so do the two checkout folder ones. About 14 changes, roughly 1,400 lines.
  Rules to change: R-QTED7.
- Completion criteria: Refuse that flag with an explanation; about 50–70 lines. Covered by a test. The rule states the
  behavior.
- Execution: planned in `plans/queue/paste-flags-and-proxy-secrets.md`

## paste-keeps-hidden-interrupt-character.md

- Outcome: `fix spec+code`
- Assessment: You paste a command copied from a web page into a terminal. A hidden Ctrl+C in it can break the shell's
  paste protection, so the lines after it run without Enter. Confirmed that Farhelm passes the character on. The shell's
  reaction rests on public reports about other terminals. Checked on main (`c755f4a1f`) by source inspection, not
  reproduced.
- Decision: One question settled 17 findings: "Should Farhelm close the rare gaps that leave a secret or permission in
  place, or destroy files and work?" The maintainer chose "Close them all" on 2026-12-24: Each gets its smallest fix.
  Two credential gaps share one change, and so do the two checkout folder ones. About 14 changes, roughly 1,400 lines.
  Rules to change: R-DMFXM.
- Completion criteria: Drop hidden control characters from pastes; about 40 lines. Covered by a test. The rule states
  the behavior.
- Execution: planned in `plans/queue/paste-flags-and-proxy-secrets.md`

## trash-delete-destroys-nested-archives.md

- Outcome: `fix code`
- Assessment: Your checkout folder is set inside an old checkout that is in Farhelm's trash. Permanently deleting the
  old one also deletes newer ones inside it. Confirmed. Extremely unlikely: you'd have to type a hidden path. Checked on
  main (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 17 findings: "Should Farhelm close the rare gaps that leave a secret or permission in
  place, or destroy files and work?" The maintainer chose "Close them all" on 2026-12-24: Each gets its smallest fix.
  Two credential gaps share one change, and so do the two checkout folder ones. About 14 changes, roughly 1,400 lines.
- Completion criteria: Refuse checkout folders inside Farhelm's own hidden folders; about 40–60 lines, shared with the
  next one. Covered by a test.
- Execution: planned in `plans/queue/deletes-spare-what-you-use.md`

## spare-cleanup-destroys-nested-checkouts.md

- Outcome: `fix code`
- Assessment: Your checkout folder is set inside one of Farhelm's hidden ready-made clones. A later cleanup deletes the
  clone and all your checkouts in it. Confirmed. Extremely unlikely, for the same reason. Checked on main (`c755f4a1f`)
  by source inspection, not reproduced.
- Decision: One question settled 17 findings: "Should Farhelm close the rare gaps that leave a secret or permission in
  place, or destroy files and work?" The maintainer chose "Close them all" on 2026-12-24: Each gets its smallest fix.
  Two credential gaps share one change, and so do the two checkout folder ones. About 14 changes, roughly 1,400 lines.
- Completion criteria: The same refusal. Covered by a test. Related fix: see `trash-delete-destroys-nested-archives.md`
  (here or in the archive).
- Execution: planned in `plans/queue/deletes-spare-what-you-use.md`

## sandbox-delete-removes-recipe-base-snapshot.md

- Outcome: `fix spec+code`
- Assessment: You made a snapshot of a sandbox and based a recipe on it. Deleting the sandbox deletes the snapshot, and
  the recipe breaks at its next rebuild. Confirmed by reading. Reasonable use. The question mentions snapshots, not the
  recipe. How Tensorlake labels your own snapshots wasn't checked. Checked on main (`c755f4a1f`) by source inspection,
  not reproduced.
- Decision: One question settled 17 findings: "Should Farhelm close the rare gaps that leave a secret or permission in
  place, or destroy files and work?" The maintainer chose "Close them all" on 2026-12-24: Each gets its smallest fix.
  Two credential gaps share one change, and so do the two checkout folder ones. About 14 changes, roughly 1,400 lines.
  Rules to change: R-ZSN74 and R-AGMPB.
- Completion criteria: Keep snapshots a recipe uses; about 60–90 lines. The kept snapshot still costs money. Covered by
  a test. The rule states the behavior.
- Execution: planned in `plans/queue/deletes-spare-what-you-use.md`

## startup-sweep-deletes-attachments-after-db-restore.md

- Outcome: `fix code`
- Assessment: You restore an older Farhelm database on a host, as Farhelm's own message suggests. At the next start it
  deletes the attachments of every session that database doesn't know. Confirmed. Rare, but permanent. Checked on main
  (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 17 findings: "Should Farhelm close the rare gaps that leave a secret or permission in
  place, or destroy files and work?" The maintainer chose "Close them all" on 2026-12-24: Each gets its smallest fix.
  Two credential gaps share one change, and so do the two checkout folder ones. About 14 changes, roughly 1,400 lines.
- Completion criteria: Keep unknown folders and log it; about 30–50 lines. Covered by a test.
- Execution: planned in `plans/queue/restored-backup-keeps-newer-work.md`

## restart-stops-hidden-working-agent-unasked.md

- Outcome: `fix spec+code`
- Assessment: After restoring an older database a session looks ended although its agent still works. Restart stops that
  agent without asking. Confirmed. Rare. The conversation survives; the current work doesn't. Checked on main
  (`c755f4a1f`) by source inspection, not reproduced. Bucket: `high` is arguable.
- Decision: One question settled 17 findings: "Should Farhelm close the rare gaps that leave a secret or permission in
  place, or destroy files and work?" The maintainer chose "Close them all" on 2026-12-24: Each gets its smallest fix.
  Two credential gaps share one change, and so do the two checkout folder ones. About 14 changes, roughly 1,400 lines.
  Rules to change: the rules on reloading sessions at startup, next to R-9BG71.
- Completion criteria: Recognize the newer running agent at startup; about 150–300 lines. It also fixes a queued item
  outside this bucket. Covered by a test. The rule states the behavior.
- Execution: planned in `plans/queue/restored-backup-keeps-newer-work.md`

## refused-retry-marks-running-session-failed.md

- Outcome: `fix code`
- Assessment: After a crash while creating a session and an unclear restart, a refused retry marks it failed though its
  agent may be running. A later Delete could end it with no warning. Confirmed that the check is missing. Extremely
  unlikely; a rule about double faults accepts part of it. Checked on main (`c755f4a1f`) by source inspection, not
  reproduced.
- Decision: One question settled 17 findings: "Should Farhelm close the rare gaps that leave a secret or permission in
  place, or destroy files and work?" The maintainer chose "Close them all" on 2026-12-24: Each gets its smallest fix.
  Two credential gaps share one change, and so do the two checkout folder ones. About 14 changes, roughly 1,400 lines.
- Completion criteria: One added condition; about 40 lines with a test. Covered by a test.
- Execution: planned in `plans/queue/restored-backup-keeps-newer-work.md`

## waiting-delete-runs-after-takeover.md

- Outcome: `fix spec`
- Assessment: You confirm a Delete that has to wait. Another Farhelm takes the host over, and the Delete then goes
  ahead. Confirmed. Very unlikely, and it does exactly what you confirmed. Checked on main (`c755f4a1f`) by source
  inspection, not reproduced. Bucket: Looks like `other`.
- Decision: One question settled 7 findings: "Are these seven acceptable as they are, and should Farhelm's rules say
  so?" The maintainer chose "Accept six, fix the outdated approval" on 2026-12-24: Six stay as they are, with the reason
  written into the rules. For the last one (an outdated approval after an update), Farhelm withholds Allow when an older
  chat session lost output. About 30 lines of rules and 40–80 of code. Rules to change: R-S6GA7.
- Completion criteria: The rule says this behavior is accepted, and why. No code change.
- Execution: planned in `plans/queue/accept-six-edge-cases.md`

## agent-stop-approval-ends-newer-run.md

- Outcome: `fix spec`
- Assessment: An agent asks to stop a session. Before you answer, someone restarts it. Allow stops the new agent. Partly
  correct: the card says it stops the session's agent and tabs, and that is what happens. Checked on main (`c755f4a1f`)
  by source inspection, not reproduced. Bucket: Looks like `other`.
- Decision: One question settled 7 findings: "Are these seven acceptable as they are, and should Farhelm's rules say
  so?" The maintainer chose "Accept six, fix the outdated approval" on 2026-12-24: Six stay as they are, with the reason
  written into the rules. For the last one (an outdated approval after an update), Farhelm withholds Allow when an older
  chat session lost output. About 30 lines of rules and 40–80 of code. Rules to change: R-1K60C.
- Completion criteria: The rule says this behavior is accepted, and why. No code change.
- Execution: planned in `plans/queue/accept-six-edge-cases.md`

## just-opened-tab-closed-uncounted.md

- Outcome: `fix spec`
- Assessment: You open a terminal tab and press Delete within about a second. The question counts one tab and closes
  two. Partly correct: the uncounted tab is one you couldn't have typed in yet. Checked on main (`c755f4a1f`) by source
  inspection, not reproduced. Bucket: Looks like `other`.
- Decision: One question settled 7 findings: "Are these seven acceptable as they are, and should Farhelm's rules say
  so?" The maintainer chose "Accept six, fix the outdated approval" on 2026-12-24: Six stay as they are, with the reason
  written into the rules. For the last one (an outdated approval after an update), Farhelm withholds Allow when an older
  chat session lost output. About 30 lines of rules and 40–80 of code. Rules to change: R-7KJS4.
- Completion criteria: The rule says this behavior is accepted, and why. No code change.
- Execution: planned in `plans/queue/accept-six-edge-cases.md`

## mac-uninstall-deletes-oddly-named-mount.md

- Outcome: `fix spec`
- Assessment: You mounted a disk inside Farhelm's own program folder on a remote Mac, and its name contains “ on ” or “
  (”. Uninstall misses it and deletes its files. Confirmed by reading. Practically never happens. You said earlier to
  leave such names alone. Checked on main (`c755f4a1f`) by source inspection, not reproduced.
- Decision: One question settled 7 findings: "Are these seven acceptable as they are, and should Farhelm's rules say
  so?" The maintainer chose "Accept six, fix the outdated approval" on 2026-12-24: Six stay as they are, with the reason
  written into the rules. For the last one (an outdated approval after an update), Farhelm withholds Allow when an older
  chat session lost output. About 30 lines of rules and 40–80 of code. Rules to change: R-KKKEH.
- Completion criteria: The rule says this behavior is accepted, and why. No code change.
- Execution: planned in `plans/queue/accept-six-edge-cases.md`

## recalled-agent-clear-runs-farhelm-clear.md

- Outcome: `fix spec`
- Assessment: You pick the agent's own /clear from the menu, cancel with Ctrl+C, then bring the line back with Up and
  press Enter. Farhelm's /clear runs instead. Partly correct: the box says /clear and that runs. No agent offering its
  own /clear was checked. Checked on main (`c755f4a1f`) by source inspection, not reproduced. Bucket: Looks like
  `other`.
- Decision: One question settled 7 findings: "Are these seven acceptable as they are, and should Farhelm's rules say
  so?" The maintainer chose "Accept six, fix the outdated approval" on 2026-12-24: Six stay as they are, with the reason
  written into the rules. For the last one (an outdated approval after an update), Farhelm withholds Allow when an older
  chat session lost output. About 30 lines of rules and 40–80 of code. Rules to change: R-51AQN.
- Completion criteria: The rule says this behavior is accepted, and why. No code change.
- Execution: planned in `plans/queue/accept-six-edge-cases.md`

## ctrl-c-interrupts-next-queued-turn.md

- Outcome: `fix spec`
- Assessment: You press Ctrl+C just as the agent finishes, and it stops your next waiting message's work instead. Partly
  correct. A very short window; the stopped message can be recalled with Up. An existing rule accepts early input like
  this, but not by name. Checked on main (`c755f4a1f`) by source inspection, not reproduced. Bucket: Looks like `other`.
- Decision: One question settled 7 findings: "Are these seven acceptable as they are, and should Farhelm's rules say
  so?" The maintainer chose "Accept six, fix the outdated approval" on 2026-12-24: Six stay as they are, with the reason
  written into the rules. For the last one (an outdated approval after an update), Farhelm withholds Allow when an older
  chat session lost output. About 30 lines of rules and 40–80 of code. Rules to change: R-HCKBW.
- Completion criteria: The rule says this behavior is accepted, and why. No code change.
- Execution: planned in `plans/queue/accept-six-edge-cases.md`

## trailing-old-checkpoint-output-gap-ignored.md

- Outcome: `fix spec+code`
- Assessment: A chat session ran under an older Farhelm and lost a lot of output. After updating, one permission request
  could show outdated details. Confirmed. Once per surviving old session at most. The rule already accepts it, but gives
  a wrong reason. You told the council on 2026-12-23 that rarity doesn't excuse this kind of gap when the fix is simple.
  Checked on main (`c755f4a1f`) by source inspection, not reproduced. Bucket: `high` fits what is shown.
- Decision: One question settled 7 findings: "Are these seven acceptable as they are, and should Farhelm's rules say
  so?" The maintainer chose "Accept six, fix the outdated approval" on 2026-12-24: Six stay as they are, with the reason
  written into the rules. For the last one (an outdated approval after an update), Farhelm withholds Allow when an older
  chat session lost output. About 30 lines of rules and 40–80 of code. Rules to change: R-AE47K.
- Completion criteria: Treat such sessions as having lost details; about 40–80 lines. Covered by a test. The rule states
  the behavior.
- Execution: planned in `plans/queue/chat-answers-match-the-screen.md`
