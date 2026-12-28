# What remains after folder browsing landed in New and Clone?

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of browse-launch-folders
- Commit: 30bc61b4a7130588d67eb033b3cb65dd6d8f023f
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Should Browse explain missing folders? What should happen when the recent folders change during a click? Does anything
else need work?

## As the user

On Linux I can see an old project in a terminal, but Browse says “No folders to show” if that project's name isn't valid
UTF-8 and it's the only folder there.

In New I press Local home while recent folders load. If Home takes its place before I release, I might end up on the
remote machine. Both choices put `~` in Folder. I'd have to notice the host before Launch. Nobody reproduced the wrong
pick.

When exploring a project I want to try a few folders without changing my launch folder until I choose Use.

## Decision

1. **Confident.** Explain the omission beside the list, with a count, a few names for identification only and advice to
   rename them. Keep other folders usable. Don't fail an entire listing over one name. Stop for reassessment if this
   takes more than extending the existing reply compatibly and showing the warning. Older hosts can't report omissions
   until updated. The warning covers only folders actually checked. Those limits are small. Supporting other encodings
   is outside the agreed path policy.
2. **Confident.** Ignore a click if a different folder, machine or home choice replaces the one pressed. Test that case.
   Having to click again is a small cost of avoiding a guess about which machine the user intended.
3. **Confident.** Leave browsing as landed otherwise. Following a link takes you to its target and Parent follows that
   location. Remembering the route back is possible but rarely needed. An accessible folder you can't list may require
   typing its path. Very large folders can omit projects. That issue is already tracked and completion while typing
   remains a separate choice.

## Why

Typing the name can't fix an unsupported encoding. A bounded warning in the existing reply can explain why the folder is
missing without another read. Recent folders come before the two home choices and the list identifies rows by position.
The recent setups list already has a test pattern for clicks across a redraw. The new browser itself keeps the previous
level usable after a failed read.

## Where the members differed

A and B wanted a warning. C initially preferred leaving a rare case alone given the cost of carrying the explanation
from host to app. The misleading empty list and the possibility of extending the existing reply changed C's mind.
Everyone agreed from the start about the click and leaving the rest of Browse alone. The best case for waiting on the
click is the short window and lack of a reproduction.

## Members' answers

### Q1: A, first answer

#### As the user

I copied old projects to a Linux server years ago, and one folder, "José", has a name in an old text encoding. In New I
browse to its parent and it isn't there. Nothing says so. I'd wonder if I was on the wrong machine, then type the name
and be told it doesn't exist. I'd rarely meet this, but it would waste my time because Farhelm knew the reason.

#### Decision

Keep the other folders usable and add one line naming the folders Browse left out, saying Farhelm can't use names that
aren't valid UTF-8. Show a few names as well as they can be displayed, then a count.

#### Why

A short explanation turns a mystery into "rename it". Rarity alone argues for A. But the maintainer already decided that
these paths are refused clearly at every surface, and that isn't being reopened.

C punishes every other folder for one bad name. Reusing the existing "Only part of this folder was checked" line would
be cheaper, but it advises typing the path, which can't work here.

The cost is an optional addition to the host's reply and one line in the list. It needs no new screen or state. If it
grows beyond that, leave the gap.

#### What the user would still run into

- The folder can't be used until it's renamed. This is existing policy, not fundamental. Few people would meet it.
- Hosts with older Farhelm software stay silent until updated. This is necessary, because they don't report the
  omission.
- In a very large folder, Browse may stop before reaching the bad name. It already says the list is partial. This is
  small.

#### Doubts

Nobody has reported this. I didn't trace the reply through every layer, so the cost is an estimate.

Option: B Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I copied old projects to a Linux server, and one folder's name is in an old text encoding. I can see it in a terminal,
but Browse leaves it out. If it's the only folder there, Browse says "No folders to show", which is false. I'd suspect
the wrong machine or the wrong path. This is rare, but I'd want to hear that the name is the problem.

#### Decision

Keep every other folder usable and add one line beside the list. It says how many folders were left out because their
names aren't valid UTF-8, shows a few of those names, and says that renaming makes them usable. "No folders to show"
must not appear when a folder was left out.

#### Why

Browse has seen the folder and knows why it can't offer it, so staying silent misleads me. The maintainer's rule is a
clear refusal at every surface.

The scope is child folders whose own names aren't valid UTF-8. The names shown are for reading only and can never be
picked.

