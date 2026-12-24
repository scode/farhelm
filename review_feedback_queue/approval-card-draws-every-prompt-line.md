# An approval card lays out every line of a huge prompt on each frame, which may stall the app

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

An agent may ask to start a session, or to prompt one, with a message that is almost all line breaks. The approval card
draws every line of it on every frame, on screen or not. With tens of thousands of lines the app may become very slow
until the request is answered, and the answer has to be given in that slow app. How slow was not measured.

## Details

Bucket: `other`. The per-frame work is established, but the slowdown was not measured and nothing is lost. A measured
freeze of the app would move it to high.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-approvals-1/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-WSGMQ's "at ordinary sizes" doesn't say which sizes and does not accept a slow app. The
"Harm whose route is not established" filter was considered. It was not used because the input is one the shipped CLI
accepts and only the size of the harm is unmeasured.

Location: `crates/gui/farhelm-gui/src/approvals/card.rs:668`

Details, from source:

- crates/gui/farhelm-gui/src/approvals/card.rs:668-725 long_text() splits the raw text on newlines and adds one
  host-text element per line inside a ScrollBox. There is no line cap.
- crates/gui/farhelm-gui/src/host_text.rs:262 element() is a div holding a text child, so each line is two elements.
- crates/gui/farhelm-gui/src/components/scroll_box.rs:145-201 puts the content in an ordinary scrolling div, not a
  virtualized list. vendor/gpui/src/elements/div.rs:2042-2225 requests layout for, prepaints and paints every child,
  with no test for whether the child is in view.
- The region is drawn uncached (Region::render, approvals/region.rs:449); the only caching wrapper is cache.rs and
  approvals does not use it. So the lines are rebuilt whenever the window draws, not only when the card changes.
- The size bound is bytes only. farhelm-proto/src/launcher.rs check_initial_prompt allows newline and tab and up to 64
  KiB; the combined create bound is also 64 KiB (session_launch.rs:778). A newline is one byte, so about 65,000 lines
  pass. The CLI reads such text from --prompt-file or stdin (R-CJ1T5), so argument limits do not reduce it.
- region_tests.rs every_kind() uses a 40-line prompt; no test there draws a large one.

Checks done: size caps in the CLI, proto and helm; ScrollBox, host_text and div child handling; caching of the region.
Missing premise: the time one such frame takes. It was not measured, and no stall was observed. What would settle it:
draw a card with a prompt of 65,000 newlines in a release build and time a frame, with a session producing output behind
it. Fix, if confirmed: draw the lines through a virtualized list, or as one text element that keeps line breaks and the
per-line escaping.

Reviewer's bucket suggestion: other. It is a responsiveness problem caused by an unusual request, with nothing lost; the
asking agent already runs with the user's permission on its host. Confidence: likely for the per-frame work, unverified
for the harm. Possible cover: R-WSGMQ says the rest of the app stays usable while cards wait 'at ordinary sizes'; its
detail section (CONTRACT/agent-cli-approvals.md:507) does not say what sizes those are or accept a slow app. R-NXJE0
requires the box to keep all of its text, so a cut-off is not an available fix.
