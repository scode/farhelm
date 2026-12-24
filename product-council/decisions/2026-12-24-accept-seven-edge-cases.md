# Are seven odd cases acceptable as they are, and should Farhelm's rules say so?

- Outcome: tentative
- Reserved: no
- Asked by: triage of the review feedback queue's highest-priority findings, 2026-12-24
- Commit: c755f4a1f0471669c576790a45e0dabbacaa4531
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Reviews kept raising seven cases where Farhelm either does what you literally asked, or the harm looked tiny or nearly
impossible:

1. You confirm deleting a session, and the host is busy, so the Delete waits. Meanwhile Farhelm on your other computer
   takes control of that host. The Delete still goes ahead, although your first computer no longer controls the host.
2. An agent asks to stop a session. Someone restarts that session before you answer, and Allow stops the new agent.
3. You open a terminal tab and press Delete within a second. The question counts one tab too few.
4. You attached a disk inside Farhelm's own program folder on a Mac, and its name contains " on " or " (". Uninstall
   doesn't recognize it as a separate disk and deletes its files.
5. Farhelm has a /clear command that starts a new conversation and discards waiting messages. An agent could offer its
   own /clear too. You pick the agent's, cancel, and bring the line back with Up. Now Farhelm's runs instead.
6. You press Ctrl+C just as the agent finishes, and it stops your next waiting message instead.
7. A chat session ran under an older Farhelm. The agent sent so much output that Farhelm dropped some, including a
   change to the command it is asking permission for. After you update, the request can show the old command, and you
   might allow something you never saw.

In the first six the harm looked small, or the situation needs split-second timing or a setup almost nobody has. The
disk case does lose files. The choices were to drop them without a word (A), to accept them all and write down why in
Farhelm's written product rules, so that reviews stop raising them (B), or to fix them all (C).

## As the user

In most of these I would shrug: I confirmed a Delete and it happened, or I pressed a key a moment late. The last one is
different. I would press Allow because of what I read, and I could never tell that it was wrong.

## Decision

Recommended, by two of the council's three members: accept the first six and write down why, and fix the seventh. That
is between choices B and C. After an update, Farhelm doesn't offer Allow on a request from an older session if that
session lost output, or if its history is too incomplete to tell.

It is a recommendation, not a decision, because the third member would also fix three of the six. They would refuse to
uninstall when a disk's name is unclear, remember which /clear you picked, and make Ctrl+C stop only the work you were
looking at. Their reason is that these can delete files or stop work you wanted.

What you would still run into:

- The six cases stay. Each could be removed with extra checks. They need unusual timing or a setup almost nobody has,
  and the two members consider them small.
- After an update, you may be unable to allow a valid request in an old session until the agent finishes its current
  work. This is unavoidable, because the older version didn't record enough.

## Why

The six do what the screen said or happen in a split second. Fixing them would take roughly 750 lines, including changes
to how the app and hosts talk to each other, for almost no visible gain. The maintainer had earlier said to leave oddly
named Mac folders alone.

This may look at odds with the decision, made at the same time, to ignore clicks and keys that land on something you
didn't aim at. The two members see a difference. A Ctrl+C pressed a moment before the screen updates is early input,
which the maintainer had already accepted, and Up brings the message back. An approved Stop does what its card says.

The seventh is a security boundary with a fix of about 40–80 lines. The existing rule accepts it because old sessions
"record no other loss", and that isn't true: the saved conversation does show when output was lost. It affects people
updating from the current stable release.

## Where the members differed

All three wanted the seventh fixed from the start. A first chose letter B, whose text changes no code, and later
corrected it to "other". All three ended on "other", so the chair compared what they wrote: A and C agree, and B
differs.

B first wanted to guard Stop as well, and dropped that because the card says it stops the session's agent and closes its
tabs. B's best argument is about Ctrl+C: bringing a message back doesn't undo the commands that were stopped. B would
also refuse a Mac uninstall only when the unclear disk name points at the folder being removed.

A and B pointed out that an old session's history may have been shortened, which hides whether output was lost. C first
called that unavoidable and then agreed to treat it as uncertain.

