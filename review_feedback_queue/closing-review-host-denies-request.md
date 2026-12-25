# Closing the Add host dialog after Review host… declines the agent's request without saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks to add a host. Its card offers "Review host…", with the help "Review the host details before adding it",
and a separate Deny. The user opens it, wants to check the address elsewhere first, and presses Escape or Cancel,
expecting the card to be waiting. The card is gone. The agent has been told that the user declined, and its instructions
tell it not to retry unless asked. The dialog said only "Close without adding a host".

## Details

Bucket: `other`. The agent can be asked to try again, and nothing else is lost.

`AddHostDialog::dismissal` (`crates/gui/farhelm-gui/src/hosts/add.rs:846-905`) answers Deny while the request waits. The
help is the same constant as for the user's own add (`add.rs:133`, used at `1553` and `1617`), and the lines the dialog
adds for an agent's request (`approvals/host_add.rs:163-196`) do not mention it. The tunnel warning opened from a link
card behaves the other way: closing it leaves the request waiting (`approvals/tunnel.rs:89-91`).

A fix lets Escape and the header close return to the waiting card and makes declining its own button. The smaller fix
labels the button Deny and says in the help that the agent is told.

Confidence: confirmed from source.

Coverage: `R-DJJX6` says "Cancel, the header close and Escape answer Deny through the ordinary approval route". It gives
no reason and says nothing about telling the user. `review-host-double-click-advises-denying.md` in the queue touches
the same denial through a second press on the card, so fix the two together.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
