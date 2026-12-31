# Should Restart suggest a choice that may be unavailable?

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of supervisor-launch-errors
- Commit: 6fdfdddedc30cc4c378befce52fc265bc1a0d82c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-30

## The question

When Restart can’t check the conversation yet, should Farhelm still suggest naming it yourself? Do the launch, Git and
Trash errors need any other changes?

## As the user

I turned off resume for a custom agent after launching it. During a brief read failure Restart tells me to try again in
a minute or use Restart with… now. That option is disabled. Separately, after a failed move I want to know where my
files are.

## Decision

Restart tip (tentative). Leave as landed — no follow-up. A temporary check failure can still point to a disabled Restart
with… after you change or remove a custom agent. That wasted trip to the menu is avoidable but rare. Nothing stopped.
Try Restart again in a minute.

Other launch errors (confident). Leave as landed — no follow-up. Git warns that a failed checkout move may have changed
files. In Trash, Copy can give a stale path when neither location can be checked. Older errors can lack a full path.
Those rare gaps can’t reliably be filled from the available information.

## Why

The wait advice works even after the agent changes. A qualification still sends you to the menu to find out. If neither
folder can be checked, the last known path may be the only lead.

## Where the members differed

A and C kept the tip. B moved from removing it to qualifying it, which avoids promising a disabled option. All three
accepted the remaining errors.

## Members' answers

### Q1: A, first answer

#### As the user

I press Restart on a session running my own custom agent. Farhelm says it couldn't check which conversation the agent is
in, that nothing was stopped, and to try again in a minute. It adds that I can name a conversation in Restart with…
instead. If my custom agent can't do that, I open the menu, find the choice unavailable, and go back to waiting. I'd
barely care.

#### Decision

Leave it. The main advice, to wait a minute and try again, is right for every agent. The extra tip is right for custom
agents that can resume by name.

#### Why

- **It's brief.** The message appears only when a read fails and Farhelm is still retrying, which lasts at most a
  minute.
- **The mismatch is narrower than the question suggests.** The message requires that the session was launched with a
  resume command. As I read it, the tip is wrong only if the custom agent was deleted or lost that command after the
  session started. That takes two unlikely things at once.
- **The fixes cost more than they give.** The host writing the message doesn't know the current custom agent settings,
  which live with the app. Checking them would add a dependency to a temporary error. Dropping the tip for all custom
  agents is easy, but takes good advice from those it works for.

#### What the user would still run into

A tip that occasionally leads to an unavailable choice. Nothing fundamental requires it. Removing it means having the
app add the tip, since it knows the agent's settings. A typical user wouldn't meet it, and nothing is stopped or lost.

#### Doubts

I read the code and didn't reproduce the message.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I press Restart on my custom agent. Farhelm says it's still checking which conversation the agent is in, that nothing
was stopped, and to try again in a minute. It adds that I can name a conversation in Restart with…. If I've turned off
resuming for that agent since the session started, the menu shows that the choice is unavailable, and I wait the minute.

#### Decision

Leave the message as it is.

#### Why

- **The tip is right for nearly everyone who sees it.** The session must have started with a resume command. The tip
  fails only if the agent was changed or deleted afterwards and a brief read failure happens at the same time.
- **The main advice always works.** A wrong tip leads to a menu that says the choice is unavailable. Nothing is stopped
  or lost.
- **"If it's available" adds little.** The person with the changed agent would still open the menu to find out. For
  everyone else, the sentence gets longer and less sure of itself.
- **Something this rare and harmless should be left alone**, even when the fix is one sentence.

#### What the user would still run into

An occasional tip that leads to an unavailable choice. Nothing fundamental requires it. Removing it completely means
having the app add the tip, since the app knows the agent's current settings. A typical user wouldn't meet it.

#### Doubts

B's wording is accurate and does no harm. If someone is editing this message anyway, I wouldn't object to it.

#### What changed

Nothing in the decision. B's new wording removes my main objection to its earlier answer, because agents that can resume
keep the tip. We now agree on everything except whether one sentence is worth changing. I don't think it is, because the
reader would do the same thing either way.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I restart a custom agent after switching conversations. Farhelm says it’s still checking which conversation I’m in, has
stopped nothing, and suggests trying again in a minute. It also suggests entering the conversation myself. If I’ve since
turned off resumption for that agent, I’ll find that option unavailable. I’d prefer advice I can act on.

#### Decision

Keep the advice to wait a minute. For custom agents, leave the additional suggestion to the Restart menu, which can
explain whether Restart with… is available.

#### Why

The proposed command check already happens. A terminal launch without a saved resume command gets its own refusal before
reaching the temporary failure message.

The remaining discrepancy arises when the saved command supports resumption but the current registration has changed or
disappeared. Plain Restart uses the saved command. Restart with… needs the current registration, which only the helm
knows about.

