# A sign-in question disappears after two minutes without warning, and later keystrokes can land in a terminal

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A host asks for a password or a one-time code. The user opens the box, goes to find the phone or password manager, and
starts typing nearly two minutes later. The box vanishes in the middle of the word, with what was typed. Nobody told the
user about a limit, and nothing at that place says that time ran out. The attention list only changes from "Waiting for
sign-in" to "Sign-in needed", which is also what a rejected answer or a cancel looks like. If a session's terminal had
the keyboard before the box was opened, it gets the keyboard back, so the remaining characters and Enter are typed into
the agent's prompt or the shell.

## Details

Suggested bucket: `highest`. It is in `highest` only because I cannot tell whether part of a password typed into an
agent's prompt or a shell counts as an exposed credential. That needs the expiry to fall while the user is typing.
Without that consequence it belongs in `other`, because the user can press Sign in and start again.

The limit is `QUESTION_LIFETIME`, 120 seconds (`crates/farhelm-helm/src/ssh_sign_in.rs:24`). On expiry the helm drops
the question with the step "SSH sign-in question expired" (744-747). The app receives `expires_at` and uses it only for
ordering (`crates/gui/farhelm-gui/src/sign_in.rs:67-78`); the form in `crates/gui/farhelm-gui/src/sign_in_form.rs` draws
no limit. The box closes as soon as its question is gone (`crates/gui/farhelm-gui/src/sign_in.rs:174-185`), and closing
a layer returns focus to what held it before. When several hosts ask at once, each question's time runs from when SSH
asked, while the window opens one box at a time.

The reason survives only in the failure text on the host's session card
(`crates/gui/farhelm-gui/src/session_pane/unavailable.rs:241-252`) and in Hosts under "Last connection error"
(`crates/gui/farhelm-gui/src/hosts.rs:1069-1109`). The website mentions the limit in
`website/src/content/docs/docs/using/manage-hosts.mdx:119`.

Fix: show the remaining time in the box, at least near the end. On expiry keep the box open and inert, say that the
question expired, and offer Sign in again, so that the keyboard does not move. To verify, expire a question in a GUI
test while the field has text and the opener was a terminal, then check focus.

Confidence: confirmed from source for the missing limit, the vanishing box and the missing notice. Likely for the
keystrokes, whose unverified premise is that the terminal held the keyboard when the box was opened, as after a click on
macOS, where a button takes no focus.

Possible cover: R-K0SBY sets the two-minute expiry and explains only why the host then waits. R-S0XCJ
(`CONTRACT/keyboard-focus.md`) accepts that a key can occasionally land in a terminal and does not mention secrets, so
it was not read as covering this.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
