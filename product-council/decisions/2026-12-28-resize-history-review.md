# Should an upgrade keep all old terminal history?

- Outcome: tentative
- Reserved: yes, older terminal output can be lost
- Asked by: landed-plan review of resize-history
- Commit: 95537137245ec8a82a43cd918d4ca07fcdf79efc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: partly 2026-12-28

## The question

Should the new memory limit apply to existing history? Does wrapping need any further work?

## As the user

I update after a long job finishes and scroll back for its earliest output. At 400 columns I might retain only 6,000
full lines instead of 12,000.

## Decision

**Upgrade (tentative)** Keep the limit and trim notice and close the revisit item. Two members want advance warning for
older installations, but the proposed release notes are already published. The update guide remains an option. A
temporary allowance could prevent rare but potentially important output loss.

**Other changes (confident)** Keep the wrapping behavior. The theoretical problem at extreme widths doesn’t warrant work
for normal terminal sizes.

## Why

A larger allowance would extend the memory cost for a shrinking group upgrading from before 0.48 with nearly full, very
wide history. A notice after trimming can’t preserve the output.

## Where the members differed

Everyone kept the limit. A joined B on advance notice but proposed editing already published notes. B switched to the
update guide. C wanted neither. They agreed on wrapping throughout.

## Members' answers

### Q1: A, first answer

#### As the user

I update Farhelm, open a session that has printed a huge amount of very wide output, and scroll to the top. The oldest
part is gone, and a line says earlier output was dropped to fit the scrollback limit.

I'd only hit this with a terminal wider than 200 columns, holding thousands of lines that fill it. Output that old is
something I'd rarely look for. If I did, I'd want to be told it was gone, and I am.

#### Decision

Leave it. The same limit applies to old and new history, with the notice at the top. Close the "revisit" entry.

#### Why

The maintainer already chose to allow fewer very long lines. The update applies that choice once to existing terminals.

The effect is narrower than the brief suggests. The old limit was 12,000 screen rows. The new one has room for 12,000
lines of 200 columns. A terminal 200 columns wide or narrower could never have held more than the new limit, so the
update removes nothing there.

The change is also already in v0.48.2. Reversing it can't restore trimmed output. Keeping the old allowance until new
output arrived would need about twice the memory for these terminals, only to delay the same loss.

#### What the user would still run into

- A one-time loss of the oldest output in very wide, very full terminals. Nothing fundamental requires it. Avoiding it
  takes a temporary larger allowance. This is old program output, not something the user wrote, and new output would
  soon push it out. A typical user wouldn't meet it.
- The draft v0.48.2 notes don't mention that updating can do this. One clause would fix that.

#### Doubts

I read the accounting code but ran nothing. Someone with a full-width window on a very large monitor is the likeliest
exception.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I'm on an older version and about to update. A finished job's very wide output is still sitting in a terminal, and I
haven't read the start of it. If the release notes said updating could shorten that history, I could save it first. A
notice in the terminal afterwards explains the loss but comes too late.

#### Decision

Keep the new limit for existing terminals. Before the v0.48.2 notes are finalized, put back the warning that updating
can shorten the history of a terminal full of very long lines. Then close the "revisit" entry.

#### Why

People who haven't updated are the only ones who can still avoid this, and a warning is all they need. Keeping the extra
output would take more memory and special recovery handling, for a loss that happens once.

The warning was already agreed. The decision on this plan asked for it, and the original draft entry had it. It was
dropped when the notes were condensed. Farhelm's wording rules keep a caveat when a user would otherwise be caught out,
and this one qualifies.

The release is published, but its notes on main are still marked as a draft, and finalizing them is a normal step. One
sentence is enough: "Updating can shorten the existing history of terminals with many lines longer than 200 columns, so
save anything you need first." If the notes have been finalized by then, leave them alone.

#### What the user would still run into

- Someone who doesn't read the notes can still lose old, very wide output. Nothing fundamental requires it. Removing it
  takes a temporary larger allowance. A typical user wouldn't meet it, because the lines must average over 200 columns
  across a nearly full history.

