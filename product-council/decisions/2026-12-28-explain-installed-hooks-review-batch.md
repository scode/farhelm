# Does deleting a hook stop a running agent from reporting conversations?

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of explain-installed-hooks
- Commit: 8f7cccd6c04df585b25d59d866ff18f6f9befc27
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-28

## The question

Does deleting a hook stop a running agent from reporting conversations?

## As the user

You disable setup and remove Farhelm’s hook files while Grok or terminal Antigravity is open. It’s unclear when that
agent notices. Conversely, your own hook can work even with setup off.

## Decision

**Follow-up — note a caveat for the next guide refresh (confident).** Record now that removal instructions should say
running agents may keep reporting conversation IDs until they exit. Leave the app alone. Testing reload timing for each
version would save a few people a possibly unnecessary restart.

**Follow-up — add Custom commands to that note (confident).** At the next refresh correct the claim that setup must be
enabled. The agents need a reporting hook, which Settings can install. The app stays the same. Until then the guide may
lead you to enable setup unnecessarily. Removing installed hooks still takes a visit to each host.

## Why

A cautious sentence avoids promising an immediate cutoff. The linked guides already explain setup, so this can wait for
a routine refresh.

## Where the members differed

B wanted the correction sooner. A and C initially saw no need to act. All agreed to one reminder, including the caveat.
The three ‘other’ answers on removal match.

## Members' answers

### Q5: A, first answer

#### As the user

I've turned off setup and deleted Farhelm's hook file, but a Grok session is still open. It might keep telling Farhelm
which conversation it's in until I close it. I probably wouldn't notice. At most, Restart would remain available for
that session, which does me no harm. If I wanted to be sure, I'd close and reopen the agent.

#### Decision

Leave it. Removing the files is the right instruction, and there is no need to research exactly when an already running
agent notices.

#### Why

The report contains a conversation ID and goes only to the user's own Farhelm, to make Restart work. A few extra reports
from an open session cost nothing and expose nothing new.

Finding the exact moment would mean testing two other companies' tools, and the answer could change with any update.
We'd be maintaining a detail that few people would ever look up.

If someone is editing these guides anyway, they could add "an agent that's already running may keep reporting until you
close it." That is cautious enough to need no testing. It isn't worth its own task.

#### What the user would still run into

The guides say deleting the files stops the reports, without mentioning sessions that are already open. Nothing
fundamental requires that gap, and the sentence above would close it. A typical user wouldn't be bothered, because the
only visible effect is that Restart may still work.

#### Doubts

I couldn't check how either agent behaves, and nobody else has. The answer doesn't depend on it, because both outcomes
are harmless.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I delete the hook files while an agent is still open. I'd like the guide to say that this session may keep reporting
until I close it. I wouldn't notice otherwise, and it does me no harm.

#### Decision

Yes, the next ordinary docs refresh should add one cautious sentence to the removal instructions: "An agent that's
already running may keep reporting until you close it." Don't investigate reload timing, and don't make a separate
change now.

#### Why

The guides say "To stop those reports, delete" the files, so this is where someone who cares would look. "May" is
accurate whichever way the agents behave, and it won't go stale when they update.

The report is only a conversation ID sent to the user's own Farhelm, so waiting is fine. The note proposed in Q6 can
carry the reminder at almost no cost.

#### What the user would still run into

- Until the refresh, the guides don't mention open sessions. This is avoidable, but few people remove hooks while an
  agent is running.
- Afterward, someone who wants certainty may close an agent unnecessarily. Testing both agents could avoid that, but it
  isn't worth the upkeep.

#### Doubts

Nobody has established how either agent behaves. The sentence leaves that open.

#### What changed

My decision is the same. All three of us now accept a brief caveat when these pages are next edited, and none of us
wants an investigation. The remaining difference is only whether to record it, and I would.

Option: other Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I turn off setup and remove the hook files while Grok is still working. I want to know whether the conversation I start
next inside that same session can still be reported. I would rather finish my work first than stop an agent
unnecessarily.

#### Decision

Qualify the removal instructions now. Explain that removing the files prevents future starts from loading those copies,
but someone who needs reporting to stop should allow existing agents to finish and start fresh afterward. Do not promise
an immediate cutoff.

#### Why

Farhelm installs configuration that the agents themselves discover. The installed commands invoke Farhelm directly.
Removing their configuration files does not establish whether an agent that already read them will invoke those commands
again.

I found no evidence establishing when either agent reloads that configuration. Their behavior could also change across
releases. A precise claim about today’s versions would need reliable vendor documentation or isolated automated evidence
for both agents, and would need maintaining.

