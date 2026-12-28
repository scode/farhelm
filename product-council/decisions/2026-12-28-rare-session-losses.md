# Which of five very rare failures that can cost a session, an agent or a recipe should Farhelm guard against?

- Outcome: tentative
- Reserved: yes, the user can lose a session or a recipe
- Asked by: triage of five findings about very rare losses
- Commit: 18aa078e2f2dc8613d75801b7d21501c6e4a89ee
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

In each case Farhelm does something it can't undo, without checking one thing that would have stopped it:

1. A new chat agent's first reply arrives while Farhelm is reconnecting to it, and the agent's process dies in the same
   moment. Replacing several sessions should skip a session with a reply the user hasn't seen, but replaces this one.
2. A new chat agent writes more than 32 MiB while it starts and Farhelm is disconnected. Farhelm keeps only the end of
   that, so it misses what the agent said first, and shows an error. Replacing several sessions then treats this one as
   having no conversation. No agent is known to write that much.
3. A backup was made while a session was being created. The user restores it later, and when Farhelm starts from it, it
   can't read or save its records. A script then repeats its request to create the session, and a second agent starts
   with the same prompt.
4. On Linux, Farhelm uses a system program (systemd-run) to start agents, and it has gone missing. Restart stops the
   working agent and then can't start the new one.
5. The user deletes a recipe, and the Delete is held up for some seconds. They import settings that contain a recipe
   with the same name, and the late Delete removes that one.

The choices were to guard against all five, against 1, 3 and 5, against all but 2, or against none.

## As the user

I delete an old recipe and import my settings file. A few seconds later the recipe I imported is gone, and I don't know
why. The others I can hardly picture, but I'd be alarmed to find a second agent repeating my prompt.

## Decision

Guard against 1, 3, 4 and 5, and state in Farhelm's written rules that case 2 is accepted. For each of the five cases,
at least two of the council's three members wanted this. With the guards:

- in case 1, the session is left out of the replacement;
- in case 3, the repeated request starts no second agent;
- in case 4, Restart refuses and leaves the working agent alone;
- in case 5, the imported recipe stays.

What the user could still run into: in case 2, the session is replaced along with the others. That is avoidable and was
considered small. In case 4, the working agent survives, but no new one can start on that host until the program is back
and Farhelm on the host has been restarted. Guarding against case 2 was turned down because no agent is known to do it.
Farhelm would also have to save a note about the missing output, or it would forget after its next restart.

## Why

Cases 1, 3 and 5 can lose something or repeat work without the user noticing, and one small check closes each. The check
for case 3 also fixes a simpler way to get a second agent. Case 4 costs 30 to 60 lines and keeps a working agent alive.

## Where the members differed

The final choices were A: 1, 3 and 5; B: all five; C: all but case 2. The script compares only the options and reports
no majority. By case, all three agree on 1, 3 and 5, B and C on 4, and A and C on leaving out 2. I counted that as two
of three, so the outcome is tentative and not deadlocked.

A first left out case 3 as well, and added it when the check turned out to be small. The best argument against the
decision is A's on case 4: both programs come in the same package, and the maintainer already calls such a host broken.

For case 5, A and B would refuse the import while a Delete is unanswered. C would have the late Delete recognize that an
import came in between, which also covers other ways of deleting a recipe.

## Members' answers

### A, first answer

#### As the user

I can picture only case 5: I delete an old recipe, then import my settings file, and the recipe is missing afterwards.
I'd be puzzled, then import again.

In 1 and 2, I marked sessions for replacement, and nothing I had sent through Farhelm had been answered. Farhelm already
asks before a replacement discards an unsent draft. I can't picture 3 or 4 happening to me.

#### Decision

Fix 1 and 5, and accept 2, 3 and 4 in the rules.

- **Case 5:** Import waits until a recipe Delete has finished, and says so.
- **Case 1:** if Farhelm loses the agent before finishing its check, bulk Replace leaves that session alone.

#### Why

Case 5 needs no ordering logic. Import already refuses while other Settings deletes and saves are running, so this
extends an existing rule. The current exception relies on the helm seeing a Delete that may still be queued.

Case 1 is a few lines: treat output as unread when the check is cut short. It also makes an existing promise true.

Case 3 needs a badly timed backup, a restore, a failed read or save at startup, and a script repeating an old request.
The rules already accept a duplicate agent after two independent faults. Case 4 is a broken host, as the maintainer has
ruled. No known agent does what case 2 needs.

#### What the user would still run into

- **Case 2:** a session with a startup error can be replaced in bulk. Avoidable by marking it unclear.
- **Case 3:** a second agent can repeat a prompt. Avoidable with one more check.
- **Case 4:** Restart can stop an agent on a damaged host. Avoidable by checking for both programs.

A typical user would meet none of these.

#### Doubts

Case 3's check is also small, so including it (B) would be reasonable. I haven't confirmed the size of either fix.

