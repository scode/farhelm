# After a mistyped password, nothing where the user typed it says that it was refused

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user answers a sign-in question from the attention list, mistypes the password and presses Send. The box closes
exactly as it does when the answer is right. A moment later the host reads "Sign-in needed", the same words as after a
cancel, an expired question or a dropped connection. Pressing Sign in opens the same empty question with nothing about
the last try. When SSH asks for a key passphrase again within the same attempt, the box simply reappears empty. The user
cannot tell a typo from a server that takes no passwords, and may use up tries that count toward a lockout.

## Details

Suggested bucket: `other`. It is a common slip, but signing in again is offered beside it and the reason can be found
one or two clicks away.

SSH gets one password try per attempt (`crates/farhelm-helm/src/ssh.rs:134` and 376). Every failure after a question
becomes the same `SignInNeeded` state (`crates/farhelm-helm/src/ssh_sign_in.rs:775-777`), although the step already
tells an expired and a cancelled question apart (745-763). A question carries only SSH's prompt (725-741), so the "try
again" text that SSH prints between two prompts is not shown. The attention row uses the bare phase words
(`crates/gui/farhelm-gui/src/session_list/attention.rs:316-358`), and the phase says "SSH sign-in did not finish."
(`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:607`). SSH's own words remain on the unavailable session card and
in Hosts details.

Fix: carry the outcome of the last attempt (refused after an answer, cancelled, expired) and word each, for example "The
host did not accept that answer. Choose Sign in to try again." Show the same line above the next question for that host,
and above a question that repeats within one attempt.

Confidence: confirmed from source for what Farhelm carries and shows. The exact text that SSH prints after a refusal was
not checked.

Possible cover: R-K0SBY groups the outcomes under "Sign-in needed" and explains why Farhelm then waits. R-JPHQX fixes
the row's words. Neither accepts that the refusal goes unsaid. The unannounced expiry is a separate item from the same
review and could share the fix.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