A sentence in the three guides gives users a dependable course of action without that investigation. I would skip a
dedicated research plan unless there is a concrete need to stop reporting without ending an existing agent.

#### What the user would still run into

Someone who needs certainty may wait for an agent to finish even if it actually notices removal immediately.
Establishing the reload behavior could spare that wait. The situation requires removing installed hooks while an
affected agent is running and needing an immediate cutoff, which limits its frequency.

#### Doubts

I could not establish the actual cutoff for either agent. That uncertainty is precisely why I would avoid promising one.

Option: other Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

I remove Farhelm’s hook files while Grok is running. I want to know whether I can count on reporting having stopped
without interrupting my work.

#### Decision

Add a short caveat at the next ordinary documentation refresh. “An agent that’s already running may keep reporting until
it exits.” Skip a separate investigation.

#### Why

The removal instructions are where someone looking for a reliable way to stop reporting will naturally look. The
qualification is useful there even without knowing how either agent reloads its configuration.

Establishing exact behavior would require evidence about two independently changing agents. Maintaining those findings
would cost considerably more than the practical benefit warrants.

The caveat can share the documentation reminder proposed in Q6.

#### What the user would still run into

Until the refresh, readers may assume removal takes effect immediately. Afterward, someone who needs certainty may wait
for an agent to exit unnecessarily. Establishing when each agent reloads its configuration could spare that wait. This
matters mainly to people removing hooks during active work who also need an immediate cutoff.

#### Doubts

Neither agent’s actual reload timing is established. The proposed wording acknowledges that uncertainty.

#### What changed

I accept A’s proposed timing. C’s objection to a dedicated task is persuasive, but the existing removal instructions
make a short qualification worthwhile during an ordinary refresh.

Option: other Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I turned off conversation hook setup for Grok or terminal Antigravity and deleted the hook file or plugin folder on my
host as documented. If I happen to have an active Grok or Antigravity session already running when I delete the file, at
worst that one open session keeps reporting its own conversation ID to my own Farhelm until I restart it. Nothing leaves
my machine, no security boundary is crossed, and every new session starts without the hook. If I want a running CLI to
pick up deleted config files, restarting it is what I would expect anyway.

#### Decision

Leave the behavior and guides as they stand; do not spend effort running live agent trials to document whether
already-running Grok or Antigravity sessions keep reporting after their hook files are deleted.

#### Why

This is a rare, low-consequence edge case governed entirely by two fast-changing external CLIs (`grok` and `agy`). The
guides do not falsely claim that file deletion stops already-running sessions immediately, and `agent-hook-injection.md`
already cautions that agent hook behavior shifts between releases. Verifying and documenting vendor-internal caching
behavior would add ongoing maintenance for facts that can go stale on any third-party update, with negligible benefit to
users.

#### What the user would still run into

An already-running Grok or terminal Antigravity session may continue reporting its conversation ID until restarted after
you remove its hook files. Whether a running third-party agent caches hooks in memory is fundamental to that agent
(necessary); adding a brief generic note to restart running sessions is avoidable, but small because few users delete
hook files mid-session and care about one local ID report.

#### Doubts

A short generic clause (“and restart any already-running sessions”) could help someone debugging why Restart still
appears in an open session, though omitting it avoids cluttering the guide with a rare caveat.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I turn off conversation hook setup and delete Farhelm’s hook file or plugin folder on my host while a Grok or terminal
Antigravity session is still open. The guide says “To stop those reports, delete” those files, which makes it sound like
deleting them cuts off reports immediately—even though an already-running session may keep reporting its conversation ID
to my own Farhelm until I close it.

#### Decision

Do not run live agent trials to establish reload timing. Instead, leave a pointer note now so the next ordinary docs
refresh adds a brief, cautious caveat to the removal instructions saying that already-running agents may keep reporting
until closed or restarted.

#### Why

We have no evidence on when `grok` or `agy` notice removed hook files, and pinning third-party CLI caching behavior
would invite drift across vendor releases. At the same time, “To stop those reports, delete” implies file removal alone
is immediately complete. A cautious “may keep reporting until you close it” sentence is accurate regardless of vendor
reload timing, needs no testing, and won’t go stale.

Because continued local ID reporting to the user’s own Farhelm is harmless and rare, it does not justify a dedicated
docs task right now; bundling a factual pointer note in `website/docs-notes.d/` with Q6 ensures the next routine docs
refresh adds it cleanly.

#### What the user would still run into

Until the next docs refresh, the removal instructions don’t mention already-running sessions (avoidable, small—rare and
harmless). Afterward, a cautious user who wants certainty may restart a running session even if that agent already
noticed removal; testing both agents could avoid that wait, but isn’t worth maintaining (avoidable, small).