Option: other Confidence: confident Limits: small

### A, final answer

#### As the user

I can picture case 5: I delete an old recipe, import my settings file, and the recipe is missing afterwards. In case 1,
I'd want a session with a reply I haven't seen left out of a bulk replacement. In case 3, I'd be alarmed to find a
second agent repeating a prompt in the same folder, though I can't picture getting there myself.

I can't picture 2 or 4 at all.

#### Decision

Guard against 1, 3 and 5, and accept 2 and 4 in the rules. For case 5, Import waits until every recipe Delete has been
answered, including one from an earlier Settings window, and says why.

#### Why

- **Case 1** is a few lines and makes an existing promise true.
- **Case 3** is 10 to 20 lines, and the same check fixes another reported case.
- **Case 5:** blocking the import is easier to understand than a Delete refused afterwards. If tracking Deletes from an
  earlier window proves awkward, noting the configuration when the helm receives the Delete also protects the recipe.
- **Case 4** is a broken host, as the maintainer has ruled. The narrow check still leaves every later start failing.
- **Case 2** needs agent behavior nobody has seen, and a lasting mark changes a saved format.

#### What the user would still run into

- **Case 2:** a chat that failed at startup can be replaced in bulk. Avoidable with a saved mark.
- **Case 4:** Restart can stop a working agent on a damaged Linux host. Avoidable for 30 to 60 lines.

A typical user would meet neither.

#### Doubts

Case 4's check is modest, so C is reasonable. I'd still not add code for a system missing half of a package.

#### What changed

I now include case 3. In the first round I dropped it for needing too many things to go wrong. The check is smaller than
I assumed and also closes a second, simpler route to a duplicate agent.

I still leave case 4 out. The best argument is that Restart should never stop an agent when a replacement can't start.
But both programs ship together, and the maintainer already treats such a host as broken.

Option: B Confidence: confident Limits: small

### B, first answer

#### As the user

I select several failed sessions and ask Farhelm to restart what it can and replace the rest. I trust it to distinguish
a fresh start from a conversation worth keeping. If it tells me some output was lost, I'd want to decide about that
session myself.

I also expect a repeated request to start an agent only once, Restart to preserve a working agent when it already knows
a replacement can't start, and Delete to affect the recipe I selected.

#### Decision

Guard against all five. Leave an uncertain chat out of bulk Replace, explain why, and let me replace it individually.

#### Why

The two chat cases merit the same answer. Farhelm knows it missed output that could have identified a conversation. The
existing replacement confirmation warns about losing work, but I rely on Farhelm's judgment about which sessions qualify
for replacement when answering it.

The second case is the weakest. Even so, the output limit is shared with diagnostic output, and Farhelm already
recognizes the particular startup failure. There's no need to preserve more output to remember that uncertainty.

The backup case can repeat work without anyone realizing it. The recipe case can delete something the user never agreed
to delete. Both warrant their small checks.

A damaged Linux installation is outside Farhelm's control, but checking that the launching program still exists before
stopping an agent is inexpensive. Repeating the entire system check would be excessive.

#### What the user would still run into

Missing output cannot establish whether a conversation existed. An individual decision is reasonable. A launch can still
fail after a successful check because the host changes in between. No preliminary check can guarantee success.

#### Doubts

None, provided the Linux check stays narrow and the lost-output case uses the existing refusal mechanism.

Option: A Confidence: confident Limits: necessary

### B, final answer

#### As the user

When I select several failed sessions, I rely on Farhelm to recognize which conversations can continue. If Farhelm knows
it missed an answer, I'd prefer to decide about that session individually.

I expect a repeated request to start an agent only once, Restart to preserve a working agent when a replacement clearly
cannot start, and Delete to affect the recipe I selected.

#### Decision

Guard against all five. Keep an uncertain chat out of bulk Replace while Farhelm remembers the lost output. Refuse
configuration import while a recipe Delete awaits an answer, including one started in an earlier Settings window.

#### Why

The two chat cases share a reason to refuse replacement. An inexpensive in-memory safeguard covers both during ordinary
use. Changing a saved format for the second case seems excessive.

The backup check also prevents duplicate agents after a failed folder listing. Repeating an agent's instructions unseen
is serious enough to justify that small check.

Verify that the Linux launch program still exists before stopping an agent. Leave broader recovery from a broken
installation alone.

For recipes, extend the existing import refusal to cover unanswered Deletes. Keep the helm's protection once deletion
has begun.

#### What the user would still run into

Restarting Farhelm on the host can erase the lost-output safeguard. Persisting it would prevent that, but requires both
an exceptional startup flood and another restart to matter.

A moved Linux tool can require restarting Farhelm on that host. Rechecking its location would help. A tool disappearing
after a successful check remains possible.

#### Doubts

The lost-output safeguard is the closest call.

#### What changed