## Members' answers

### A, first answer

#### As the user

In most of these I'd shrug. I confirmed a Delete and it happened. I allowed a Stop and the session stopped. I pressed
Ctrl+C a moment late, and Up brings the message back. I can't picture myself mounting a disk inside Farhelm's own
program folder.

The last one is different. After an update, a permission request might show an outdated command, and I'd press Allow
because of what I read. I couldn't notice.

#### Decision

Accept the first six and write down why. Fix the last one: when an older session may have lost output, Farhelm shouldn't
offer Allow on details it can't vouch for.

#### Why

The six either do what the user asked or need timing or a setup that hardly occurs. Fixing them would cost hundreds of
lines for no visible gain.

The outdated approval is a security boundary, and the fix is about 40–80 lines. The maintainer agreed yesterday to plug
the same kind of hole because the fix was simple. The rule accepts this gap because old sessions "record no other loss",
but v0.47.0 did write lost output into the saved conversation. The fix matters for the next stable release, when those
sessions get updated.

#### What the user would still run into

- **Tab count:** the question can be one tab short, normally for under a second, or up to about 30 seconds if an update
  is missed. With confirmations skipped, nothing is asked. Avoidable, but few would notice.
- **Stop and Ctrl+C:** either can interrupt newer work. Avoidable, but the timing is unusual, and the session or message
  can be recovered.
- **Recalled /clear:** it discards waiting messages. Avoidable, but no agent is known to offer its own /clear.
- **Mac uninstall:** files on that disk would be deleted. Avoidable, but it requires mounting a disk inside Farhelm's
  internal folder, which a reasonable user wouldn't do.
- **After the fix:** a good request may occasionally be refused after updating. That is necessary, since the lost output
  is unknown.

#### Doubts

The saved conversation is trimmed, so the fix should also treat a trimmed one as uncertain. If an agent does offer its
own /clear, revisit that case.

Option: B Confidence: confident Limits: small

### A, final answer

#### As the user

In the first six, Farhelm does what the screen said, or I was a split second late. If I restart a session and then allow
an old request to stop it, I'd be annoyed, but the card said it would stop that session's agent. The seventh is
different: I could allow a command that isn't what I read, and never know.

#### Decision

Accept the first six and write down why. Fix the seventh: after updating, don't offer Allow on details from an older
session if output was lost, or if its saved history is incomplete and Farhelm can't tell.

#### Why

The seventh is a security boundary with a small fix, like the one the maintainer approved yesterday. It affects people
updating from the current stable release.

The other six cost far more than they return. The maintainer already accepted split-second early input. For the Mac
disk, they said to leave ambiguous names alone, and nobody reasonable mounts a disk inside Farhelm's own folder.

#### What the user would still run into

- **Old Stop request:** it can stop a newer agent for up to nine minutes. Avoidable, but it needs a restart while the
  card waits. The conversation can usually be resumed, though open tabs close.
- **Late Ctrl+C, tab count:** avoidable, but brief. Up recalls the message.
- **Recalled /clear:** it discards waiting messages. Avoidable, but no supported agent is known to offer its own.
- **Mac disk:** its files would be deleted. Avoidable, but only for someone who put a disk there.
- **After the fix:** a good request may be refused until the agent finishes its current work. Necessary.

#### Doubts

The Stop case is the closest call. If people restart sessions while such cards wait, it deserves the 100–150 lines.

#### What changed

My decision is the same, but `other` is the honest letter, since B changes no code. C calls it unavoidable that Farhelm
can't know about losses in trimmed history. That is wrong: the saved conversation records that it was trimmed, so
Farhelm can be cautious. B's narrower Mac check is sensible, but its benefit is close to nil. B's strongest case is
Stop, but the card's words match what happens.

Option: other Confidence: confident Limits: small

### B, first answer

#### As the user

I would expect a Delete I confirmed to finish even if I changed computers. But if I restart a failed agent while an old
Stop request is waiting, I wouldn't expect approving that request to kill the replacement. And I would never knowingly
approve a command based on outdated details.

#### Decision