The cost condition is one optional addition to the existing reply, within its size limit, passed through the helm to one
line in the app. Farhelm's compatibility rules allow such additions without cutting off older hosts. If it needs a new
request, stored state or a compatibility break, leave the gap and ask the maintainer.

#### What the user would still run into

- The folder is unusable until renamed. This is existing policy, not fundamental. Few people would meet it, so it's
  small.
- Older hosts stay silent until updated. This is necessary, because they never report the omission.
- In very large folders, Browse may stop before reaching the name. It already says the list is partial. This is small.
- Folders with control characters in their names are still left out silently. They need different advice, and I can't
  picture an ordinary user having one. This is small.

#### Doubts

Nobody has reported this, and C's case for waiting is reasonable on rarity alone.

#### What changed

My choice is the same, but I narrowed the scope and set a firmer cost condition. B's example of a lone project made the
case stronger, because the message is then wrong rather than just incomplete.

C's best argument is the cost across several parts of Farhelm. It is real, but it amounts to one optional value passed
along. The 2026-10-01 exceptions C cites cover an internal program search and a stored location hint, not a list someone
is reading. That sweep did send non-trivial changes back to the maintainer, which is why I'd stop if this grows. C is
also wrong that Parent can disappear for this reason: if the current folder's full path is valid, so is its parent's.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I unpack an older project archive on a Linux host and open Browse to start a session there. I can see the project in a
terminal, but Farhelm leaves it out. If it's the only project there, Farhelm says “No folders to show.” I might spend
quite a while checking which machine and directory I'm looking at. I'd want to know that I need to rename the folder.

#### Decision

Warn beside the listing when Browse encounters a folder whose name isn't valid UTF-8. Identify the omitted folder as
accurately as possible, explain that renaming it would make it usable, and leave the other folders available.

#### Why

The maintainer explicitly decided that unsupported paths should be refused clearly wherever Farhelm encounters them. The
current omission gives no explanation, even when Browse has inspected the folder and knows why it cannot offer it.

Failing the entire read would let one unrelated folder prevent me from exploring every other project alongside it.

The supervisor already detects these names. Carrying a bounded diagnostic through the helm to the app adds some work.
The existing partial-list flag cannot explain the problem, and its advice to type the path would be misleading here.
Keep diagnostic spellings strictly separate from selectable paths.

#### What the user would still run into

The folder itself remains unusable until renamed under the existing path policy. Older supervisors cannot report
omissions they never communicated. Updating them addresses that limitation. A directory with many unsupported names may
need a count and representative examples to keep the reply bounded.

#### Doubts

None about the desired behavior. We don't know how frequently this occurs.

Option: B Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I unpack an old project archive on a Linux machine. The folder is there in my terminal, but Browse says “No folders to
show.” I check the host, try again, and wonder whether something happened to my files. I'd want Farhelm to explain that
it can't use the folder's name and that renaming it would help.

#### Decision

Warn beside the listing when Browse encounters a child folder whose name isn't valid UTF-8. Show a few recognizable
names and a count of any others omitted. Keep supported folders usable.

#### Why

The maintainer explicitly decided that unsupported paths should be refused clearly wherever encountered. Browse presents
the directory contents directly to the user. Silently omitting a folder here can give a misleading answer about what's
on disk.

The existing partial-list message recommends typing the path, which cannot solve this problem. Failing the whole read
would unnecessarily block unrelated work.

I would accept the cost of carrying a bounded diagnostic through the supervisor, helm and app, including accounting for
its encoded size and handling older hosts. Keep it within the existing directory read. No additional scanning,
persistent state or support for launching with these names.

#### What the user would still run into

Unsupported folders still require renaming under existing policy. Older supervisors cannot report omissions until
updated. Browse cannot identify names beyond its scan limit without reading further. These are small limitations for
this decision.

#### Doubts

Frequency is unknown. I'd reconsider if a bounded diagnostic proved to require substantially more than extending the
existing reply and displaying it.

#### What changed

C correctly identifies the cross-layer cost. The earlier exceptions for internal lookups don't justify withholding
information from someone explicitly inspecting a directory. The selected canonical path is already validated, so there
is no separate missing-Parent problem here.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I'm in New or Clone on a Linux host, browsing a folder to pick where to start an agent. If one stray subfolder in that
directory happens to have a broken, non-UTF-8 name—from an old archive or legacy mount—I still expect to see and open
all my normal folders. Failing the whole listing because of one unrelated sibling would break browsing for ordinary
work. If I were specifically trying to browse into that broken-named folder, not seeing it listed could briefly puzzle
me, though Farhelm wouldn't let me launch a session there anyway.

