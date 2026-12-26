# The Restart button has a different name for screen readers and voice control

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When a session is interrupted, the window says "Restart it when you're ready", and a button reads Restart. A person
using a screen reader who looks for it hears Stop, Resume conversation, Replace, Clone, Delete. A person using voice
control says "click Restart", the word they see, and may get no match.

## Details

Suggested bucket: `other`. The button works and can be found by exploring. Confirmed from source that the names differ.
The effect on a given screen reader or voice tool is inferred.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

`session_list/restart.rs:83-91` (`offer_label`) returns the accessible name, and the session's top row sets it on the
button (`session_pane/header.rs`, `action_button`). `components/button.rs:507` documents that a name can differ from the
label, and `session_pane/header_tests.rs:314` pins the names in the row.

The comment on `offer_label` gives a reason: "Restart" alone would leave the user guessing whether the conversation
survives. That speaks for adding the offer to the name. It does not speak for dropping the word that everyone sees. The
button's help, which also becomes its accessible description, already says what happens to the conversation.

Possible cover: the comment cites R-3XDE5, whose text says when Restart is offered and nothing about the button's name.

Verify by reading the names in the accessibility tree of an interrupted session. Fix: start the name with the visible
word, for example "Restart, resumes the conversation", and update the test.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.
