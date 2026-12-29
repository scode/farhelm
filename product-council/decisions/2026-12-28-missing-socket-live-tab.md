# If a live shell tab's private connection file disappears externally, should Farhelm keep guarding against killing it?

- Outcome: confident
- Reserved: yes, a live shell process can be killed if its private connection file is removed externally
- Asked by: triage of trailing-stop-end-older-live-shell.md, trailing-automatic-cleanup-end-live-adopted.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-28

## The question

Suppose you have a session with a shell tab running a command, and something outside Farhelm deletes that tab's private
connection file inside Farhelm's private state folder while the shell is still running. No shipped Farhelm action
deletes a live tab's private connection file, and normal system housekeeping does not clean that folder.

Once that file is gone externally, two things can happen:

1. If Farhelm's connection to that already-running tab drops and it tries to reconnect automatically, Farhelm marks the
   tab gone without checking whether the shell is still alive, and automatic dead-tab cleanup ends the still-running
   shell with no click from you.
2. While that tab is temporarily hidden from the tab strip because its connection file is missing, if a second shell tab
   is still visible and you click **Stop** → **Confirm stop** (whose question counts only the 1 visible tab) before
   background cleanup re-checks hidden tabs, Farhelm closes both the visible tab and the hidden live shell.

The choices were to treat missing private connection files as unsupported in Farhelm's written rules and add no more
recovery code; to close both holes so live tabs with missing connection files are always protected; to fix only
automatic cleanup without user action while accepting Stop when another tab is visible; or to make no change.

## As the user

I have a build running in a shell tab. For either of these to happen, something outside Farhelm has to reach into
Farhelm's private state folder and delete one of its internal connection files while the shell is still alive. Neither
Farhelm nor ordinary system cleanup removes files there. If an outside tool or I delete a program's private files while
it is running, losing that shell is frustrating, but I do not expect Farhelm to guarantee recovery from tampering with
its own private state.

## Decision

Treat missing private connection files as unsupported, add no further recovery code, and clarify Farhelm's written rules
so the narrower missing-file checks that already exist for starting tabs and zero-tab Stops are not read as extending to
these externally deleted files.

What the user would still run into:

- After something outside Farhelm deletes a live shell tab's private connection file, automatic reconnect cleanup can
  end that running shell with no click.
- Confirming **Stop** while another shell tab is visible can close the hidden live shell even though the confirmation
  counted only the visible tab.

Both limits are avoidable—checking whether the shell process is still alive before automatic cleanup ends an
already-connected tab and reconciling hidden tabs on Stop even when another tab is visible would remove them. They were
considered small because reaching either state requires external deletion of files inside Farhelm's private state
folder, which no shipped Farhelm action or normal system cleanup performs.

Closing both holes (or closing only automatic cleanup) was turned down because Farhelm's rules already exclude external
removal of private connection files from every guarantee and advise against adding recovery complexity for it.

## Why

Neither failure happens in ordinary Farhelm use: no shipped Farhelm action or normal system cleanup deletes a live shell
tab's private connection file, so reaching either state requires external tampering with Farhelm's private state folder.
In the multi-tab Stop case, the user has also already confirmed closing the session's open tabs (matching the 2026-12-28
ruling on late tabs).

In `registry.rs` and `client.rs`, `confirm_with_process` checks the process table and classifies an uncertain or
still-running terminal host as `Unavailable` rather than `Gone`, so a live shell tab becomes `Gone` only when its socket
file is unlinked externally. `R-EQ4P1` explicitly places external socket removal outside every Farhelm guarantee and
forbids adding code to detect or recover from it—a rule the maintainer reaffirmed on 2026-12-24 (`#6612`).

The tension arose because `#6867` added partial missing-socket checks for startup placeholders (`R-7FHN1`) and zero-tab
Stops (`R-JGQCF`), whose wording read like a broader promise and invited follow-up reports for adjacent routes. Keeping
those existing checks while clarifying in the spec that they do not extend to externally removed sockets avoids adding
30 to 160 lines of recovery machinery around uncertain process state and hidden-tab reconciliation strictly for external
tampering.

## Where the members differed

All three chose treating missing private connection files as unsupported in the first round, so there was no debate. A
and B both noted that if real evidence ever showed these files disappearing without outside interference, this decision
should be reopened immediately. The best argument against is that killing a live shell with no user click—or closing
more tabs than a Stop confirmation counted—is severe if the file ever vanished unexpectedly.

## Members' answers

### A, first answer

#### As the user