A persuaded me that preventing the recipe overlap is simpler. C persuaded me against changing the saved format. The
cheaper in-memory check still earns its place.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

When I bulk-replace sessions, I expect Farhelm to skip any session with unread output; wiping one that replied right
before its process died breaks that trust. If I delete a recipe while a slow terminal open delays my requests, then
import a configuration containing a recipe of the same name, I expect the imported recipe to stay instead of
disappearing seconds later. If I restart a working agent on Linux when a required system tool is missing, I want Restart
to refuse before killing my agent. If I restore a backup and a script retries a create request, I don't want a second
agent running the same prompt unseen. By contrast, I can't picture a real agent dumping 32 MiB before answering its
first prompt—and if a broken one failed while starting, replacing it is reasonable.

#### Decision

Guard against cases 1, 3, 4, and 5 so bulk Replace protects unread output, Restart verifies both Linux tools before
stopping an agent, delayed recipe deletes don't remove newly imported recipes, and retried creates see restarted
sessions after a restored backup. Accept case 2 in the rules.

#### Why

Cases 1, 3, and 5 prevent silent work loss or duplicate agents with small checks completing existing guards: preserving
the unread flag across early reconnect returns, checking beyond generation 0 on backup-restored launch evidence, and
recording import generation when a queued delete arrives. Case 4 adds only ~50 lines to check the cached `systemd-run`
path alongside `systemctl` in Restart's pre-check (and re-probe if missing), protecting running agents and allowing
recovery if the tool moves or returns.

Case 2 would add ~100–150 lines of persisted state across checkpoints for a hypothetical 32 MiB pre-prompt startup flood
with no real conversation to lose.

#### What the user would still run into

- If an agent ever wrote over 32 MiB during initial startup while disconnected and failed to start, bulk Replace would
  still replace it and drop any unsent prompt or attachments. Carrying a startup-gap flag through checkpoints (Option A)
  would prevent this, but typical users won't hit it (avoidable, small).
- A Linux tool vanishing between Restart's check and the new launch, or a backup restored after every trace of a
  restarted session is gone, cannot be prevented (necessary).

#### Doubts

Case 4 is very rare on standard Linux distributions shipping both systemd tools together, so Option B is a reasonable
alternative.

Option: C Confidence: confident Limits: small

### C, final answer

#### As the user

When I bulk-replace sessions, I expect Farhelm to skip any session with unread output; wiping one that replied right
before its process died breaks that promise. If I delete a recipe while a slow terminal open delays my requests, then
import a configuration with a recipe of the same name, I expect the imported recipe to stay instead of disappearing
seconds later. If I restart a working agent on Linux when its launch tool is missing, I want Restart to refuse before
killing my agent. If I restore a backup and a script retries a create request, I don't want a second agent running the
same prompt unseen. By contrast, I can't picture a real agent dumping 32 MiB before answering its first prompt—and if a
broken one failed while starting, replacing it is fine.

#### Decision

Guard against cases 1, 3, 4, and 5 so bulk Replace protects unread output, Restart checks both Linux tools before
stopping an agent, delayed recipe deletes don't remove newly imported recipes, and retried creates see restarted
sessions after a restored backup. Accept case 2 in the rules.

#### Why

Cases 1, 3, and 4 are all small, narrow checks: preserving unread across early reconnect returns; checking beyond
generation 0 on restored launch evidence (10–20 lines, also fixing the folder-listing-failure overlap); and verifying
the cached `systemd-run` path alongside `systemctl` in Restart's pre-check (30–60 lines, keeping the cached-probe rule
intact).

For case 5, recording the import generation when the helm receives a queued Delete fixes the root cause for every caller
without making Settings track Deletes from earlier windows. For case 2, a durable mark needs ~100+ lines and a
saved-format change for a session that never received a prompt.

#### What the user would still run into

- If an agent ever dumped over 32 MiB during initial startup while disconnected and failed to start, bulk Replace would
  still replace it and drop any unsent prompt or attachments. Persisting a startup-gap flag (Option A) would prevent
  this, but typical users won't hit it (avoidable, small).
- On a broken Linux host whose launch tool vanished, later starts still fail until Farhelm there restarts; a tool
  vanishing after Restart's check, or a backup restored after all traces of a restarted session are gone, cannot be
  prevented (necessary).

#### Doubts

Case 4 is rare on standard Linux distributions shipping both systemd tools together, so dropping it (Option B) remains a
reasonable alternative.

#### What changed

Held Option C, narrowing case 4 to check the cached launch tool without changing the cached-good-probe rule. A's
argument to drop case 3 didn't hold up once the chair confirmed it is 10–20 lines and fixes a second overlap bug, and
stamping the import generation on arrival in the helm fixes case 5 at its source for all callers. B's case for case 2
didn't persuade me: even sharing the buffer with startup diagnostics, no prompt has been answered and the durable fix
needs a saved-format change.

Option: C Confidence: confident Limits: small