#### Decision

Leave unsupported non-UTF-8 child folder names omitted from Browse without a warning for now, while keeping all
supported folders in that directory usable.

#### Why

Failing the whole directory read (C) turns one stray sibling into a blocker for every normal folder in `~` or `/mnt`.
Showing a warning that names omitted folders while keeping supported ones usable (B) requires adding a new field across
the supervisor wire message (`ControlMsg::DirectoryListing`), the helm reply (`BrowseDirectoryReply`), and the GUI
browser—plus lossy display formatting, response byte-budgeting, and mixed-version handling for older hosts
(`browse_directory_blocking` also skips control-character child names the same way, while already refusing a non-UTF-8
target directory itself). Modern Linux project directories are almost always UTF-8, macOS enforces UTF-8 filenames at
the filesystem level, nothing is corrupted or lost, and no session can run in an unsupported path anyway. Under
Principle 8 and the maintainer's 2026-10-01 complexity-gated non-UTF-8 sweep (which accepted skipping non-UTF-8
directories during PATH scans), cross-layer protocol and UI work isn't warranted unless users actually run into it.

#### What the user would still run into

On Linux, a child folder with an invalid UTF-8 name (or control characters) silently disappears from Browse, and a
non-UTF-8 parent hides Parent. Nothing fundamental requires this; removing it takes adding omitted-name reporting across
supervisor, helm, and GUI. Typical users rarely keep non-UTF-8 folder names in development directories, and Farhelm
refuses launching there anyway, so this is small.

#### Doubts

If strict uniform enforcement of `R-039HR` is desired even for unselected entries during directory scans, Option B is
the right alternative (never C).

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I unpack an older project archive on a Linux host and open Browse to start a session there. The folder has a name in a
legacy encoding that isn't valid UTF-8. I can see it in a terminal, yet Browse leaves it out completely—and if it's the
only subfolder there, Browse tells me "No folders to show." I waste time checking whether I picked the wrong machine or
path, when Farhelm already saw the folder and knew why it couldn't offer it.

#### Decision

Keep supported folders usable, and show a concise warning in Browse naming any skipped non-UTF-8 folders (a few examples
plus a count) and explaining that renaming them makes them usable—provided the change stays a small additive
pass-through with no protocol bump.

#### Why

Tracing the actual reply path (`DirectoryBrowse` → `ControlMsg::DirectoryListing` → helm `BrowseDirectoryBody` →
`BrowseDirectoryReply` → `browse.rs`) shows the cost is much smaller than I estimated: one additive, optional diagnostic
field (`#[serde(default)]`) counted inside the existing 64 KiB budget and one escaped warning line in `browse.rs`, with
no protocol bump (`R-62WE3`/`R-BHMV9`) and no new UI state. Reusing `truncated` fails because its text advises typing
the full path, which cannot work here. Meanwhile, saying "No folders to show" when an unsupported child exists is an
active misstatement, and the 2026-10-01 exceptions (`resolve_program_in`, `record_captured_conversation`) were internal
lookups, not a user-facing surface under `R-039HR`.

Scope: non-UTF-8 child directories (or symlinks to directories) seen within the existing 1,024-entry scan cap; keep
lossy display names strictly separate from selectable paths, and don't show bare "No folders to show" when omissions
exist. Cost condition: if this requires a protocol bump or anything beyond that pass-through and one warning line, stop
and leave the gap.

#### What the user would still run into

