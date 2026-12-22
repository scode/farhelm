---
kind: fixed
---

In an Antigravity (ACP) session, a stray carriage return at the very end of a reply, a command, a notice or a changed
line is now shown as `<U+000D>`, in the transcript and in the permission bar. It used to be left out, so a command or an
edit that ended in one looked the same as one that didn't.

Carriage returns anywhere else in the text were already shown. One that is part of a Windows line ending still isn't,
because that is an ordinary line break. The plan's own release note says none is needed, so the curator may leave this
out.