#### Doubts

Few affected people will read that line. It's worth adding only because it costs almost nothing.

#### What changed

I moved from A to B. I had already said the sentence should go back, but treated it as a side note. The chair's question
makes it the one useful thing left to do, and B is right to make it the decision. I still disagree with B's `avoidable`,
because a typical user wouldn't plausibly run into this.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I ran a long job in a wide terminal and left the output there to investigate later. After updating Farhelm, I scroll
back looking for the first error. Thousands of lines I could read yesterday are gone, even though the job finished
before I updated. The notice explains what happened, but I may have no way to get that output back.

#### Decision

Keep the new limit for existing terminals as well as new ones. Keep the notice at the beginning of the remaining
history.

#### Why

The maintainer chose to let long lines consume more of the allowance. I would apply that consistently across updates. A
terminal full of 400-column lines previously held twice the new allowance, and even wider terminals could hold
considerably more.

Preserving the excess until the next output would help particularly with finished jobs. But it could leave those
terminals consuming extra memory indefinitely. Some terminals also rebuild from raw output without a saved screen, and
the recording doesn't establish which retention policy previously applied. Reconstructing the older allowance could
bring back output that had already disappeared.

This change has shipped in v0.48.0. Changing the policy now cannot reliably recover what earlier upgrades discarded.

#### What the user would still run into

An upgrade from an older release can permanently remove useful output without advance warning. Avoiding that would
require preserving excess history through recovery, or giving users an opportunity to save it before the upgrade.
Neither is worth building for this transition now, but the loss is real.

#### Doubts

The published release notes describe the new allowance but omit the original draft's explicit warning about existing
history. That makes the surprise worse.

Option: A Confidence: confident Limits: avoidable

### Q1: B, final answer

#### As the user

I still have an older version of Farhelm. Before updating, I check what happens to my running sessions. If the update
might discard part of a long job's output, I'd like to know while I can still copy it somewhere else.

#### Decision

Keep the existing limit and notice. Add a short warning to the update guide for people upgrading from before v0.48.0,
then close the revisit entry.

#### Why

Both releases are published. A change now could only protect people who haven't crossed the transition yet. Keeping
excess history would increase memory use, potentially indefinitely for finished jobs, and introduce ambiguity when
rebuilding terminals from recorded output alone.

A sentence in the update guide costs little and gives remaining users something useful to do. Explain that updating can
shorten existing scrollback containing very long lines and suggest saving important output first. Leave published
release notes alone.

The affected population is narrow, although a terminal needn't contain exclusively long lines. A full history of
ordinary lines interspersed with substantially longer ones can also exceed the allowance.

#### What the user would still run into

People who update automatically without reading the guide can still lose useful output. Preventing that would require
preserving the excess or providing an advance warning through an update mechanism older installations already receive.
The loss is avoidable, but the combination of an older installation, substantial wide output and a need for its oldest
portion makes it unlikely for a typical user.

#### Doubts

The guide will reach only some affected users.

#### What changed

The chair's publication check rules out my proposed release-note edit. A and C persuaded me that the remaining exposure
warrants `small` given the narrow transition, although an affected individual could lose important evidence.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I have a long-running terminal open when I update Farhelm, holding thousands of very wide lines (say, 400 characters
each). After updating, even though nothing new printed, I scroll to the very top and find roughly the oldest half of
those lines gone, with a notice explaining that earlier output was dropped to fit the scrollback limit. Ordinary
terminals with up to 12,000 normal-width lines lose nothing, and the newest 6,000 wide lines remain. I would only notice
if a pre-update terminal full of extra-wide lines stayed completely quiet after updating—because the very next line
printed would apply the new limit anyway.

#### Decision

Leave the behavior as landed: apply the new scrollback size limit to existing terminals on upgrade, show the
scrollback-limit notice when older output no longer fits, and clear the revisit entry.

#### Why

