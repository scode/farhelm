# What is left to do about the row that sums up an agent's work?

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of direct-agent-compact-work-groups
- Commit: 7ecd9055408843eec7c71d66f1251de901b2397d
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Farhelm can draw the conversation with the coding agent Antigravity itself, instead of showing the agent's own terminal
screen. The commands, file reads and edits the agent makes are now collapsed into closed rows, such as
`Worked for 48s · 1 failed command`. You click a row to see what is in it. Whenever the agent writes you a message, a
new row starts after it. That change is finished, and two questions came out of it.

**Should anything change for the case that a message from the agent arrives damaged?** Farhelm can't read such a
message, so it skips it. It also skips stray text that some agents print, which it can tell apart because it doesn't
begin the way a message does. Two things can then go wrong. The row can be slightly off: it may say `1 unfinished` about
a command that did finish. Or it may say `Turn complete`, which normally means that the agent ended without doing or
answering anything, when the answer is what got lost. And you may not hear about the loss. Farhelm shows a warning the
first three times it skips something of either kind, and after that it says nothing more for as long as the agent keeps
running. Nobody knows how often messages arrive damaged. The choices were:

- leave all this alone;
- leave out `unfinished` and `Turn complete` when a message was damaged;
- treat a damaged message like a longer loss of the agent's output, which also hides times that are still right and
  cancels permission requests that are waiting;
- always show the warning, also after the third time.

**Does anything else about the row need work?**

## As the user

A slightly wrong count next to a warning wouldn't bother me. What would bother me is an answer with a piece missing and
nothing telling me so, because I might act on it.

As for the row itself, I'm typing my next message and see `1 failed command`. I want to read the error. Before this
change it was open, and I could scroll up to it from the keyboard. Now I have to reach for the mouse and click, every
time.

## Decision

**Damaged messages (confident): always say when something was lost, and leave the row alone.** Each time the agent works
on a message of yours and Farhelm has to skip something the agent may have been telling you, it shows the warning at
least once, no matter how many warnings came before. Stray text still stops being reported after three times. This
should be done now, together with a related problem that is already waiting to be fixed: if the damaged message was the
agent asking for permission, the agent waits for an answer until you cancel, and nothing tells you that it is waiting.

The row can still be slightly wrong next to the warning. There is also a line above the box you type in that names the
command the agent is running. If the lost message said that this command had finished, and you had sent the agent
another message while it was working, the line can go on showing the command as running for a while. Both are small, and
each needs a damaged message of just the right kind at just the right moment. The only way to avoid them is to stop
showing anything the lost message might contradict. That was turned down because Farhelm can't tell what was lost, so it
would also have to hide commands that really are running.

**Anything else (tentative): make it possible to open the agent's work from the keyboard.** This is a recommendation for
the maintainer. All three members agree that it's needed, because reading a failure no longer works without the mouse.
They don't agree on how, which is why this is only tentative. The recommendation is what two of them want: keys for
moving from row to row in the conversation and opening or closing the one you're on, including the longer output inside
it. You would first move from the box you type in to the conversation, with the key that does that today, and then back.
The third could accept that but would rather have one key that opens every row on screen while you keep typing.

A key that opens only the newest row was turned down. After a failure, the agent often writes a short message and tries
again, so the failure is in the row before. With the recommended keys you would still have to open rows again after
switching to another session and back, which Farhelm could avoid but is small.

## Why

Losing part of an answer without a word is the real harm here, and the wording of the row isn't. Harmless stray text and
damaged messages share the same allowance of three warnings today, so a few odd lines at startup can use it up, and
everything damaged after that disappears silently. Waiting until somebody reports it doesn't help, because after the
third time there is nothing to see. Farhelm's supervisor (the part that runs the agent) already tells a broken message
from stray text for another purpose, so this is a small change there and the app needs none. Correcting the row, the
single commands and the line above the prompt needs a new signal from the supervisor to the app, which also has to
survive a reconnect.

Reading a failure is common work, and Farhelm is meant to be quick from the keyboard. Collapsing the work took that
away. Moving between rows is more work to build than a single key, because the selected row has to get along with
scrolling, tables and new output. But a single key can't reach the other steps and the long output inside a row. The
approved plan rules out making every row a stop for the Tab key, and none of these ideas does that.

