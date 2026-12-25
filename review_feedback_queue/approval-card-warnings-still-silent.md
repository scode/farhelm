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
