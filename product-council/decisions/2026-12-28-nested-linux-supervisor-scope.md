# If you launch the Linux desktop app from inside a Farhelm session, should stopping that session also stop the local supervisor?

- Outcome: confident
- Reserved: no
- Asked by: triage of nested-linux-supervisor-scope.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: partly 2026-12-28

## The question

On Linux, the desktop app has no installer yet and is run directly from a build. If you launch that desktop app from
inside an existing Farhelm session (such as a session's shell tab), it starts a local background service (supervisor) to
manage your local sessions. Later, if you stop, replace, or delete that enclosing session (or close the tab you launched
the app from), Farhelm stops everything started inside that session—both the desktop app window and the local background
service it started.

If that local background service was carrying out the Stop, the desktop window closes without finishing its usual
confirmation while the enclosing session still stops. Your other local sessions keep running on their own, and reopening
Farhelm restarts the background service and reconnects to them, so no other sessions' work is lost.

The choices were to keep today's behavior and explain in Farhelm's written rules why it is accepted; to start the Linux
desktop app's local background service in its own separate process group so stopping the enclosing session leaves it
running; or to make no change.

## As the user

I build Farhelm on Linux, launch the desktop app from a shell tab inside a Farhelm session, and later stop that session.
I expect the window I started in that tab to close, as anything started there does. Having the local background service
stop too—closing the window mid-action—is a minor surprise, but when I reopen Farhelm my other sessions are still
running and reconnect.

## Decision

Keep today's behavior and explain in Farhelm's written rules why it is accepted.

What the user would still run into:

- Stopping, replacing, or deleting the session that launched the Linux desktop build (or closing that shell tab) also
  closes the desktop window and stops the local background service it started, sometimes before the action finishes
  reporting its result (and replacing a session with a new one can be cut off before the replacement finishes). Even if
  you quit the nested desktop window cleanly beforehand, its local background service stays tied to the enclosing
  session and still stops with it. Reopening Farhelm restarts the service and reconnects to other local sessions.

The interruption to the local background service is avoidable by starting it detached from the enclosing session (though
the desktop window launched inside the session would still close). It was considered small because it affects only
uninstalled Linux development builds launched from inside a session, loses no other sessions' work, and recovers on
reopen.

Starting the local background service detached now was turned down because Linux desktop installation and service
hosting are deliberately deferred; adding Linux-only startup code and a fallback for systems that cannot detach adds
complexity that a proper installer would likely replace, and still cannot keep the nested desktop window itself open.

## Why

No other sessions lose work: every Linux session runs in its own isolated group (`R-CEY1Z`), so other sessions keep
running and reconnect as soon as Farhelm reopens.

In addition, this only happens when launching a Linux desktop build inside a session and having that launch start a new
supervisor (ordinarily an already-running supervisor is reused). Putting the local supervisor into its own transient
systemd user scope (`crates/farhelm-desktop/src/lib.rs`, ~80 to 150 lines) adds a separate Linux-only startup and
fallback path while Linux desktop installation remains deferred (`R-8QWNH`, `R-G90Z4`). Writing down the reason also
clears the unexplained `(accepted)` summaries in `R-FF6BP` and `R-SRER9` so reviews stop flagging them.

Note one factual correction to the brief pointed out by Member B: Restart leaves separate shell tabs running, so
restarting an agent does not stop a desktop app launched from a separate shell tab; stopping or deleting that session,
or closing the tab itself, does.

## Where the members differed

All three chose keeping today's behavior and recording why in the first round, so there was no debate. B corrected the
brief's detail about Restart leaving separate shell tabs running, and A and B suggested revisiting this if Linux gets an
installed desktop workflow. The best argument against is that losing the background service managing other local
sessions is surprising even when those sessions survive—especially if you already closed the nested window and reopened
Farhelm elsewhere.

## Members' answers

### A, first answer

#### As the user

I build Farhelm on Linux, start the desktop app from a shell tab inside a Farhelm session, and later stop that session.
I'd expect the app I started there to close, as anything started in that tab does. I might be surprised that the
background part went too, but I'd reopen Farhelm and find my other sessions still running.

#### Decision

Keep today's behavior and write down why it's acceptable: other sessions keep running, and reopening Farhelm reconnects
to them.

#### Why

Nothing the user made is lost, and recovery is one obvious step. The rules require every Linux session to run in its own
process group, which is why the others survive.

Only people running a development build can reach this. You deferred Linux desktop installation, and how the background
part is hosted belongs with that work. A separate group now would add a second way of starting it, plus a fallback, that
a proper installer would probably replace.

The rules already say "accepted" in two places without a reason. A few sentences would stop reviews from raising it
again. They should also say to revisit this when Linux gets an installer.

#### What the user would still run into

- Stopping, restarting, replacing or deleting that session closes the app and its local background part, sometimes
  before the action reports a result.
- A Restart or Replace may be cut off partway, so I'd have to finish it after reopening.

Neither limit is fundamental. Starting the background part in its own group would keep it running. A typical user
wouldn't meet this, because there is no installed Linux desktop app.

#### Doubts

If the Linux desktop app ships before hosting is designed, this should be reopened.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I’m developing on Linux and launch a new desktop build from a Farhelm shell tab. Closing the tab taking down a window I
launched from it makes sense. Losing the service managing my other sessions is more surprising, particularly if I’ve
already quit that window and reopened Farhelm elsewhere.

I’d care most about whether my other agents keep working and whether I can get back to them.

#### Decision

Accept and explain the limitation for the current Linux desktop build. Keep other sessions running independently and let
reopening Farhelm restore management of them.

#### Why

This requires launching the desktop build inside a session and having that launch actually start a supervisor.
Ordinarily an answering supervisor is reused.

The supervisor already detaches from the terminal and sheds session markers. Neither moves it out of the enclosing
systemd scope. Giving it independent service hosting would introduce another startup and failure path while Linux
desktop installation remains deliberately deferred.

One correction to the brief matters here. Restart leaves separate shell tabs running. Restarting the agent won’t cause
this when the app was launched from such a tab. Ending the tab’s own scope will.

#### What the user would still run into

The window can disappear before reporting the result, and management of other local sessions can be interrupted until
reopening. Quitting the nested window first doesn’t move its supervisor elsewhere.

Independent hosting would avoid the supervisor interruption. The unusual launch arrangement, build-only distribution and
survival of other sessions make this a small limitation today.

#### Doubts

I would reconsider when Linux desktop installation becomes a supported everyday workflow.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

On Linux, Farhelm's desktop app has no installer yet and is run directly from a build. If I launch that build from a
shell tab inside an existing Farhelm session and later stop or delete that session, Farhelm stops everything started
inside it—both the desktop window and the local background service it launched. My other sessions keep running, and
reopening Farhelm restarts the service and reconnects to them. The window vanishing mid-Stop without a confirmation is a
minor rough edge, not lost work.

#### Decision

Keep today's behavior and explain in Farhelm's rules why it is accepted until Linux gets a proper desktop installer.

#### Why

No other sessions lose work: every other session runs in its own Linux process group (`R-CEY1Z`) and reconnects when
Farhelm reopens. Starting the local supervisor in its own transient systemd scope (Option B, ~80–150 lines) adds
Linux-only launch plumbing for an uninstalled build run from inside a session, and still cannot prevent the desktop app
window itself from closing mid-Stop. Proper Linux service hosting belongs to the future Linux desktop installer
(`R-8QWNH`, `R-G90Z4`). Adding the missing explanation resolves the unexplained `(accepted)` summaries in `R-FF6BP` and
`R-SRER9` so reviews stop flagging them.

#### What the user would still run into

Stopping a Farhelm session from which you launched a Linux desktop build also stops the local background service it
started until you reopen Farhelm. This is avoidable by placing the local supervisor in its own systemd scope (Option B),
though the desktop window itself would still close; it is small because it affects only uninstalled Linux builds
launched inside a session, loses no other sessions' work, and recovers on reopen.

#### Doubts

None.

Option: A Confidence: confident Limits: small

## Maintainer review

The maintainer partly agreed: "The missing stated reason is that this is a completely unsupported operation that makes
no sense to support and add complexity for doing to begin with."

In triage they chose "Explicitly accept this in the specification with its reason", with the note: "The spec needs to
say that starting a Farhelm desktop application or any other component manually within a Farhelm session is simply
unsupported. If we can cheaply and trivially refuse that with a nice error message, we do so, but we do not add
significant complexity to deal with this case."

The council's reasoning focused on Linux desktop installation being deferred, and A and B suggested revisiting this once
Linux gets a desktop installer. The maintainer instead treated manually launching the desktop app or another Farhelm
component inside a Farhelm session as unsupported in general, leaving out any plan to revisit it for a future installer.
