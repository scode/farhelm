# Opening a session whose host is offline clears its unread mark although its output was never shown

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent on a remote machine finishes overnight, and its session is marked as having new output. In the morning the
machine is offline. The user clicks the session, gets a card saying that the host isn't responding, and moves on to
other work. When the machine returns, the session looks as if its result had been read. Nothing reminds the user that
there is something to look at. If the session is still open when the machine returns, its terminal appears and no harm
is done.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

Opening a session records it as seen. `seen_due` (`crates/gui/farhelm-gui/src/session_list/selection.rs:283-302`) sends
that mark for any open session that is unseen and not retired, whether or not the row is stale. The helm accepts the
mark for an offline host. A session opened while its host is away has no terminal to draw, so the user has seen only the
card.

Activity that the helm had not yet received still turns the session unread after the host reconnects. The loss therefore
concerns output the helm already knew about.

To verify, open a stale, unseen session in the list's tests, select another one, and read the seen record after the host
reconnects.

Fix: hold the automatic mark while the open session has no terminal on screen, and send it when the terminal appears.

Confidence: confirmed from source.

Suggested bucket: `other`. The output is intact and reachable, and only the reminder is lost.

Possible cover: R-PB3GC says that the automatic marking applies to every session, "a stale or ended one included",
without a reason. The comments record this as the maintainer's decision of 2026-11-16, made so that a session does not
read as unseen after the user has looked at it (`crates/gui/farhelm-gui/src/session_list/tests.rs:958-966`). When only
the card was shown, the user has not looked at the output, so that reason does not reach this case. A fix would narrow
the decision and should be confirmed with the maintainer at triage.
