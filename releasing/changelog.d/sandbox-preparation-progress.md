---
kind: changed
---

The session launcher now says when a launch may have to prepare a recipe's snapshot first, which takes about a minute
and uses a billed temporary sandbox. While that runs, the progress message at the bottom of the window shows what it is
doing and why, instead of cutting the reason off.

Preparing happens on a recipe's first use, after a rebuild or a Farhelm update, and when the prepared snapshot is more
than 24 hours old. The note is an estimate: another launch can finish the preparation first. For containers, the same
message now shows the latest line of the image build.
