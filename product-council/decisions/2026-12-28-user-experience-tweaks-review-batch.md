# Should another usability batch start before folder browsing lands?

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of user-experience-tweaks
- Commit: 8f7cccd6c04df585b25d59d866ff18f6f9befc27
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Should another usability batch start before folder browsing lands?

## As the user

You want to pick a project several folders deep in New or Clone. Today you have to reopen Browse after each choice.
Typing part of a path doesn’t suggest the rest.

## Decision

**Leave as landed — no follow-up (tentative).** Wait for the existing New and Clone folder browser. Add no work now. At
reassessment, clear resolved findings and revisit completion, large directories that omit entries, mouse-only unfolding
in chat, terminal scroll jumps, missing-agent errors and form focus. Those fixable gaps can still get in the way.

## Why

Seeing what browsing solves will make it easier to judge which problems still need completion or other work.

## Where the members differed

All chose to wait. C became confident despite independent problems such as misleading errors for missing agents. The
avoidable gaps keep the recommendation tentative.

## Members' answers

### A, first answer

#### As the user

I'm starting an agent in a project I haven't used in Farhelm. I want to open folders one by one beside the Folder field
and choose the right one. Today the list appears far down the form and closes at every pick. I'd meet this early and be
annoyed. I can already reach sessions by keyboard and see which tunnel field is wrong.

#### Decision

Finish folder browsing as planned and add nothing else until it lands. Then reassess, keeping the effort open. Look
first at completing a typed folder path, then at opening an agent's folded work from the keyboard.

#### Why

Browsing fixes the most common problem left in this batch. The maintainer agreed to these three changes followed by a
reassessment, and two have landed. The tunnel work needs no follow-up now.

Neither candidate should start today. Path completion changes the same form as browsing, and using the new browser will
show how much it's still needed. Keyboard access to folded work changes the same chat rows as the Q1 experiment. The
rest of the list is long and unverified, so its length isn't a reason to schedule more.

At reassessment, also clear the reports that the landed work resolved. The index still lists the old marking and tunnel
complaints.

#### What the user would still run into

- Typing `~/work/w` won't suggest `website`. Nothing fundamental requires this. People used to a terminal would
  plausibly hit it and be bothered, though they can browse or type the full path. Removing it means asking the host for
  matching folders as you type.
- In chats, opening folded work to read a command's error needs a mouse. This is avoidable too. It needs keys to move
  between rows and open them, without making every row a Tab stop.

#### Doubts

The maintainer may want keyboard access to folded work sooner, since Farhelm favors keyboard users. I read the code and
rules but didn't run the app.

Option: A Confidence: confident Limits: avoidable

### A, final answer

#### As the user

I'm starting an agent in a project I haven't used in Farhelm. I want to open folders one by one beside the Folder field
and choose the right one. Today the list appears far down the form and closes at every pick. Session keys and tunnel
labels already work for me.

#### Decision

Finish the folder browser for New and Clone and add no new work before reassessing. Keep the effort open.

#### Why

Only one plan is left, and the maintainer agreed to reassess after this batch. I found no remaining problem that loses
work or blocks people badly enough to skip that short wait.

Topics for the next review, not work now:

1. Say plainly when an agent isn't installed. Codex currently blames its configuration folder, which sends a new user
   the wrong way.
2. Complete a typed folder path, judged after using the new browser.
3. Open an agent's folded work from the keyboard, after the Q1 change to the same rows.

Also clear resolved reports from the index.

#### What the user would still run into

All three gaps stay until then. None is fundamental, and typical users could hit the first two and be bothered. Removing
them takes a clearer error for a missing program, a host lookup while typing, and keys for moving between folded rows.

#### Doubts

The missing-agent message touches different code from the browser, so starting it now would also be reasonable.

#### What changed

C's missing-agent example is better than either of mine. It's an ordinary first-run failure with misleading advice, so
it now leads the list. It doesn't change the decision, because the wait is short and the maintainer asked to reassess
first.

Option: A Confidence: confident Limits: avoidable

### B, first answer

#### As the user

I can now leave the terminal, mark several sessions and return to typing without reaching for the mouse. When I edit a
tunnel, I can tell which port belongs where. But on a new host, finding a project several folders down still means
repeatedly reopening Browse and searching for the result below the form.

#### Decision

Finish the folder browser in New and Clone, then reassess the three changes together. Keep completion while typing as a
separate decision.

#### Why

The browser addresses three connected problems in an ordinary launch. I need to see that Farhelm is working, find my
project among hidden folders and explore without committing to each intermediate folder.

The approved design covers those needs, including returning safely after a failed read or cancellation. The keyboard and
tunnel changes already cover their agreed scope. I found no reason to extend either before seeing the completed batch.

At reassessment, retire resolved findings from the index and narrow the partially resolved ones. In particular, adding a
tunnel now focuses its first field, while opening New recipe in Settings still focuses Back. That deserves consideration
alongside other form-focus problems.

#### What the user would still run into

Typing the beginning of an unfamiliar path still offers only remembered folders and reset choices. A large directory can
also omit the folder I need. Both are avoidable and could bother keyboard users. Completion would require asking the
host for matching children, handling incomplete listings and keeping suggestions current while I type. Browsing alone
doesn't fulfill the existing promise of completion.

#### Doubts

None about finishing the agreed batch first. Completion may well deserve the next sitting.

Option: A Confidence: confident Limits: avoidable

### B, final answer

#### As the user