## Where the members differed

**Damaged messages.** The members started far apart. C wanted to change nothing, and B wanted the row, the single
commands and the line above the prompt to stop claiming what the lost message could contradict. C moved after A pointed
out that stray text can use up the warnings. B gave up the larger change in the last round, once it was clear how rarely
a finished command would keep looking active and how that ends. The best argument against the decision is B's earlier
one: a warning further up doesn't help much while a clock keeps running beside a command that finished long ago. The
script reported no majority, because it compares only option letters and all three had picked "other". Their decisions
are the same, so I counted them as agreeing.

**Anything else.** C first wanted to wait until the maintainer has tried the view on a Mac, then wanted a single key for
the newest row, and in the end joined B. A first wanted a key for the newest row and then for the lowest row on screen.
It gave up both because of B's example of a failure followed by a retry, and is unsure about its new idea of opening
everything on screen. All three ended with the same option letter, but A chose it only as the best of the three ways it
was given. The best argument for doing nothing yet is that the maintainer approved rows that are clicked and hasn't
asked for keys.

## Members' answers

### Q1: A, first answer

#### As the user

I ask for something and the agent works for a while. The row says `1 unfinished` about a command that did finish, or
`Turn complete` with no answer above it. The first hardly matters. In the second I'd just ask again. What would bother
me is an answer with a piece missing and nothing telling me. That can happen today after the third ignored line.

#### Decision

Leave the row as it is. Whenever Farhelm loses a real message from the agent, show the warning at least once in that
turn, however many came before. Stray text that isn't a message keeps today's limit of three.

#### Why

The row's mistake is small, but losing part of an answer silently isn't (principle 5). Stray startup lines and damaged
messages share the same three warnings today, so harmless noise can use them up.

Once per turn also removes D's flooding problem. The cost is small: the supervisor already separates broken messages
from stray text for another purpose, so the app needs no change.

B throws away correct times and cancels running calls because of one bad message. C needs a new kind of notice sent to
the app, just to fix wording.

#### What the user would still run into

The row can still be slightly wrong, with a warning in the conversation. Nothing fundamental requires that. Removing it
means doing C. A typical user would rarely see it and wouldn't be bothered.

#### Doubts

Nobody has measured how often this happens. If it is close to never, A is just as good.

A worse effect of the same damage is already in the review queue: a damaged permission request leaves the agent waiting
until I cancel. That deserves fixing before any wording.

Option: other Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I come back and see `run cargo test (10m)`. If that command finished long ago, I might stop work that is going fine.
That is annoying, but the warning in the conversation gives me a reason to check. I would mind it just as much if a
command that really is running disappeared from the line because some unrelated message was damaged.

#### Decision

Warn in every turn that lost something that may have been a message. Leave the row, the calls and the status line as
they are. Do this now, together with the queued fix for damaged permission requests.

#### Why

Farhelm can't read the damaged message, so it can't tell whether it was the end of a command or a piece of an answer.
The larger change would therefore also withdraw claims that are true. The user could lose sight of a command that is
still running, which is the main thing the line is for.

The stale clock needs two things at once: a damaged message that was the end of a command, and another message from the
user during that turn. It also corrects itself once a later turn ends normally or the agent reports on another call.
That doesn't justify a new signal that has to survive reconnecting (principles 7 and 8).

If damaged messages turn out to be common, the larger change can follow later. The warning doesn't stand in its way.

#### What the user would still run into

The row can be slightly wrong, and a finished command can keep its clock for a while. Nothing fundamental requires
either. Removing them takes the new signal, and has the cost described above. A typical user would rarely meet them.

#### Doubts

Nobody has measured how often messages arrive damaged.

#### What changed

My position is the same. B is right that the clock can mislead someone into stepping in, and that the warning may have
scrolled away. But B also accepts that running commands could disappear from the line, and I think that is the worse
trade.

Option: other Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I ask the agent to make a change, go away, and come back to `Turn complete` with no answer. I'd probably ask again. If
Farhelm missed something the agent said, I'd want to know that before asking it to repeat work it might already have
done.

#### Decision

Show one warning per affected turn that some of the agent's output may be missing, even after earlier warnings. Keep
times and outcomes Farhelm can establish, but stop claiming an empty turn or continuing activity that the missing
message could contradict.

