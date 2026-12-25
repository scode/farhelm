# The open session is replaced by another without a word when it is deleted from elsewhere

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user is reading or typing in a session when an agent that may manage sessions, or a `farhelm agent delete` typed in
another terminal, deletes it. The window shows another session in its place, and that session's terminal has the
keyboard. Nothing says that a session was deleted, which one it was, or that the view changed. The two terminals often
look alike, so the user may finish a prompt in the wrong agent, or think that Farhelm lost their work.

## Details

Bucket: `other`. The deletion was permitted and the switch is specified; the silence is the defect. If someone
establishes that a stray Enter approves an action in the next agent, reconsider the bucket.

When the listing proves the open session gone, `SessionList::settle`
(`crates/gui/farhelm-gui/src/session_list.rs:551-660`) calls `selection::open_automatically`
(`crates/gui/farhelm-gui/src/session_list/selection.rs:439`), which opens another session and posts no notice. The
`Notice` kinds in `crates/gui/farhelm-gui/src/notices.rs:25-62` include none for this. The notices bell gets an entry
for an agent's Delete only when the Delete reported cleanup details (R-3SVK0;
`crates/farhelm-helm/src/agent_requests.rs`, about line 3109), so a clean Delete leaves no trace. The test
`a_removal_pushed_from_elsewhere_selects_the_next_session_whose_terminal_takes_focus`
(`crates/gui/farhelm-gui/src/session_pane/tests.rs:453-488`) pins the switch and that the next letter typed reaches the
other session.

R-S0XCJ (`CONTRACT/keyboard-focus.md`) accepts that the next terminal can take the rest of the user's typing, and it
names a Delete from the command line or by an agent. That part is settled and is not reported here. R-6B2BH specifies
the switch and R-9V7NV says outside changes appear on their own. None of them says that the switch may go unexplained.

A fix: when the open session goes away and this window did not ask for it, show a notice that names the deleted session
and the one now shown. A test can extend the one named above. Confidence: confirmed from source.

This came from the whole-product user-experience review. It was read from source and not reproduced.