- The folder stays unusable until renamed (existing path policy; small because non-UTF-8 directories are rare).
- Older hosts stay silent until updated (necessary: they don't send the field).
- In directories over 1,024 entries, scanning can stop before reaching the bad name, and many bad names are summarized
  by examples plus a count (small).

#### Doubts

Frequency is unknown, so the cost condition matters.

#### What changed

Switched from A to B. Tracing `DirectoryListing` proved the change is a small additive pass-through rather than heavy
protocol machinery, A and B's "No folders to show" case showed an active misstatement rather than harmless silence, and
the chair correctly noted both that the 2026-10-01 exceptions were internal and that `parent` cannot be non-UTF-8 once
canonical `cwd` passes.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I open New, click in Folder and press on a recent folder just as the list changes. I let go and get its neighbor. I'd
probably never meet this, and I could see the wrong path in Folder before launching. If I missed it, an agent would
start in the wrong project.

#### Decision

If the row under the pointer changes during a click, the click does nothing and I click again. Make only this small
change, with one test.

#### Why

The brief makes this sound likelier than it is. New doesn't follow other launches while open. It reads recent folders
when it opens, when the host or its connection changes, and after checkout setup. The likeliest slip is pressing Home
just as the first list arrives.

On rarity alone I'd leave it. Two things tip it:

- The maintainer wrote on December 24 that the only reason to leave such a case is tiny consequences combined with "a
  ton of complexity". That is later than the October discard.
- The fix is tiny. Rows are identified by position, so a press carries over to whatever takes that position. Identifying
  them by folder and machine, as the new browser does for child folders, ends that. The shared row control already asks
  for this. Most of the work is updating about 34 test references.

B costs nearly as much, because the test is most of the work. If C needs more than this, choose A.

#### What the user would still run into

A click that spans a change is ignored and must be repeated. This is necessary, because Farhelm can't know which list I
meant.

#### Doubts

The queue's own filter would discard a race this short with a recoverable result. I read the click handling but
reproduced nothing.

Option: C Confidence: confident Limits: necessary

### Q2: B, first answer

#### As the user

I'm setting up a session on a remote host, then decide to work locally instead. I press Local home just as the recent
folders arrive. If releasing the mouse picks Home on the remote machine instead, I could miss the difference because
both choices put `~` in Folder. I'd expect the click to do nothing if my choice moved away.

#### Decision

Tie each click to the folder and machine it started on, including the two home choices. If another choice replaces it
before release, leave the draft alone and let me click again.

#### Why

The strongest precedent is the maintainer-approved fix for recent **setups** in
[#6552](https://github.com/scode/farhelm/pull/6552/changes). That issue also involved a visible change to a draft before
Launch.

The folder list doesn't routinely refresh after other launches. But the first history reply can arrive while the list is
open. A single recent folder changes the second selectable entry from Local home to Home. The list still identifies that
entry by number, and the UI framework retains the pending mouse press by that identity across redraws. Capturing the
choice in the new click handler doesn't preserve the old press.

The recent-setups fix already supplies a design and an automated test pattern. Apply them here, including a test with
the pointer over the replacement. No need to freeze the list or change keyboard behavior.

#### What the user would still run into

A choice that moves during a click may require another click. Preserving it would mean acting on something no longer
under the pointer. The interruption is small given when history loads.

#### Doubts

I haven't reproduced the wrong selection. The existing mechanism and closely matching precedent are enough to justify
the narrow change.

Option: C Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I open New, click into Folder right away before the host's recent folders finish loading (or while a host reconnects),
and click Home, Local home, or a recent folder. If the list updates between mouse-down and mouse-up so another folder
slides into that slot, releasing the mouse shouldn't fill Folder with a different path—or leave me on a remote host when
I aimed at Local home. Even though Folder shows the chosen path before Launch, clicking a row and immediately tapping
Enter is a natural habit, and clicks should act only on what I aimed at.

#### Decision

Tie clicks in the recent-folder dropdown to the specific folder and machine (or Home/Local home choice) across redraws
now, and add a test confirming a mid-click refresh doesn't pick a replacement row.

#### Why

Checking the code settles the question without a separate investigation (B): `folder_list.rs` is the only launcher
dropdown still using positional element IDs (`launcher-folder-{index}`), contrary to `R-SAMRN` and `OptionRow`'s own
contract. Every sibling dropdown (`model_field`, `checkout`, `host_picker`, `search`, `browse`) already keys rows by
domain identity, and `search_view_tests.rs` already proves that positional `OptionRow` IDs hand both pending clicks and
hover tooltips to replacement rows on redraw. History doesn't poll while New is open, so this race only arises during
initial history load or reconnects—rare, yet the fix is tiny (replacing one positional ID format with a
choice-and-install ID plus a regression test). That meets Principle 8's simple-fix exception and matches the
maintainer's 2026-12-23 and 2026-12-24 rulings on click-vs-update races, including `#6222` on this same dropdown.

#### What the user would still run into

If the dropdown shifts underneath a click, releasing the mouse does nothing and the user clicks again on the updated
list. Something fundamental requires this: once the row moves mid-click, Farhelm can't safely assume the user wanted
whatever slid into its place.

#### Doubts

Because the timing window is narrow and Folder displays the selected path before Launch, a sensible person could still
prefer Option A to avoid spending a small PR on an unreported edge case.

Option: C Confidence: confident Limits: necessary

### Q3: A, first answer

#### As the user

I open Browse, walk into work, then api, go back with Parent and choose Use. If a folder refuses to open, I see which
one and carry on. Cancel leaves my path alone. That is what I wanted, and I can't think of an ordinary step that still
gets me stuck.

#### Decision

Nothing further beyond the two small fixes in Q1 and Q2.

#### Why

The landed work covers what was asked for. Landing also fixed three problems before release: Browse waiting on another
launch, a close button that didn't work during a read, and a double-click that could discard the form.

I looked for another concrete problem and found only ones already recorded:

- Very large folders are in the feedback queue.
- "No recent folders" appearing while the list is loading or the host is offline is also in the queue.
- Completion while typing was deferred by the maintainer.

One piece of housekeeping needs no plan. The effort's index still lists three reports this work fixed: results hidden
below the form, Browse closing at every folder, and hidden folders listed first. Remove them when recording this review.

#### What the user would still run into

- With more than 200 folders in one place, or more than 1,024 entries, some can't be found by browsing. This is
  avoidable by letting Browse filter by the first letters. Most people don't keep that many in one folder, and the full
  path can be typed, so it's small.
- Browsing can wait briefly while an ordinary session is being launched, because the two requests are handled in order.
  This is small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I'm cloning a session and want a neighboring project. I open Browse, go up one level, try a folder I can't read, then
pick another. I want to keep my original folder until I've found the right place, and I don't want closing the list to
throw away the rest of my setup.

#### Decision

Leave the landed browsing interaction in place. Beyond the two issues above, I found no additional problem worth
scheduling.

#### Why

The interaction handles the ordinary detours well. A failed read identifies the path and leaves the previous level
usable. Use and Cancel return me to a control where another Enter won't launch. Cancelling a pending read keeps the
draft, and its eventual answer cannot reopen the list.

The landing fixes also addressed the disabled close button, accidental dismissal on double-click and unnecessary waiting
behind another environment launch. The implementation and automated tests cover those behaviors.

The remaining large-directory problem already has a feedback entry. Completion while typing has its own outstanding
decision.

#### What the user would still run into

Following a symbolic link takes me to its target. Parent then follows the target's location, so retracing my route may
require reopening Browse. Remembering the navigation route would address that, but the resolved path is visible and
ordinary directory navigation needs no such history.

A folder I can enter but cannot list still requires typing its path. The host's permissions prevent listing it. Farhelm
could separately offer to select that unopened folder, but this requires that unusual permission combination.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

In New or Clone, I click Browse, see progress and failures right under Folder, walk into child folders and back to
Parent without overwriting Folder, see ordinary folders before hidden dot-folders, and commit only when I click Use.
Cancel, Escape, and the dialog close button put browsing away without discarding my setup, and if a folder refuses to
open I see which path failed while my last readable level stays usable. Everyday browsing now behaves the way I expect.

#### Decision

Do nothing further on folder browsing right now; leave large-folder limits and typed path completion to their existing
separate tracks.

#### Why

Inspecting `#7164` and its landing fixes confirms the core browsing flow, inline placement, error recovery, symlink
target resolution, dot-folder priority (both on updated hosts and in the GUI for older hosts), keyboard and pointer
guards, and double-click close protection (`R-6V6DF`) are complete and thoroughly tested. Landing already caught and
fixed the remaining real snags: Browse no longer waits on another form's long container or sandbox launch, the header
close button works during a pending read, and double-clicking close won't drop the draft. The two substantial limits
remaining—large directories truncated past 200 subfolders or 1,024 entries, and no path completion while typing—are
already tracked in `review_feedback_queue/browse-narrow-advice-does-not-work.md` and deferred by the maintainer. Under
Principle 8, stopping here is the normal answer after a clean landing.

#### What the user would still run into

Aside from the separately tracked large-folder truncation and deferred typed path completion, each Browse row repeats
the full path instead of a short folder name and sorts in ASCII order (capitals before lowercase). Nothing fundamental
requires either; changing them would take basename labels (with clear context) and case-insensitive sorting in
supervisor and GUI. Neither gets in the way of ordinary browsing now that hidden folders come last, so both are small.

#### Doubts

None.

Option: A Confidence: confident Limits: small