#### Why

The problem goes beyond the wording of the row. A missed finish can leave a command looking active on the status line,
with its clock ticking, even after another prompt.

The supervisor already distinguishes broken JSON that could have been an agent message from ordinary stray output. It
should communicate that distinction explicitly and retain it through reconnection. The warning limit currently counts
both kinds together.

Use that information for the work row, individual calls and current activity. A fresh report can establish activity
again. Leave the existing permission safeguards intact. Cancelling an otherwise valid waiting request over a damaged
line would be an unnecessary interruption.

#### What the user would still run into

Farhelm cannot reconstruct unreadable text or establish what actually happened to a call without further evidence.
Occasionally a harmless malformed line could produce a warning. There's no reliable way to tell those apart.

#### Doubts

A damaged message could itself be the answer that ends the turn. I'd want the recovery behavior for that case settled
alongside this change. A warning alone could leave someone waiting indefinitely.

Option: other Confidence: unsure Limits: necessary

### Q1: B, final answer

#### As the user

I return to a conversation and see an answer that seems incomplete. A warning that Farhelm missed some output would tell
me to check before relying on it. I'd be more confused if a command I thought had finished still had a running clock,
particularly if the warning had scrolled away.

#### Decision

Warn once in every affected turn, independently of earlier warnings about stray text. Do that now. Leave the work row,
individual calls and status line unchanged unless real use establishes that their misleading states warrant further
work.

#### Why

Silent loss is worth addressing without waiting for a report. The supervisor already recognizes potentially damaged
messages, and the warning can accompany the queued work on damaged permission requests.

The misleading clock requires a particular sequence of events. The damaged message must have reported a call finishing,
the user must have steered the agent during that turn, and the stale call must remain the latest reported activity. Its
prominence ends when another call takes precedence or a later turn finishes normally.

Correcting all three displays consistently requires distinguishing damage from ordinary warnings throughout live viewing
and reconnection. That cost is harder to justify once every affected turn warns.

#### What the user would still run into

A damaged message can leave an inaccurate completion row, call outcome or running clock. These are avoidable with a
dedicated signal retained across reconnection. The more misleading cases require the particular circumstances above, and
the warning makes the less serious ones understandable.

#### Doubts

The frequency of damaged messages remains unknown.

#### What changed

I've changed my position on the larger fix. The chair clarified how the stale clock ends, and A and C made a convincing
case that the warning addresses the main harm independently. I'd ship that improvement without waiting for the larger
change.

Option: other Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I'm working with an agent and one of its messages arrives corrupted. Farhelm warns me in the conversation that it
ignored a line. In two narrow situations the folded work row can then look slightly off: if the lost line reported a
tool finishing and I also sent a follow-up mid-turn, the row says `1 unfinished` for a call that actually finished; if
the lost line was the agent's only reply in a no-work turn, the conversation says `Turn complete` with no answer. I'd
care if the agent's reply vanished, not about a minor phrasing quirk next to a warning—though if it happened a fourth
time in one session with no warning, `Turn complete` alone would look odd.

#### Decision

Leave the work row as it is, and document that its `unfinished` count and `Turn complete` row can be off after a damaged
agent message.

#### Why

Neither case has been seen, and both require a protocol-speaking agent to emit malformed JSON on a specific kind of
event. The real safety risk—a later permission prompt missing details from a damaged tool message—is already handled in
`acp.rs` by cancelling those requests.

Option B is worse for the user: treating a damaged line like lost output would cancel unrelated pending approvals and
drop valid turn times. Option C needs a new protocol signal (plus checkpoint changes) so the desktop view can
distinguish damaged-JSON warnings—including silenced ones—from ordinary warnings, and hiding `Turn complete` when a sole
reply was lost leaves the prompt hanging with nothing after it. Option D removes flood protection against chatty agents
without fixing the row.

#### What the user would still run into

- After a damaged line, the row can show `1 unfinished` or `Turn complete` inaccurately; after three ignored lines in
  one run, no warning appears beside it. Nothing fundamental requires this—a dedicated damaged-message signal or a
  collapsed warning count would remove it—but it needs malformed protocol output hitting narrow turn shapes and affects
  only minor wording, not user data or approval safety.

#### Doubts

