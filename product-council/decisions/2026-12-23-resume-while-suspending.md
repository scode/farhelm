# What should happen when you resume a cloud sandbox that is still suspending?

- Outcome: confident
- Reserved: no
- Asked by: a trial of the council on items from the review feedback queue
- Commit: 32f827515721b35331ff86b77d134e89d9588974
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-23)

## The question

One of your hosts is a Tensorlake cloud sandbox, which is an experimental feature. It has started to suspend, but
Farhelm hasn't noticed yet and still offers Resume. You click it, or launch something on that host. Farhelm shows
"Resuming…" for up to two minutes and then gives up. It asks Tensorlake to resume only once, at the start, and if that
is turned down because the sandbox is still suspending, it never asks again. Until then you can't do anything else with
that host, including deleting it. If you clicked Resume in the host list or in a session, you may never be told why it
failed.

The choices were to refuse right away, to wait for the suspend to finish and then resume, or to leave it alone.

## As the user

I'd like one click to work. But if the sandbox is still on its way down, I'd accept being told so at once, so I know to
try again shortly. What I don't want is to wait two minutes for something that was never going to happen, with the host
locked, and then get no explanation.

## Decision

Farhelm refuses right away and says the sandbox is still suspending and can be resumed once that finishes. The host then
shows that it is suspending. If you were launching something, what you entered is kept. Farhelm doesn't resume it for
you afterwards. That would be nicer, but a suspend can take up to about 20 seconds, and it might have been started on
purpose somewhere else.

## Why

A quick, true answer is better than a long false one. This should also be rare, because Farhelm hides Resume whenever it
knows the sandbox is suspending.

Waiting for the suspend and then resuming would be nicer, since one click would do it. It isn't worth it here. The only
figure in the project says a suspend can take up to about 20 seconds, and after 20 seconds Farhelm stops showing why a
Resume failed. Doing it properly would need an honest "waiting to resume" state and better failure messages. It could
also undo a suspend that was started on purpose somewhere else. Refusing needs one check, because Farhelm already looks
at the sandbox's state before it asks to resume it.

Nobody has tested how Tensorlake really answers in this situation. If it accepts a resume during a suspend, Farhelm
would be refusing something that could have worked, at the cost of one more click.

## Where the members differed

All three chose this from the start, but B was unsure and would have preferred waiting if suspends finish within a few
seconds. The 20-second figure, and the point about undoing somebody's deliberate suspend, made B confident. Nobody knows
how that figure was measured.

## Members' answers

### A, first answer

#### As the user

My cloud sandbox looks suspended, so I click Resume, but it is actually on its way down again. I see "Resuming…" for two
minutes and can't do anything else with the host. Ideally one click would just work. Failing that, I want to be told
straight away what is going on. Two minutes of false progress is the worst outcome.

#### Decision

Farhelm should refuse right away, saying the sandbox is still suspending and can be resumed once that finishes. The host
should then show "Suspending…", followed by the normal Resume button.

#### Why

A quick, true answer beats a long false one. Today is also worse than the brief says. By the product's own rules, a
Resume from Hosts or a session that fails after 20 seconds reports its reason only to a log. That user may see
"Resuming…" fall back to "Suspended" with no explanation. Only the launcher reports a late failure.

It should also be rarer than the brief suggests. A connected sandbox isn't offered Resume, and Farhelm's own suspend
already blocks other actions while it runs. It mostly takes a suspend from outside Farhelm, or one that outlasted
Farhelm's wait, plus a stale screen.

That rarity argues for the smallest fix. Farhelm already reads the sandbox's state before asking it to resume, so A is
one check there. It also doesn't depend on how Tensorlake answers in this state. B is nicer to use, but it adds waiting
and a second resume request, against a service whose timing nobody measured.

#### Doubts

If suspends usually finish within a few seconds, B would feel better for little more work. A launch in this state would
fail and need repeating, though the launcher returns the draft.

Option: A Confidence: confident

### A, final answer

#### As the user

I click Resume on a sandbox that is on its way down. I'd like one click to work, but I'd accept "still suspending, try
again when it finishes" if it came at once. I don't want two minutes of "Resuming…" with the host locked, possibly
ending with no explanation.

#### Decision

Farhelm refuses right away, saying the sandbox is still suspending and can be resumed once that finishes. The host then
shows its real state, and a launch keeps its draft.

