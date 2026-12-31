# Must a local prompt file have a UTF-8 name?

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of agent-cli-errors-and-help
- Commit: 6fdfdddedc30cc4c378befce52fc265bc1a0d82c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-30

## The question

Should a readable prompt be refused because of its Unix file name? What can I retry after losing a connection?

## As the user

I pass a file from an old directory to --prompt-file. Its name contains bytes that aren’t text. I want the prompt sent
exactly once, even if the connection drops.

## Decision

Prompt file names (confident). Follow-up — Document a local Unix exception in the general path and prompt-file rules.
The CLI stays the same. It opens the exact file even with a non-UTF-8 name and requires UTF-8 text. Unusual names may
display ambiguously in errors.

Connection loss (confident). Follow-up — Correct the written rule saying every pending request has an unknown outcome.
The app stays the same. Listings are safe to repeat. Retrying a link or notification can duplicate it. If a launch reply
is lost, check farhelm agent sessions for the new session before trying again. The list alone can’t prove the agent read
the prompt. Retrying blindly can start a second session.

## Why

Only the text leaves the machine. Rejecting the file would break working commands. Once a reply is lost, Farhelm can’t
prove whether a remote action ran. Extra tabs and alerts are an accepted inconvenience.

## Where the members differed

All favored an exception. A verified the inconsistent connection rule. B withdrew a separate runtime warning for
duplicate alerts and pages after checking the existing policy.

## Members' answers

### Q3: A, first answer

#### As the user

I pass a prompt file to the command line. Its name came from an old archive and contains bytes that aren't valid text.
Farhelm opens the file and uses the prompt. That's what I'd expect, since every other command-line tool does the same. A
refusal would annoy me, because the file is readable and its name has nothing to do with the prompt. Hardly anyone has
such a file.

#### Decision

Keep accepting these files, and add a sentence to the written path rule saying that a local prompt file is an exception.
Users see no change.

#### Why

- **The rule's purpose isn't at stake.** It exists so that Farhelm never turns an unusual path into a different one.
  Here it opens exactly the file named, reads it on the spot, and passes on only the text. It doesn't use the name
  again, except to show it in an error.
- **Rejecting would only take something away.** Commands that work today would fail, and nobody would be safer.
- **The rule needs the exception.** It says every surface refuses such paths. An agent following it could later "fix"
  this and break it. The maintainer has already agreed that wrong written rules should be corrected.
- **The cost is one sentence.** There is no compatibility cost and no need for a separate plan.

This is the second half of option B, documenting a local exception.

#### What the user would still run into

An error about such a file may show replacement characters in its name. That is necessary, since those bytes have no
text form. The contents must still be UTF-8, which is a sensible requirement for a prompt.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: B, first answer

#### As the user

My script passes Farhelm a prompt file from an older Unix directory. The shell finds the file and its contents are
ordinary text. I’d be surprised if an update made me rename it or change my script simply because some bytes in the
filename aren’t valid UTF-8.

#### Decision

Document a narrow exception for local Unix `--prompt-file` names. Keep opening the exact file supplied and requiring
UTF-8 contents.

#### Why

The name is only an instruction to the local computer about where to read. The CLI opens the native path directly, reads
the bounded contents, and replaces the file argument with the prompt before contacting Farhelm. Approvals and retries
deal with the resulting text.

The general path rule protects against silently changing a path and operating on a different file. Keeping the original
filename intact serves that purpose here. Rejecting it would break working commands without improving the reliability of
the request.

Record the exception alongside the general rule (R-039HR) and the prompt-file rule. There is no compatibility cost to
keeping current behavior.

#### What the user would still run into

An error displaying a filename containing invalid bytes can replace those bytes with a placeholder, making similar names
hard to distinguish. Escaping the invalid bytes in diagnostics would remove that ambiguity. It requires both an unusual
filename and a failed read or invalid prompt. The file actually opened is unaffected.

The exception wouldn’t extend to working directories or attachments, which have separate uses beyond reading local text.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I'm on Linux and run Farhelm's command line with `--prompt-file` pointing to a local file on my machine whose contents
are ordinary UTF-8 text. Farhelm reads the file locally and sends only the text to start the session. If that file
happens to sit in an older directory or have a filename with non-UTF-8 bytes, I expect Farhelm to read the file rather
than refusing it for no visible reason.

#### Decision

Keep allowing local Unix prompt file paths that are not valid UTF-8, and document this as a local exception in Farhelm's
path rules so code and rules agree. This has zero compatibility cost.

#### Why

Rejecting non-UTF-8 paths for `--prompt-file` would break existing local Unix commands with zero safety or protocol
benefit. Unlike working directories, checkout roots, state directories, or uploaded attachments—which must cross UTF-8
JSON, SQLite, or remote-host boundaries—`read_initial_prompt` in `crates/farhelm/src/main.rs` hands the `PathBuf`
straight to `std::fs::File::open` and never serializes, stores, or transmits the path, nor acts on a lossy conversion.
On failure, `path.display()` only formats the path for stderr, which `R-039HR` already allows. The file's _contents_ are
still strictly checked as UTF-8.

