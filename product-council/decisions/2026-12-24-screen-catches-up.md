# Should what's on screen catch up once the situation it describes is over?

- Outcome: confident
- Reserved: no
- Asked by: triage of 22 findings about outdated messages and labels, 2026-12-24
- Commit: 230cbcdb142d8aa3223a11827d19fd2810c38fbc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-24)

## The question

An error, a “running” label or a list entry stays after its cause is gone, so you can't tell whether something is still
wrong. For example:

- Deleting from the Trash takes too long to answer but works. The Trash keeps saying that it couldn't delete, until you
  restart the app.
- A Settings save is refused and you press Discard. The text goes back, but the error about it stays.
- An agent finishes its answer, starts one more command, and then the agent itself ends. The command is shown as running
  until you restart the session.
- You are editing a sandbox recipe that needs a token, and follow the page's suggestion to add one in another part of
  Settings. Back in the recipe, the list of tokens doesn't have it.

Eight come up in ordinary use now and then. Nothing is lost in any of them.

The choices were to fix all 22 (A), to fix the 14 that stay until you restart, refresh or reopen something (B), or to
leave them (C).

## As the user

I empty something large from the Trash. It works, but Farhelm insists for the rest of the day that it couldn't, and
nothing I press clears that. I'd wonder whether something is still wrong and check again. After a while I'd stop taking
the warnings seriously.

## Decision

Fix all 22. An error, label or list entry goes away when what it describes is over. A warning stays if its cause does,
for example when you make Farhelm forget a checkout but its folder is still on the disk.

What you would still run into:

- For a slow or unreachable host, Farhelm shows the last thing it knew. This is necessary.
- If an agent disappears without saying how a command ended, the outcome is shown as unknown. This is necessary.

Fixing only the ones that stay for long was turned down because it draws the line in the wrong place. It would leave
wrong displays that pass by themselves but come up in ordinary use, such as a “working” spinner that has stopped
turning, during a Restart, or a red error for a tab that did close.

## Why

A false alarm that won't go away teaches people to ignore real ones. The fixes are small, several of them one to five
lines, and about 940 lines in all. One of them must not make Stop feel slower.

## Where the members differed

All three chose this in their first answers, so there was no debate. The best argument against it is that nothing is
ever lost in these cases.

## Members' answers

### A, first answer

#### As the user

I empty something large from the Trash. It works, but Farhelm insists for the rest of the day that it couldn't, and
nothing I press clears that. Or I press Stop, and the row goes back to "running". I'd wonder whether something is still
wrong and check again. Nothing is lost, but I would stop taking the warnings seriously.

#### Decision

Fix them all. A message, label or list entry goes away when the thing it describes is over.

#### Why

A warning that outlives its cause makes the next real warning easier to ignore.

B sounds like the natural cut, but its line is in the wrong place. Four of the eight it leaves come up in ordinary use:
the stuck scrollbar, the frozen spinner, the missing help, and Stop or a closed tab that seems not to have worked. In
the last case, closing the tab again gives a red error for something that succeeded.

The other four are rare and mild, and I wouldn't defend them alone. They cost roughly 175 lines together, so carving
them out saves little. The whole set is about 940 lines, and the maintainer has already chosen "close or invalidate
them" for the same pattern.

#### What the user would still run into

- **A slow or unreachable host:** Farhelm shows the last thing it knew until the host answers. That is necessary,
  because nobody has the newer fact yet.

#### Doubts

The Stop and tab fix is the largest and touches the order in which answers and list updates arrive. It must not make
Stop feel slower. If it would, showing the confirmed result immediately is better than waiting for the list.

Option: A Confidence: confident Limits: necessary

### B, first answer

#### As the user

I follow the recipe editor's suggestion to add a credential. I come back and it isn't there. I'd wonder whether I saved
it properly or whether I have to abandon the recipe I'm editing.

If Trash still warns about a failed deletion after the checkout disappears, I'd worry that there's a folder somewhere I
need to clean up myself.

#### Decision

Fix all 22. Keep current status and available choices up to date, preserve unfinished edits, and retain warnings about
consequences that haven't been resolved.

#### Why

The distinction between a brief delay and a persistent mistake doesn't hold up. An older list can bring a deleted
container back even after the newer list arrived. Hover help can stay missing until I leave the line. A confirmed tab
close can offer another close while the list catches up.

Most fixes amount to knowing which edit, operation or listing a result belongs to. Stop and tab changes deserve the same
ordering as other session changes.

There's an important exception to clearing messages on disappearance. Farhelm can deliberately stop tracking a checkout
while leaving its folder untouched. That warning must survive the row.

#### What the user would still run into

An unreachable host or an older host that can't report pending cleanup may leave deletion unconfirmed. That's necessary
until reliable evidence arrives. Keep the explanation available.

Similarly, if an agent disappears without reporting how a command ended, show that its outcome is unknown. Claiming
success or cancellation would be guesswork.

#### Doubts

None. I wouldn't require extra polling to eliminate ordinary network delay.

Option: A Confidence: confident Limits: necessary

### C, first answer

#### As the user

I delete checkouts from the Trash, it times out with a warning, and then succeeds—yet the Trash keeps warning me it
failed until I restart Farhelm. In Settings, a save is refused, I press Discard to abandon my edit, and the error stays
on screen (or an old "Saved" banner reappears). An agent finishes and exits, yet a command still says "Running" forever.
I follow the recipe editor's hint to add a credential, return to the recipe, and the new credential isn't in the
dropdown. A slow restart's spinner freezes while seconds keep ticking, making me think Farhelm hung. Stale state forces
me to guess whether something is still broken or whether the UI just fell behind.

#### Decision

Fix all 22 findings so every error, status label, list entry, and dropdown catches up as soon as the situation it
describes is over.

#### Why

Option B draws the wrong line: several of the 8 findings it leaves out do not merely flicker away harmlessly. A frozen
restart spinner looks hung for the entire restart; an older container listing can revive a deleted container for up to
20 seconds; automatically switching to a session that is actively being deleted yanks you away when it vanishes; and a
closed tab staying clickable gives a red refusal for a close that already worked. Checking the code shows these are
tiny, low-complexity fixes—several are one- to five-line omissions (forgetting to include restarts in the active-spinner
check, or not incrementing the listing generation on delete). The whole batch of 22 is under 1,000 lines with low
inherent complexity.

#### What the user would still run into

- Changes happening on a remote host or in another window still take one network round trip before the screen reflects
  them (necessary: network propagation latency).

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

## Maintainer review

> Agree with the decision and the reasoning.

In triage the maintainer chose to fix all 22.
