# Parts of an approval card are still silent to screen readers

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks to run something through a wrapper command that Farhelm cannot inspect, or to remove a host. The card
carries a warning about it. A person using a screen reader hears the heading, who asks, the values and the buttons, but
not the warning. They also do not hear how many requests wait, or which field a long value belongs to. When an agent
asks to add a host, the dialog does not tell them who asks or the details that Add approves. The command, the link and
the reason of a refused answer used to be silent as well, and main has fixed those.

## Details

Suggested bucket: `high`. People consent to an agent's request without hearing its warnings. Triage could rate it higher
for that reason. Confirmed from source for the card. For the Add host request this relies on what R-R42A3 says.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

A plain string has no accessibility node (`vendor/gpui/src/elements/text.rs:171-193`). The card draws these as plain
strings:

- its fixed notes (`approvals/card.rs:142` and `:708`), such as "The agent supplied this wrapper. Farhelm can't inspect
  what it runs, so you need to allow it explicitly" (`approvals/model.rs:1206`) and the note that every host change
  needs approval;
- the "Agent request" badge (`approvals/card.rs:238`) and the count of waiting requests;
- the name of a field whose value wraps, while the value itself is now exposed;
- a template's permission mode, which is drawn as a chip around unlabelled host text (`approvals/card.rs:447`).

Main fixed the other half after the reviewed commit, in pull requests 6150, 6151 and 6153: the values, the lines in the
command and prompt boxes, and the reason of a refused answer.

Possible cover: R-R42A3 (`CONTRACT/keyboard-focus.md`) lists exactly these parts as text that "reaches no assistive
technology". It introduces the list as "The known differences, each a known gap until fixed", and says that such a
difference is "a known drift to fix toward the rule". R-R6TZG requires all consent and warning text to be exposed. No
other queue item or queued plan covers this rest.

Verify by comparing the accessibility tree of a card that has a wrapper warning with what is drawn. Fix: give each of
these an id, a label role and its words, as the card's other facts have, and do the same in the Add host request. Then
remove the entry from R-R42A3 and the known gap from R-R6TZG.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.

## Further evidence through 6551db14

A screen reader user cannot discover how to reach a waiting request from the card or the Keyboard shortcuts dialog. The
shortcut itself works if known.

Review agent-3/l7 at e534f39ac5d74f08ca438145ba6a9daa364e93b5

Relative to crates/gui/farhelm-gui/src, approvals/card.rs:208-210,300-325 labels the group and heading with the action
alone (approvals/model.rs:191), drawing the chord with components/key_chip.rs:9-19. shortcuts.rs:236,451-472 draws the
new action and chord as plain strings in anonymous containers too. vendor/gpui/src/elements/text.rs:298-321 gives these
strings no ID, and vendor/gpui/src/element.rs:461-464 needs both ID and role. The chip and the dialog row supply
neither. approvals/region_tests.rs:1540-1546 checks drawn text only. Give the chip or its parent a stable ID and label
naming the action and platform chord, and expose the shortcut row likewise. Check both accessibility trees for the
action and chord alongside the existing visual assertions.

Suggested bucket: other, a discoverability gap with a functioning binding. Confidence: confirmed from source only.

Possible coverage: CONTRACT/keyboard-focus.md R-R42A3 lists the preexisting inaccessible badge and waiting count, not
the new shortcut or overview row. R-R6TZG covers consent, warning and status text. Reporting the missing keyboard
guidance as a functional accessibility issue independent of whether it is status text. CONTRACT/agent-cli-approvals.md
R-8H1WV specifies showing the shortcut.