#### Doubts

None.

#### What changed

I moved from A to `other`. Member A and Member B convinced me that “To stop those reports, delete” implies immediate
cutoff enough to warrant a cautious one-sentence caveat, while a `website/docs-notes.d/` note for the next ordinary docs
refresh avoids both live trials and a separate docs PR.

Option: other Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I turned off hook setup and wonder why Restart still works in Grok. The guide now tells me that the installed hook is
still there, which file to delete, and that I need to do it on each machine. The setting itself also names the file.
That answers my question.

#### Decision

Nothing more. The guides and the setting now explain what turning setup off does and how to remove what's left.

#### Why

The maintainer chose to explain the existing behavior rather than change it, and all three relevant guides now do that.
The page about custom commands mentions only turning setup on, but what it says is true and it links to the corrected
instructions. It can wait for the next docs refresh.

Removing the files automatically would mean handling machines that are offline and files another Farhelm installation
may still use. That is a lot of work to clean up something that quietly does nothing outside Farhelm.

#### What the user would still run into

I have to delete the files by hand on each host. Nothing fundamental requires that, since Farhelm installed them and
could offer to remove them on hosts it can reach. A typical user wouldn't be bothered, because few people turn this off
and leftover hooks do no harm. The maintainer has already accepted this cost.

#### Doubts

If people start turning setup off across many machines, a removal button would deserve another look.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I'm setting up a custom command for Grok, and the guide says I must turn on hook setup in Settings. If I'm starting
fresh, that works. If I already have my own reporting hook, I might turn on something I don't need, though the linked
page would tell me more.

#### Decision

Leave a note for the next docs refresh, and make no separate docs change now. The refresh should say that Grok and
terminal Antigravity need a reporting hook, which Farhelm can install from Settings.

#### Why

The sentence is wrong as an absolute requirement, so "no change" isn't right. It still gives most readers working
advice, and the links lead to accurate pages.

The refresh is the normal way to correct a guide like this, but nothing currently tracks the problem. A short note in
the place kept for such reminders fixes that in a few lines, and can carry the sentence from Q5.

#### What the user would still run into

- Until the refresh, someone with their own hook may turn on setup unnecessarily. This is avoidable by editing now.
  Farhelm would add its own file and leave theirs alone, so little harm is done.
- Removing hooks still means deleting files on each host. This is avoidable too, but occasional, and the maintainer has
  accepted it.

#### Doubts

If a refresh is far off, or someone opens a docs task sooner, the sentence should be corrected then.

#### What changed

My decision is the same. B's example of a user with their own hook is the strongest case for acting now, and I've added
it as a limit. It is uncommon and does little harm. C would wait without recording anything, but the landing report says
nothing tracks this, so it could be missed.

Option: B Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I use a custom command to start Grok. I read that conversation tracking requires opting into hook setup in Settings. I
have turned that off, yet Farhelm still learns the conversation ID. I would wonder whether custom commands ignore my
choice.

#### Decision

Correct the Custom commands guide now as a small documentation follow-up. Explain that Grok and terminal Antigravity
need a reporting hook, and that an existing hook can work with automatic setup off.

#### Why

The remaining guide does more than omit opt-out instructions. It says these agents require their opt-in setup in
Settings before conversations are captured. That is inaccurate for previously installed hooks and independently
installed reporting hooks.

The supervisor distinguishes installation from reporting for both agents, including declared command launches. The guide
already links to the corrected setup instructions, so a replacement sentence is enough. Keep the separate explanation
that a custom command needs a resume command to use Restart.

This is the same correction the maintainer approved for the other guides. It costs a few lines and a documentation
check. No installer, permission, cleanup or host changes are warranted.

#### What the user would still run into

Removing Farhelm’s hooks still takes work on each affected host. Automatic removal would require handling unavailable
hosts, different configuration locations and ownership of files. This is an occasional reversal of an explicit
installation choice, and the documented paths make it manageable.

Independently installed hooks remain the user’s responsibility. Removing them automatically would risk deleting
configuration the user created. The running-agent qualification belongs with the removal instructions as described in
Q5.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q6: B, final answer

#### As the user

I already have a working Grok reporting hook and am configuring a custom command. The guide says I must enable automatic
setup. I might unnecessarily authorize Farhelm to install and maintain additional files.

#### Decision

Record a documentation note now for the next ordinary refresh. Correct the Custom commands guide to say that these
agents need a reporting hook, which Farhelm can install if requested. Include Q5’s caveat in the same note.