Leaving the mismatch undocumented invites future agents to "fix" `--prompt-file` against `R-039HR`'s broad summary and
break working callers. Consistent with the maintainer's rule in `2026-12-24-wrong-written-rules.md` (always bring spec
and implementation into consistency), a two-line exception in `CONTRACT/global.md` (`R-039HR`) aligns the rule with the
intended behavior at trivial cost and zero compatibility risk.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q4: A, first answer

#### As the user

I write a prompt on Windows and pass it to the command line, and it works. If a listing times out, I'm told it's safe to
ask again. If something that may have taken effect times out, I'm warned. If I start a second supervisor by mistake, I'm
told which directory is already in use. I don't expect anything more here.

#### Decision

No other work, apart from the one-sentence rule correction in Q3.

#### Why

- **The three reported problems are fixed.** The converted text is also what gets shown for approval and used on a
  retry, so what I approve is what gets sent.
- **The distinction between timeouts is right.** Only commands that change nothing say that it's safe to repeat them.
- **The other leftover is wording in the written rules.** The landing report says that one description claims every
  request has an unknown outcome after a dropped connection, although listings behave better than that. It affects no
  user. If it's still there, correct it together with the Q3 sentence. It doesn't need a plan.

#### What the user would still run into

After a timeout on something like a create, I may have to check whether it happened. That is necessary, because the
reply never arrived and the command line can't know.

#### Doubts

I searched for the dropped-connection description and didn't find it, so I can't say whether it has already been
corrected. It wouldn't change the answer.

Option: A Confidence: confident Limits: necessary

### Q4: A, final answer

#### As the user

My agent lists sessions and the connection drops. It's told to reconnect and try again, which is right. If it was
opening a page or sending me an alert, trying again might give me two. I'd close the extra tab or ignore the extra
alert.

#### Decision

Correct the one written rule that says every request has an unknown outcome when the connection drops. Leave the app's
advice alone, including for links and notifications.

#### Why

- **The rule is wrong and easy to fix.** R-ZTKTN contradicts both the neighboring rule and the code. Only requests that
  change a session end with an unknown outcome. It's one sentence, and can go with the Q3 correction.
- **The advice for links and alerts was a deliberate choice.** The rules say that a page opened twice loses nothing and
  accept a repeated alert. Trying again is usually what the user wants, since a missed alert is worse than a second one.
- **Changing it adds little.** The agent still couldn't find out whether the page opened. It would only be more hesitant
  about a harmless retry.

#### What the user would still run into

An occasional duplicate page or alert after a dropped connection. That a duplicate is possible is necessary, because the
reply never arrived. The missing warning is not, and adding it means carrying the timeout's distinction into this
message. It wouldn't bother a typical user.

#### Doubts

The timeout message does mention the doubt for these two, so the messages differ slightly.

#### What changed

I moved from A to B because the chair located the wrong rule, which I had looked for and missed. B is right that the two
messages differ, but the harm is an extra tab or alert, and the rules already accept that.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I ask an agent to list sessions and the connection disappears. I’m happy for it to ask again. If it was sending me a
notification or opening a browser page, I’d like it to know that repeating the request might give me two copies.

#### Decision

Give queued requests to open a page or send a notification the same warning about possible duplication when the
connection drops as when the reply times out. Keep listings safe to retry and preserve the stronger advice for actions
that change sessions.

#### Why

The landed timeout advice makes a useful distinction that disappears on connection loss. In that case the current error
tells the caller to reconnect and try again, even if the page already opened or the notification went out.

The shared rules explicitly accept those duplicate effects. We can keep that policy and the existing error categories
while improving the advice. Carry the existing distinction between listings and other requests through both ways of
losing the connection. Correct the overly broad description of pending requests in R-ZTKTN at the same time.

This is a small change to request bookkeeping, wording and automated coverage. The prompt normalization and
second-supervisor refusal look complete.

#### What the user would still run into

Farhelm cannot tell whether the other computer acted before the connection disappeared. A deliberate retry can still
duplicate a page or alert. Preventing that would require tracking and recognizing repeated requests across connections,
which is disproportionate for these effects.

#### Doubts

The consequences are modest, and the existing rule deliberately accepts them. Leaving the connection-loss advice alone
is defensible.

Option: B Confidence: unsure Limits: small

### Q4: B, final answer

#### As the user

I want to know whether repeating a command could do something twice. Listing sessions again is harmless. Opening a
browser page or sending an alert twice is a nuisance. Creating a second session by accident is considerably worse.

#### Decision

Correct the written rule about dropped connections now. Leave the existing advice for links and notifications alone,
including their duplication warning when a reply times out.

#### Why

The contradiction is real. R-ZTKTN says retiring a connection leaves every pending request with an unknown outcome.
R-66SF7 and the implementation distinguish mutations from listings, links and notifications. Replace the broad statement
with a reference to the latter rule. This is a small documentation correction that can accompany Q3.

