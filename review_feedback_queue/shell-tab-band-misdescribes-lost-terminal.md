# The message on an unreachable shell tab blames a "host" and tells the user to restart a "supervisor"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When Farhelm cannot reach the process behind a shell tab, a red band on the tab says "Detached: this terminal's host
could not be adopted yet (the terminal host stayed busy); the supervisor keeps trying, and an attach can work once it
has". Everywhere else in Farhelm a host is a machine, so the user looks for a machine or network problem that is not
there. For lasting problems the band says that the terminal cannot be read "and will not be until the supervisor
restarts". Most users do not know what the supervisor is, and for some of these problems restarting it changes nothing.

## Details

Bucket: `other`. The state is uncommon and the failure itself is reported; the words send the user the wrong way.

Location: `host_attach_refusal`, `crates/farhelm-supervisor/src/service/handlers.rs:1732-1752`. The helm passes the text
on for a shell tab (`refused_attach_notice`, `crates/farhelm-helm/src/terminal.rs`), and the app draws it after
"Detached: " with a Reconnect button (`crates/gui/farhelm-gui/src/terminal/chrome.rs`, `StreamState::Detached`).

The lasting text is used for every reason whose `may_pass` is false
(`crates/farhelm-supervisor/src/hosts/terminal.rs:633`). The comment on `may_pass` says that these reasons "stay as they
are until something changes outside this supervisor". A restart does look again at a terminal that could not be
identified at startup. It reads the same bytes again for a saved screen that cannot be restored, and it meets the same
protocol version again. For those made by a newer Farhelm, the remedy is to update Farhelm on that machine; the program
in the tab is still running. Stop and Restart of a chat agent already give that advice (`service/core/direct_agents.rs`,
the docs of `RefusedAction` and its refusal, which also say why restarting is never suggested: the app offers no control
for it on a remote host).

How often a saved screen or protocol from a newer Farhelm occurs is not established. At this commit only one
saved-screen format exists, so that case waits for the next one.

The words will soon reach more people. The plan `hosts-reconnect-with-reasons` shows this same text on the reconnect
card of a session's main terminal, from `reconnect-card-hides-host-refusal-reason.md`. It does not change the text.

Other failures use the same vocabulary, for example "starting the session's terminal host: the terminal host did not
start" for a launch or Restart on a strained machine (`crates/farhelm-supervisor/src/hosts/spawn.rs`,
`service/core/host_launch.rs`). Whether the window shows that one unchanged was not traced.

How to verify: read the functions above; not executed.

Fix: say what the user knows, for example "Farhelm can't reach this terminal right now. It keeps trying; choose
Reconnect in a moment." Word a lasting problem by its reason, and advise updating Farhelm on that machine where a newer
version wrote the state. Keep the word host for machines.

Possible cover: none that accepts it. R-6GBV1 calls terminal hosts "an implementation detail, not an interface", which
speaks against the wording. R-0GZCQ asks for failures to surface.

Confidence: confirmed from source for the texts and their path to a shell tab. From the whole-product user-experience
review; two reviewers reported it.

Similar refusals come from `crates/farhelm-supervisor/src/service/core.rs:15572-15581`, which quotes a session ID, and
from `crates/farhelm-supervisor/src/service/core/host_tabs.rs:1012-1023`. One reason prints the name of a constant:
"more than EVENT_QUEUE_LIMIT of events went unread" (`crates/farhelm-supervisor/src/hosts/client.rs:350`). Quitting the
app does not restart the supervisor either, so the advice has no control behind it. R-YP71A asks such a message to say
what can help.