Document that accepted Deletes finish after takeover and that session-wide actions close all tabs, making the displayed
count explicitly advisory. Guard Stop against a replacement run, preserve the choice of an agent's `/clear` on recall,
keep Ctrl+C aimed at the work shown, refuse Mac uninstall when an ambiguous listing could name the installation folder,
and withhold approvals based on unreliable older records.

#### Why

The Delete already has consent. The tab question can describe its actual scope without tracking every tab individually.
The new tab isn't usable before it appears.

The other cases can end unrelated work, discard waiting messages, delete files or authorize something different from
what I saw. The earlier Mac decision protected uninstall from unrelated oddly named disks. A check restricted to the
folder being removed preserves that benefit.

Yesterday's approval decision applies here. Older transcripts can record lost output even when the current turn looks
healthy. They can also be trimmed, so absence of that evidence alone doesn't establish safety.

#### What the user would still run into

A stale Stop or interrupt may need repeating. A genuine approval may be withheld until Farhelm has trustworthy details
again. A misleading mount listing could require resolving the ambiguity before uninstalling. Better identification of
mounted volumes could remove that last inconvenience, but the unusual setup makes it a small one.

#### Doubts

Ctrl+C has a reasonable competing interpretation as an immediate interrupt of whatever is running. Preserve immediate
cancellation of a prompt I just sent, even before it appears.

Option: other Confidence: unsure Limits: small

### B, final answer

#### As the user

If I approve stopping a session's agent and closing its tabs, I expect that session to stop. I care much more if an
approval shows an outdated command, or if uninstalling Farhelm deletes files on another disk.

I also wouldn't expect interrupting one instruction to stop work on the next.

#### Decision

Accept and document the confirmed Delete, session-wide Stop and tab-count cases. Protect against outdated approvals,
refuse Mac uninstall when an ambiguous mount listing implicates the installation folder, preserve a recalled agent
command's identity, and protect the displayed turn against a late Ctrl+C.

#### Why

The Stop card describes the entire session and makes no claim about a failed run. The tab warning should say all tabs
close, with the count identifying those currently shown.

The other members underestimate the consequence of Ctrl+C. Recalling the message doesn't restore commands it terminated.
Preserve immediate interruption of a newly sent prompt while guarding a known turn against replacement.

For Mac uninstall, unrelated ambiguous volume names should remain harmless. A line identifying the directory about to be
recursively removed deserves different treatment.

Older stable releases saved evidence of lost output. Use it, and account for trimmed history that could conceal the
evidence, before offering Allow.

#### What the user would still run into

The tab count can lag. Exact counts would require checking the tabs at execution. An interrupt may need repeating, and
an ambiguous mount listing or incomplete approval history can cause unnecessary refusals. These are small
inconveniences.

#### Doubts

No supported agent has been shown to offer `/clear`. I'd fold that protection into the prompt-history work if practical.

#### What changed

The session-wide wording persuaded me to accept Stop. I retain the other safeguards because recalling text cannot
restore terminated processes, and the narrower Mac check needn't reject unrelated disks. The earlier maintainer
instruction makes that recommendation worth reviewing explicitly.

Option: other Confidence: unsure Limits: small

### C, first answer

#### As the user

In the first six cases, Farhelm either does what I asked or hits a tiny timing edge with low harm: a Delete I confirmed
finishes; an approval card saying "Stop a session's agent and close its terminal tabs" does exactly that; closing a
session with open tabs also closes one I opened a split-second ago; recalling plain `/clear` after pressing Ctrl+C runs
`/clear`; Ctrl+C right at a turn boundary stops the next queued turn (leaving its text recallable); and nobody mounts a
weirdly named disk inside Farhelm's own install folder. The seventh is different: right after updating Farhelm, I could
be shown outdated details on a permission request and click Allow on something else.

#### Decision

Accept the first six and record why in Farhelm's rules (as in Option B), with no code changes. Fix the seventh: when
adopting a pre-format-7 checkpoint whose saved transcript records lost output, engage the lost-tool-state guard so
Farhelm never offers Allow on potentially outdated details after an update.