#### Why

The user gets a true answer immediately and keeps control of the host. The case is rare, since Farhelm hides Resume
during a suspend it knows about, so the smallest fix fits.

The November figure counts against waiting. If a suspend can take about 20 seconds, a waiting Resume could still be
running at the point where later failures from the host list or a session go only to a log. A launch also has just one
minute for the host to come back, and waiting out the suspend could use a third of that. Doing it well would need an
honest "waiting for suspend" state and better failure reporting, which is too much for this case.

#### Doubts

If Tensorlake would accept a resume in this state, we'd be refusing something that could have worked. The cost is one
more click after a short wait. The 20-second figure has no recorded method behind it.

#### What changed

My answer is the same, with a firmer reason. B's condition for waiting was that suspends reliably finish within a few
seconds, and the only figure we have doesn't support that. C also makes a fair point that resuming automatically could
undo a suspend someone chose elsewhere, though the user's explicit click weakens it.

Option: A Confidence: confident

### B, first answer

#### As the user

I come back to work and launch a session on a sandbox that Farhelm says I can resume. I see “Resuming…” and assume I can
leave it to finish. Two minutes later I'm still waiting, and I can't do anything else with that host.

I'd prefer my launch to go through in one click. If the sandbox can't resume yet, I'd be happy with a prompt
explanation, my launch details intact, and a clear indication of when I can try again.

#### Decision

When Tensorlake reports that the sandbox is still suspending, say so immediately and tell me to retry once it finishes.
Keep showing the actual suspension progress and preserve any launch draft.

#### Why

A quick, actionable refusal is a reasonable price for an unusual timing problem. Farhelm already makes Resume
unavailable during a known suspension. Its own idle suspension also holds the host lock, so an ordinary idle timeout
alone doesn't explain this particular failure.

Waiting automatically would be convenient, but it adds a pending request to reverse a suspension that may have been
initiated elsewhere. Farhelm would need to represent that accurately and decide how long the request remains valid.

The current wait can be worse than described. After 20 seconds, a manual Resume reports that work continues. A
subsequent failure reason can reach only the helm log.

#### Doubts

We don't know how often Tensorlake refuses this request or how quickly suspension finishes. If the overlap is common and
suspension reliably finishes in a few seconds, I'd favor completing the original request automatically.

Option: A Confidence: unsure

### B, final answer

#### As the user

I click Resume on a sandbox that looks suspended. Farhelm starts showing “Resuming…”, so I assume I can wait for it to
become available. Eventually it goes back to Suspended without telling me what went wrong.

I'd prefer a single click to work. But if the sandbox is still shutting down, tell me that immediately so I know when to
try again. If I was launching a session, keep what I entered.

#### Decision

When Tensorlake reports that the sandbox is still suspending, decline Resume immediately, show the actual suspension
progress, and explain that I can resume once it finishes. Preserve any launch draft.

#### Why

A retry is a small inconvenience in an unusual situation. Farhelm normally prevents competing actions during suspension,
and its own idle suspension already excludes a concurrent Resume.

Waiting introduces a commitment to wake the sandbox after a suspension that someone else may have deliberately
initiated. Farhelm would also have to explain the wait and decide how long to hold other operations back.

The November estimate puts suspension alone at up to about 20 seconds. That's already the point at which a later failure
of a manual Resume can disappear into the log.

#### Doubts

Tensorlake might accept a Resume during suspension. The repository doesn't establish its behavior, and the timing
estimate is weak evidence.

#### What changed

I previously gave more weight to the possibility of a very short wait. Member C's point about reversing a newer
suspension matters more. Even a fast suspension can represent a deliberate decision elsewhere. Combined with the timing
estimate and the limited visibility of late failures, that makes me confident in refusing promptly.

Option: A Confidence: confident

### C, first answer

#### As the user

I have a Tensorlake cloud sandbox host. From the app, Resume is normally only offered when Farhelm believes the sandbox
is already suspended, so hitting a sandbox that is mid-suspend happens either when it was resumed and started suspending
again outside Farhelm before the app updated, or when Resume is triggered directly via CLI or API during a suspend. When
that happens today, Farhelm shows "Resuming…" for two full minutes, locks me out of deleting, suspending, updating, or
retrying the host, and then times out telling me to try again. I want Farhelm to tell me immediately that the sandbox is
still suspending so the host stops being locked and shows its real state.

