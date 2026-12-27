# Follow-ups after credential-delivery and cleanup changes

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of credential-delivery-follow-ups
- Commit: 398e2d8fad79cf03cc71de12d9cae3a0c767234f
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent updates finished several credential-delivery improvements: a failure delivering or removing Claude or Codex API
credentials no longer blocks updating or removing a GitHub token on the same host (or vice versa), with both reasons
shown when both fail; replacing a credential on a sandbox or container now warns and retries on reconnect when an old
temporary copy cannot be removed; ordinary SSH hosts get a one-time sweep for leftover temporary copies after updating
Farhelm on the host; rerunning sandbox setup after a failed Take over (claiming a host previously owned by another
Farhelm installation) preserves existing Codex credentials; and when Take over cannot save its local reminder to clean
up old credentials before connecting, Farhelm now explains that clearly instead of blaming credential storage or SSH.
Four follow-up questions came up afterward:

1. **Ordinary SSH hosts still say credentials could not be installed when the new file succeeded and only removing an
   old temporary copy failed:** Farhelm writes credentials via temporary files so updates never leave a half-written
   file behind. On a sandbox or container, when Farhelm writes a new credential file successfully but cannot delete an
   old temporary copy, Hosts accurately reports that the new credential is in place while old temporary copies could not
   be confirmed gone. On an ordinary SSH host, the same failure still reports that the credential "could not be
   installed," even though the new file was written and only temporary-copy cleanup failed. During planning, fixing this
   on ordinary SSH hosts was excluded on the assumption that telling the two cases apart required changing how Farhelm
   and the host's background service communicate. Should Farhelm leave this wording gap as is, note it for the next time
   that communication format changes for another reason, plan a standalone communication-format change, or (a fourth
   option raised during the council's review) fix the wording without changing the communication format by having the
   host's background service describe the cleanup failure in its existing error text and making Farhelm's opening phrase
   neutral?
2. **Two adjacent credential-warning clarity issues remain separate and tracked:** Two nearby issues were deliberately
   left outside this work and already have their own open tracking issues: some existing credential warnings still use
   misleading wording (such as blaming an "SSH timeout" when Farhelm actually timed out waiting on itself on your own
   computer), and a failed credential upload to a sandbox or container hides the failure reason while safe wording rules
   (to avoid leaking secrets in error messages) are still being finalized. Should Farhelm leave both issues to their
   existing tracked issues with no extra action from this review, or pull one or both forward into a dedicated follow-up
   plan now?
3. **When a GitHub token is also configured, API-credential uploads get about 14 of the 30 seconds before timing out:**
   To stop a stalled Claude or Codex API-credential upload from blocking a GitHub token update or removal on the same
   host, Farhelm gives API credentials at most half of the remaining delivery time whenever GitHub may need work, and
   also reserves 5% of the 30-second delivery attempt (1.5 seconds) so Farhelm has time to record and return a stalled
   upload's own clear error instead of losing the entire attempt to the overall timeout. Together, those leave about 14
   seconds (minus any time spent reading saved credentials or preparing the transfer) for the API-credential upload when
   a GitHub token is also chosen — or when Farhelm has not yet confirmed that no earlier GitHub token remains on the
   host to remove. On a very slow host where uploading that small file consistently takes more than 14 seconds, every
   attempt will time out and Hosts will report a timeout, whereas previously it had nearly 30 seconds. Should Farhelm
   keep the ~14-second split and 5% reporting reserve as they are, give slower hosts more headroom (for example,
   shrinking the reporting reserve or raising the overall time limit when both credentials need work), or set this aside
   for later review?
4. **Anything else needed after these credential-delivery updates:** Beyond items 1–3, does anything else in these
   changes need a fix, follow-up, or decision?

## As the user

1. I replace a GitHub token on an ordinary SSH server (perhaps because I want the old token off that machine). The new
   token is written and active, and only deleting an old temporary copy fails. Farhelm tells me the token "could not be
   installed," sending me off to troubleshoot why the new token failed instead of telling me the new token is live and
   an old copy of the previous secret may still be sitting on disk. On an ordinary SSH server, however, both steps
   happen locally inside one private folder owned by Farhelm, so failing to delete an old copy right after writing a new
   file in the same folder almost never happens in normal use.
2. A credential upload to a container fails and Farhelm gives me no reason, leaving a full disk, a dropped connection,
   and a permission problem looking identical. Another time, a credential save blames an "SSH timeout" even though the
   delay happened inside Farhelm on my own computer. Both are frustrating when something goes wrong, though Farhelm
   still reports the failure and retries later, and neither breaks running sessions or loses work.
3. I configure both Claude or Codex credentials and a GitHub token on a host. The credential files are tiny, so on any
   normal connection uploading one takes well under a second and a ~14-second limit is plenty — and if that upload
   stalls, removing or updating my GitHub token still finishes instead of being blocked. Only on a severely degraded
   host that always takes longer than ~14 seconds to send a tiny file would I hit repeated timeouts.
4. I replace a GitHub token on a sandbox or container. The new token arrives and only old temporary-copy cleanup fails.
   Settings tells me "Saved, but couldn't deliver to [host]: the new GitHub token is in place, but Farhelm could not
   confirm that old temporary copies are gone." Meanwhile, the attention list labels the host "Credentials not
   delivered," and Host details says "Credentials not delivered: the new GitHub token is in place…". The app directly
   contradicts itself in the same sentence, leaving me to guess whether the token actually arrived or whether I should
   replace it again. Separately, if this happens the first time a GitHub token is set up on a sandbox or container (for
   example, when an older temporary copy from an interrupted attempt remains behind), private checkouts started by
   Farhelm still work, but other Git tools running there may still ask me to sign in because Git's additional sign-in
   helper waits for cleanup to finish.

## Decision

1. **Ordinary SSH hosts still say credentials could not be installed when only temporary-copy cleanup failed —
   tentative:** Recommendation (two of three council members; awaiting a decision from the maintainer): fix the wording
   without changing how Farhelm and the host's background service communicate. Have the host's background service
   explicitly report when replacing (or removing) the credential file succeeded and only deleting an old temporary copy
   failed, and make Farhelm's opening wording neutral (for example, saying the update did not finish instead of saying
   the credential could not be installed) so the combined message tells the truth, while continuing to retry cleanup on
   reconnect. A standalone communication-format change and deferring to a future format change were turned down because
   both outcomes already trigger the same retry behavior and no format change is needed — correcting the premise on
   which this gap was excluded during planning. The third council member recommends leaving it as is because on an
   ordinary SSH host, writing the file and deleting old temporary copies in the same folder happen locally inside one
   private folder owned by the host service (unlike sandboxes and containers, where a network drop can fall between two
   separate remote commands), making that failure close to unreachable in normal use and not worth changing both Farhelm
   and the host's background service on its own.
   - _Limits:_ An ordinary SSH host running an older copy of Farhelm's background service will keep producing the old
     wording until that host is updated. This is necessary because the older program already on the host writes that
     text. (A lost network reply can also leave the outcome genuinely unknown until another connection settles it, which
     is likewise necessary.)
