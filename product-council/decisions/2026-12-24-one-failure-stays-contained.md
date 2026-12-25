# Should one slow, failed or oversized thing be kept from breaking or blocking everything around it?

- Outcome: confident
- Reserved: no
- Asked by: triage of 29 findings about slow, failed or oversized things, 2026-12-24
- Commit: 230cbcdb142d8aa3223a11827d19fd2810c38fbc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-24)

## The question

One failed status check, one slow host or one oversized message takes down something much bigger: a paid build, a
launch, a host's connection, or your other clicks. For example:

- You build a sandbox recipe (the list of what a new sandbox should contain), which takes many minutes and is billed.
  One failed status check near the end throws the whole build away.
- You check a host whose network has gone bad. For up to 20 seconds, restarts, renames and new tabs on your healthy
  hosts wait too.
- Farhelm keeps a checkout ready to start sessions faster. If somebody has since moved a Git tag in the repository to
  another commit, the launch fails, where an ordinary clone would have worked.
- On hotel Wi-Fi you open a long conversation in the chat view. Farhelm gives up after five seconds and starts over,
  forever.
- A file of more than about 4 MB can fail to attach to a prompt when the host's disk is briefly slow.

Eleven come up in ordinary use now and then; most of the others are rare.

The choices were to fix all 29 (A), to fix the eleven that ordinary use runs into (B), or to leave them (C).

## As the user

I wait 20 minutes for a sandbox I'm paying for, my Wi-Fi blinks, and the build is thrown away. I check one dead server,
and renaming a session on a healthy one does nothing for 20 seconds. On a train, my long conversation never opens.

## Decision

Fix all 29. Most follow from four shared rules:

- A failed check is tried again for as long as the build or launch it belongs to may take. A transfer that is slow but
  still moving, such as a long conversation or an attached file, isn't cut off.
- Slow work on one host never holds up another.
- When a faster way fails, such as the checkout that was kept ready, Farhelm uses the ordinary one.
- A request that is over a size limit is refused with a reason, and doesn't take the host's connection down.

Another of the 29 is the list of containers that Farhelm no longer uses. Today a single host that doesn't answer keeps
the whole list from showing. It will show the hosts that answered and name the ones that didn't. That changes a decision
from November to show nothing, because a partial list would look complete.

What you would still run into:

- A long outage still fails a build, and a long conversation still takes a while on a slow connection. Both are
  necessary.
- If the connection drops while a long conversation is loading, loading starts again. This is avoidable but small,
  because few people would hit it repeatedly.
- Actions on the slow host itself still wait. This is necessary.

## Why

A failed check doesn't mean that the build failed, and a slow connection doesn't mean that a transfer is stuck. Many of
the rare cases share a cause with the frequent ones, so fixing only those would leave the same flaw next door. It is
about 2,080 lines, and several findings share one helper. The riskiest part is letting actions run side by side: actions
on the same session have to stay in order.

## Where the members differed

All three chose this in their first answers, so there was no debate. The best argument against it is that the weakest
cases, such as a launch with a megabyte of options, hardly matter by themselves.

## Members' answers

### A, first answer

#### As the user

I wait 20 minutes for a sandbox build I'm paying for, my Wi-Fi blinks, and it's thrown away. I check one dead server,
and renaming a session on a healthy one does nothing for 20 seconds. On a train, my long conversation never opens. These
are ordinary, and each makes Farhelm the thing in my way.

#### Decision

Fix all 29, as shared rules more than separate patches:

- A failed check is retried until its time limit.
- Slow work on one host never holds up another.
- A shortcut that fails falls back to the normal way.
- A request that is too big is refused with a reason.

The leftover list shows the hosts that answered and names those that didn't.

#### Why

Eleven of these come up in ordinary use, and many rare ones share their causes. Fixing the build check but leaving the
same flaw in starting a sandbox would make no sense to a user. Several rare ones also have no way out, such as Downloads
on an exFAT drive, where saving never works.

The per-host list changes an earlier ruling. Its reason was that a partial list would wrongly suggest the other hosts
have no leftovers. Naming the hosts that didn't answer solves that.

The weakest cases are the launch with a megabyte of options and the emoji in a very heavily decorated terminal. Both are
about 40 lines, and the first follows from the size rule.

#### What the user would still run into

