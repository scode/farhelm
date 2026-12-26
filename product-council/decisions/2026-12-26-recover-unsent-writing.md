# How much unsent writing should survive interruption?

- Outcome: tentative
- Reserved: yes, possible loss of work or unintended access
- Asked by: triage of `reboot-drops-queued-prompts-silently.md`, `unsent-draft-vanishes-when-agent-ends.md`,
  `restart-to-update-drops-unsent-prompts.md`, `undelivered-initial-prompt-lost.md`
- Commit: 0ec6dee808d0d9e7eda02aabd11fdcc698bd45f0
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: disagree 2026-12-26

## The question

How much unsent writing should survive interruption? On Dec 24 you chose “Nothing typed or shown is lost silently” but
did not choose storage after app exit. You allowed rare costly exceptions with minor impact.

## As the user

Prompts can disappear after a reboot or failed launch. Ended sessions hide drafts, and Quit or an update can lose
unfinished writing.

## Decision

Keep drafts and unfinished answers privately on the computer across exits. The session host keeps accepted prompts until
settled. Make failed or uncertain messages copyable, preserve access on replacement and never resend automatically.

## Why

A warning cannot recover a crash. Persistence also retains sensitive writing and can still lose recent keystrokes.
Saving drafts after quit expands the December choice.

## Where the members differed

Two members wanted durable drafts from the start. The third moved from warnings to persistence. They remained unsure
about retention, complexity and privacy. The maintainer's options were expanded after debate to include Keep accepted
messages on host.

## Members' answers

### A, first answer

#### As the user

I'm three paragraphs into a prompt when Farhelm offers an update and says my sessions keep running. I click it, and my
text is gone. That could happen any week, and I'd be angry, because text half-typed in a terminal agent survives the
same restart.

The others hurt too. On a new host the agent isn't installed, and my long first message is gone. An agent exits and my
text vanishes. After a host reboot I believe waiting prompts were delivered.

I want my words to still be there. A question at every quit is second best.

#### Decision

What I typed stays until I send it, clear it or delete its session, even after closing Farhelm.

- Ended or failed sessions show unsent text with Copy. Replace carries it over, unsent.
- Waiting prompts and failed first messages stay recoverable, marked "not delivered" or "may have been delivered".
  Nothing is resent automatically.
- Quitting asks only if something couldn't be saved.

#### Why

All four share one cause: the text lives somewhere that disappears. Option A still loses drafts in a crash or power cut,
and adds a question to routine quits.

The maintainer didn't choose saved drafts on December 24, so this needs their explicit yes. The new consideration is
that the alternative is now a quit warning. The app also already has a private database on the user's computer, which
stores templates, including their prompts. Saved drafts would need cleanup rules and changes to written rules.

If the answer is still no, do A.

#### What the user would still run into

- Delivery is sometimes unknowable. Necessary.
- Drafts don't follow me to another computer. Host storage would fix that; few people switch mid-draft.
- After a host reboot, prompts this computer never saw waiting go unmentioned. Saving the queue on the host would fix
  that. It's rare: another computer or agent must have sent them.
- The last moment's typing may be lost in a crash.

#### Doubts

It reopens a recent choice whose reason isn't recorded. I haven't estimated the storage work.

Option: B Confidence: unsure Limits: small

### A, final answer

#### As the user

I have half-written prompts in three sessions when Farhelm offers an update. I want to click it and carry on afterwards.

If a host reboots overnight while Farhelm is closed, I want the prompts I'd left waiting. And if my first message never
reached an agent, I want to copy it, fix the problem and try again.

#### Decision

Unsent writing stays until I send it, clear it or delete its session. At minimum:

- **My computer** keeps unfinished text: prompt drafts, including ones set aside under Up, partly answered questions,
  and messages the host hasn't confirmed.
- **The session's host** keeps messages it accepted, including a failed first message, until their fate is known. They
  survive its reboot.
- **Ended or failed sessions** show the text with Copy, marked "not delivered" or "may have been delivered". Replace
  carries drafts over, unsent. Nothing is resent automatically.
- **Quitting** asks only if saving failed.

#### Why

Whoever is responsible for the text keeps it. Drafts never leave my computer, and accepted messages don't depend on
which window was open.

**Privacy:** drafts go in Farhelm's existing private folder, which only my account can open. They are deleted when sent,
cleared or their session is deleted, and left out of exports and logs. The help should say drafts are saved. I wouldn't
add an expiry date, because that would be another silent loss.

**Crashes:** save shortly after typing pauses, and again on quitting.