2. **Two adjacent credential-warning clarity issues remain separate and tracked — confident:** Leave both issues to
   their existing tracked issues with no extra follow-up plan from this review. Pulling one or both forward now was
   turned down because neither issue was caused or worsened by these changes (which already improved the most common
   remote timeouts with per-credential messages), both are already tracked with clear next steps (including showing
   failure reasons Farhelm knows itself without exposing raw remote output that could contain a secret), and the
   remaining warning wording belongs in one consistent pass alongside related credential-warning fixes rather than
   piecemeal.
   - _Limits:_ Until those existing issues are fixed, failed credential uploads to sandboxes and containers still omit
     the reason Farhelm knows itself, and an overall timeout can still blame SSH for a local wait. This waiting period
     is avoidable (by pulling the work forward now), and small because both issues are already tracked, failures are
     always reported and retried, and no user work is lost.
3. **API-credential uploads get about 14 of the 30 seconds when a GitHub token is also configured — confident:** Keep
   the ~14-second split and 5% reporting reserve as they are. Giving slower hosts more headroom was turned down because
   ensuring a stalled API upload cannot block a GitHub token removal is the higher priority (and was already approved),
   shrinking the 1.5-second reporting reserve to half a second frees only one second overall — adding just half a second
   to the API-credential upload once the remaining time is split in half — while risking losing the per-credential
   timeout report under local load, and raising the overall time limit makes every stalled host wait longer and delays
   other work sharing that host's connection. Once Farhelm confirms no GitHub token is chosen or present on a host, API
   credentials already receive nearly the full 30 seconds again.
   - _Limits:_ A host that consistently needs more than about 14 seconds (or somewhat less when earlier setup steps run
     on a sandbox or container) to upload its small API-credential file while a GitHub token is also configured will
     time out on every attempt and show a timeout warning in Hosts. This is avoidable (by raising the overall delivery
     time limit), and small because healthy hosts transfer a tiny file in well under a second and failures are reported
     clearly.
4. **Anything else needed after these credential-delivery updates — confident:** Add this leftover-cleanup case to the
   existing tracked issue about post-delivery setup steps being wrongly labeled as undelivered credentials, and fix them
   together so Host details, the attention list, the host's status indicator, and Settings all use neutral headings
   (such as "Credential warning" and "Saved with a warning") whenever a credential arrived and only cleanup or a
   follow-up setup step failed, and clarify when Git's additional sign-in helper setup is waiting on cleanup. Doing
   nothing was turned down because the new cleanup warning was added specifically to tell the user truthfully that the
   new credential is in place, yet those screens immediately contradict that sentence by labeling the credentials as
   undelivered (and fixing these surrounding status headings also prevents the same contradiction if item 1's ordinary
   SSH host wording fix is made, since item 1 changes the detail sentence inside the warning while these headings sit in
   front of it).
   - _Limits:_ On a sandbox or container, if a first GitHub token is written while an old temporary copy cannot be
     removed, setting up Git's additional sign-in helper still waits until temporary-copy cleanup succeeds on a later
     reconnect. This is avoidable (by running that helper setup first and remembering its completion separately), and
     small because Farhelm warns clearly and Git inside Farhelm-started sessions and checkouts already uses the token
     directly without that helper. (The sandbox documentation's note about when that helper is ready can be updated
     during the next documentation refresh.)

## Why

1. **Fixing ordinary SSH host cleanup wording without a protocol bump (Q5):** Inspecting
   `crates/farhelm-supervisor/src/service/credential_files.rs` (lines 171–178) and
   `crates/farhelm-helm/src/provisioning/credential_delivery.rs` (lines 212–238) shows that the assumption behind
   Maintainer Decision #6 — that distinguishing write failure from leftover-copy cleanup failure requires a wire
   protocol bump — does not hold for wording. On ordinary SSH hosts there is no `gh` helper setup, so Farhelm takes the
   same recovery action either way (keep the slot unknown, warn, and retry on reconnect). The supervisor already knows
   whether `write_durable_sync` or `remove_durably` succeeded before `swept` failed and returns a free-text
   `ControlMsg::Error { message, .. }` that the helm appends after its own opening wording. Having the supervisor state
   that the new file is in place (or removal succeeded) while old temporary copies could not be removed, and changing
   the helm's opening phrase from "could not install…" to a neutral phrasing like "updating the GitHub token did not
   finish," takes roughly 15 lines with no protocol bump or forced fleet upgrade. The dissent rests on frequency: unlike
   sandboxes and containers (where install and cleanup are two separate SSH commands that a network drop can split),
   ordinary SSH hosts perform both locally in one blocking call inside the supervisor's own `0700` state directory (and
   cleanup ignores non-files and unrelated names), so unlink failing immediately after rename in the same directory is
   close to unreachable without a disk fault or externally locked file.
2. **Leaving adjacent credential-warning issues to existing tracking (Q6):** Neither issue was introduced or worsened by
   `credential-delivery-follow-ups` (which replaced the most common `"SSH timeout"` cases with per-slot `LAUNCH_TIMEOUT`
   and `GITHUB_TIMEOUT` messages). Both already have accurate tracking items with concrete fixes:
   `review_feedback_queue/credential-warning-words-mislead.md` (covering remaining `TIMED_OUT` local waits and
   inconsistent terms such as "managed launch credentials" vs. "agent API credentials") and
   `efforts/user-experience-tweaks/environment-credential-failure-reason-hidden.md` (covering safe locally known causes
   for sandbox/container uploads). Fixing the wording items together in one pass — alongside the Q8 label contradiction
   — avoids piecemeal churn and duplicate planning.