- **A long conversation still takes a while on a slow link:** this is necessary. Farhelm should show that it's loading.
- **If that link drops partway, loading starts again:** resuming partway would avoid it, but needs a new way to continue
  a transfer. Few people would hit this repeatedly.
- **A long Tensorlake outage still fails a build:** this is necessary.

#### Doubts

Letting actions run side by side is the riskiest change. Actions on the same session must keep their order.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I'm building a paid sandbox recipe while working on another host. The connection hiccups near the end. I expect Farhelm
to check again, and I expect to keep working elsewhere while it does.

On a slow connection, watching the same conversation download from the beginning every few seconds is worse than waiting
a minute for it to open.

#### Decision

Fix all twenty-nine. Keep unrelated work responsive, retry temporary failures of status checks, let transfers continue
while they're making progress, and fall back to ordinary checkout preparation when a prepared copy is unusable.

#### Why

A failed observation doesn't establish that a paid build failed. A slow connection doesn't establish that a transfer
stalled. Those distinctions apply across several findings and are worth implementing consistently.

I'd revisit the earlier ruling on leftover containers. Keeping the previous list helps after a successful refresh, but
does nothing the first time I open Settings with one host offline. Show results from responding hosts and name the ones
Farhelm couldn't check.

Keep the checkout fallback safe. Establish that the prepared copy is usable before moving it into the session folder.
Preserve Git's verification settings and any files already moved. Don't repeat a potentially successful launch or
purchase merely because its reply was lost.

#### What the user would still run into

A genuinely stalled connection eventually fails. Farhelm cannot establish the outcome of an unanswered operation until
it can reach the host again.

A damaged permission request may need to be withdrawn and repeated. A destination that cannot safely save a complete
file without overwriting another must produce a visible failure.

#### Doubts

None about the product direction. The fixes should preserve ordering between actions that genuinely depend on each
other.

Option: A Confidence: confident Limits: necessary

### C, first answer

#### As the user

When I kick off a long, billed sandbox recipe build, one dropped network check near the end should never throw the whole
build away. When one remote host goes offline or lags, clicking around on my healthy hosts—restarting, renaming,
filtering, opening tabs, or checking leftover containers—should stay snappy instead of freezing for 20 seconds. When a
speed optimization like a ready checkout hits a moved Git tag, a hook-modified file, or a signed-merge setting,
launching a session should fall back to a normal clone instead of failing. And on hotel Wi-Fi, slow disks, or an exFAT
Downloads drive, opening long chats, uploading files, saving downloads, or deleting a session with a hung shell tab
should just work.

#### Decision

Fix all 29. Transient status-check errors retry until the deadline, slow host work and uploads stop blocking unrelated
hosts or actions, optimizations like ready checkouts fall back cleanly when they fail, leftover containers report
healthy hosts alongside naming unreachable ones, hung shell tabs can be ended through Delete, and oversized requests are
refused instead of dropping the host connection.

#### Why

Option B (~1100 lines) misses half the point and fixes instances instead of patterns: the three failed-poll bugs share
one polling helper and the three ready-checkout bugs share one fallback to a plain clone, yet B fixes only one of each.
Option B also drops deleting a session with a hung shell tab (already agreed by the maintainer on 2026-12-23),
completely broken downloads on exFAT drives, prompting wrappers breaking Codex, terminal output swallowed after an
output gap, an infinite reconnect loop from a keycap emoji, and 25–35 line size checks preventing host disconnects. The
18 extra fixes average ~54 lines each (~980 lines total) with low inherent complexity.

#### What the user would still run into

- Actions targeting a slow or offline host itself still have to wait or time out, and persistent network failures past
  the retry deadline still fail visibly (necessary: the host or network is unavailable).
- Falling back from a ready checkout to a plain clone makes that launch slower, and an undeletable folder on disk still
  uses space until removed manually (necessary: the optimization cannot be reused and the OS refused deletion).
- A large upload on a slow uplink still shares bandwidth with other sessions on that same host, so attaching there can
  be slower, though it no longer loops or times out falsely (necessary: finite link bandwidth).
- Output already dropped during a fast-output gap or a corrupted permission line still cannot be recovered (necessary:
  data is gone or unreadable).

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

## Maintainer review

The maintainer agreed and gave no reason.

In triage the maintainer chose to fix all 29.