The supervisor already omits the custom-agent suggestion for missing conversations for precisely this reason (R-C34JG).
Apply the same distinction here. This is a small wording change with no new lookup or change to restart eligibility.

#### What the user would still run into

Someone who could resume immediately by naming the conversation might wait a minute unnecessarily. The option remains
discoverable in the Restart menu. Showing tailored advice in the error would require the app to supply it using its
registration information. That seems excessive for a custom agent encountering a temporary report failure during
Restart.

#### Doubts

A conditional suggestion such as “If Restart with… is available” would also be reasonable.

Option: other Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I press Restart on my custom agent. Farhelm says it’s still checking which conversation the agent is using, nothing
stopped, and I should try again in a minute. If I already know the conversation ID, I’d appreciate knowing there might
be a quicker way forward.

#### Decision

Keep the tip with conditional wording. “If Restart with… is available in the app, you can specify the conversation there
now.”

#### Why

The saved launch already establishes that the agent had a resume command. The tip becomes inaccurate if the registration
subsequently disappears or loses resumption support. The supervisor cannot establish whether that happened from its
saved command.

The existing advice to wait is useful regardless. Adding a short qualification preserves the alternative for everyone
who can use it, including someone reading the refusal through the CLI. It requires no new lookup, capability check or
coordination between the supervisor and the app.

The discrepancy is uncommon enough that I wouldn't schedule separate work for it. The wording change is worthwhile
because it is genuinely trivial.

#### What the user would still run into

Someone whose custom agent registration changed may open the menu and discover the option is unavailable. Avoiding that
trip would require tailoring the error using the current registration. Few users will encounter a temporary report
failure during Restart after changing their agent’s capabilities.

#### Doubts

None.

#### What changed

I retain the conditional wording. A and C make a convincing case against removing useful advice or adding a registration
lookup. Neither cost applies to the revised sentence. The distinction from the lasting missing-conversation refusal also
supports keeping the tip here.

Option: other Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I'm running a custom agent session and press Restart while Farhelm is momentarily unable to read the agent's
conversation report. Nothing stops; Farhelm tells me it couldn't check which conversation the agent is in, is still
trying, and to try again in a minute—and adds that I can specify a conversation now in the app's Restart with… form.
Only if I had already deleted that custom agent or removed its resume command since starting the session would Restart
with… be unavailable in the app, making that extra sentence a harmless dead end while I wait a minute.

#### Decision

Leave the temporary read-retry message as landed.

#### Why

The premise of Option B is narrower than it sounds. In `crates/farhelm-supervisor/src/service/core.rs`,
`waiting_for_report` only fires when `snapshot.restart_offer` is `Resume` or `NotCaptured`, which already requires a
saved resume command (`agent_kind/mod.rs` returns `NoResumeCommand` when `resume_template` is `None`). So a custom agent
launched without resume never sees this message.

The advice can only misfire when four things coincide: a custom agent launched with reporting and resume later loses
resume support or is deleted in the helm, a transient OS read error hits the pinned reporting process
(`positional::CUSTOM`), and the user clicks Restart inside that brief retry window. Because the supervisor doesn't hold
the helm's custom-agent catalog (`R-PKF9T`), checking the stored command wouldn't detect a changed registration anyway;
omitting the sentence unconditionally for `AgentKind::Custom` would remove helpful advice for intact custom agents to
polish a quadruple-rare case where nothing stops and the UI already greys out Restart with…. Per principle 8, leave it
alone.

#### What the user would still run into

If a custom agent launched with reporting and resume is later deleted or stripped of resume support in the helm, and the
user presses Restart during a brief report-read retry, the temporary refusal still mentions Restart with… even though
the app disables it. Nothing fundamental prevents suppressing it (the supervisor could omit the hint for custom agents
or the helm could strip it), so it is avoidable, but a typical user is very unlikely to hit all four conditions or be
bothered when nothing stops.

#### Doubts

If strict consistency with `R-C34JG`'s custom-agent omission on `NotCaptured` refusals is valued over keeping the hint
for intact custom agents, dropping the sentence for `AgentKind::Custom` would be only a few lines.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I press Restart on a custom agent session while Farhelm is momentarily unable to read the agent's conversation report.
Nothing stops; Farhelm tells me it couldn't check which conversation the agent is in, is still trying, and to try again
in a minute—and adds a tip that I can specify a conversation now in the app's Restart with… form. Even if I had since
turned off resume for that agent, I still open the menu to see whether it's available, find it greyed out, and wait the
minute I was already told to wait.

#### Decision

Leave the temporary read-retry message as landed.

#### Why

Member B's conditional wording ("If Restart with… is available in the app…") avoids dropping good advice for intact
custom agents, but still isn't worth a follow-up change after landing.

- **Broadening it weakens the common case:** Changing the shared sentence in
  `crates/farhelm-supervisor/src/service/core.rs` (`waiting_for_report`) would hedge accurate advice for every built-in
  agent where Restart with… is guaranteed available.