3. **Keeping the ~14-second split and 5% reporting reserve (Q7):** In
   `crates/farhelm-helm/src/provisioning/credential_delivery.rs` (lines 1882–1896),
   `github_deadline = deadline - self.budget / 20` reserves 1.5 seconds of the 30-second `COMMAND_TIMEOUT` for
   reporting, and `launch_deadline` takes half of the remaining time (~14.25 seconds when the full budget is available)
   whenever GitHub may need work (`R-0FYHC`, matching Maintainer Decision #4). Protecting GitHub token revocations from
   a stalled API upload is a real security boundary. Reducing the reserve to 500 ms buys only ~0.5 seconds while risking
   the outer timeout swallowing the per-slot report under local SQLite contention, and raising `COMMAND_TIMEOUT` holds
   the per-host delivery lock longer on stalled hosts, delaying reconnects, saves, and take-over cleanup notes.
4. **Fixing the self-contradictory "Credentials not delivered" headings (Q8):** PR #6786 (`6316e9c2b`) added accurate
   `FileWording::leftover` messages (`credential_delivery.rs`, lines 227 and 235), but three UI surfaces still wrap
   every `host.credential_warning` unconditionally as a delivery failure:
   `crates/gui/farhelm-gui/src/hosts/identity/phase.rs` (line 300, `"Credentials not delivered: "`),
   `crates/gui/farhelm-gui/src/session_list/attention.rs` (line 321, `"Credentials not delivered"`), and
   `crates/gui/farhelm-gui/src/settings/credentials.rs` (line 666, `"Saved, but couldn't deliver to "`). The existing
   finding `extra-step-flagged-as-undelivered-credentials.md` already describes the same prefix bug for extra setup
   steps, so folding this leftover-cleanup case into it fixes all three surfaces (and the avatar indicator) with neutral
   headings in one pass. The Tensorlake guide's note about `gh` helper timing fits the normal docs-refresh flow.

## Where the members differed

- **Q5 (Ordinary SSH host cleanup wording) — chair's correction to the script's comparison:**
  ``scripts/product-council.ts`` printed ``no majority (compare the \``other\` answers
  yourself)``after round 2 because it compares option letters only and never counts``other``votes as agreement. Reading the round-2 answers shows a **2–1 majority for the same``other``proposal** (fixing the wording via``ControlMsg::Error`
  and a neutral helm prefix without changing the wire protocol), making Q5 **tentative** rather than deadlocked.
  - Round 1 was a three-way split: Member A proposed `other` (confident) for the protocol-free wording fix; Member B
    chose Option C (confident) for a standalone wire protocol change; and Member C chose Option A (confident), arguing
    that local unlink failing after rename in the supervisor's `0700` directory is near-impossible.
  - In round 2, after the chair verified both facts (the wording can be fixed via `ControlMsg::Error` without a protocol
    change, and the local POSIX failure is much rarer than a two-SSH-command sandbox drop), Members B and C both adopted
    Member A's protocol-free wording fix (`other`, confident) — noting that the plan's earlier exclusion had assumed a
    protocol change was needed and the fix is roughly 15 lines. At the same time, Member A switched from `other` to
    Option A (confident), persuaded by C's round-1 argument that the local failure in Farhelm's own private folder is
    close to unreachable and not worth a two-sided change on its own.
  - The best argument against the majority recommendation is Member A's final position: because writing and unlinking
    run locally in one private folder owned by the supervisor (ignoring non-files and unrelated names), the failure is
    virtually unreachable in normal use, so even a small change on both helm and supervisor may not be worth making for
    its own sake.
- **Q6 (Adjacent tracked credential-warning issues):** In round 1, all three members chose Option A (confident), but
  Member B marked `Limits: avoidable` (rating the underlying unhelpful messages until scheduled) while Members A and C
  marked `Limits: small`. In round 2, Member B changed `Limits` to `small` (holding Option A, confident), agreeing that
  the question is only whether to pull two already-tracked pre-existing issues ahead of their queues. The best argument
  against leaving them in their existing queues is that until those entries are worked, a user troubleshooting a failed
  upload or local timeout can still be misled.
- **Q7 (API-credential ~14-second budget split):** All three members agreed unanimously and confidently on Option A in
  round 1 with no debate needed. The best argument against leaving the split as is is that nobody measured real delivery
  times on slow sandboxes, and a host consistently needing over ~14 seconds while a GitHub token is also configured will
  time out on every attempt.
- **Q8 (Anything else needed):** Round 1 split 2–1 — Members A and C chose Option A (confident), while Member B chose
  Option B (confident) after spotting that Host details, the attention list, and Settings unconditionally label the new
  leftover-cleanup warning as undelivered credentials. After the chair verified all three UI strings in `phase.rs`,
  `attention.rs`, and `credentials.rs`, Members A and C both moved to Option B (confident) in round 2, converging with
  Member B on extending the existing `extra-step-flagged-as-undelivered-credentials.md` finding so all surfaces use
  neutral headings and agree with the warning message. No counterargument remained after verification.

## Members' answers

### Q5: A, first answer

#### As the user

I replace my GitHub token for a server and Farhelm says it "could not be installed". I'd try again, or go looking for a
permission problem. In fact the new token is there and working, and what's left is an old copy of the previous one. That
is worth knowing, because I may have replaced the token to get rid of it.

I'd very rarely see this.

#### Decision

Fix the wording now, without changing how Farhelm and the host talk to each other. The message says that the new
credential is in place but an old temporary copy could not be removed.

#### Why

The reason given for postponing doesn't hold for the wording. The host already answers a failure with a free-text
explanation, and Farhelm shows it after its own "could not install…" opening. The host knows which part failed and
discards that fact just before writing the text. It can say so instead, and Farhelm's opening can become neutral, such
as "The GitHub token update didn't finish".

That's a small text change in two places. A protocol change is needed only if Farhelm must act differently in the two
cases, and it needn't, because both are retried at a later connection.

The case is rare, since a folder that just accepted a new file seldom refuses to delete an old one. I'd leave it if it
were expensive. The maintainer has already agreed that untrue messages should be corrected.

#### What the user would still run into

A host that hasn't been updated yet gives the old explanation until it is. That's necessary, because the older program
there writes that text.

#### Doubts

The maintainer excluded this believing it needed a protocol change, so the record should say that the premise changed.

Option: other Confidence: confident Limits: necessary

### Q5: A, final answer

#### As the user

Farhelm says my new token couldn't be installed on a server, although it's there and only an old copy remains. I'd be
misled. But I now struggle to describe how I would ever get into this situation on an ordinary server.

#### Decision

Leave it. I'm still warned, and Farhelm tries again at a later connection.

#### Why

On an ordinary server, writing the new file and deleting the old copy happen together, on the same machine, in a private
folder that Farhelm owns. If the folder accepts the new file, it will practically always let Farhelm delete the old one.
The cleanup also ignores anything there that isn't a plain file with exactly the kind of name Farhelm gives its copies,
so a stray folder can't cause this. That leaves a disk fault or a file someone deliberately locked.

Sandboxes and containers are different, because the cleanup there is a separate remote command that can be cut off. They
already have the accurate message.

A protocol change (C) is far too much for this. Even my wording fix touches the programs on both sides, for a message
that almost nobody will see.

#### What the user would still run into

In that near-impossible case, the message blames the installation. Nothing fundamental requires that, and a wording
change on both sides would remove it. A typical user won't meet it.

#### Doubts

If someone reworks these messages anyway, this can be corrected without a protocol change. The record should say so,
because the plan assumed otherwise.

#### What changed

C's argument changed my mind. I had called this rare but cheap to fix. After checking how the cleanup works, I think
it's close to unreachable, and then even a cheap fix isn't worth making for its own sake.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I rotate a GitHub token and Farhelm says it couldn't install the replacement. I might spend time checking the new token
or rotate it again. Meanwhile, the actual problem is that an old temporary copy may still be on the server.

I'd want to know both which credential new work will use and what remains to be cleaned up.

#### Decision

Make a dedicated follow-up so ordinary SSH hosts report successful replacement and failed cleanup separately. Keep the
warning and retry cleanup on reconnect.

#### Why

Farhelm already knows both outcomes on the host. The supervisor combines them into one failure before replying, and the
desktop describes that failure as an unsuccessful installation. The same problem can misdescribe a removal that
succeeded apart from cleanup.

A distinct reply for successful file work with incomplete cleanup would let Farhelm tell the truth without interpreting
error text. This is worth doing independently. The maintainer excluded protocol changes from the landed plan, and
Farhelm's engineering rules explicitly say that needing a protocol change is no reason to defer the right design.

This is especially important when the leftover contains a credential. The user needs to understand what remains even if
retrying ultimately succeeds.

#### What the user would still run into

A lost reply can leave the outcome genuinely unknown. Farhelm should say so until another connection settles it.
Updating the host service is also required for the new reply, as with other protocol changes.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q5: B, final answer

#### As the user

I rotate a GitHub token and Farhelm says it couldn't install the replacement. I'd investigate the new token, although it
already works and the outstanding problem is an old temporary copy.

I'd want the warning to tell me which credential is in place and what cleanup remains.

#### Decision

Correct the wording using the existing communication between Farhelm and the host. When replacement succeeds but cleanup
fails, say both things explicitly. Keep retrying cleanup on reconnect.

#### Why

The supervisor already knows the separate results before combining them into one error. Its existing error reply carries
an explanation that the desktop displays after its own introductory wording.

The supervisor can describe the successful replacement and unfinished cleanup. The desktop can introduce the explanation
neutrally, for example with “GitHub token update incomplete”. Apply the same distinction to a successful removal with
leftover copies.

Both outcomes already require another delivery attempt. Farhelm has no reason to interpret the explanation
programmatically, and the existing safeguards against displaying secrets can stay.

#### What the user would still run into

An older supervisor cannot provide the more precise explanation until updated. A lost reply can also leave the outcome
genuinely unknown. Neither case justifies guessing what happened.

#### Doubts

None.

#### What changed

A demonstrated that my proposed structured reply was unnecessary for the behavior we want. C also made a persuasive case
that this particular filesystem failure is exceptionally uncommon, although the supervisor actually attempts cleanup
before the replacement. Given the small wording correction available, I'd still fix it. The maintainer's earlier
exclusion rested on a protocol change being necessary.

Option: other Confidence: confident Limits: necessary

### Q5: C, first answer

#### As the user

On an ordinary SSH host, I update a credential. Farhelm writes the new credential file successfully, fails to delete an
old temporary copy in the same private folder, and warns me in Hosts that the credential "could not be installed."
Because it says the install failed, I might think my agents still lack the new token rather than realizing the new token
is live and an old temporary copy couldn't be removed. Still, I am clearly warned, Farhelm retries cleanup on reconnect,
and this failure is virtually unreachable in normal use.

#### Decision

Leave the ordinary SSH host wording as it is rather than changing the wire protocol or tracking a protocol follow-up for
it.

#### Why

Checking `credential_files.rs` shows why ordinary SSH hosts differ fundamentally from sandboxes and containers. On
sandboxes and containers, installing the file and sweeping temporary copies are two separate SSH commands, so a
realistic network drop or timeout between them leaves the new file in place while cleanup fails. On an ordinary SSH
host, both operations run locally inside one blocking call in the supervisor's own `0700` state directory with no
network hop in between. On POSIX, if creating and renaming the new file in that directory succeeds, unlinking a sibling
temp file in that exact same directory can only fail from an exotic anomaly (such as an immutable file or directory
someone placed inside Farhelm's private state folder, or a microsecond I/O glitch). Bumping the wire protocol (Option C)
would force host upgrades across every user's fleet for nothing, and keeping a backlog TODO for a future protocol bump
(Option B) adds ongoing tracking and future compatibility surface for a near-impossible edge case where the user is
still warned and retried anyway.

#### What the user would still run into

In that exotic filesystem failure on an ordinary SSH host, Hosts says the credential could not be installed instead of
saying the new credential is in place while old copies remain, though the supervisor log names the copy failure and
Farhelm retries on reconnect. This is avoidable via a protocol change, but a typical user will not encounter it.

#### Doubts

A sensible person could prefer Option B as a low-cost note to piggyback on a future protocol bump for full wording
parity with sandboxes and containers.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I replace a GitHub token on an ordinary SSH server. The new token is written and active, and only deleting an old
temporary copy fails. Farhelm tells me it "could not install" the token, sending me off to debug why the new token
failed instead of telling me the new token is in place and an old copy of the previous secret may still be sitting on
disk.

#### Decision

Fix the wording without changing the wire protocol: have the host's background service report when the new file
succeeded and only removing an old temporary copy failed, and make Farhelm's opening wording neutral so the combined
message tells the truth.

#### Why

Checking `credential_files.rs` and `credential_delivery.rs` confirms Member A's insight: no wire protocol bump is
needed. On ordinary SSH hosts there is no `gh` helper setup, so Farhelm takes the exact same action for a failed write
and a failed copy cleanup (keep the slot unknown, warn, and retry on reconnect). The supervisor already knows whether
`write_durable_sync`/`remove_durably` succeeded before `swept` failed and already returns a free-text
`ControlMsg::Error` that the helm appends after its own opening phrase. Making the supervisor report the leftover-copy
failure explicitly and changing the helm's opening phrase from "could not install..." to a neutral phrasing like
"updating the GitHub token did not finish" is roughly 15 lines with zero protocol bump or forced host upgrades. That
beats Option C (unnecessary wire bump) and Option A (leaving an untruthful message when the fix is trivial, per
`2026-12-24-messages-tell-the-truth.md`).

#### What the user would still run into

An older host service that hasn't been updated yet will keep sending its old error text until updated. This is necessary
because the older binary already on that host writes the message.

#### Doubts

None.

#### What changed

Changed from Option A to `other`. In Round 1 I treated this as requiring a wire protocol bump for a very rare local
POSIX failure; Member A showed that `ControlMsg::Error` plus a neutral helm prefix fixes the untruthful message in ~15
lines without touching the wire protocol, which makes fixing it clearly worthwhile.

Option: other Confidence: confident Limits: necessary

### Q6: A, first answer

#### As the user

My token doesn't reach a container, and Farhelm says only that it couldn't install it. I don't know whether the disk is
full or the connection dropped. Another time it blames SSH when the delay was on my own computer. Both would annoy me,
but only on a day when something else has already gone wrong.

#### Decision

Leave both to their existing entries. They're real and should be fixed there, not in a new plan started from this
review.

#### Why

Both entries describe the problem clearly and propose a fix. This work made neither worse for the user, and nothing here
makes them urgent.

They also belong with their neighbors. Several other recorded findings concern the same warnings, such as having no
visible way to resend credentials. Rewording the messages once, together, beats doing it in pieces.

One thing for whoever picks up the wording entry: some newer messages say "agent API credentials" where older ones say
"managed launch credentials" for the same thing. They should end up with one name.

#### What the user would still run into

Until those entries are done, some warnings stay vague or point at the wrong cause. Nothing fundamental requires that,
and removing it means doing the tracked work. A typical user sees it only when a delivery fails. The failure itself is
always reported, and nothing is lost.

#### Doubts

If those entries sit untouched for long, the missing reason is the one to do first, because the user can't work out what
to fix.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

A credential doesn't reach my container and Farhelm doesn't say why, or it blames SSH for a delay on my own computer.
I'd be annoyed, but I'd know that it failed, and this happens only when something else has already gone wrong.

#### Decision

Leave both to their existing entries.

#### Why

Both are recorded with concrete fixes, and these changes didn't make either worse. The messages should be reworded
together with their neighbors, not in pieces.

#### What the user would still run into

Until that work is done, some warnings stay vague or point at the wrong cause. Nothing fundamental requires that, and
the tracked work removes it. A typical user meets it only after a failed delivery. The failure is always reported, and
nothing the user made is lost.

#### Doubts

Nobody has said when the entries will be done. The missing reason matters more than the wording, because without it the
user can't tell what to fix.

#### What changed

Nothing. B calls the limit avoidable because someone troubleshooting can be sent the wrong way. That's true of the
problem, but it isn't something a typical user runs into. The question here is also only whether to pull the work
forward, and B agrees that it shouldn't be. Asking the maintainer to confirm that existing entries stay where they are
would add nothing.

Option: A Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

A credential save times out and Farhelm blames SSH, although I can still use the host. On another host an upload fails
without saying why. In either case I have little idea what to try next.

I'd want Farhelm to distinguish a connection problem from its own delays, without putting my token into an error
message.

#### Decision

Leave both issues with their existing tracking items. Keep their proposed corrections, including giving a safe reason
for an upload failure whenever Farhelm knows one.

#### Why

Both items are still present and describe concrete fixes. The timeout wording item covers local waits and several other
misleading messages. The upload item already identifies a useful distinction between facts Farhelm can supply itself and
raw output that might repeat a secret.

The landed work improves the timeout messages for individual credential files. The misleading SSH wording remains for
the overall timeout. The implementation still suppresses most upload diagnostics except a recognized session-limit
refusal.

Neither finding requires another round of investigation here. I would keep the wording work independent so it can
proceed without waiting for decisions about showing more upload detail.

#### What the user would still run into

Until those items are addressed, someone troubleshooting a failed upload can still be sent in the wrong direction.
That's avoidable and potentially frustrating. Correcting the timeout wording and exposing known, locally determined
failure categories would remove most of it.

Some remote failures genuinely provide no safe explanation beyond the step that failed.

#### Doubts

The existing items establish what needs doing, but I found no commitment about when they will be addressed.

Option: A Confidence: confident Limits: avoidable

### Q6: B, final answer

#### As the user

A credential upload fails and Farhelm gives me no reason. Another time it blames SSH when the delay occurred on my own
computer. Both make troubleshooting harder, although I know something failed and can still use the host.

#### Decision

Leave both issues with their existing tracking items. Keep the proposed improvements to the wording and safe failure
explanations without starting another plan for them here.

#### Why

Both items accurately describe the remaining problems. The upload item already identifies useful information Farhelm can
supply without exposing potentially sensitive host output. The wording item covers several related messages that should
use consistent names and remedies.

The landed work improves individual credential timeout messages. The misleading SSH wording remains when the overall
attempt expires, including while waiting for local work.

Neither problem was introduced by these changes. Scheduling them separately now would duplicate the existing
prioritization work without resolving a new dependency.

#### What the user would still run into

Until the tracked work lands, some unsuccessful uploads will require extra troubleshooting, and an overall timeout can
still point at the wrong cause. Completing those items removes the avoidable part. These shortcomings require a delivery
failure or exhausted deadline, and Farhelm still reports failure and retries unfinished work.

Some host errors may genuinely offer no safe additional explanation.

#### Doubts

None.

#### What changed

I previously rated the outstanding messages themselves. The chair's distinction is persuasive. The decision here is
whether to give two already tracked problems additional priority. Given the circumstances in which users encounter them
and the existing failure reporting, the consequence of retaining their current priority is small.

Option: A Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

When credential delivery fails, I can still run into two unhelpful messages: some warnings use internal or inaccurate
wording (like "managed launch credentials," "SSH timeout" even for a local wait, or "cleanup is pending" without telling
me to fix a broken settings file and click Retry), and a failed credential upload to a sandbox or container doesn't tell
me why it failed (full disk, dropped connection, or permissions all look the same). Both are real rough edges when
something goes wrong, though neither breaks my session, loses data, or leaves me stuck.

#### Decision

Leave both issues to their existing tracking items (`review_feedback_queue/credential-warning-words-mislead.md` and
`efforts/user-experience-tweaks/environment-credential-failure-reason-hidden.md`) with no extra follow-up plan from this
review.

#### Why

Neither issue was caused or worsened by `credential-delivery-follow-ups`—in fact, the landed work already replaced the
most common `"SSH timeout"` cases with clear per-slot timeout messages (`LAUNCH_TIMEOUT`, `GITHUB_TIMEOUT`). Both
remaining problems are already accurately captured where they belong: the hidden sandbox/container upload reason was
already triaged into the `user-experience-tweaks` effort (`#6796`), and the misleading credential-warning phrasing is
queued in `review_feedback_queue/` so all those strings can be fixed together in one consistent pass rather than
piecemeal. Pulling either into a separate ad-hoc plan now would duplicate tracking and jump ahead of peers with similar
impact.

#### What the user would still run into

Until those existing tracking items are worked, failed sandbox/container credential uploads still omit the helm-known
cause, and some credential warnings still use unclear wording (including `TIMED_OUT` blaming an "SSH timeout" on a local
lock or database wait). This delay is avoidable by pulling them forward now, but small given they are already tracked
and carry no security or data-loss risk.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

When a credential delivery fails, I can still hit two rough messages: a sandbox or container upload failure gives no
reason at all (full disk, dropped connection, and permissions look identical), and a local lock or database timeout
still blames an "SSH timeout" alongside other confusing credential wording. Both are annoying when something goes wrong,
though neither breaks sessions, loses data, or leaves me stuck.

#### Decision

Leave both issues to their existing tracking items (`review_feedback_queue/credential-warning-words-mislead.md` and
`efforts/user-experience-tweaks/environment-credential-failure-reason-hidden.md`) with no separate plan started from
this review.

#### Why

Both issues pre-date this plan (which actually improved the most common remote timeouts with per-slot messages), both
are accurately captured in the repository's normal tracking queues, and the wording item belongs in one coherent pass
with its neighboring credential-warning findings (including the Q8 label contradiction). Pulling them into an ad-hoc
plan from this review would duplicate tracking and jump them ahead of peer UX items.

#### What the user would still run into

Until those existing tracking items are worked, failed sandbox/container uploads still hide helm-known causes and some
credential warnings remain misleading. The limit of _this_ decision is only waiting for those queues to run rather than
starting a duplicate plan; nothing is lost and failures are always surfaced, so it is small.

#### Doubts

None.

#### What changed

Held Option A and `Limits: small`. Member B marked `Limits: avoidable` because the underlying bugs haven't been
scheduled yet, but Option A does not accept leaving them unfixed—it routes them to their existing queues. Escalating a
unanimous queue-routing decision to the maintainer via `avoidable` isn't warranted when both items are already tracked
and cause no data loss or stuck state.

Option: A Confidence: confident Limits: small

### Q7: A, first answer

#### As the user

I've chosen Claude credentials and a GitHub token for a server. The files are tiny. If sending one takes more than 14
seconds, my connection is so bad that working there is already miserable. What I'd care about more is that when I
withdraw a GitHub token, it goes away even if something else is stuck.

#### Decision

Leave the time split as it is.

#### Why

It protects the more important thing, removing a token I no longer want on that machine. The maintainer approved the
split, knowing that a very slow upload could time out sooner.

The proposed adjustments barely help. Shrinking the reporting reserve to half a second gives the upload about half a
second more. A longer overall limit makes every stuck host take longer to report.

The limit also eases by itself when no GitHub token is chosen. Once Farhelm has confirmed that none is on the host, the
other credentials get nearly the whole time at the next attempt.

#### What the user would still run into

A server that always needs more than about 14 seconds, or somewhat less if earlier steps on a sandbox or container were
slow, never gets the Claude or Codex credentials while a GitHub token is also chosen. Hosts says that it timed out.
Nothing fundamental requires that exact limit, and a longer overall limit would remove it. A typical user won't meet it,
because the upload is one small file.

#### Doubts

Nobody measured real delivery times on slow sandboxes. If timeouts get reported, raise the overall limit.

Option: A Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

I remove a GitHub token while my agent's credentials are having trouble reaching the server. I'd be considerably more
concerned about the token remaining there than about having to retry the agent update.

On a slow connection, though, repeatedly getting the same timeout after reconnecting would be frustrating.

#### Decision

Keep the current time split and reporting allowance. Give GitHub changes a chance to finish even when the agent
credentials stall, and tell me which operation timed out.

#### Why

The split protects a withdrawal the user has already requested. The reporting allowance protects the useful distinction
between the two outcomes.

With the full 30 seconds available, the agent work gets 14.25 seconds when GitHub might need work. Reducing the
reporting allowance to half a second would buy the agent operation just half a second. Increasing the overall deadline
would extend waits for stalled hosts and could delay other saves.

I found no evidence that otherwise healthy hosts commonly need that long for these small files. The allowance covers
several operations, though, so file size alone doesn't settle the question.

#### What the user would still run into

A host that consistently needs longer than its share can keep failing on every retry. Even an unchanged GitHub selection
can reserve time because the saved token might have changed. Farhelm could check the current token revision earlier or
allow a longer attempt. The extra work seems unwarranted absent evidence of recurring delays on usable hosts.

#### Doubts

Actual timing data from affected hosts could change this judgment.

Option: A Confidence: confident Limits: small

### Q7: C, first answer

#### As the user

I configure both an API credential and a GitHub token on a host. On any normal host, writing a tiny credential file
takes well under a second, so a ~14-second limit for the API credential upload is plenty of room, and if that upload
stalls, my GitHub token update or revocation still gets its own ~14 seconds and isn't blocked. Only on an extremely slow
or degraded host where uploading a tiny file consistently takes more than 14 seconds would I hit repeated timeouts—and
if I do, Hosts tells me clearly that updating the agent API credentials timed out.

#### Decision

Keep the ~14-second split and 5% reporting reserve as landed.

#### Why

Protecting GitHub token removals from being starved by a stalled API-credential upload is a real security boundary, and
the maintainer already approved splitting the remaining delivery budget in half for this exact reason (Maintainer
Decision #4). Adjusting the reporting reserve from 5% (1.5 seconds of the 30-second `COMMAND_TIMEOUT`) down to 500 ms
would add only half a second to the API upload (~14.25s to ~14.75s)—imperceptible to any real slow host—while risking
the outer timeout dropping the per-slot report under local SQLite contention. Raising the overall pass budget would hold
the per-host delivery mutex longer on stalled hosts, delaying reconnects, credential saves, and take-over cleanup notes
that share a 20-second connection deadline.

#### What the user would still run into

A host where uploading a tiny API-credential file consistently takes over ~14 seconds (or ~9 seconds during a slow
first-run Claude onboarding seed) while a GitHub token is also configured will time out on every attempt and show a
timeout warning in Hosts. This is avoidable by raising the overall delivery budget, but small: healthy hosts transfer a
sub-4 KiB file in well under a second, and failures are reported clearly.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q8: A, first answer

#### As the user

I replace or remove credentials and expect each one to succeed or fail on its own, with a message that tells me which.
After an update I expect old leftovers to be cleaned up without having to do anything. That's what these changes give
me, and I can't find an ordinary situation where they'd surprise me badly.

#### Decision

Nothing else needs to happen.

#### Why

I looked for ways this could hurt someone. A failed credential no longer blocks the other one, each success is
remembered, and failed cleanup is retried at a later connection. The one-time check on ordinary servers touches only
Farhelm's two private files and their temporary copies, never personal Git or agent settings. Someone who edited those
private files by hand could lose the edit, but that is changing Farhelm's internals.

The website's sandbox page says Git's helper is ready before the first clone, which isn't true while cleanup is pending.
Git in sessions and checkouts started by Farhelm uses the token without that helper, so private clones there still work.
The next docs refresh can correct it.

#### What the user would still run into

On a sandbox or container, GitHub's own Git setup waits until an old copy has been cleaned up. Nothing fundamental
requires that order. It was chosen so that a cleanup that keeps failing doesn't rerun the setup each time. It would
matter only to someone using Git there outside Farhelm's sessions while cleanup is failing, and Farhelm warns about the
failed cleanup.

#### Doubts

I read the main delivery code and the reports, not every line. Real sandboxes and real older hosts weren't tried by the
people who built it.

Option: A Confidence: confident Limits: small

### Q8: A, final answer

#### As the user

I replace the GitHub token for my sandbox. Farhelm answers: "Saved, but couldn't deliver to my-sandbox: the new GitHub
token is in place, but…". The host is marked "Credentials not delivered". Which half do I believe? I'd probably replace
the token again.

#### Decision

Make the headings agree with the message. When the new credential is in place and only cleanup is unfinished, no heading
or label says that it wasn't delivered. Add this case to the existing entry about hosts wrongly marked "Credentials not
delivered", and fix them together.

#### Why

These changes added an accurate message and put it under headings that contradict it, in three places: the host's
details, the attention list and Settings. An accurate message was the point of the work, so this is unfinished, not a
separate wish.

It can realistically happen on sandboxes and containers, where a dropped connection can fall between installing the file
and cleaning up.

The existing entry, `extra-step-flagged-as-undelivered-credentials.md`, already describes the same fault for two other
steps and proposes the right kind of fix, so this needs no new plan. A neutral heading such as "Credential warning"
would cover all of them.

#### What the user would still run into

On a sandbox or container, GitHub's own Git setup still waits for the cleanup. Nothing fundamental requires that order.
Changing it would mean remembering that setup separately. Git in sessions started by Farhelm works without it, so a
typical user won't notice.

#### Doubts

None.

#### What changed

B found something I missed. I had read the new messages without checking what the app puts in front of them. I've now
confirmed the wording in all three places.

Option: B Confidence: confident Limits: small

### Q8: B, first answer

#### As the user

I replace a sandbox's GitHub token. Settings says it couldn't deliver the token, the host is marked “Credentials not
delivered,” and opening its details tells me the new token is in place.

I'd have to guess which statement to believe. I might also wonder why a private checkout works while another Git tool
still asks me to sign in.

#### Decision

Make the summary, host details and save result agree when the new credential arrived but cleanup remains unfinished.
Explain when Git's additional sign-in setup is waiting for cleanup, and correct the sandbox guide accordingly.

#### Why

The new explanation is accurate, but the surrounding interface still contradicts it. Host details prepend “Credentials
not delivered” to every credential warning. The attention list and avatar use the same diagnosis, and Settings
introduces a replacement warning with “Saved, but couldn't deliver to”.

The existing finding about extra setup steps being labelled as undelivered credentials should cover this newly
introduced case too. Use a neutral heading such as “Credential warning” wherever several outcomes share a heading, and
preserve the specific explanation for each file.

The Tensorlake guide also promises that Git's helper is ready before cloning. Farhelm's own checkouts can use the token
independently, so the guide should explain that distinction.

#### What the user would still run into

A tool relying solely on Git's configured helper can still lack sign-in until cleanup succeeds. This affects first-time
helper setup when cleanup also fails. Running helper setup earlier and remembering its success separately could remove
that limitation, but the maintainer deliberately accepted the delay to avoid repeated setup attempts.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q8: B, final answer

#### As the user

I replace a sandbox's GitHub token. Settings says it couldn't deliver the token, the attention list agrees, and the
host's details say the new token is in place.

I'd have to guess which message to trust. I might replace a working token again and overlook the remaining cleanup
problem.

#### Decision

Extend the existing finding about credentials incorrectly being marked undelivered to cover successful replacements with
unfinished cleanup. Make the attention list, host details, avatar and save result agree.

#### Why

The new explanation accurately describes what happened, but every surrounding message assumes a delivery failure. That
produces a contradiction whenever the new cleanup warning appears.

The implementation already carries an explanation suitable for displaying to the user. A neutral heading such as
“Credential warning” and a save result such as “Saved with a warning for [host]” would accommodate partial success,
ordinary failure and multiple problems without interpreting the warning's wording.

The existing `extra-step-flagged-as-undelivered-credentials.md` finding covers the same underlying problem. Extend it
with this specific case rather than creating another independent plan. The Tensorlake guide's promise about Git helper
readiness can be corrected during its next refresh.

#### What the user would still run into

Git tools relying exclusively on the configured helper may still lack sign-in while first-time helper setup waits for
cleanup. Running that setup earlier and remembering its success separately could remove the limitation. Its impact is
small because Farhelm-started sessions and checkouts already receive the token directly.

#### Doubts

None.

#### What changed

The other members' assessment of delivery and retry behavior holds. It doesn't resolve what the user actually reads. The
chair's verification confirms that the newly accurate explanation appears under contradictory headings, making this a
concrete addition to the existing finding.

Option: B Confidence: confident Limits: small

### Q8: C, first answer

#### As the user

API-credential failures no longer block GitHub token updates or removals (and vice versa), both reasons show when both
fail, sandbox and container replacements warn and retry failed temporary-copy cleanup, ordinary SSH hosts get a one-time
sweep for leftover temporary copies after updating, sandbox setup reruns preserve Codex credentials after a failed
take-over, and a take-over blocked by an unsaved local cleanup note gives a clear, truthful explanation instead of
blaming SSH or generic credential storage.

#### Decision

Nothing else needs to happen beyond Q5–Q7.

#### Why

Checking all four landed commits (`40a77beda`, `1acc3dd87`, `6316e9c2b`, `bd3c47d98`), their specs, and the schema 119
migration shows that every requirement and edge case—including keeping the delivery lock across both slots, reverting
in-memory launch stamps on a failed record write, stopping on removed hosts or `Replaced` answers, and keeping the local
take-over failure cleanly separated from SSH errors—was handled thoroughly with no bugs or overlooked traps. The
Tensorlake docs note about `gh` helper timing is already covered by the existing docs-refresh flow and draft release
note.

#### What the user would still run into

- On a sandbox or container, if a first GitHub token is written while an old temporary copy cannot be removed, `gh`'s
  Git helper setup waits until cleanup succeeds on a later reconnect. Avoidable by running `gh` setup before cleanup,
  which would re-introduce it into retry loops; small because Farhelm warns clearly and Git in Farhelm-started sessions,
  tabs, and checkouts already uses the token directly without the `gh` helper.
- If a take-over saves its local cleanup note and the subsequent connection fails before reaching the host, the next
  full connection re-sends or removes both credential files once even if choices didn't change. Avoidable, and small (a
  harmless idempotent refresh).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q8: C, final answer

#### As the user

I replace a GitHub token on a sandbox or container, the new token arrives, and only deleting an old temporary copy
fails. Settings tells me "Saved, but couldn't deliver to my-sandbox: the new GitHub token is in place, but Farhelm could
not confirm that old temporary copies are gone." The attention list says "Credentials not delivered," and Host details
says "Credentials not delivered: the new GitHub token is in place..." The app directly contradicts itself in the same
sentence.

#### Decision

Schedule a small follow-up (combined with the existing `extra-step-flagged-as-undelivered-credentials.md` finding) to
replace the unconditional "Credentials not delivered" and "Saved, but couldn't deliver" prefixes across Host details,
the attention list, and Settings with neutral wording when a credential arrived and only cleanup or an extra step
failed, and clarify when `gh`'s Git helper setup is waiting on cleanup.

#### Why

This is a verified self-contradiction directly introduced by PR 3 (`#6786`). `hosts/identity/phase.rs`,
`session_list/attention.rs`, and `settings/credentials.rs` all hardcode "Credentials not delivered" / "couldn't deliver"
around `credential_warning`, so the new `FileWording::leftover` text literally contradicts its own prefix on all three
surfaces. Fixing it together with `extra-step-flagged-as-undelivered-credentials.md` resolves the whole pattern (and
prevents the exact same contradiction once Q5's SSH-host wording fix lands). The Tensorlake docs page note about `gh`
helper timing can stay with the normal docs refresh.

#### What the user would still run into

On a sandbox or container, first-time `gh` Git helper setup still waits until temporary-copy cleanup succeeds on a
reconnect. This is avoidable by running `gh` setup first, but small because Farhelm warns clearly and Git in
Farhelm-started sessions and checkouts already uses the token directly without `gh`.

#### Doubts

None.

#### What changed

Changed from Option A to Option B. Member B caught a real, verified contradiction across three UI surfaces that PR 3's
new leftover-copy wording directly introduced; fixing it together with the existing extra-step finding resolves the
shared prefix bug cleanly.

Option: B Confidence: confident Limits: small