#### Why

The first six match existing principles and precedent—confirmed intent, literal wording on screen (principle 4),
sub-second early input (`R-5NHH8`), and not guarding against bizarre self-inflicted host setups like mounting volumes
inside `~/.local/lib/farhelm` (principle 10, plus prior maintainer guidance). Fixing all six costs ~750 lines across
protocol and UI for negligible benefit. Writing the reasons into `R-S6GA7`, `R-1K60C`, `R-2ABHP`, `R-7KJS4`, `R-KKKEH`,
`R-51AQN`, and `R-HCKBW` stops repeated review churn.

The seventh crosses a permission safety boundary (principles 6, 9). Format 6 shipped days ago, not months ago;
`R-AE47K`'s excuse ("they record no other loss") is false because the checkpoint's transcript keeps `OutputGap`; and
checking for it in `on_restored` (`acp.rs`) is ~40–80 lines with zero false alarms on healthy sessions—matching
yesterday's maintainer ruling to plug simple outdated-approval holes.

#### What the user would still run into

- The six accepted edge cases remain. Each could be removed with extra guards, protocol IDs, or parser checks (60–300
  lines each, 25–40 for the Mac mount), but none would plausibly bother a typical user (small).
- If a pre-format-7 session lost output so far back that its `OutputGap` was trimmed from the transcript before
  updating, Farhelm still won't know (necessary: older formats kept no separate flag).

#### Doubts

None.

Option: other Confidence: confident Limits: small

### C, final answer

#### As the user

In the first six cases, Farhelm does what I saw on screen or hits a tiny, low-harm edge: a confirmed Delete finishes; an
approval card headed "Stop a session's agent and close its terminal tabs" stops the session's agent and tabs; closing a
session with open tabs includes one opened a moment ago; recalling plain `/clear` after Ctrl+C runs `/clear`; a late
Ctrl+C stops the next queued turn while keeping its message under Up; and no reasonable user mounts an oddly named disk
inside Farhelm's own install folder. The seventh is different: after updating an older session, I could be shown
outdated details and click Allow on something else.

#### Decision

Accept the first six and record why in Farhelm's rules, with no code changes. Fix the seventh: when adopting an older
chat session whose saved record shows lost output—or was trimmed so earlier lost output could be missing—withhold Allow
on details Farhelm can't vouch for.

#### Why

The seventh is a security boundary on sessions written by stable releases as well as recent RCs, and plugging it in
`on_restored` (`acp.rs`) is ~40–80 lines. Checking both `OutputGap` and `earlier_omitted` (already saved in checkpoints)
closes even trimmed transcripts with zero false alarms on healthy untrimmed sessions, matching yesterday's maintainer
ruling.

The other six don't justify ~750 lines of protocol and UI complexity: Stop's card never names a run or status; no
supported agent offers its own `/clear` and recalling plain `/clear` after Ctrl+C matches what's shown; late Ctrl+C
preserves early interrupts and keeps the message under Up; and guarding against mounting a volume with `on` or ` (`
inside `~/.local/lib/farhelm` fails principle 10 and the maintainer's guidance to leave ambiguous folder names alone.

#### What the user would still run into

- The six accepted edge cases remain (each avoidable with 25–300 lines of extra guards, IDs, or parser checks), but none
  would plausibly harm or bother a typical user (small).
- After the fix, a long trimmed session upgraded from an older release may have one valid in-flight approval withheld
  until the turn ends (necessary: older formats didn't record whether trimmed output held a gap).

#### Doubts

If a supported agent later ships its own `/clear`, revisit that case.

#### What changed

Held my decision to accept the first six and fix only the seventh, and adopted Members A and B's catch that trimmed
older transcripts (`earlier_omitted`) must also be treated as uncertain. Member B's push to fix four more didn't
persuade me: Stop's card literally authorizes stopping the session's agent and tabs, no supported agent has `/clear`,
late Ctrl+C preserves both the prompt and early cancellation, and the Mac mount scenario fails principle 10 and prior
maintainer guidance.

Option: other Confidence: confident Limits: small
