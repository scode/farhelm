# After you press Restart, when should the session's terminal still take you back to where you were reading?

- Outcome: confident
- Reserved: no
- Asked by: the landing monitor, for the blocked plan `terminal-input-and-scroll`
- Commit: f99338caa8171821d09e21c44960870f38e7fad4
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

You scroll up in a session's terminal to read older output, switch to another session and come back. Today you lose your
place and land at the bottom. Work under way fixes that: the terminal opens where you were reading.

Restart needs care. It ends the agent and starts it again in the same session, and the old output stays above the new
run's screen. If Restart worked, the terminal should open at the bottom, where the new run is. At your old place you
would see only old output and could miss that the agent had restarted. If Restart was refused, nothing changed, and your
old place is right.

Sometimes Farhelm can't tell which happened. On a slow or unreachable host it stops waiting for an answer and says that
the agent may already have restarted. You press Restart again and get no answer either. Later a notice says that a
Restart was refused, without saying which one. When you next come back to the session, should the terminal open at the
bottom or at your old place?

The choices were:

- have the window try to work out which Restart a late notice belongs to, as the work under way does, and open at the
  bottom when it can't;
- trust any refusal and go back to the old place;
- open at the bottom once after every Restart that was sent, even a refused one;
- label every answer and notice with the Restart it belongs to, and have the terminal say which run of the agent it
  shows;
- don't allow a second Restart while the first is unanswered.

During the debate the members added two more: keep your place only if the refusal arrives while Farhelm is still
waiting, or have just the terminal say which run it shows and leave answers and notices alone.

## As the user

I'm scrolled up reading an error and press Restart. If a new run started, I want to see it. If the old one is still
there, I want my error back. I don't care how many times I tried, how slow the host was, or whether another window or an
agent did the restarting. If Farhelm really can't tell, I'd rather see what the agent is doing now than old output that
looks as if nothing happened.

## Decision

When the terminal is shown again after you switch sessions or reconnect, it says which run of the agent it shows. If it
is the run you were reading, Farhelm takes you back to your place. If a new run has started, it opens at the bottom. If
the host doesn't say which run it is, the terminal opens at the bottom, as it does today. The session's shell tabs,
where you run your own commands, aren't touched by Restart and always keep their places. Farhelm no longer tries to work
out from its own clicks and late notices whether a Restart happened.

What the user would still run into:

- A host with an older Farhelm that can still connect but doesn't say which run it shows forgets your place in the
  agent's terminal when you switch sessions or reconnect. Updating that host fixes it. We could avoid the limit by
  refusing to connect to such hosts until they are updated. It is a small limit: no output is lost, and it is no worse
  than today. The next release already requires every host to update, so if this work ships with that release, no
  released host has the limit at all.

Keeping your place on such older hosts after a refused Restart sounds nicer, but it was turned down. The window would
have to go on tracking your Restarts and the notices about them, for hosts that will hardly exist. Labelling every
answer and notice was turned down because knowing which run is on screen already settles the question.

## Why

You get the right place in every case the question raised, and in two that the other choices got wrong: a slow Restart
that happens after you have come back and scrolled up again, and a Restart started from another window or by an agent.

It also takes less code in the window. Host software (the supervisor) already numbers each run of an agent and keeps
that number with the terminal for as long as the terminal lives, across supervisor updates too. The first message a
terminal sends when it is attached (`GridOutput::Hello`) gains that number as an optional field. The window saves it
with the reading place and compares the two when the terminal comes back. The tracking of sent Restarts, the counting of
unanswered ones and the matching of notices can all go, with their tests. Reviews of the unfinished work had found fault
after fault in that part.

The cost is that the work now reaches past the window into the supervisor and the terminal message format, with their
written contracts.

The number needs no protocol version of its own. The latest release has protocol version 128 and main already has an
unreleased 129, and Farhelm refuses hosts with another version. A missing number is harmless either way, which is what
the rule on optional fields asks for (R-GHG95).

## Where the members differed

A first wanted to keep the place only when the refusal arrives while Farhelm is still waiting for it, and otherwise to
open at the bottom once. B (unsure) and C wanted the terminal to say which run it shows. All three had answered "other"
in the first round, so the script could not compare them.

A moved to the run number in the second round. What was left was a host that doesn't send it. A wanted the bottom, B
wanted A's first idea as a fallback there, and C wanted a new protocol version, so that such hosts have to update. The
members then learned that every released host has to update for the next release anyway, and B and C dropped their
extras. All three ended confident.

The best argument against the decision is that it widens nearly finished work for a rare case, when the simpler rule A
started with would have been good enough. The members were won over because the simpler rule still opens on old output
after a slow Restart or one started elsewhere.

## Members' answers

### A, first answer

#### As the user

I'm scrolled up reading, and I press Restart. Usually it works, and I want to see the new run. Sometimes Farhelm refuses
at once, perhaps because the agent has just started working. Nothing changed, so I'd be annoyed to lose my place when I
switch away and back.

