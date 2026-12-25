# The error for an interrupted checkout says what Farhelm will not do, and not what the user can do

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user presses Ctrl+C at a Git sign-in prompt or during a slow install in a new checkout, or the host reboots during the
clone. The session ends in "Error" with "checkout preparation did not finish before its terminal stopped; clone and
post-clone hook will not be repeated automatically". That does not say that the folder may be incomplete or that the way
on is to launch a new checkout and delete this session.

## Details

`interrupted_preparation_detail` (`crates/farhelm-supervisor/src/service/status.rs:819-840`) builds three variants; two
speak of missing or unreadable "checkout preparation evidence". The app draws the text as it is
(`crates/gui/farhelm-gui/src/session_list/status.rs:444-448`). Settings calls the hook the "post-clone command".

Ctrl+C reaches this text because the setup process and Git share a process group (`launch.rs:3344-3356` runs the child
with an ordinary `Command`), so the setup process ends with its child before it can write its own report. The recovery
card does not use the detail and guesses at a cause (`session_pane/card.rs:281`). The Restart refusal for the same state
is as bare: "checkout preparation is not Ready; restart will not repeat clone or hook" (`service/core.rs:13457-13460`).

A fix shares one sentence between these places, such as "Cloning acme/app was interrupted, so its folder may be
incomplete. Use Clone to start again on a new checkout." `launch.rs:2943-2955` already gives similar advice, where the
user does not see it.

Confidence: confirmed from source. That Ctrl+C takes this route was read, not tried.

Suggested bucket: `other`. Nothing is lost, and someone who pressed Ctrl+C can guess part of the cause.

Possible cover: `R-9MZ90` requires that setup is not repeated automatically and says nothing about the words. `R-0GZCQ`
asks for actionable errors.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
