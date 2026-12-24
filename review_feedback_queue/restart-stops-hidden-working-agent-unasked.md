# Restart of a session shown as ended can stop its still-working agent without asking

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When Farhelm has lost track of a session's live agent and lists the session as ended, pressing Restart stops that agent
with no warning, even if it is in the middle of work. Restart normally asks before stopping a working agent.

This happens after an older copy of the supervisor's database is restored, for a session restarted since that copy was
made.

## Details

Bucket: `highest`. One click on a session shown as ended stops a working agent without the promised question, and its
work in progress is lost. The route is established from source, since the app itself advises the restore. Uncertain: the
conversation survives and only the current turn is lost, so triage may read it as high.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-core-hosts-1/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-BQ832 states the choice for directly integrated agents with no runtime ("no status that
reads as working, so it asks no consent to stop that agent"), and R-ZHVGQ stops an unknown agent unasked. Neither covers
a terminal session listed as ended. R-RZ3CE gives the reason for stopping such a program, not for doing so unasked.
Against a drop, R-9BG71 (`CONTRACT/destructive-consent.md`) says "a Restart whose prompt did not say it stops a running
agent is refused if the agent is working", and its exception names only an idle, waiting or unknown agent. The reviewer
proposed a drop.

`restart_session` (`crates/farhelm-supervisor/src/service/core.rs`) computes alive_pid once, from the terminal the
session holds, and passes alive_pid.is_some() to both consent checks (core.rs:13615 and 13644).
settle_outstanding_launches (host_restart.rs:575-693) can find a program running in a host the session does not hold,
and returns it as a sweep root. The second check runs after that but ignores outstanding.roots, so with no held terminal
it always passes, and the else branch sweeps those roots.

`refuse_unconsented_stop` (`core.rs:4007`) also reads the session's published status, which says ended here, so passing
the roots alone would not make it refuse.

Route: `supervisor.db` is restored from an older copy, as the desktop app's identity-mismatch message advises
(crates/farhelm-desktop/src/lib.rs, around 1647-1665), while a session restarted after that copy still runs. The reload
records a previously Running row as ended (core.rs around 7604-7635).

The reload does not recognize a host at a later launch generation than the restored row, so nothing tells the user that
the agent still runs (`service/core/host_handover.rs:776-792`).

Not a second route: a Restart whose outcome was ambiguous keeps a launching row with no terminal (R-ZWW0Y), so its
status reads unknown, which R-ZHVGQ stops unasked, and a reload finds that host by its tag.

Loss: the turn in progress. The conversation is resumable from whatever identity the restored row holds.

Rule text: R-9BG71 (`CONTRACT/destructive-consent.md`) says that "a Restart whose prompt did not say it stops a running
agent is refused if the agent is working", with an exception only for "an idle, waiting or unknown agent".

How to verify: read the cited lines. What a fix looks like: when the settle returns a running program and the request
carries no consent, refuse with the same Conflict so the app asks.

Its status would have to be read from that host, or treated as working, for the refusal to follow R-ZHVGQ. Not recording
an exit for such a session at reload would remove this route as well.

Confidence: confirmed by source reading that the stop happens without a consent check; nothing was executed.

Possible cover: `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` R-BQ832, on settling the current launch's own
host when no runtime holds it: "no status that reads as working, so it asks no consent to stop that agent
(`CONTRACT/sessions-restart.md`, R-ZHVGQ: an unknown one is stopped unasked)". `service/core/host_launch/CONTRACT.md`
R-RZ3CE orders the consent check before the settle and gives the reason for the stop: "left running, its agent would
resume the conversation beside the new one, and nothing would end it until Delete". The first is about directly
integrated agents, and neither covers a session listed as ended rather than unknown.
