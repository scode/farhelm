# Escape can cancel a newly released prompt without ever showing its stop or ten-second warning

Reviewed commit: b2f2c196c82cd9383719f259a579525e9f4e45fa

## TLDR

If a message starts between joining the queue and the host receiving Escape, the agent can continue working without the
promised stop warning.

## Details

Review messages-6/l3 at b2f2c196c82cd9383719f259a579525e9f4e45fa (#6722). History pins the introduction of the timer
cleanup there at view.rs:3575, with listing settlement at 3709, Escape at 4591 and acp.rs:3709 already matching the
released turn. Reviewed commit c664df93f8ccc23f61b7992cc5199504a06aba34 changes the Escape contract but inherits the
clock loss. Attribution correction after comparing its parent 5d8f9419e147966fd1994f6f55130ea92e91b1eb, where
view.rs:4651 already stopped by prompt ID, queue_updated at 3757 removed the send, and settle_stops at 3618 dropped the
timer. The old ACP StopTarget::Prompt also stopped a matching released turn. Treat this as a pre-existing issue retained
in the new take-back path.

Source only. A send during startup queues (crates/farhelm-supervisor/src/direct_agent/acp.rs:5823-5835). Before the
listing reaches the viewer, Escape names it (crates/gui/farhelm-gui/src/direct_agent/view.rs:5060-5084). Startup can
finish and release it before that stop arrives (acp.rs:3576-3597,3510-3528). The host cancels its turn at
acp.rs:3696-3706. The viewer processes the earlier listing at view.rs:3905-3911, making the entry no longer sending
(outbox.rs:114-116,389-394). settle_stops at view.rs:4059,4150-4153 deletes the clock before the echo and turn start can
use it at 3818-3831. The activity line at 10436-10485 never shows the overdue warning. Keep the press time for this ID
until the take-back settles and restore it on release.

Suggested bucket: other, timing-dependent feedback. Confidence: confirmed by source. Synthesis: distinct from messages-4
l3 and lifecycle-4 l5. One Escape on B suffices, with no overwrite. After a previous cancellation A blocks B until A
ends (acp.rs:3539-3564,3737-3749). If A finishes before B's Escape reaches the host, end_turn releases B (3631-3642),
which is then cancelled by ID. If the press beats release B is simply returned. Neither case retries any setting. A
per-ID map alone still fails if the listing deletes its entry.

Possible coverage: R-F20D9 at GUI direct_agent/CONTRACT.md:820-827 says to forget when queued, but a listing predating
the stop does not establish the queue branch. R-ATSYP and R-P2FZ3 govern the actual turn. No explicit acceptance.