How often real agents emit damaged JSON lines hasn't been measured. If it turns out to be common, surfacing a collapsed
count after the third warning would be worth revisiting.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I'm in a long session where the agent printed a few stray lines earlier. Hours later, a real message from the agent
arrives damaged. If Farhelm warns me in that turn that a message was lost, I know not to trust a missing reply or a
slightly off summary. I don't want part of an answer to vanish silently just because earlier stray lines used up the
three-warning cap.

#### Decision

I still hold my position: warn at least once per turn whenever a real message from the agent is lost (separately from
the three-warning cap for stray text), bundle this now with the queued fix for damaged permission requests, and leave
the work row, individual calls, and status line unchanged.

#### Why

Once every affected turn shows a warning, the real harm—silent loss of an answer (principle 5)—is closed with a tiny
supervisor-only change in `acp.rs`, and the queued broken-line permission fix already routes damaged requests and
turn-ending replies through lost-output recovery.

Member B's lingering-clock case requires an extreme stack of coincidences: an unobserved malformed notification line,
specifically a tool-finish update, during a turn where the user sent a mid-turn follow-up, with no subsequent tool
report and no normal turn end yet. Adding a new protocol and checkpoint signal that survives reconnection just for
that—while also hiding genuinely running commands whenever any notification arrives damaged—fails principle 8. If
damaged notifications ever turn out to happen in real use, the larger change can follow later.

#### What the user would still run into

- Alongside the turn's warning, the work row can still say `1 unfinished` or `Turn complete`, and a finished command can
  keep ticking on the status line after a mid-turn follow-up until another call reports or a turn ends. Nothing
  fundamental requires this—removing it needs Member B's cross-layer signal—but with the warning visible and the
  preconditions so narrow, a typical user would rarely encounter or be bothered by it.

#### Doubts

If real agents turn out to emit damaged notification lines regularly, Member B's fuller signal becomes worth building.

#### What changed

Nothing changed my vote. Member B's strongest point is that a lingering clock on the status line contradicts an earlier
warning, but the chair's facts confirm it requires a damaged tool-finish notification combined with a mid-turn follow-up
and no newer tool update or turn end—too rare and transient to justify protocol and checkpoint complexity before a
single sighting.

Option: other Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I come back and see `Worked for 48s · 1 failed command`. I want to know what failed. My hands are on the keyboard and
I'm typing the next prompt. There is no key that opens the row, so I have to reach for the mouse. Earlier, running
commands and edits were open without my doing anything. Now everything starts behind that click.

Otherwise the row is what I'd want: quiet, and honest about failures.

#### Decision

Add a keyboard way to open and close work without leaving the prompt. At the least, one shortcut should open or close
the newest work row. The rest can stay.

#### Why

Checking what the agent did is common work, and Farhelm is meant for people on the keyboard (principle 3). The written
rules make these rows click-only, because making each one a Tab stop could put hundreds of stops in the way. That is a
good reason against Tab stops, but not against a single shortcut. Folding made the gap matter more, because the row now
hides nearly all the detail.

The cost should be modest, since opening and closing already work. The key needs choosing with care.

#### What the user would still run into

- Every message from the agent divides the work. This is necessary, because Antigravity doesn't mark progress notes.
- Older rows, and items inside an open row, would still need the mouse. Removing that takes a way to move between rows.
  Most people look at the newest work, so this is small.
- The `new lines` button can cover a failure count in a tiny pane with very large text. This is small, and scrolling
  fixes it.

#### Doubts

The maintainer approved a design that says not to add Tab stops, and may be happy to click. This could also wait for the
Mac trial.

Option: B Confidence: unsure Limits: small

### Q2: A, final answer

#### As the user

I see `1 failed`, a short message from the agent, and below it the row for its second try. I'm typing and want to read
the first error. A key that opens only the newest row shows me the wrong work. A key that opens only the lowest row on
screen does the same, because both rows are usually on screen together.

#### Decision

Build one shortcut that works from the prompt and opens the work rows on screen, all of them if there are several.
Pressing it again closes the ones it opened. If it has to be exactly one of the three listed, I'd pick moving between
rows inside the conversation.

#### Why

The retry is an ordinary case, and Antigravity's messages divide work often. A shortcut that misses it doesn't repair
what folding took away.