Syncing between computers, a drafts screen, and saving Settings edits or unlaunched forms aren't part of the minimum.

#### What the user would still run into

- Delivery is sometimes unknowable. Necessary.
- A crash can lose the last moment's typing. Necessary, because waiting for the disk on every key would slow typing.
- A half-filled launcher form or unsaved Settings edits still go on quitting. The same storage could hold them later.
  They're usually finished in one sitting, so few would be bothered.
- Drafts stay on one computer. Sharing them would send unfinished writing elsewhere.

#### Doubts

It reopens a December 24 choice, and nobody has estimated the cost. If drafts on disk are refused, warn before quitting
and still save accepted messages on the host.

#### What changed

All three of us now agree on where each kind of text belongs. I dropped unlaunched forms and the Settings question from
my last answer, because they go beyond the reported problems. I disagree with C's short lifetime for orphaned drafts:
deleting the session is the clear moment to remove them.

Option: B Confidence: unsure Limits: small

### B, first answer

#### As the user

I’ve written a detailed first prompt, launched the agent and discovered it isn’t installed. I want to fix that and reuse
what I wrote. Later, I have drafts in three sessions when Farhelm invites me to update. I don’t want to finish them all
now or find somewhere else to keep them.

#### Decision

Keep unfinished writing across app exits, including partial answers and failed first prompts. Make interrupted messages
available to copy even without an editor, explain which may have arrived, and never resend them automatically.

#### Why

A warning before updating would make me choose between updating and keeping my work. That’s a poor bargain for a routine
action Farhelm itself recommends.

I’d reopen December 24’s decision because closing the app is now directly at issue. December 23’s ruling also matters.
Submitted prompts belong with the session. Keeping only what an open window last saw would fail when I quit before the
host reboots.

Keep accepted, unresolved messages durably on their host. Keep unfinished writing and unconfirmed submissions privately
on the desktop. Give recovery copies an explicit lifetime, clear them when resolved or deliberately discarded, and keep
them out of reusable launch settings.

#### What the user would still run into

Delivery can genuinely be uncertain. Say how many messages are affected and which files need attaching again. Restore
answers only to the same outstanding question. Otherwise offer their text for copying.

Private drafts stay on the computer where I wrote them. Sharing them would require sending unfinished writing elsewhere,
which I wouldn’t expect.

#### Doubts

Saving sensitive writing that users currently expect to disappear is a real change. The privacy and retention choices
deserve the maintainer’s explicit decision.

Option: B Confidence: unsure Limits: small

### B, final answer

#### As the user

I want to quit for the evening with several unfinished prompts and find them tomorrow. If a host reboots overnight, I
also want the messages I left waiting there. I wouldn't expect a remote host to have a copy of anything I hadn't
submitted.

#### Decision

Save drafts, set-aside writing, partial answers and unsubmitted first prompts privately on my computer. Once a host
accepts a message, including a first prompt, keep it there until delivery is settled or I deliberately discard it.

Ended and failed sessions offer Copy. Replace preserves access to the writing without sending it. Distinguish confirmed
non-delivery from uncertainty.

#### Why

Keep a local recovery copy through submission until the host takes responsibility. Otherwise a disconnection during that
handoff recreates the same loss.

Save frequently while typing and finish saving before an orderly quit or update. Ask only if saving failed. Explain
local retention, restrict access to my account, exclude drafts from logs and exports, and remove recovery copies when
their purpose ends. Restore partial answers only to the same outstanding question.

#### What the user would still run into

A crash can lose edits since the last save. Waiting for durable storage before displaying every edit would prevent that
at an unacceptable cost to typing responsiveness. Delivery can genuinely be unknowable. Drafts stay on the computer
where I wrote them, deliberately, for privacy.

#### Doubts

Automatic storage of unsubmitted text needs the maintainer's explicit acceptance. Choosing to save a template doesn't
imply consent to save every draft.

#### What changed

A and C persuaded me to specify the deletion policy and orderly quit behavior. I still count the crash window as
avoidable because its size depends on a responsiveness tradeoff. I wouldn't silently expire an unfinished draft.

Option: B Confidence: unsure Limits: avoidable

### C, first answer

#### As the user

I queue follow-up prompts for a busy agent and its host reboots; I am halfway through a long prompt when the agent ends
and I choose Replace; I launch a session with a detailed first message and the agent never starts; or I click "Restart
to update" after reading "Sessions keep running." In each case my typed text vanishes without a word. I want my words
kept copyable or warned about before anything discards them, and never sent again on their own.