The described case is different. The host is slow, Farhelm has told me the agent may already have restarted, and I've
tried twice. By then I want to know what the agent is doing now. Opening at the bottom answers that, and I probably
wouldn't notice that my old place was forgotten. Opening on old output could make me think nothing had happened.

#### Decision

If Farhelm refuses a Restart while I'm still waiting for its answer, my reading place is kept. After any other Restart,
including one Farhelm stopped waiting for, the terminal opens at the bottom once. A refusal that arrives later as a
notice doesn't change that.

#### Why

This sits between A and C. It keeps my place in the ordinary refusal, which C loses for no reason I could guess. It
differs from A only when a refusal arrives after Farhelm's 20-second wait.

Direct answers already belong to a known request, and a session has only one Restart request in flight at a time. The
window therefore needs a small "may have restarted" mark, which a direct refusal undoes without erasing an earlier
unanswered Restart. The counting of unanswered Restarts, the matching of notices and successes to them, and their tests
can go. Review passes kept finding faults in that tracking, and it serves a rare case with a small consequence. That A
is already built doesn't justify keeping it.

B risks hiding a new run. D is too much machinery for a scroll position. E takes away a useful retry.

#### What the user would still run into

- **Late refusal:** after one, the next switch or reconnect opens at the bottom once. Nothing fundamental requires this.
  A's tracking would avoid it for a single Restart, and D for all. It needs a host slower than 20 seconds, a refusal,
  and scrolled-back reading. The output is still there, so a typical user wouldn't be bothered.
- **Late Restart:** if a slow Restart happens after I've returned and scrolled up again, the new run may open at that
  newer place. From the draft's code, A has this limit too, though the brief mentions it only for C. Removing it takes
  D. It is rare, and scrolling down fixes it.

#### Doubts

I read the draft but ran nothing. How often hosts take over 20 seconds and then refuse isn't measured. If that is
common, A's extra tracking would be worth more.

Option: other Confidence: confident Limits: small

### A, final answer

#### As the user

I'm scrolled up reading an error and press Restart. If a new run started, I want to see it. If the old one is still
there, I want my error back. If Farhelm can't tell which it is, I'd rather see what the agent is doing now than old
output that looks as if nothing happened.

#### Decision

Choose G. When the terminal is attached again, Farhelm returns to my place if the same run is there and opens at the
bottom if a new one is. If the terminal doesn't say which run it shows, it opens at the bottom, as it does today. Shell
tabs keep their places.

#### Why

My earlier answer on a missing run stands, and the chair's facts strengthen it. If this lands before version 129 ships,
every released host that can connect sends the run. Using F as a fallback would then mean building and testing Restart
tracking for development builds only.

The window still needs an answer for a missing number, and opening at the bottom takes no extra state. It never hides a
new run.

It also means this change needs no version bump of its own. If 129 ships first, a missing number costs only a new
convenience, which I read R-GHG95 as allowing. Refusing to connect to a host over a scroll position would be out of
proportion. If another change raises the version anyway, that's fine.

#### What the user would still run into

None if this lands before 129 ships. If it lands later, a remote host still on 129 loses my place in the agent's
terminal after a session switch or reconnect, until it is updated. Raising the version would remove that by forcing the
update, which is worse than the limit. Automatic remote updates are on by default, it's no worse than today, and no
output is lost.

#### Doubts

If 129 ships first, someone could read R-BHMV9 as requiring version 130. That would change when hosts must update, not
what the window does. I read the code but ran nothing.

#### What changed

My decision didn't change. B's best argument is that F preserves ordinary refusals on older hosts, but the version facts
leave almost no such hosts to serve. C is right that bumps are routine, but this field doesn't need one, because the
window behaves safely without it.

Option: G Confidence: confident Limits: small

### B, first answer

#### As the user

I’m reading an earlier error when I decide to restart the agent. The host is slow, so I work elsewhere. When I come
back, I want to see the new agent if it started. If I’m still looking at the same run, I want my error back. I’d expect
that even if I’d tried Restart twice.

#### Decision

Remember where I was reading for each run of the agent. Whenever I return or reconnect, restore my place if the same run
is there and show the bottom if a new one has started. Leave shell tabs alone.

#### Why

The question that matters is which run I’m looking at. Farhelm can answer that without working out which Restart a
refusal belongs to.

The supervisor already knows the actual terminal’s launch generation. It can include that number in the terminal’s
opening message, which the helm forwards unchanged. Save it alongside the reading place. This needs part of D, but no
request identifiers, matching of notices or counting of outstanding Restarts.

That also handles a single slow Restart that succeeds after I’ve returned and scrolled up again. A can spend its one
trip to the bottom on the old run.

#### What the user would still run into

For older hosts that omit the number, keep my place on a definite direct refusal and otherwise show the bottom once
after a sent Restart. A late refusal could cost me my place, or a particularly late success could open above the new
screen. Updating the host removes that limitation. Neither loses output.

Quitting the app still forgets reading places, as planned.

#### Doubts

This extends the approved work beyond the window. I think removing the uncertainty from ordinary reconnects justifies
that cost, but keeping A is defensible.