The maintainer already chose to allow fewer very long lines so wrapping alone never evicts history, and to tell the user
when output is dropped. This is a one-time upgrade effect that only touches already-running, silent terminals holding
more than 2.4 million cells; one new line of output trims the same oldest lines anyway. Keeping a temporary legacy grace
allowance on version 1 snapshots would let wide terminals exceed the per-terminal memory budget until new output
arrives, and terminals recovering solely from a host journal carry no record of which Farhelm version showed them, so a
legacy recovery allowance could resurrect output that had already been evicted. Showing "Earlier output was dropped to
fit the scrollback limit" avoids silent loss.

#### What the user would still run into

- Updating from an older version can drop the oldest part of scrollback in an already-running, quiet terminal full of
  lines wider than 200 columns. Keeping a temporary legacy allowance on version 1 snapshots until new output scrolls
  would avoid it for snapshotted terminals (journal-only recoveries cannot distinguish versions cleanly). This is small:
  it is a one-time upgrade edge case, keeps all ordinary 10,000–12,000-line history and the newest ~6,000 400-column
  lines, and displays a clear notice.
- Finite scrollback eventually displacing old output is necessary because memory is bounded.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I am still on an older version of Farhelm with a finished job in a very wide terminal, holding thousands of lines wider
than 200 columns. When I eventually update, scrolling to the top shows roughly the oldest half of those lines is gone,
with a notice saying earlier output was dropped to fit the scrollback limit. Any normal-width terminal loses nothing,
and the newest ~6,000 wide lines remain.

#### Decision

Nothing remains worth doing for users who have not upgraded yet. Leave the behavior and published release notes as they
are, and close the revisit entry.

#### Why