#### Decision

Refuse Resume immediately with a clear message that the sandbox is still suspending and can be resumed once suspension
finishes, and release the host so it updates to show that it is suspending.

#### Why

A two-minute lockout under a misleading "Resuming…" spinner violates reliability, responsiveness, and clear failure
reporting (principles 1, 2, 5).

Waiting for suspend to finish and then resuming (Option B) looks convenient on paper, but carries real tradeoffs for a
very rare race: suspend duration is unmeasured, holding the host lock across two cloud transitions blocks Delete and
Retry, the UI would either lie ("Resuming…" while still suspending) or need a new two-phase transitional state, and
auto-resuming immediately after a suspend can silently undo an intentional suspension from another surface (conflicting
with the launcher's rule not to override a suspension and risking unwanted billing).

Option A is a tiny guard in `tensorlake/lifecycle.rs` (`transition` checking `SandboxStatus::Suspending` before calling
`resume_sandbox`, plus failing fast on `Conflict` if polling sees `Suspending`/`Suspended`), matching the existing
wording in `tensorlake/hosts.rs`—well-matched to an experimental feature (principles 7, 8, 13).

#### Doubts

Tensorlake's real API behavior when calling resume on a `Suspending` sandbox has not been tested; if the service
actually queues or honors resume instead of returning 409 Conflict, refusing up front would decline a request Tensorlake
would have accepted.

Option: A Confidence: confident

### C, final answer

#### As the user

My Tensorlake sandbox looks suspended, so I click Resume or launch a session on it—or trigger Resume via CLI—while the
sandbox is actually mid-suspend. Today Farhelm shows "Resuming…" for two full minutes and locks me out of deleting,
suspending, updating, or retrying the host. Worse, if I clicked Resume from Hosts or a session, after 20 seconds Farhelm
stops showing later errors in the app, so after two minutes "Resuming…" just drops back to "Suspended" with no
explanation. I want Farhelm to tell me immediately that the sandbox is still suspending so the host unlocks and shows
its real state.

#### Decision

Refuse Resume immediately with a clear message that the sandbox is still suspending and can be resumed once suspension
finishes, and release the host so it shows its suspending progress and offers Resume once done.

#### Why

A fast, honest refusal beats a two-minute lockout that can end with no visible error at all (principles 1, 2, 5). This
race is also rare from the GUI, because Resume is only offered on hosts already shown as suspended and Farhelm's own
suspend holds the host lock.

Option B (wait for suspend, then resume) looks tempting if suspends took only a second or two, but a project note puts
suspend at up to ~20 seconds. Waiting ~20 seconds for suspend plus resume time routinely pushes manual Resumes past the
20-second reply bound (`R-SQRNA`) where later failures go only to the log, holds the host lock across two cloud calls
(blocking Delete), requires either a misleading "Resuming…" label or a new two-phase state, and risks silently undoing
an intentional suspension started elsewhere.

Option A is a tiny guard in `tensorlake/lifecycle.rs` (`transition` checking `SandboxStatus::Suspending` before calling
`resume_sandbox`), needs no assumptions about Tensorlake's unverified 409 behavior, and answers well within the
visible-error window (principles 7, 8, 13).

#### Doubts

Tensorlake's real response to resuming a `Suspending` sandbox hasn't been tested; if the API actually queues resume
cleanly, refusing up front declines a call it would have accepted.

#### What changed

Nothing changed my vote, and the chair's facts plus Members A and B strengthened my confidence in A. Surfacing both the
20-second log-only failure cutoff (`R-SQRNA`) and the ~20-second suspend time makes the current 120s stall even worse
and directly answers Member B's case for Option B: waiting through a ~20s suspend plus resume is not "a few seconds" and
pushes failures out of the UI.

Option: A Confidence: confident

## Maintainer review

> The potentially unnecessary refusal is not a big deal because this is an extremely rare circumstance. Having to wait
> for some unknown thing going on in the background is extremely infuriating as a user, and even having that happen once
> or twice would sour my experience with the product. I could see leaving the behavior in place with the waiting if
> fixing it would be exceedingly complicated, but it doesn't sound like that is the case.