Option: other Confidence: unsure Limits: small

### B, final answer

#### As the user

I want to return to the error I was reading if the same agent is still running. If Restart worked, I want to see the new
run. I wouldn’t expect a host update to be required solely to remember my scrolling.

#### Decision

Choose G. Restore my reading place only when Farhelm can confirm that the terminal shows the same run. If the run is
different or unknown, open at the bottom. Leave shell tabs alone.

#### Why

This removes all Restart tracking from the window. It also gives a sensible answer when the saved place or the returning
terminal lacks a run number.

If the change lands before protocol 129 ships, every compatible released host will supply the number anyway. There is no
reason to maintain a separate Restart mechanism for intermediate development builds.

If 129 ships first, I would still make the field optional. Its absence preserves today's behavior, and an older receiver
can safely ignore it. That fits the additive-field rule. The window needs positive evidence to restore a place, so it
never depends on an older supervisor providing information it lacks.

#### What the user would still run into

On a compatible host that omits the number, switching sessions or reconnecting loses the agent terminal's reading place.
Updating the host removes that limitation. With the expected release order, only users mixing development builds would
encounter it. No output is lost.

#### Doubts

None.

#### What changed

I withdraw F as the fallback. The release timing makes its benefit negligible. Member A's simpler fallback also handles
missing information safely. Member C's proposed version bump would ensure uniform behavior, but the existing bump
already achieves that for released hosts if this lands in time.

Option: G Confidence: confident Limits: small

### C, first answer

#### As the user

I scroll up to read an error and press Restart. If Restart works, I want the terminal at the bottom where the new run
is, not stranded in old output. If Restart is refused, nothing changed, so my reading place should survive switching
sessions and coming back. If two Restarts go unanswered on a slow host, I still want the bottom if a new run started and
my old place if it didn't.

#### Decision

Have each terminal report which agent run it belongs to, and remove all Restart tracking from the window. Restore a
saved reading place whenever the terminal shows the same run, and open at the bottom whenever a new run has
started—including after slow, retried, or external Restarts.

#### Why

The ambiguity only exists because the window guesses whether Restart ran by correlating its own clicks, timeouts, and
coalesced notices—leaving fragile state that still fails for external Restarts or a slow Restart finishing after you
return and scroll.

Unlike full Option D, Restart replies and notices needn't change at all. The supervisor already tags each agent terminal
with its launch generation (`HostRole::Agent { generation }` on `self.host.tag()`), keeps it on refusal, and leaves
shell tabs on separate hosts. Adding that optional field to `GridOutput::Hello` is additive JSON that the helm relays
untouched and older peers ignore. Comparing it replaces ~200 lines of tracking and hooks across `session_pane.rs`,
`operations.rs`, and `session_list/outcome.rs` with one equality check—simpler than even Option C, with none of C's
wrong landings.

#### What the user would still run into

- An un-updated remote host omits the run field, so Restart there may reopen at the old place until updated. Bumping the
  protocol version or keeping a temporary fallback would avoid this, but it is small: local hosts update with the app,
  and remote hosts only see it until updated.

#### Doubts

None.

Option: other Confidence: confident Limits: small

### C, final answer

#### As the user

I scroll up to read an error and press Restart. If a new run starts, I want the terminal at the bottom; if Restart is
refused, nothing changed, so my place should survive switching sessions and coming back. Even after two slow, unanswered
Restarts—or one started elsewhere—I want the bottom for a new run and my old place for the same run.

#### Decision

Choose G: have each agent terminal report which run it shows, and remove all Restart tracking from the window. Restore
the saved place when the same run returns, and open at the bottom for a new run (leaving shell tabs untouched). If a
host doesn't send a run, open its agent terminal at the bottom on switch or reconnect, as Farhelm does today.

#### Why

Comparing the supervisor's existing launch generation (`HostTag`) on `GridOutput::Hello` handles slow, retried, and
external Restarts with zero tracking in `operations.rs` or `session_pane.rs`.

Requiring both saved and new agent runs to be present and equal—otherwise opening at the bottom—beats both alternatives.
Since v0.48.2 is on protocol 128 and 129 is unshipped, every released host updates on the next release anyway; landing
this before 129 ships leaves no released host without it. Even if 129 ships first, falling back to bottom-open never
hides a new run, needs zero fallback machinery (unlike Member B's F fallback), and is harmlessly additive under
`R-GHG95` without another bump.

#### What the user would still run into

- If protocol 129 ships first, an un-updated 129 remote host keeps opening its agent terminal at the bottom on switch or
  reconnect (resizes still keep the place) until updated. Bumping to 130 would remove that window, but it is small:
  nothing regresses from today, and updates clear it.

#### Doubts

None.

#### What changed

Adopted Member A's missing-run rule (open at the bottom as today) over forcing a separate protocol bump. With 129
unshipped, released hosts already update from 128; even if 129 ships first, opening at the bottom never hides a new run,
fits `R-GHG95`, and avoids carrying Member B's F fallback tracking for a brief version gap.

Option: G Confidence: confident Limits: small