#### Decision

Recover unsent text while Farhelm runs: keep last-seen queued prompts and failed initial prompts visible and copyable
with delivery status, show held drafts on ended sessions, warn before Replace, Quit, window close, or Restart to update
drops unfinished input, and never resend automatically.

#### Why

Prompts and partial form answers are user work; losing them silently breaks trust, especially behind an update button
promising sessions keep running. Option A closes all four silent losses without writing unsubmitted (potentially
sensitive) drafts to disk or adding retention, pruning, and stale-form/attachment reconciliation across restarts,
matching the Dec 24 scope. Quit stays instant when no drafts exist. For failed terminal launches, the supervisor's
launch handoff marker already separates confirmed non-delivery from uncertain starts.

#### What the user would still run into

- **Updating, quitting, or crashing with drafts:** Warning during updates forces manual copy-paste, and an app crash or
  connection reset still loses drafts. Avoidable via Option B's private local disk storage; updates are routine and
  losing typed work is never small.
- **Host reboot while the app is closed:** Host-queued prompts still vanish. Avoidable only by persisting queues on the
  host.
- **Delivery uncertainty:** After a reboot or late failure, Farhelm cannot know whether the agent read a prompt.
  Necessary.

#### Doubts

A sensible person could choose Option B: "Restart to update" is routine and Farhelm-prompted, terminal sessions already
keep half-typed prompts across updates, and the desktop app already has a private state directory.

Option: A Confidence: unsure Limits: avoidable

### C, final answer

#### As the user

I have half-written prompts in three sessions when Farhelm invites me to update and says my sessions keep running. I
want to update and pick up where I left off—not copy drafts into another app first. And if a host reboots overnight
after I close Farhelm, or an agent fails to start or exits before I press Replace, I expect the prompts I already typed
or submitted to stay recoverable, without ever being resent behind my back.

#### Decision

Keep unfinished writing across app exits and restarts with a two-part minimum scope:

- **My computer** privately saves unfinished drafts, set-aside prompts, partially answered forms, unconfirmed sends, and
  unlaunched first prompts until sent, cleared, deleted, or expired.
- **The session's host** saves accepted queued prompts and accepted initial prompts until delivered, cleared, or
  deleted.

Ended or failed sessions show recoverable text with Copy and honest delivery status; Replace carries drafts over unsent;
partial answers restore only to the same waiting form (otherwise offered to copy); nothing resends automatically;
quitting asks only if saving failed or Settings has unsaved edits.

#### Why

Option A's quit warning breaks prompt quitting, adds recurring friction to routine updates, and gives no crash recovery.
Splitting storage by ownership fixes the root cause: unsubmitted drafts never leave the user's private `0700` desktop
state directory (debounced while typing, flushed on quit/update, excluded from logs and exports), while prompts already
submitted to a host live briefly in that host's private supervisor store (never in reusable launch settings), surviving
reboots even when the app is closed.

#### What the user would still run into

- **Privacy:** Unsubmitted drafts rest on the user's local disk until cleared, sent, deleted, or expired (disclose this
  clearly).
- **Crash recovery:** Debounced desktop saves and normal host commits can still lose the last keystrokes or second
  before an abrupt crash or power cut. Necessary without blocking typing on disk sync.
- **Delivery uncertainty and uploads:** Farhelm cannot always confirm whether an agent read a prompt before a reboot or
  late failure, and quitting still interrupts in-flight uploads (named for re-attaching). Necessary.
- **Another computer:** Local drafts stay on the computer where I typed them. Small; deliberate for privacy.

#### Doubts

Storing unsubmitted drafts on disk reopens December 24's decision and changes Farhelm's privacy posture; if the
maintainer prefers zero drafts on disk, keep host storage for accepted prompts and fall back to Option A's quit/update
warning for local drafts.

#### What changed

Kept Option B (`unsure`, `small`) and sharpened the minimum scope, explicitly adding unlaunched initial prompts,
exclusion from logs/exports, clear disclosure of local draft storage, and the Option A fallback if unsubmitted disk
storage is declined.

Option: B Confidence: unsure Limits: small

## Maintainer review

> This is just going too overboard. This is a very rare case: you're typing something, the host is down, blah, blah,
> blah. It's not completely unreasonable, but it's just going overboard trying to say we're going to add a bunch of
> mechanisms to save this in the Helm or the UI or whatever. It's just too much.

The maintainer chose to keep unfinished writing available while Farhelm stays open and warn before losing it on Replace
or quit. This leaves out the council’s proposal to save drafts on disk.
