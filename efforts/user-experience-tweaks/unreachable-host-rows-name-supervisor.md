# Sessions on an unreachable host say "Waiting for supervisor" instead of that the host cannot be reached

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user's remote machine is switched off, or the laptop changes networks. Every session on that machine now reads
"Waiting for supervisor". Hovering adds only that this is the session's last-known state. Someone who has not read how
Farhelm is built does not know what a supervisor is. They may think an agent is waiting for approval, or go looking for
a program to restart, when the machine simply cannot be reached. The Hosts panel calls the same condition "Unreachable,
retrying".

The phrase also appears for a few seconds at every start while hosts are connecting, so an ordinary start and a dead
machine look alike.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

`cause` (`crates/gui/farhelm-gui/src/session_list/status.rs:517-519`) gives one phrase for both `Connecting` and
`Unreachable`. The Hosts panel and the attention list use `crates/gui/farhelm-gui/src/hosts/identity/phase.rs:54-55`,
which say "Connecting" and "Unreachable, retrying". `cause_help` (status.rs:554-556) adds no condition and no remedy.
The card over an open session puts the same words in its heading, after "Session unavailable"
(`crates/gui/farhelm-gui/src/session_pane/unavailable.rs:209`), although it explains the condition beneath. In compact
rows the phrase is available only as the hover text of a small clock. A disconnected host differs in the same way: "Host
connection stopped" on the row and "Disconnected" in Hosts.

Tests pin the present words in `crates/gui/farhelm-gui/src/session_list/row_tests.rs:409-412` and
`crates/gui/farhelm-gui/src/session_list/summary_tests.rs:541-546`, and the documentation page
`website/src/content/docs/docs/using/session-list.mdx`, line 24, quotes them.

To verify, compare the two match statements.

Fix: use the Hosts panel's words with the host as the subject, such as "Host unreachable, retrying" and "Connecting to
host". Let the hover say that Farhelm keeps trying and that Hosts has the details. A separate phrase can stay for the
one accurate case, this machine's own supervisor not running.

Confidence: confirmed from source.

Suggested bucket: `other`. It is common, but the row is correctly shown as out of date, and both the open session's card
and Hosts explain more.

Possible cover: R-MYHGM says the cause mark reads, "for example, `Waiting for supervisor`". It uses the phrase as an
example and gives no reason for it, so a fix should update the rule's example.

On the card over the open session these are the largest words. R-08DR0 asks the card to name the cause, which here is
the unreachable host.
