# The advertised Option and digit shortcut fails with the right Option key

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user has a draft when an agent asks for permission. The request says that Option with a digit answers while they
type. They hold the right Option key and press 1. A microphone bar flashes and goes away, and the request still waits.
Trying again does the same. Only the left Option key answers, and nothing says so.

## Details

`alt_digit` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:6743`) prints the Option symbol without a side. Right
Option is the default dictation key, and a recording starts as soon as it goes down
(`crates/gui/farhelm-gui/src/actions.rs:944-956`). The next key cancels the recording and is used up. The test
`voice_cancel_precedes_permission_answers` (`session_pane/tests.rs:3631-3690`) pins that Right Option with 1 answers
nothing and that the left key does.

While the key is held, the microphone bar explains how to cancel the recording, but nothing explains the missing answer.
The docs say `Option+1` without a side (`agents/antigravity.md` and `using/keyboard-shortcuts.mdx`).

A fix would name the other side in the hint, such as `left ⌥1–3`, while the dictation key is an Option key. A note in
`website/docs-notes.d/` can carry the same to the docs.

Confidence: confirmed from source and that test. Suggested bucket: `other`: the left key and a click work.

Possible cover: R-6VHWT says that such a press must not answer a permission request, which is right. It doesn't accept
that the request advertises the key.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
