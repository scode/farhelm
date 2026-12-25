# A host reboot loses queued prompts and nothing says they existed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You line up several written prompts for an Antigravity (Farhelm) agent while it waits for an approval, and leave. The
host reboots overnight. The session's card says that a reboot ended the agent and offers Restart. After Restart the
conversation is back, but the waiting prompts are gone, and nothing on the card or in the conversation says that there
were any. You believe the agent has them. The open window was still showing the prompts when the card took its place.

## Details

Prompts wait mostly while a permission request or a form is open, while the agent starts, after a cancel and during a
`/clear`, because this agent takes prompts during an ordinary turn. The queue and its saved copy live in the agent
host's memory, which a reboot ends. The supervisor's own copy (`dropped_queue`,
`crates/farhelm-supervisor/src/direct_agent/runtime.rs:2782` and 3791) is in memory too, so `restart_carry`
(`crates/farhelm-supervisor/src/service/core/direct_agents.rs:869`) has nothing to name.

In the app, `SessionPane::sync` drops the whole set of terminals once the recovery card shows
(`crates/gui/farhelm-gui/src/session_pane.rs:570-590`), and `prune_parked` does the same for a session kept in the
background; its comment says that prompts the set still held go with it (718-727). The card's text
(`crates/gui/farhelm-gui/src/session_pane/card.rs:270-318`) speaks only of the reboot and of Restart and Replace. A
draft that was never sent does survive (`R-F8PMQ`).

To verify: queue two prompts behind a permission request, reboot the host with the window open, read the card, then
Restart and press Up. The loss and the silence are confirmed from source. The Restart after a reboot was not traced end
to end.

A fix could keep the texts the app last showed as waiting when the card replaces the view, put them in the session's
prompt history and say on the card how many prompts the agent never got. Saving the queue durably on the host would also
cover a window that was closed.

Suggested bucket: `highest`, with doubt. Up to 16 prompts the user wrote and Farhelm accepted are lost by an ordinary
reboot. If the exemption for something the user can recreate in a moment covers prompts, this is `high`. Earlier queue
items about lost prompt text chose `highest` for the same reason.

Possible cover: `R-ATSYP` in `CONTRACT/direct-agents.md` says that a prompt "a reboot ended goes unnamed, R-8D35C",
without a reason, and `R-8D35C` speaks only of terminal contents. `plans/queue/keep-typed-messages.md`, which keeps
undelivered prompts for the other endings, lists the reboot as a gap. The user docs state the loss, which does not help
at the moment it happens.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
