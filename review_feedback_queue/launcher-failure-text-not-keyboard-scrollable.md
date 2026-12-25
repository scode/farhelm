# A long launch failure in New session is cut off in an area the keyboard cannot scroll

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a launch fails with a long reason, New session shows only its first lines in a small scrolling area. The mouse
wheel can scroll it, but the keyboard cannot reach the rest.

## Details

Bucket: `other`. Only the tail of a long error is affected, only for someone not using a mouse, and nothing is lost.
That the text overflows was estimated.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-components-1/f8`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-4QMTF says notices without the stop take none of the scroll keys, which does not accept
a text-only region without a stop. R-R42A3 names only the session bell's list as behind R-A06TZ. The filter "Dialog
explanations out of view but reachable by scrolling" excludes content that a keyboard-only user cannot reach.

Location: `crates/gui/farhelm-gui/src/launcher/view.rs:3348`

Read from source, not executed.

- The dialog frame caps its notices region at 24% of the content height and lets it scroll
  (crates/gui/farhelm-gui/src/components/dialog.rs:71, 640-656). The region becomes a tab stop, and takes the scroll
  keys, only if the caller sets notices_stop (dialog.rs:654-656); otherwise it returns with neither.
- The launcher puts its refusal in that region and sets notices_stop only for the sandbox creation question
  (crates/gui/farhelm-gui/src/launcher/view.rs:3346-3354). The refusal is plain text with no control in it
  (view.rs:3393).
- Route to a long reason: press Launch for a session in a new Tensorlake sandbox, and Tensorlake refuses a setup call.
  The helm keeps up to 1,024 characters of the provider's answer (crates/farhelm-helm/src/tensorlake/http.rs:40,
  185-203), puts it in the error (tensorlake/api.rs:235-268), and publishes "Not launched. \<error>" as the run's
  message, with a second error added if cleanup also fails (provisioning/tensorlake_add.rs:1319-1337). The launcher
  shows that message whole (launcher/launch.rs run_end, failed_words, run_failed; view.rs:3135-3160).
- Size: the smallest window is 720 by 560 (bootstrap.rs:64), so the region is at most about 134 pixels there, and about
  182 at a height of 760. By estimate, 1,024 characters of 13-pixel text take 11 or more lines at the smallest width,
  which does not fit in 134 pixels. In the widest launcher (960 pixels) one such error may fit, and two may not. Why
  wrong: R-A06TZ (CONTRACT/keyboard-focus.md:140) says "A scrollable region whose content holds nothing focusable gets
  its own tab stop with an accessible name." Not affected: a screen reader gets the whole sentence from the alert's
  name. The other callers without the stop hold short text, a list with a stop of its own (the hosts using a recipe), or
  buttons. Tests: components/tests/dialog.rs covers the region with the stop, and that without it the keys do nothing
  from its answers. None covers plain text that overflows without the stop. How to verify: in a launcher test at
  MIN_WINDOW_SIZE, fail an environment create's run with a 1,024-character message, check that launcher-notices cuts the
  alert off, then press Tab through the dialog and check that no stop scrolls it. Fix: give the launcher's notices a
  stop whenever they are drawn (the frame already drops it while the region holds a control), or have the frame require
  a label for every notices region. A stop also turns on the scroll keys from a question's answers, so the YOLO and hook
  setup questions would then need the guard the sandbox question has (`scrollable_question`,
  launcher/view/sandbox_question.rs:198), which keeps Enter from pressing an answer scrolled out of view.

Reviewer's bucket suggestion: other. Only the tail of a long error is affected, only for someone not using a mouse, and
nothing is lost. Confidence: likely. Unverified premises: that the text overflows was estimated, not rendered, and how
long Tensorlake's real error answers are is unknown; the helm only sets the limit. Possible cover: R-4QMTF
(components/CONTRACT.md) says "notices without the stop take none of the keys", which describes the keys from a control
inside and does not accept a text-only region without a stop. R-R42A3 lists the session bell's list as a known R-A06TZ
gap, not this one.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this. A failed container image
build is a second and longer route to the same box. The helm keeps up to 2,000 characters from the end of the build's
output (`shown_failure`, `crates/farhelm-helm/src/environment/podman_probe.rs:1662`), about twice what it keeps of a
Tensorlake answer, and the launcher shows them after "Not launched. container setup failed".

The end is the part that matters there. A build prints its steps first and the reason it stopped last, such as a package
that cannot be found. A keyboard user therefore sees the steps and not the reason. With the notices stop that the
completion criteria ask for, End reaches it. Starting a failed build's box at its end would help pointer users as well.

A screen reader gets the whole text, since the refusal carries it in its label
(`crates/gui/farhelm-gui/src/launcher/view.rs:3416`). That the text overflows in an ordinary window is estimated from
its length and was not measured.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds that the launcher's questions
have the same problem, and that there the hidden part can be a safety warning.

The question "Confirm YOLO launch" is drawn in the same notices region
(`crates/gui/farhelm-gui/src/launcher/view.rs:3367-3372` at that commit), which gets a keyboard stop only for the
sandbox creation question. The YOLO question (`crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:610-656`) holds
the consequence sentence, the reason, a checkbox and two buttons, and focus starts on Cancel. In the smallest window
(720 by 560) the region is about 134 pixels high. By estimate the question is taller than that, and a warning about
replacing or restarting a session can sit above it. Focus on Cancel then scrolls the end into view and hides the
beginning, which says that the agent runs without approval prompts. A keyboard user can answer the question but cannot
scroll up to read it. The hook setup question that Restart with can show uses the same region.

This matters for the fix. Of the two forms in this item's triage outcome, asking for the stop "whenever the launcher
shows a failure" leaves the questions out. Having every dialog add the stop when its notices overflow covers them. A
check should include the YOLO question in the smallest window, with and without a warning above it.

Confidence: the missing stop is confirmed from source. The overflow is estimated from the text and the region's size,
not measured.