Opening everything on screen handles it with one key and without choosing a row. Failures are already open inside, and
older work is reached by scrolling with the existing keys first. It also acts on exactly what the user sees (principle
4).

Moving between rows covers even more, including successful steps and long output. It costs more, because it needs a
selected row that must work alongside scrolling, tables and approvals. The user also has to leave the prompt and come
back. I could accept it. I wouldn't accept the newest-row shortcut as the whole answer.

#### What the user would still run into

- Successful steps and long output inside an open row still need the mouse. Removing that takes B's navigation. It is
  small, since failures are what people usually look for.
- Opening several rows can push some of them off the screen. It is small, since the scroll keys still work.
- Opened work closes again after switching sessions. Farhelm could remember it. It is small, since one key reopens it.

#### Doubts

Opening several rows at once may feel like too much, and nobody has tried it. The maintainer could reasonably prefer B's
version, and the key still has to be chosen.

#### What changed

B's retry example defeats my earlier version too, because the failed row is often on screen just above the retry. I
changed what the shortcut opens, and I now rank B's navigation above the other two listed forms. C is right that staying
in the prompt matters, so I still prefer a shortcut.

Option: B Confidence: unsure Limits: small

### Q2: B, first answer

#### As the user

The agent reports that it fixed my build, but the work row says `1 failed command`. I want to check which command failed
and whether the retry covered it. I'm already typing my next prompt. I can scroll back with the keyboard, but I have to
reach for the mouse to see the error.

#### Decision

Give the transcript a keyboard way to move between expandable rows and open or close them, including nested details and
longer output. Keep the current defaults and leave focus in the editor until I deliberately enter the transcript.

#### Why

Folding everything changes the significance of an existing limitation. Previously I could scroll straight to a failed
command and read it. Now even that requires a click.

The reason for keeping individual rows out of the Tab order is sound. Hundreds of stops would be dreadful. The
transcript already has its own keyboard focus stop. Let it support navigation between disclosures without adding a stop
per row or consuming the editor's keys.

Keep every unclassified agent message visible. Guessing which ones are disposable could hide the answer I came back for.

#### What the user would still run into

The new-lines button can obscure part of a failure count near the bottom, particularly with enlarged text in a narrow
pane. Scrolling reveals it. Reserving space for the button would remove the overlap at the cost of reading space.

Older sessions with ambiguous call identities can undercount failures. Missing history cannot reliably be reconstructed.
Reopening the app resets expansion choices, which could be preserved separately if needed.

#### Doubts

Keyboard inspection adds interaction complexity. I'd keep it confined to the existing transcript focus stop and check it
against scrolling, tables and pending approvals.

Option: B Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

I see a failed command followed by the agent explaining its retry. I want to compare the failed command with the
successful one. The failure might be several rows back, and the useful part of its output might be beyond the initial
preview. I want to do that without reaching for the mouse.

#### Decision

If only one approach is built, let me move between expandable rows and operate them from the keyboard while the
conversation has focus. I'd accept the shortcut for the lowest visible work row as a smaller first step.

#### Why

Both outer-row shortcuts restore access to many failures. Neither restores access to running commands and edits, which
also used to be open, or lets me expand a long error. The newest-row shortcut additionally misses an earlier failure
whenever the agent explains its retry.

The lowest-visible-row shortcut is better because existing scrolling keys can reach older work. But positioning the
desired row by scrolling until every later work row disappears is awkward.

Navigation within the existing transcript focus stop gives the user an explicit target. Keep the editor's ordinary keys
untouched, preserve scrolling, and avoid adding individual Tab stops.

#### What the user would still run into

Inspecting a failure requires moving focus into the conversation and back. A separate prompt shortcut could save those
keystrokes, but checking details already involves deliberately leaving the draft to read earlier output.

Expansion choices can reset when the view is discarded. Remembering them would require retaining those choices across
visits.

#### Doubts

Navigating disclosures alongside scrolling, tables and incoming output introduces more interaction complexity than
either shortcut.

#### What changed

A's lowest-visible-row proposal addresses my objection to targeting only the newest work. I'd accept it as an
incremental improvement. I still prefer navigation if we're choosing a lasting solution, because opening the outer row
alone leaves much of the previously readable work inaccessible.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

