# One Escape or Cancel throws away a long typed first message without asking

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The first message to an agent is the longest text many users write in Farhelm. A single Escape while typing in that box
closes the New session dialog and discards everything, without a question. Cancel does the same. Opening New again shows
an empty form. A user who presses Escape to leave a field, or once more after closing a list, loses several paragraphs.

## Details

The dialog's `on_dismiss` (`crates/gui/farhelm-gui/src/launcher/view.rs:236-257`) keeps the launcher open only while a
write is in flight, while the search results are open or while the Save as template panel is open. Otherwise it returns
`Close`. `cancel` (`view.rs:1808`, documented as "close the launcher, discarding its draft") behaves the same way.
Neither checks whether anything was typed. A draft is restored only after a refused launch or a follow-up question
(R-1ZYR9). A text field passes Escape on (`crates/gui/farhelm-gui/src/components/text_input.rs:84-88`), and the launcher
registers no handler for it.

The Templates editor asks Keep editing, Discard or Save before discarding edits (R-W310D), usually for less text. To
verify, type in Initial prompt and press Escape once. This was read from source and not run.

A fix asks before discarding when the user typed a prompt or a command in this opening, or keeps the last discarded
draft and offers it on the next New.

It is not `highest` because the lost text is unsent form input, which the bucket rules keep out of that bucket when it
can be recreated in a moment. A long message takes longer than a moment, so triage may see it differently.

Possible cover: `held-escape-on-launcher-list-discards-draft.md` loses the same draft through a held key that repeats.
Its fix ignores repeats and leaves a deliberate or habitual single press as it is. No rule found accepts the loss.

Confidence: confirmed from source, not run. Suggested bucket: `high`. This came from the whole-product user-experience
review at the reviewed commit. The problem is still in the source on main as of 2026-12-24.

## Further evidence through 6551db14

Escape pressed while the failure is still being drawn appears blocked, but keeping that key down can discard the whole
draft without a fresh press.

Review launch-14/l6 at 56d651cc75a8eed944f2a566468d53fbadfb136d extends the dismissal hold through refusal presentation.
The busy return predates it.

Source only. Under crates/gui/farhelm-gui/src, take an ordinary launcher without any subpanel, focus still on the
answer. launcher/view.rs:260-283,2531 and view/hook_question.rs:522-528 return Stay before presentation.
layers.rs:2042-2069 leaves no closing-key guard on Stay. Inline refusal retains focus (prompt.rs:995-1019), so the
repeat is neither from elsewhere nor a closing repeat (focus.rs:489-512, actions.rs:737-741). Dismiss is bound at
actions.rs:578 and absent from ONCE_PER_PRESS at 1309. After presentation prompt.rs:1233-1253, focus.rs:1500-1504
dispatches the same key to the now unlocked hook, which closes. Trace the two dispatches across presentation. Arm the
held-only closing guard on a blocked Escape as for the adjacent search branch.

Suggested bucket: other, rare loss of unsent form input. Confidence: confirmed from source. The same handle stays on the
confirm button in prompt.rs:1283-1295. Busy retains focus at components/button.rs:1223-1228 and the existing
launcher/view_tests.rs:636-654 assertions check that identity through refusal. focus.rs:643-654 and actions.rs:779-785
therefore allow that repeat. No runtime observation.

Possible coverage: R-X7RG1 says Escape closes nothing while the hook keeps the layer open. The repeat occurs once that
hold ends. Separate from the neighboring held pointer findings.