For a lost connection, links and notifications currently get the ordinary unavailable-and-retry advice. The specific
rule expressly accepts that another page or alert may result. A timeout already warns about possible repetition.

Changing the dropped-connection advice would require preserving a further distinction among pending requests through
both connection-loss paths. The consequence it addresses is modest and requires losing the reply after the operation
took effect.

#### What the user would still run into

A retry after a dropped connection can open a second page or send another alert without warning. Carrying the request
category through connection loss would allow a warning. A typical user is unlikely to encounter this often. Checking
whether a session-changing operation succeeded remains necessary when its reply was lost.

#### Doubts

None.

#### What changed

C identified the exact contradictory sentence. I reconsidered my proposed runtime change against the explicit acceptance
of duplicate pages and alerts. The inexpensive rule correction is worthwhile on its own.

Option: B Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I never read Farhelm's internal rules, but I care that future updates don't break what happens when a host connection
drops while an agent is running a harmless listing command—it should still report the host as unavailable and safe to
retry rather than warning that the outcome is unknown.

#### Decision

Make one tiny rule-text correction now (alongside Q3's path-rule clarification) so Farhelm's written rules agree that a
dropped connection leaves read-only listings safely retryable rather than claiming every pending request has an unknown
outcome. No app behavior changes.

#### Why

All three UX fixes in #7369 and #7377 landed cleanly, passed tests and spec/wording reviews, and need no runtime code
changes. However, the landing review surfaced an active contradiction inside `crates/SHARED/agent-relay.md`: `R-ZTKTN`
states that ending the link makes "every pending upcall on it resolve as the delivered-outcome-unknown ending", directly
contradicting `R-66SF7` in the same file (and the working code), where only mutating verbs become outcome-unknown while
listings, link requests, and notifies resolve as `Unavailable`.

Per the maintainer's precedent in `2026-12-24-wrong-written-rules.md`, we always resolve spec-versus-implementation
contradictions once found. Updating that sentence in `R-ZTKTN` (and bundling it with Q3's two-line `R-039HR` exception)
costs a few lines of Markdown and `spec-for check`, with zero runtime risk.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q4: C, final answer

#### As the user

I never read Farhelm's internal rules, but I care that future updates keep listings safe to retry when a connection
drops while still warning about operations that may have changed a session. If a connection drops right as an agent asks
to open a browser page or send a blocked alert, getting a duplicate tab or alert on retry is a minor annoyance I can
live with.

#### Decision

Make one tiny rule-text correction now (alongside Q3's path-rule exception) so Farhelm's written rules agree that a
dropped connection leaves read-only listings, links, and notifications retryable instead of claiming every pending
request has an unknown outcome. Do not change the connection-loss advice for opening links or sending notifications.

#### Why

We verified the live contradiction in `crates/SHARED/agent-relay.md`: `R-ZTKTN` says retiring the link makes "every
pending upcall on it resolve as the delivered-outcome-unknown ending", directly contradicting `R-66SF7` in the same file
(and `connection_lost_after_queueing` in `crates/farhelm-supervisor/src/service/agent_relay.rs`), where only mutating
verbs become `Timeout` / outcome-unknown while listings, `OpenUrl`, and `Notify` resolve as `Unavailable`. Per
`2026-12-24-wrong-written-rules.md`, we should always align contradicting rules once found; fixing that sentence in
`R-ZTKTN` alongside Q3's `R-039HR` clarification is a few lines of Markdown with zero runtime risk.

Separately, changing connection-loss advice for `OpenUrl` and `Notify` is not worth doing. `R-8K281` and `R-66SF7`
explicitly accept a possible duplicate browser tab or repeated blocked alert on retry under `Unavailable` because
neither changes session state or loses data. Adding a third wording inside `connection_lost_after_queueing` would blur
`Unavailable`'s clean "retry freely" meaning and require plumbing `listing` into every pending waiter in `HelmLink` for
a rare dropped-connection race with minor consequences (principle 8).

#### What the user would still run into

If the connection drops after a queued open-link or notify request was sent, the error tells the caller to reconnect and
retry without warning that the browser page or alert may already have fired. Avoidable (track listings separately on
pending waiters and add a warning), but the consequence is a harmless duplicate tab or alert that the rules deliberately
accept.

#### Doubts

None.

#### What changed

Held Option B for fixing `R-ZTKTN` alone, and updated `Limits` from `none` to `small` to acknowledge Member B's point
about duplicate tabs or alerts on connection loss. Member B's argument to warn on dropped-connection `OpenUrl` and
`Notify` didn't persuade me because `R-8K281` and `R-66SF7` deliberately accept those minor repeats to keep the two-kind
`Unavailable`/`Timeout` boundary clean, and even Member B noted the modest consequences.

Option: B Confidence: confident Limits: small

## Maintainer review

Agreed without giving a reason.