My agent runs a dozen reads and a couple of commands, one of which fails, and then answers. Instead of scrolling past
walls of tool output, I see one quiet row—`Worked for 48s · 1 failed command`—right above the answer. Clicking it
reveals the steps in order with the failed command already open, while keeping my place in the conversation so new
output doesn't yank me away. That matches what I want.

#### Decision

Do nothing more on folded work groups right now; let the maintainer try the pane in a real session before adding polish.

#### Why

The delivered view matches the approved mockup, keeps approvals and answers visible, preserves text selection across
live count updates, and cuts closed-work redraws from 520 ms to under 1 ms. None of the report's remaining items
warrants speculative work before live use: unmarked progress notes and missing subagent rosters are Antigravity limits,
omitting unproven times after lost history is honest, shared legacy call IDs only affect much older sessions, and docs
drift is already queued for the next docs refresh.

#### What the user would still run into

- Progress notes divide work groups, subagents count as generic tool calls, and cut or lost history omits unproven times
  and `Turn complete`. These are fundamental: Antigravity doesn't mark progress or report live subagents, and lost
  history can't be reconstructed.
- Opening a work group is click-only, so a keyboard user must use the mouse to inspect even a failed command. That's
  avoidable (adding a shortcut to toggle the latest group, or transcript navigation), traded off against keeping
  disclosure rows out of Tab order; live use will show if it grates.
- Switching to another session and back re-collapses open work groups (switching to a shell tab in the same session
  keeps them open). Removing this means storing fold state in UI-session memory alongside drafts, but reopening takes
  one click and loses no work.
- At minimum pane width and maximum text size, `↓ N new lines` can partly cover a failure count on an open row at the
  bottom edge (scrolling one line reveals it).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

The agent tries a command that fails, writes a short message explaining its next attempt, and runs a retry that
succeeds. Both work rows sit right above my prompt. I want to read the original error—and expand the rest of its stack
trace or inspect an edit—without taking my hands off the keyboard. Scrolling by full pages from the prompt skips past
both rows or does nothing on a short conversation, so a shortcut aimed at only the newest or lowest row on screen still
sends me to the mouse.

#### Decision

If only one of the three is built, add keyboard navigation across all expandable rows—work rows, nested items, and
`… N more lines`—inside the conversation's existing focus stop (`Shift+Tab`), keeping focus in the prompt by default and
adding no Tab stops. I could accept Member A's lowest-on-screen shortcut as a stopgap, but not a newest-row-only
shortcut.

#### Why

Folding everything turned click-only disclosure into a real keyboard regression for inspecting failures (principle 3),
and the Mac trial has no date.

The chair's retry example exposes why both single-row shortcuts fall short: Antigravity's unmarked progress notes
routinely split a failure a few lines above a retry on the same screen. Because `Shift+PageUp` jumps an entire screen
height (and cannot scroll a short conversation at all), neither "newest work row" nor "lowest work row on screen" can
reliably reach that failure from the prompt—and neither can open closed edits, completed `exit unknown` commands, or
`… N more lines` on a long error trace.

Using the existing transcript focus stop fixes the whole pattern in one place (principles 12 and 13) without adding Tab
stops or consuming an editor chord. Its interaction complexity (coexisting with scrolling, tables, and incoming output)
is real, but worth it compared to a brittle shortcut that fails on ordinary retries.

#### What the user would still run into

- Unmarked progress notes still divide work, subagents lack a roster, and cut/lost history omits unproven times (all
  fundamental to Antigravity and missing data).
- Switching to another session and back resets open work rows (removable by storing folds in UI-session memory, small
  once keyboard access makes reopening easy), and `↓ N new lines` can partly cover a failure count at 320 px and max
  zoom (scrolling reveals it).

#### Doubts

Navigating disclosures inside the transcript stop must coexist cleanly with arrow scrolling, wide-table panning, and
incoming output; if the maintainer wants minimal scope first, Member A's lowest-on-screen shortcut is an acceptable
interim compromise.

#### What changed

I switched from my newest-row shortcut to Member B's transcript-stop disclosure navigation. The chair's retry
example—combined with `Shift+PageUp` paging by full screens—showed that both "newest row" and "lowest row on screen"
fail to reach an ordinary failure sitting a few lines above a retry on the same screen, and still leave closed edits and
long error previews click-only.

Option: B Confidence: confident Limits: small