I can reach my sessions by keyboard and correct a bad tunnel field. On an unfamiliar host, I still want to explore
several folders without repeatedly reopening Browse or wondering whether the host answered.

#### Decision

Finish the existing browser for New and Clone. Add no further work before reassessing the completed batch.

#### Why

The browser addresses the remaining agreed task. Its progress indication, navigation, explicit choice and safe return to
the form belong together.

The maintainer deliberately deferred completion while typing. Seeing what browsing solves will help distinguish the
remaining need for completion from shortcomings of the old picker.

At reassessment, remove resolved findings from the index, narrow partially resolved ones and consider typed completion,
keyboard access to folded agent work and initial focus in New recipe. Verify outstanding reports before choosing another
batch.

#### What the user would still run into

Typing `~/work/w` still won't suggest an unfamiliar `website` folder. A large directory can also omit the desired folder
from Browse. Keyboard users could reasonably find both frustrating. Addressing these gaps requires requesting matching
children from the host and handling incomplete results as the path changes.

Opening New recipe in Settings still starts on Back. Focusing Name while keeping the editor scrolled to its top would
remove that smaller inconvenience.

#### Doubts

None about waiting for this batch to finish.

#### What changed

C’s strongest argument is that another independent fix could keep the queue occupied. An empty queue is inexpensive
compared with committing to another batch before reviewing the agreed one. A’s keyboard-access suggestion is worth
considering at that review.

Option: A Confidence: confident Limits: avoidable

### C, first answer

#### As the user

I can now jump between a terminal and the session list by keyboard, mark sessions without a mouse, open Mac Settings
with Command-comma, and read clear tunnel direction labels and field errors. In New, I'm still waiting for inline folder
browsing to land—and I still hit other rough edges, like terminals losing my reading place and cryptic errors when an
agent isn't installed.

#### Decision

Let the in-flight folder browser finish landing, then reassess the usability effort before queueing more work. At
reassessment, clear finished items from the effort index and pick the next batch together—including whether typed folder
completion is still needed.

#### Why

On 2026-12-28 the maintainer agreed to plan keyboard navigation, folder browsing, and tunnel editing together and
reassess once they land. Two landed cleanly with no urgent code follow-ups (only routine docs-refresh items,
out-of-scope Mac menu entries, and unconfirmed redraw guesses), and `browse-launch-folders` is the sole remaining plan
in flight. Waiting avoids colliding with active `launcher/` edits and lets one natural review boundary prune the stale
index (~70+ resolved reports still listed) and judge typed folder completion (`R-YAFBF`) once inline browsing is done.

#### What the user would still run into

- Avoidable everyday gaps remain unscheduled until reassessment: typed folder completion in New, terminals jumping to
  the bottom on resize, text-size change, reconnect, or session switch (`viewport.rs`) with no new-output cue, and raw
  `exec_failed` or misleading Codex/Grok errors when an agent isn't installed (`launch.rs`). Nothing fundamental
  requires these; removing them means verifying and planning the next batch, and typical users plausibly hit them.

#### Doubts

Because `browse-launch-folders` is the only plan left in `plans/queue/INDEX.md`, queueing a small, verified,
non-overlapping fix now—such as plain-English missing-agent launch errors in `launch.rs`—is also sensible to avoid an
idle queue.

Option: A Confidence: unsure Limits: avoidable

### C, final answer

#### As the user

I can now move between a terminal and the session list by keyboard, mark sessions without a mouse, open Mac Settings
with Command-comma, and read clear tunnel direction labels and field errors. In New and Clone, I'm still waiting for
inline folder browsing to land—and other rough edges remain, like missing path completion, terminals losing my reading
place, and cryptic errors when an agent isn't installed.

#### Decision

Add no new usability work now; let the in-flight folder browser for New and Clone finish landing, then reassess the
effort. At the next review, clear resolved reports from the index and choose the next batch—weighing typed folder
completion, keyboard access to folded chat work, terminal reading place, missing-agent launch errors, and remaining
form-focus gaps.

#### Why

None of the remaining usability issues justifies breaking the 2026-12-28 agreement to finish keyboard navigation, folder
browsing, and tunnel editing before reassessing. Two landed cleanly with no urgent code follow-ups, and
`browse-launch-folders` is already in flight. Typed folder completion edits the same launcher form and should be judged
after inline browsing lands; keyboard access to folded work overlaps Q1's chat view; and verified non-overlapping items
like missing-agent errors (`launch.rs`) or terminal scrollback (`viewport.rs`) aren't urgent enough to schedule
mid-batch while Q1 can keep the queue busy.

#### What the user would still run into

- Avoidable gaps typical users plausibly hit stay unscheduled until reassessment: typed folder completion in New
  (`R-YAFBF`), mouse-only unfolding of chat work, terminals jumping to the bottom on resize/reconnect/session switch
  (`viewport.rs`) with no new-output cue, and raw `exec_failed` or misleading Codex/Grok errors for uninstalled agents
  (`launch.rs`). Removing them takes verifying and planning the next batch.

#### Doubts

None about finishing the folder browser before adding new usability plans.

#### What changed

Kept Option A and `Limits: avoidable`, and moved from `unsure` to `confident`. Members A and B convinced me that no
remaining item justifies breaking the agreed batch boundary mid-flight—missing-agent errors and terminal scrollback
aren't urgent enough to jump ahead of reassessment, and Q1 prevents an idle queue. Added B's point about narrowing
partially resolved index items like New recipe focus at reassessment.

Option: A Confidence: confident Limits: avoidable
