# The quick-launch sequence pill is an empty status to screen readers

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Starting a quick-launch sequence captures the keyboard and shows an amber pill with what has been queued, what is being
typed, warnings about unbound number keys, and which keys launch or cancel. A screen reader finds a status with no name
and no text. That user cannot tell that keys are being captured, what Enter will launch, or that a key was not bound.

## Details

Bucket: `other`. It affects screen reader users of one keyboard feature. Escape still cancels, and what launches is what
the user typed.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-components-4/f1`, `gui-components-3/f1`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: R-R42A3's named gap for R-R6TZG covers approval text only.

Location: `crates/gui/farhelm-gui/src/components/sequence_pill.rs:238`

SequencePill::render ends in a div with an id and .role(Role::Status) but no aria_label, aria_value or aria_description
(components/sequence_pill.rs:235-247). Everything inside is text without a node: the label and hint are
div().child(SharedString), SequenceChip::Words is div().child(words), and template names, the word in progress and the
candidates go through host_text::element, which is div().child(text.presentation()) (host_text.rs:262) with no id, role
or name (its neighbour's doc says it 'has no accessible name of its own, as element has none'). GPUI's SharedString
element has no id and defines no role (vendor/gpui/src/elements/text.rs:314), and a div's node gets a label only from
its own aria fields (vendor/gpui/src/elements/div.rs write_a11y_info, 3713). So the status node is published empty.
Route in shipped code: the quick-launch prefix key; templates/armed.rs PillView::render builds the pill with the launch
or apply label and hint, a chip per queued entry (Chip::Unbound becomes SequenceChip::Words), the word and the
candidates. No other accessible copy of these words was found in that render. Why it is wrong: R-R6TZG
(CONTRACT/keyboard-focus.md): 'All consent, warning and status text shown in the desktop app is exposed to assistive
technology', and R-CST41 calls this 'a non-modal amber status pill'. Tests: templates/armed_tests.rs reads the pill
through painted text (its line 284 and 758 helpers), and components/tests/sequence_pill.rs checks only that a click
passes through, so none would notice. How to verify: record the driver nodes with a sequence armed; the sequence-pill
node has role Status and no label or value. From source only, not run. Fix: give the pill an accessible name composed
from its label, chips, word, candidates and hint, with the names in their escaped spelling through a HostSentence, and
assert it in armed_tests.

Reviewer's bucket suggestion: other. It affects screen reader users of one keyboard feature; Escape still cancels and an
incomplete sequence opens New rather than launching. Confidence: confirmed by source for the empty node.

Possible cover: R-R42A3's named R-R6TZG gap covers approval text only. The confirmation questions and window notices
have the same root cause (bare strings), on different surfaces.

The caller adds nothing: `PillView::render` returns the SequencePill itself (templates/armed.rs:425-465). Sibling pills
do name themselves: launcher/pill.rs builds an accessible name for `launch-progress`, and voice/overlay.rs and
terminal/drag_notice.rs set aria_label.
