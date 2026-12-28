# Which quits and first messages need a warning?

- Outcome: tentative
- Reserved: yes, quitting can lose drafts
- Asked by: landed-plan review of quit-drafts
- Commit: 95537137245ec8a82a43cd918d4ca07fcdf79efc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Can quits from the Mac Dock and app switcher ask about drafts without blocking shutdown? What about a first message
still in the launcher?

## As the user

I quit after a launch fails in the background. The only copy of my first message may be in a form I haven’t reopened.

## Decision

**Mac Quit (tentative)** Investigate whether either route reliably identifies a user quit. Warn only for proven routes.
Let system and unknown requests proceed. If identification fails, document the gap. Unrecognized quits can still lose
drafts, and saving them to disk was declined.

**Launcher writing (confident)** Include edited first messages in exit and update warnings while open, awaiting a reply
or returned after a failure, even behind a notice. Count each once, exclude untouched template text and allow
cancellation. A warning just before success is a small cost of not waiting.

## Why

People expect the same protection when quitting from elsewhere. Guessing wrong could hold up a system update. The app
already holds launcher writing but needs to track it through launch.

## Where the members differed

A moved from implementation to investigation because a missing reason proves nothing. B and C also wanted proof first. A
and B spotted launcher gaps and C joined after checking the handoff. No reliable Mac distinction was established.

## Members' answers

### Q6: A, first answer

#### As the user

I'm on a Mac with half-written prompts in two sessions. I hold Cmd+Tab and press Q on Farhelm, or right-click its Dock
icon and choose Quit. Both are everyday ways to quit, and the first is a keyboard habit. My prompts vanish. Cmd+Q inside
the app would have warned me, so I've learned to trust a warning that isn't there this time.

#### Decision

Quitting from the Dock or the app switcher asks the same question as Cmd+Q. Logging out, restarting or shutting down the
Mac still closes Farhelm without asking.

#### Why

The maintainer already chose to warn before "quitting with unfinished work". Users see one action, Quit, so the route
shouldn't matter.