Both `v0.48.0` and `v0.48.2` are already published, and published release notes are frozen (`AGENTS.md`, "Frozen
material"), so Member B's Option B (editing the `v0.48.2` draft) is no longer available. Adding a retroactive caveat to
a future release like `v0.48.3` for a transition that shipped in `v0.48.0` adds noise without helping users decide
before upgrading.

All three members already agree that changing the code to preserve excess version 1 scrollback until new output scrolls
is not worth its cost: it would keep wide finished terminals far above the memory budget indefinitely, still could not
handle journal-only recoveries without risking resurrecting evicted output, and would only help the shrinking set of
users upgrading from `v0.47.x` or older who have a silent terminal physically wider than 200 columns packed past 2.4
million cells.

#### What the user would still run into

- A user upgrading from `v0.47.x` or older with a silent, full terminal wider than 200 columns loses the oldest part of
  that scrollback once, without advance warning in the release notes, while seeing the in-app notice at the top. Keeping
  a temporary legacy allowance on version 1 snapshots would avoid it. This is `small` rather than `avoidable`: it is
  bounded program output rather than user-authored work, and a typical user will not plausibly hit it.
- Finite scrollback turnover on new output is necessary.

#### Doubts

None.

#### What changed

Held Option A, `confident`, `small`. The chair's confirmation that `v0.48.0` and `v0.48.2` are already published closes
B's Option B (restoring the note in draft `v0.48.2`). I keep `small` over B's `avoidable` because `avoidable` requires a
typical user plausibly running into the limit, which this shrinking pre-`v0.48.0`, >200-column, silent-terminal cohort
does not meet.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I narrow a window or enlarge the text, and my history stays. That's what I wanted. In a long session I eventually scroll
to the top and see that older output was dropped, which is clear enough.

I can't think of a realistic situation where the other leftovers would affect me.

#### Decision

Nothing more is needed. Keep the change as it is.

#### Why

The landing left two other items, and neither needs work:

- **The website's promise of 10,000 lines.** A later docs refresh already changed it to "at least 10,000 ordinary lines
  of scrollback", which is accurate.
- **Memory in an extremely narrow terminal.** The estimate of 150 MB was for a terminal one column wide. Farhelm keeps
  the main area at least 320 pixels wide, so even the largest text leaves well over ten columns. The extra cost per row
  shrinks quickly as the terminal widens. Building a guard for a width the app doesn't normally produce isn't
  worthwhile.

Measured memory for ordinary wrapping and resizing stayed within the existing budget.

#### What the user would still run into

- New output eventually replaces the oldest output. This is necessary because memory is finite, and the notice says so.
- Very long lines leave room for fewer lines. This follows from limiting history by size, which the maintainer chose.

#### Doubts

Nobody measured memory or resize speed at the narrowest realistic width with a full history. I estimated it from the
code and expect it to be modest.

Option: A Confidence: confident Limits: necessary

### Q2: B, first answer

#### As the user

I put Farhelm beside another window and increase the text size so I can read the output. Several tabs have long build
logs. I want to be able to scroll back through them without making the whole machine sluggish.

#### Decision

Keep the current behavior. No further change is warranted by the remaining findings.

#### Why

The website has already been corrected. It now promises at least 10,000 _ordinary_ lines, and the published release
notes explain the 200-column qualification.

The other concern was an unmeasured estimate of 150 MB for a one-column terminal. The desktop app never requests fewer
than two columns, reserves 320 pixels for the main pane and caps text size at 28 points. A one-column terminal is a poor
model of what happens when someone makes the window narrow.

The existing tests cover retaining 10,000 styled lines through a resize to 16 columns. The separate memory measurements
cover less extreme widths, so they don't establish the cost at 16. Still, there's no evidence of a performance problem
at a width a user would ordinarily reach. I wouldn't introduce a second limit that could erase history on resize to
address that estimate.

#### What the user would still run into

Long lines leave room for fewer lines of output. Some limit is necessary to keep memory bounded. The particular
allowance is a judgment call the maintainer has already made.

#### Doubts

Measured memory growth or noticeable stalls with several full terminals at the largest text size would change my
assessment.

Option: A Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

I narrow a window, widen it again, or increase text size across all my tabs—including hidden ones—and my terminal
scrollback stays intact instead of quietly disappearing. When real output eventually reaches the scrollback limit,
scrolling to the top tells me earlier output was dropped. Everything behaves as I expect when resizing terminals.

#### Decision

Leave the change as landed; no additional fix or follow-up plan is needed.

#### Why

Checking current `main` shows the documentation leftover from the landing review is already resolved:
`website/src/content/docs/docs/using/work-in-a-session.mdx` was updated in #7050 to state "at least 10,000 ordinary
lines of scrollback", and the companion fix preserving an exited full-screen frame (#6953) has also landed. The other
untracked leftover—a reviewer's ~150 MiB estimate for a 1-column terminal—is unreachable from the desktop app.
`bootstrap.rs` enforces a 720 px minimum window width and `fit()` in `terminal/attached.rs` clamps columns to at least
2; even at the 28 pt maximum font size, a desktop terminal stays around 20+ columns, where per-row overhead adds only a
few MiB and stays within the 80 MiB ordinary budget. Even if a non-desktop client forced 1 column, snapshot and wire row
caps (`MAX_RESTORE_ROWS` / `GRID_MAX_HISTORY_CAP` = 4,000,000, `history_row_limit`) keep it bounded below the 190 MiB
hostile budget. Release memory benchmarks passed at 57–66 MiB including restore, and recovery-gap notices still take
priority over ordinary scrollback-limit notices.

#### What the user would still run into

- A terminal forced to extreme single-digit column widths outside the desktop app carries higher per-row overhead (up to
  ~150 MiB at 1 column). Packing tiny rows or tightening the row cap would avoid it, but desktop users cannot reach
  those widths, so the impact is small.
- Normal scrollback turnover and the 16 MiB checkpoint cap remain necessary to bound memory and snapshots.

#### Doubts

Memory at 1–2 columns was estimated from row structure rather than measured in the release benchmark, though real
desktop widths are much wider and covered.

Option: A Confidence: confident Limits: small

## Maintainer review

I agree with the confident outcome here. I do not agree with the tentative one. This is simply not worth some kind of
advance warning. These are details that nobody cares about.