#### Why

The current sentence states a prerequisite that does not exist. Existing and independently installed hooks can report
with setup disabled.

The linked guides explain the distinction, and the recommended setup works for someone starting without hooks. That
reduces the urgency. The correction itself needs only a sentence, without duplicating removal instructions.

Recording it now prevents the omission from disappearing between reviews while avoiding a dedicated documentation task.
No application or permission changes are needed.

#### What the user would still run into

Until the refresh, the incorrect prerequisite remains visible. Correcting it immediately would remove that gap, but the
linked guidance and ordinary first-time setup path limit its impact.

Removing previously installed hooks still requires visiting each affected host. Automatic removal would require handling
unavailable hosts and configuration ownership, which is disproportionate for an occasional opt-out.

#### Doubts

None.

#### What changed

A persuaded me that a tracked correction at the next refresh is proportionate. I still disagree with treating the
sentence as accurate introductory guidance. The links reduce the urgency of correcting it, but the correction should be
explicitly recorded.

Option: B Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

When I read the Grok, Antigravity, or hook-injection guides to understand what turning off conversation hook setup does,
they now explain plainly that turning off setup stops future installations and updates, that files already on disk can
still report conversation IDs for Restart, and exactly which file or folder to remove on each affected host while
leaving my own manual hooks alone.

#### Decision

No other work is needed after this change.

#### Why

The three updated guides (`grok.md`, `antigravity.md`, `agent-hook-injection.md`) and `website/CONTRACT.md` carry out
the maintainer’s 2026-12-28 decision to fix the guides and leave the app unchanged. The one page left
untouched—`custom-commands.md`—mentions Grok and Antigravity opt-in only while explaining how to enable tracking on a
custom command, and links straight to all three corrected pages; repeating opt-out details there would clutter general
guidance without fixing an untruth. Both `using/settings.md` and the in-app Settings text (`hook_setup.rs`) already
accurately state what the switch installs and leaves behind.

#### What the user would still run into

- Stopping reports completely after opting out still requires deleting the hook file or plugin folder by hand on each
  affected host. Automatic cleanup is avoidable, but would have to handle offline hosts and shared installations for an
  occasional opt-out, so it is small.
- The Custom commands guide and Settings page summarize opt-in without repeating opt-out details inline (avoidable,
  small—they link directly to the corrected guides).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

When I read the Grok, Antigravity, or hook-injection guides, they accurately explain that turning off hook setup leaves
existing hooks reporting until removed on each host. When I read the Custom commands guide, it says Grok and Antigravity
“still require their opt-in hook setup in Settings before conversations are captured,” which is slightly too absolute if
a hook was already installed earlier or added independently, even though it links straight to the corrected guides.

#### Decision

Leave a brief factual pointer note now so the next ordinary docs refresh corrects the Custom commands sentence (and adds
Q5’s running-agent caveat). Do not open a separate docs-page task just for that sentence.

#### Why

Member B is right that the sentence in `custom-commands.md` is strictly too absolute for previously installed or
independent hooks, and Member A is right that relying on a future docs refresh without tracking it would let it be
forgotten—`explain-installed-hooks` changed no code, spec, or changelog fragment that a refresh automatically inspects.

Adding one short factual note in `website/docs-notes.d/` (covering both `custom-commands.md` and Q5’s caveat) follows
`website/AGENTS.md` (“Regular changes do not edit docs pages”), costs a few lines, and guarantees the next refresh
updates it—without spinning up a separate docs PR for a sentence that already directs new users to the right setup and
links straight to all three corrected pages.

#### What the user would still run into

- Until the next docs refresh, the Custom commands bullet remains slightly too absolute for previously installed or
  independent hooks (avoidable by editing now, but small because all three links in that bullet explain the exact
  behavior and nobody is harmed).
- Removing Farhelm’s hooks still requires deleting the file or folder by hand on each affected host (avoidable,
  small—already accepted).

#### Doubts

If no docs refresh is planned soon, editing `custom-commands.md` and the three removal notes directly in one small docs
PR would also be reasonable.

#### What changed

I moved from A to B (specifically a `website/docs-notes.d/` pointer note for the next ordinary refresh, rather than a
standalone docs PR). Member B showed the sentence is strictly inaccurate, and Member A caught that waiting for a docs
refresh without a tracking note means the refresh would miss it.

Option: B Confidence: confident Limits: small

## Maintainer review

Yeah, this is intended behavior, and it's totally reasonable to be more clear in docs and stuff. But I especially agree
with the fact that the council didn't start saying, "Oh my God, we need to fix the behavior," because this is reasonable
behavior.