The executor thought this needed a separate way to recognize a shutdown. macOS appears to supply one: its quit request
carries a reason for logout, restart or shutdown, and none for a Dock quit. Other apps use this
([Rune](https://github.com/anomalyco/rune/pull/2926), [mygo](https://github.com/egoist/mygo/pull/3545),
[Apple forum thread](https://developer.apple.com/forums/thread/94126)).

The cost is a small patch to the bundled Mac window library, which currently has no hook for refusing a quit. It also
needs a path that lets a confirmed quit through, and tests for each reason. The question itself already exists.

#### What the user would still run into

- Logout and shutdown still discard drafts without asking. The maintainer chose that, so shutdown is never held up.
- Force Quit can't be intercepted. This is necessary.
- A script that asks Farhelm to quit looks like a Dock quit, so it would get the question. That is harmless and rare.

#### Doubts

Those sources disagree about where macOS stores the reason, so the code should check both places. I couldn't test on a
Mac. If the reason were missed, unfinished input could hold up a logout. This narrow piece deserves one real logout
check before release.

Option: B Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I press Cmd+Tab and then Q, and lose two half-written prompts. I'd like the question I get from Cmd+Q. If Farhelm can't
always tell my quit from a shutdown, I'd rather it asked when it's sure than never. I wouldn't forgive it for blocking
an overnight update.

#### Decision

Still investigate. Ask only when Farhelm has positive evidence that the quit came from the Dock or app switcher. Let
every other quit through as today. If no such evidence exists, stop there and say in the docs that these two ways of
quitting don't warn.

#### Why

Letting unrecognized quits through makes the investigation safer. The worst result is today's behavior, never a blocked
shutdown.

It does change what to look for. A missing reason can't count as evidence, so checking for shutdown reasons isn't enough
by itself. The useful question is whether macOS says which program asked. If the Dock and the app switcher can be
recognized that way, the everyday cases are covered.

Keep it small: one session on a real Mac, recording what arrives for Dock, app switcher, logout, restart, shutdown and a
system update. This gathers a missing fact. It isn't a manual test of finished work. Build only if the answer is clear,
because the change means maintaining another patch to the bundled Mac window library.

#### What the user would still run into

- Quits Farhelm can't recognize still lose drafts. If the Dock and app switcher are among them, a typical user would be
  bothered. Saving drafts to disk would fix it, and the maintainer declined that.
- Logout and shutdown discard drafts without asking, as the maintainer wanted.

#### Doubts

Nobody on the council could test on a Mac. That macOS identifies the requesting program reliably is my suggestion, not
an established fact.

#### What changed

The recommendation is the same, with a clearer stopping point. All three of us now agree that unknown quits must go
through. C's plan still centers on the quit reason. If a Dock quit carries none, that plan would never ask, so the
investigation should start with who sent the request.

Option: C Confidence: unsure Limits: avoidable

### Q6: B, first answer

#### As the user

I finish work in another app and use the Mac app switcher to quit Farhelm. I've left a substantial draft in a background
session. I would expect exactly the same warning as when I press Cmd+Q inside Farhelm. I wouldn't expect Farhelm to
interrupt an unattended overnight system update.

#### Decision

Extend the existing warning to ordinary Quit requests from the Dock and app switcher wherever Farhelm can reliably
distinguish them from system shutdown, restart or logout. Preserve unattended system termination.

#### Why

These are ordinary ways of quitting a Mac app. The current distinction is invisible until someone loses work.

The Mac integration currently handles final cleanup after the decision to terminate.
[AppKit provides an earlier termination decision](https://developer.apple.com/documentation/appkit/nsapplicationdelegate/applicationshouldterminate%28_%3A%29),
but system termination also uses it. The
[quit event's reason](https://docs.rs/objc2-core-services/latest/src/objc2_core_services/generated/AE/AERegistry.rs.html)
can identify system operations when present.

A focused platform follow-up should establish which requests can reliably be distinguished, reuse the existing question
and cancellation behavior, and avoid asking twice after an approved quit or update. It must handle shutdown arriving
while a question is already open.

#### What the user would still run into

An indistinguishable request could still bypass protection. Losing a draft matters. Removing that gap would require
reliable information about the request or preserving writing across exit, which the maintainer declined. Don't assume
that a missing reason proves a user initiated Quit.

#### Doubts

I couldn't establish that every supported Mac supplies enough information to distinguish these requests reliably.

Option: C Confidence: unsure Limits: avoidable

### Q6: B, final answer

#### As the user

I quit Farhelm from the Dock or app switcher and lose a draft that Cmd+Q would have protected. I'd want that fixed. I
also want to be able to leave my Mac installing an update overnight without wondering whether Farhelm will prevent it
from restarting.

#### Decision

Commission a bounded investigation into whether Farhelm can reliably recognize either user-initiated Quit route. Extend
the warning only to routes that can be positively identified. Continue allowing unidentified termination requests
through immediately.

#### Why

A common way of quitting can silently lose substantial writing. That warrants finding out whether a reliable distinction
exists, even if the investigation concludes that no change is safe.

The investigation should establish what evidence distinguishes each interactive request from logout, restart, shutdown
and unattended updates. A missing reason alone is insufficient. Sender information is worth examining, but its
reliability remains unproven.

If neither route can be identified reliably, stop there and explain the limitation in the existing guidance about
quitting. Avoid maintaining a platform patch that provides no dependable protection. If one route can be identified
independently, cover that one without waiting for both.

#### What the user would still run into

Any unrecognized user quit can still lose drafts. Removing that risk requires better evidence about termination or
retaining drafts across exit, which the maintainer declined. Force Quit and crashes remain outside the protection.

#### Doubts

I don't know whether macOS exposes reliable evidence for either route. That uncertainty limits the implementation
recommendation, but it is precisely what the investigation should settle.

#### What changed

A identified the key practical problem with relying on missing reasons. That strengthens the case for an investigation
with a stopping point. I disagree with treating the remaining loss as small while everyday user quits might still be
unrecognizable.

Option: C Confidence: confident Limits: avoidable

### Q6: C, first answer

#### As the user

I am on a Mac with half-written prompts or partial agent-question answers in two sessions. While working in another app,
I press `Cmd+Tab`, highlight Farhelm, and press `Q`—or right-click Farhelm in the Dock and choose Quit. Farhelm closes
instantly with no warning and all my drafts are gone, even though pressing `Cmd+Q` inside Farhelm or closing the window
would have stopped and asked me. On macOS, `Cmd+Tab` then `Q` is a daily habit for keyboard power users, so losing
drafts silently there feels like a real safety hole—as long as shutting down or logging out of my Mac is never blocked.

#### Decision

Plan a follow-up to intercept macOS Dock and app-switcher Quit with the same unfinished-messages warning (bringing the
window forward to show it), while allowing logout, restart, and shutdown through without blocking.

#### Why

macOS is Farhelm's released desktop platform, and silently dropping drafts on `Cmd+Tab` + `Q` or Dock Quit contradicts
the warning users just learned to trust on `Cmd+Q` and window close. AppKit exposes the distinction:
`applicationShouldTerminate:` can inspect the current `kAEQuitApplication` AppleEvent's `kAEQuitReason` attribute
(`kAELogOut`, `kAEReallyLogOut`, `kAERestart`, `kAEShutDown`) and `NSWorkspaceWillPowerOffNotification`, vetoing with
`NSTerminateCancel` (and unhiding/activating the main window) only for ordinary user quits when unfinished input exists,
and failing open on any shutdown/logout or unknown system reason. Because this requires patching vendored `vendor/gpui`
and `vendor/gpui_platform_macos` (plus patch-file upkeep in `vendor/README.md`), careful handling of hidden/minimized
windows and confirmed-quit bypass, and Mac-side verification that logout and OS updates never stall, it belongs in a
dedicated plan rather than an ad-hoc fix.

#### What the user would still run into

- Unattended AppleScript `quit` sends the same plain quit event and would prompt when drafts exist; failing open on any
  unrecognized `kAEQuitReason` preserves shutdown safety. Small.
- Force Quit and crashes still lose in-memory drafts (necessary for Force Quit; accepted for crashes).

#### Doubts

I could not verify modern macOS `kAEQuitReason` behavior across Dock Quit, `Cmd+Tab` + `Q`, logout, and macOS Software
Update restarts on this Linux machine, and adding another patch layer to vendored GPUI has real upgrade-maintenance
cost. A sensible maintainer might decide that cost outweighs covering Dock/app-switcher Quit.

Option: C Confidence: unsure Limits: small

### Q6: C, final answer

#### As the user

I am on a Mac with half-written prompts in background sessions and press `Cmd+Tab` then `Q`, or choose Quit from the
Dock. Farhelm closes without warning and my drafts disappear, even though `Cmd+Q` inside Farhelm would have warned me. I
want Dock and app-switcher Quit to ask too, without ever risking a hung Mac logout, restart, shutdown, or overnight OS
update.

#### Decision

Still run a small Mac-only investigation first, with a strict go/no-go gate: change behavior only if Dock and
app-switcher Quits can be _positively_ identified on real macOS while unrecognized quits keep terminating without
interruption.

#### Why

Lack of reliable classification does not make investigation pointless—it makes investigation the prerequisite before
touching `vendor/gpui_platform_macos`. Member A rightly identified the trap in checking `kAEQuitReason` alone: if Dock
Quit omits `kAEQuitReason`, then failing open on missing reasons makes the patch a no-op, while treating missing reasons
as user quits risks hanging a logout or Software Update that also omits it. The investigation should therefore test
_positive_ sender signals on real macOS (such as the `kAEQuitApplication` AppleEvent's sender PID/audit token/bundle ID
distinguishing Dock/app-switcher from `loginwindow`/system services, alongside both `kAEQuitReason` locations and
`NSWorkspaceWillPowerOffNotification`) across Dock Quit, `Cmd+Tab` + `Q`, Log Out, Restart, Shut Down, and Software
Update. If positive identification works reliably, proceed to intercept only those proven user quits (bringing the
window forward, bypassing confirmed/updater quits, and exiting if shutdown arrives mid-dialog). If macOS provides no
reliable positive signal, stop without patching GPUI and document the limitation.

#### What the user would still run into

Any quit path macOS leaves unclassifiable—and Dock/`Cmd+Tab` Quit if the investigation finds no reliable positive
signal—still discards in-memory drafts without asking. Losing typed drafts is not small; removing it without OS evidence
would require saving drafts to disk, which the maintainer declined.

#### Doubts

We have not verified on real macOS whether AppleEvent sender attributes reliably identify Dock and app-switcher Quits
across current macOS versions and OS updates, and maintaining a new GPUI vendor patch has real upkeep cost.

#### What changed

Held Option C (`unsure`), adopted Member A's critique of the missing-reason trap by making positive sender
identification the investigation's explicit go/no-go gate, and raised `Limits` from `small` to `avoidable` because
losing user drafts on unclassified quits is never small.

Option: C Confidence: unsure Limits: avoidable

### Q7: A, first answer

#### As the user

I write a long first message in the session launcher, launch, and switch to another session. The host refuses the
launch, and a notice offers my form back. Before I open it, I press Cmd+Q or restart for an update. Farhelm says
nothing, and my message is gone. The same happens if I press Cmd+Q while still writing in the launcher. I'd expect the
new warning to cover both.

#### Decision

Include first messages typed in the launcher, whether the form is open or waiting behind a notice. The quit question
should say how many there are and that the launcher still has them.

#### Why

I traced what the question counts. It covers session drafts, partial answers, failed messages tied to a session, and
first messages whose session couldn't be identified. An ordinary refused launch is in none of these, though its form
holds the only copy. That falls within the maintainer's "failed messages".

A form still being written is the same kind of unfinished work. Text that came unchanged from a template shouldn't
count.

The cost is small: the app already keeps these forms, and the question already has a line for first messages in the
launcher. It needs a wider count and tests.

The report's other consequences are fine. An occasional extra warning is the safe mistake, and a failed update restart
now keeps the question open.

#### What the user would still run into

- Unsaved Settings edits still go on quit, although closing Settings asks. Including them means reusing that check. They
  are usually short and on screen at the time, so few would be bothered.
- Quitting during a sandbox or container launch loses the launch. That is already queued as its own finding.

#### Doubts

The report doesn't mention this gap. I found it by reading the code and didn't run it. Someone could see a form still
being written as disposable, and cover only refused launches.

Option: B Confidence: unsure Limits: small

### Q7: A, final answer

#### As the user

I write a long first message in New, launch, and move to another session. The host refuses the launch, and a notice
offers my form back. I quit before opening it, and my message is gone without a word. The same happens if I quit while
still writing, or just before the host answers.

#### Decision

The quit question covers any first message I typed, from the moment I start writing until Farhelm knows what became of
it. It says how many there are and where to find them. Text that came unchanged from a template doesn't count.

#### Why

The question counts session drafts and first messages whose session couldn't be identified. It doesn't look at launcher
forms. All of these should count:

- **Open forms:** New, Clone, Replace with and Restart with, wherever I typed a first message, even if switching agent
  type or tab hides it for now.
- **Returned forms:** those waiting behind a notice, even one I dismissed.
- **Launches awaiting a reply:** if refused, the app holds the only copy.

Count each message once as it moves between these. To exclude template text, remember what the template filled in and
compare. If I changed it, it counts.

The app already keeps these forms in memory, so there is no new storage. The work is in handling the handover between
stages correctly.

#### What the user would still run into

- Quitting just before a successful reply can produce an unneeded warning. Avoiding it would mean waiting for the host.
  Cancel is safe.
- Unsaved Settings edits still go on quit. Reusing the question that closing Settings asks would fix that. They are
  usually short and on screen, so few would be bothered.

#### Doubts

I read this in the code and didn't run it.

#### What changed

B reached the same gap independently and added launches still awaiting a reply, which I had missed. That makes this a
planned follow-up, not a quick correction, and I'm now confident. C's answer relies on the landing review, which didn't
cover launcher text.

Option: C Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

I'm writing a detailed initial prompt in the New session window. I decide to update Farhelm before starting the agent,
or accidentally quit while switching apps. I'd expect the same chance to keep my writing that I get when composing a
message in an existing session.

#### Decision

Include unfinished first messages in the existing exit warning, from the time I start writing through any launch whose
outcome is still uncertain. Let Cancel return me to the writing.

#### Why

The report mentions first messages that Farhelm cannot associate with a session. Current main counts those retained
after certain launch outcomes, but the exit check doesn't inspect the initial prompt being edited in the launcher. A
first message awaiting a launch reply also has a period before the existing recovery checks take responsibility.

Cover New, Clone and Replace with, including a prompt temporarily hidden by changing agent type or tab. Count the
message once as it moves from the launcher to a known session or an uncertain launch. Keep the actual words out of the
question. This needs coordination between launcher and exit handling, without new storage.

I would retain the report's conservative warnings for unavailable session listings and background forms. Missing an
actual loss is worse than an occasional extra question.

#### What the user would still run into

An unavailable listing or delayed form withdrawal can produce an unnecessary warning. Eliminating that would require
fresher information or waiting during Quit. It takes a stale or unavailable session view alongside unfinished input, and
cancellation remains safe.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q7: B, final answer

#### As the user

I write a detailed first message in New. The launch fails after I've switched to another session, leaving my form behind
a notice. I quit before reopening it and lose the message. I'd expect the same protection while writing it, while
waiting for the launch and after a refusal.

#### Decision

Include user-written first messages in the existing exit warning throughout those stages, including forms waiting behind
notices. Exclude unchanged template text. Let Cancel return me to the work without submitting anything.

#### Why

A failed launch can leave the form holding the only copy of my writing. The current exit check covers messages
associated with sessions and certain completed launches whose session couldn't be identified. Neither covers every
launcher draft.

The launcher already distinguishes loaded text, user edits and Undo back to the loaded value. Use that distinction for
nonempty drafts, including ones temporarily hidden by changing agent or tab. Cover New, Clone and Replace with.

Include open forms, launches in preparation or awaiting replies, and returned forms even after their notice disappears.
Count the same message once as responsibility passes to session recovery or an unidentified first-message copy. Refresh
the question when a reply arrives. Keep the words themselves private.

This is a focused follow-up across launcher and exit handling. The difficult part is the handoff between those states.

#### What the user would still run into

An occasional unnecessary warning remains possible while the host's answer is outstanding. Eliminating it would require
waiting for the answer before quitting, which would be more disruptive.

#### Doubts

None.

#### What changed

A identified the ordinary refusal case I hadn't called out separately. Checking the launcher's edit tracking also
confirms that excluding untouched template text is practical. C's assessment misses writing that never reached a
session.

Option: C Confidence: confident Limits: small

### Q7: C, first answer

#### As the user

When I press `Cmd+Q`, close the main window, or click Restart to update while I have drafts, partial answers to agent
questions, or the only copy of a failed or uncertain message, Farhelm lists the affected sessions, selects Cancel, and
keeps my work safe. If an update restart fails after I confirm, the dialog stays open so I can return to my work instead
of losing it. Aside from macOS Dock and app-switcher Quit (Q6), quitting and updating behave the way I expect.

#### Decision

Leave the rest of this change as it stands; nothing else needs doing beyond Q6.

#### Why

The landing review already closed the real edge cases around Codex queued refusals, post-Restart partial answers, and
failed update relaunches, and current main's docs (`docs/install_uninstall.md`, `what-survives-what.md`,
`work-in-a-session.mdx`) already reflect the warning. The remaining behaviors noted in the report—erring on the side of
warning when a filtered/unavailable listing hides a session with held recovery text, or when a background session's
question form ended before the desktop reattached—fail safe and never discard user work. One tiny cosmetic flaw in
`desktop/quit.rs` (an empty session title would render a leading `" · "` separator) is too minor for its own follow-up.

#### What the user would still run into

- An occasional unnecessary warning if a background session's question form ended while you were not viewing it, or if a
  listing filter/disconnect hides a session with held recovery text. Avoidable by tracking background streams, but
  harmless and small.
- An app crash still loses in-memory drafts (already accepted by the maintainer's 2026-12-26 decision).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q7: C, final answer

#### As the user

I write a detailed first message in the New session launcher (or Clone / Replace with), hit Launch, and switch away.
Either the launch is still waiting on a slow host, or the host refuses it and a notice offers my form back—or I am still
typing in the open launcher—when I press `Cmd+Q` or click Restart to update. Farhelm exits without warning and loses the
message I wrote. By contrast, if I merely picked a template and never edited its prompt, quitting should not nag me
because that prompt is already saved in the template.

#### Decision

Plan a follow-up to include user-typed first messages from the open launcher, returned failed/uncertain forms, and
in-flight launches awaiting replies in the Quit, close, and Restart-to-update warning, excluding unedited template text.

#### Why

Checking `desktop/quit.rs` and `launcher/launch.rs` confirms Members A and B's finding: Quit counts only
`LaunchSlot.unidentified` (completed creates lacking a session key), completely missing `LaunchSlot.returned`
(refused/uncertain forms behind a notice), `LaunchSlot.held` (launches awaiting a reply, wake, or environment run), and
an open `New`/`Clone`/`Replace with` launcher (including prompts temporarily hidden after switching tabs or agent
types). `LaunchDraft` already tracks `origins.prompt`: checking
`origins.prompt == TextOrigin::Edited && !prompt.is_empty()` excludes unedited template text (`Loaded` and `Undone`)
cleanly. Coordinating all four launcher states—deduplicating as a prompt transitions from open → held →
returned/session/unidentified, live-refreshing the quit prompt when `LaunchSlot` changes, updating the dialog wording
for open vs waiting vs returned forms, and keeping prompt contents private—fits a cohesive follow-up plan.

#### What the user would still run into

- Unsaved Settings edits still clear on quit (short and on screen; small).
- An occasional extra warning remains possible for a background form whose withdrawal has not arrived yet or a hidden
  listing (safe-side, small).

#### Doubts

None.

#### What changed

Changed from Option A to Option C. Members A and B uncovered a genuine gap in `quit.rs` around open, returned, and
in-flight launcher prompts; inspecting `launcher/launch.rs` and `origins.prompt` confirmed the gap and showed how to
exclude unedited template text cleanly.

Option: C Confidence: confident Limits: small
