# `farhelm agent notify` says "Notified the user." when no phone alert was sent

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent that needs its user runs the notify command and is told "Notified the user." By default nothing is pushed to
anyone: the session is only marked as waiting inside the app. The agent stops and waits, and tells the user in its
transcript that they were notified. A user who turned phone alerts on, but left the separate switch for blocked agents
off, comes back hours later to find that nothing reached them.

## Details

`crates/farhelm/src/main.rs:2792` prints the line for every success. The helm's `notify_blocked`
(`crates/farhelm-helm/src/agent_requests.rs:1358-1402`) always answers an empty `Notified`, whether or not an alert goes
out. The alert needs the master switch, a topic and `notify_blocked`, which is off by default while `notify_waiting` is
on (`crates/farhelm-proto/src/ntfy.rs:238-272`). So neither the agent nor the user can tell the two results apart.

The command's help and its line in the agent manual do say that an alert is sent only "if they turned blocked alerts
on". The condition is therefore documented, but the printed result still claims delivery.

Fix: have the reply say whether an alert was queued, and print for example "Marked this session as waiting for the user.
No phone alert was sent: alerts for blocked agents are off in Settings." Without a protocol change, "Marked this session
as waiting for the user." would be true in both cases.

Suggested bucket: `other`, because the condition is documented and the app does mark the session. It is close to `high`,
since it misleads exactly when the user is away.

Confidence: confirmed from source.

Possible cover: R-GXX3A (`CONTRACT/agent-cli-core.md`) says that notify marks the session, sends the alert "when that is
on", and prints one confirmation line. It does not accept a line that hides a switched-off alert.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.

The line comes before the grace period, quiet hours, the rate limit and the send have decided anything. R-P9EN0 is the
rule to compare.