I have a build running in a shell tab, and something deletes a file from Farhelm's private folder. I can't think of an
ordinary reason for that. Nothing in Farhelm does it, and I'd have no reason to go in there. If a cleanup tool did, I'd
be annoyed to lose the build, but I'd expect deleting a program's private files to break things.

#### Decision

Treat a missing private connection file as unsupported and add no more recovery for it. Correct the written rules so
they no longer suggest that these two cases are protected.

#### Why

Your rule already says that removing these files is outside every guarantee, and that no code should be added to detect
or recover from it. You reaffirmed that on 24 December. This is the same situation reached by two more routes.

Killing a live shell is serious, so I looked for an innocent cause. The files live in Farhelm's own data folder, not in
a temporary folder the system cleans. I found nothing in Farhelm that knowingly removes one while its shell is alive.

The trouble comes from a recent change that added partial protection, and its rules now read like a general promise.
Each partial guard invites a report about the next gap. The existing checks can stay, but the rules should say they are
extras and don't extend to these cases.

#### What the user would still run into

- A shell whose connection file was deleted can be ended without a click.
- Stop can close one more tab than its question counted.

Neither limit is fundamental. Checking that the shell is alive before any cleanup would remove both. A typical user
wouldn't run into either, because something must first delete Farhelm's private files.

#### Doubts

If a real report shows these files vanishing without outside interference, this should be reopened at once, starting
with why they vanish.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

If a shell running a long command disappears during reconnection, I’d be angry to discover Farhelm killed it without
asking. I’d also expect a warning about one terminal to account for the terminals I already had open.

I can’t identify an ordinary Farhelm operation that removes a running terminal’s private connection file, though. A lost
network connection alone doesn’t do that.

#### Decision

Keep the existing protections and explicitly document their limits. Don’t extend recovery to cover external removal of a
live terminal’s private connection file.

#### Why

The distinction that matters is how the file disappeared. Farhelm already deals with ordinary failed connections,
unresponsive terminals and supervisor restarts. The two reported sequences require an additional intervention in private
state that the maintainer explicitly excluded from support.

The current checks protect some of those cases incidentally. That’s worth preserving, but extending them would add
decisions about uncertain process state and when hidden tabs should return or block cleanup.

The earlier ruling about late-opening tabs gives some support to closing all terminals after consent. It doesn’t settle
automatic cleanup or an older hidden tab. The external interference is what decides both cases for me.

#### What the user would still run into

After that interference, automatic cleanup can kill a live shell, and Stop can close more tabs than counted. Checking
the previously connected process before cleanup and reconciling hidden tabs before Stop would reduce both risks. I see
no reason a typical user’s private connection files would be removed while their shells remain alive.

#### Doubts

Evidence that ordinary Farhelm use or routine operating-system housekeeping can produce this state would change my
decision.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

I have a session with a running shell tab. For either failure here to happen, something outside Farhelm has to delete
that tab's private connection file inside Farhelm's own state folder while the shell is still running. Neither Farhelm
nor normal system activity deletes files there. If an external tool or I manually delete Farhelm's private internal
state files while it is running, I do not expect Farhelm to guarantee recovery.

#### Decision

Treat missing private connection files as unsupported, add no further recovery code, and clarify Farhelm's rules so the
two existing partial checks are not expected to extend to these cases.

#### Why

In `registry.rs` and `client.rs`, `confirm_with_process` checks the process table and classifies an uncertain or
still-running host as `Unavailable`, not `Gone`, so a live shell tab only becomes `Gone` if its socket file was unlinked
externally. `R-EQ4P1` explicitly puts external socket removal outside every Farhelm guarantee and forbids adding code to
detect or recover from it—reaffirmed in `#6612` on 2026-12-24. In the multi-tab Stop case, the user also already
confirmed closing the session's open tabs, matching the 2026-12-28 precedent. Options B and C add 30–160 lines of
recovery machinery strictly for external tampering with Farhelm's private state folder.

#### What the user would still run into

If something outside Farhelm deletes a live shell tab's private connection file, automatic reconnect cleanup can end
that shell without a click, and confirming Stop while another tab is visible can close the hidden shell while counting
only visible tabs. This is avoidable via Option B, but small because no shipped Farhelm action deletes live sockets and
a reasonable user does not delete files inside Farhelm's private state folder.

#### Doubts

None.

Option: A Confidence: confident Limits: small

## Maintainer review

The maintainer agreed: "Another instance of the user's environment being manipulated in such a way that is effectively
arbitrary corruption of Farhelm-owned state, which we do not add complexity to protect against".

In triage they chose "Treat missing private connection files as unsupported in the specification". No council suggestion
beyond the chosen option was left out.
