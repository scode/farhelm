# Pressing a template key that has no template never says which key was empty

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user presses the shortcut for template 4, but the template is on 5, or lost its key. The Templates window opens with
"Assign a number shortcut with the key button next to ⚡. Press ... to launch it directly." It reads as a general tip.
Nothing says that key 4 has no template, so the user may think the shortcut always opens this window. With no templates
at all, the line points at buttons on rows that do not exist.

In a sequence of several keys, one empty key refuses the whole sequence. In New the message is "A shortcut in this
sequence isn't assigned or its template is missing", which names no key. Outside New the same general tip appears in
Templates and does not even say that a sequence was refused.

## Details

`Refusal::hint` (`crates/gui/farhelm-gui/src/templates/sequence.rs:372-392`) drops the digit it holds, so `Hint::text`
(`crates/gui/farhelm-gui/src/templates/dialog.rs:147-159`) can only print a fixed line; the line for a missing
quick-launch mark has the same problem. In the launcher `unbound_sentence`
(`crates/gui/farhelm-gui/src/templates/sequence.rs:465-480`) names the key only when it was the whole sequence. While
the sequence is being typed the pill does show "Unbound key 3", but it is gone once Enter is pressed.

Fix: say what happened first, then the instruction. For example "No template is assigned to 4." or "Key 3 in this
sequence has no template.", with a separate line when there are no templates at all. Verify with an unassigned number
key pressed alone, and in a sequence of three, both with New open and closed.

Partly covered: PR 4 of `plans/queue/templates-apply-what-they-show.md` makes a deleted template in a launcher sequence
read "Template ... is no longer available". That plan does not change what is said about an unassigned key, and its PR 4
edits the same functions, so do this after it.

Confidence: confirmed from source, not run. Suggested bucket: other; easy to recover from. Possible cover: R-K4BPH asks
for an explanation and R-DBAH9 for a binding hint, and R-KQ634 says where a refusal shows. None accepts these words.

Source: the whole-product user-experience review of the commit above; source analysis only.
