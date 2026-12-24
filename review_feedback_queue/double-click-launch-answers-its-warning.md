# Double-clicking Launch can also confirm the YOLO or sandbox question it raises

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a launch needs a warning first, the launcher's question opens under the button row and puts its confirming button
where Launch was. A user who double-clicks Launch can confirm the warning with the second click, before reading it. That
can create a sandbox that costs money, or start an agent that acts without approvals or sandbox checks on a host set to
ask first.

## Details

Bucket: `highest`. It gives consent the user did not give: an agent running without approvals or sandbox checks, or a
sandbox that costs money. The button positions were worked out from the layout code, not rendered, and the YOLO case
needs the helm's reply to arrive between the two presses.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-prompt-operations-1/f6`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: R-5NHH8 (CONTRACT/helm-connection.md) accepts "an action taken in the sub-second window
before the screen updates". Here the screen has already updated, so its words don't reach this, and R-YT23K keeps the
guards the spec names.

Location: `crates/gui/farhelm-gui/src/launcher/view.rs:3351`

Read from source, not executed.

- Place: the launcher draws its notices, the questions included, below the row that holds Launch (launcher/view.rs,
  frame.notices(notices).notices_below(); components/dialog.rs, render: footer.children(row).children(notices)). In the
  wide layout the card has a fixed height (view.rs, fixed_height), so its bottom edge stays and the row moves up. Both
  the row and an inline question right-align their buttons, and the confirming answer is the last one
  (prompt.rs:1107-1110, 1325-1333).
  - Sandbox question: a plain inline question with no padding, so 'Create and launch' ends at the same right and bottom
    edges as Launch did. Long terms scroll, and focus on Cancel reveals the answers at the bottom of the region (the
    code comment there says so).
  - YOLO question: the loud look adds a 2-pixel edge and 10 by 12 pixels of padding, so 'Start YOLO session anyway' is
    offset by about 12 to 14 pixels and still covers most of where Launch was.
- Timing, sandbox: the question opens inside the first click's own handler (submit, hold_for_creation_question), so it
  is on screen a frame or two later, well inside a double-click.
- Timing, YOLO: the first click sends the launch and closes the launcher. The helm refuses before any dispatch
  (crates/farhelm-helm/src/sessions.rs, the CreateOrigin::User arm calling yolo_guard::check), and launch.rs settle
  brings the launcher back with the question if the user has not moved on. A second press before that reply counts as
  moving on, so nothing opens; a second press after it lands on the question. With a local helm the reply can come
  between the two presses.
- No guard: Prompt::answer refuses a non-Cancel answer only until one frame has shown the question (prompt.rs:846,
  1045-1052). starts_on_cancel moves keyboard focus only. Nothing looks at the click count (components/mod.rs:457-469).
  hold_for_creation_question then sees the scope and sets confirmed = true. Why wrong: R-1FQYB and R-H5QV0
  (CONTRACT/environments-sandbox-sessions.md): only the setting skips the sandbox question, and Create and launch
  confirms the scope as displayed. R-4PAGG (CONTRACT/keyboard-focus.md) starts both on Cancel because their risk is
  unexpected, which protects the keyboard and not the pointer. The product expects double-clicks on create: R-VQ08N
  names one, and the approval cards pause 700 ms to 'absorb a double click's second click'. Tests:
  a_press_asks_before_creating_a_sandbox_with_cancel_focused and the YOLO tests press once and then look; none sends a
  second click at the same point. How to verify: in the first of those tests, record the center of launcher-launch,
  click it, show two frames, click the same point again with a click count of 2, and check that no create is sent. Do
  the same for YOLO with the refusal delivered between the clicks. Fix: keep every answer but Cancel disarmed for a
  short time after a question opens or replaces another (approvals/answers.rs ARM_DELAY is the model), or refuse a click
  whose count is above one on an answer whose question was not on screen at the first press. Done in the prompt, either
  also covers a recipe's 'Delete anyway' and the session Delete question that reopens as a whole-sandbox Delete.

Reviewer's bucket suggestion: highest. It gives consent the user did not give, for an agent running without its safety
checks and for spending money. Confidence: likely. Unverified premises: the button positions are worked out from the
layout code and not rendered (in a narrow window the card is not of fixed height, so the overlap may be smaller), and
the YOLO case needs the helm's reply between the two presses. Possible cover: R-5NHH8 (CONTRACT/helm-connection.md)
accepts 'an action taken in the sub-second window before the screen updates'. Here the screen has updated, so its words
do not reach this, and R-YT23K keeps the guards the spec names. R-YNKQ8 (a fresh Enter goes ahead on a question the user
asked for) doesn't cover it either: these questions start on Cancel, so Enter is safe.
