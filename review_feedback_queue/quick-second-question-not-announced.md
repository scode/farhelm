# A second question right after an answer is never announced

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks to run a command. The user allows it and switches to another session, or leaves the desk. A second later
the agent asks its next question. Farhelm looks at the screen every two seconds and sees one long wait, which the user
has already dealt with. The row stays red, but the bell does not ring and the phone gets nothing, so someone who relies
on either comes back much later to an agent that has been stuck since they left.

## Details

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source and contract
analysis only; nothing was run.

Suggested bucket: `other`. The row does stay red. The missed bell or alert is final for that question.

The sampler runs every two seconds, less often per session on a host with many (`TICKER_INTERVAL` in
`crates/farhelm-supervisor/src/service/ticker.rs`). When it sees Waiting before and after the answer, the listed status
does not change, so nothing reaches the app or the helm. The app rings only when the status before was not Waiting
(`crates/gui/farhelm-gui/src/sounds/rules.rs`, `events`, about 245). The helm sends one alert per waiting spell
(`crates/farhelm-helm/src/ntfy.rs`, `Policy`, about 255-285), and typing the answer withdraws that spell's alert
(`note_attention`, 820). When the alert had already been sent, the spell is used up as well.

Agents often ask for several commands in a row, so two questions close together are ordinary.

A directly integrated agent has an exact status, but the helm reads it on combined hints, so a very short Running
between two questions can be missed there too. Two requests open at the same time are one wait throughout.

Verify with a sampler test in which two different questions follow each other in consecutive samples, and by reading the
two policies.

Fix: let the user's own Enter in a waiting session end the spell in the helm, and announce the session again if it still
reads waiting some seconds later. The alternative is to remember the question's text and treat a different one as a new
wait.

Confidence: likely. The missing change and the withdrawn alert are confirmed from source; how often agents ask again
that fast was not measured. Possible cover: R-5M4P1 (`CONTRACT/notifications-alerts.md`) says "once per waiting spell"
and that leaving and re-entering waiting starts another. It does not mention a second question within one observed
spell. R-8XZ82 defines typing as attention.