- **Scoping it adds churn for almost no user gain:** Branching on `AgentKind::Custom` adds a custom-agent wording path,
  tests, and a review/landing cycle for a triple-rare coincidence (a custom agent launched with reporting and resume
  later loses resume support in the helm, a transient OS read failure hits its pinned process, and Restart is pressed
  inside that one-minute window).
- **No practical difference for the user:** Even with conditional wording, someone in that rare state still opens the
  Restart menu to check whether Restart with… is available—the exact same action they take today, with nothing stopped
  or lost. Per principle 8, leave it alone.

#### What the user would still run into

If a custom agent launched with reporting and resume is later deleted or stripped of resume in the helm, and the user
presses Restart during a brief report-read retry, the temporary refusal still mentions Restart with… unconditionally
even though the app disables it. Avoidable (conditional wording or app-side tailoring), but a typical user is very
unlikely to hit this or be bothered when nothing stops.

#### Doubts

If the message is touched later for another reason, softening the wording for custom agents would be harmless.

#### What changed

Held Option A. Member B's conditional wording solves the main objection to dropping the tip, but didn't change my
choice: hedging the shared text weakens built-in agents' advice, scoping it to custom agents still spends a change cycle
on a triple-rare case, and neither saves the user from opening the menu to check.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I mistype a program name, wait on a busy checkout, or find a folder stuck in Trash. Farhelm now says which program is
missing, why it's waiting, or where the folder is. That is what I wanted. I can't think of an ordinary next step in
these situations where I'd be stuck.

#### Decision

No other work.

#### Why

- **The six reported problems are explained where they happen.** The safeguards on launching and deleting didn't change.
- **The one leftover is Q1.** It isn't worth a change.
- **The rest has no user behind it.** The report suggests continuing work that is already planned and names no other
  gap. Something that just landed should normally be left alone until people report trouble.

#### What the user would still run into

- **An old Trash failure can lack a clear location.** Errors saved by earlier versions may hold a shortened path.
  Farhelm says which operation failed and doesn't guess. The missing text can't be recovered, so this is necessary.
- **The last recorded Trash path can be out of date** when Farhelm can verify neither location. It can't know where a
  folder went if someone else moved it, so this is necessary too.
- **The Restart with… tip from Q1.** This is avoidable but small.

#### Doubts

I relied on the report for the Trash behavior and its test results, and didn't check each case in the code.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I start a session on a remote host and it fails. I want to know which program to install, whether another checkout is
holding things up, or whether I should inspect the files before trying again. If Trash gets stuck, I want the folder’s
location and the name of whatever prevented deletion.

#### Decision

Keep the landed changes. I wouldn't schedule further work on these errors beyond Q1.

#### Why

The explanations distinguish failures that call for different actions. A missing executable can also mean its
interpreter is missing. The checkout wait names the repository and explains why another session might need attention.

The brief combines two different failures. The warning about Git changing files concerns updating a ready checkout after
moving its files into place. Trash separately reports removal failures and locates the folder, including when an
attempted move was rolled back.

The subsequent session-error changes improve access to the full explanation and distinguish retrying from starting over.
Trash still verifies the folder before attempting deletion. A useful path for investigating a failure gives Farhelm no
additional authority to delete anything.

#### What the user would still run into

If Farhelm cannot confirm either possible folder location, it displays the recorded hidden path. Copying it may lead
nowhere. This takes a removal problem and an inability to establish either location. Distinguishing an unverified path
would require carrying that fact through the listing and its displays. The likely consequence is a little extra
investigation.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

When a program is missing, Codex's home check fails, a checkout waits on a shared repository cache or fails, a
conversation wasn't captured, or Trash gets stuck deleting a folder, Farhelm now explains what actually went wrong in
plain terms, shows where the stuck folder lives with a Copy button, and points me to Restart with… before Replace.

#### Decision

No other work is needed after landing.

#### Why

All six UX findings landed across #7322, #7331, and #7337 with matching contract updates, targeted unit/GUI/e2e
coverage, updated goldens, and independent spec and wording reviews. The landing pass also resolved the subtle
integration details: preserving quiet Git fetches alongside checkout failure messages, checking the actual on-disk Trash
path after each Delete or Retry attempt, and keeping old or malformed Trash errors out of the bell's copyable path. The
only leftover raised in the report is the rare custom-agent retry-window hint handled in Q1, and the tab-close follow-up
from `session-errors-and-retry` is already covered elsewhere. Per principle 8, no further follow-up is warranted.

#### What the user would still run into

During Trash removal, if Farhelm cannot confirm either the hidden or original folder name on disk, it falls back to the
last recorded hidden path, which can be stale. Something fundamental requires this: Farhelm cannot confirm a location
that the filesystem check could not verify.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

## Maintainer review

Agreed without giving a reason.
