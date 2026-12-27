# Follow-ups after host setup, update, logout-warning, and uninstall changes

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of host-setup-update-and-uninstall-follow-ups
- Commit: 398e2d8fad79cf03cc71de12d9cae3a0c767234f
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent updates finished seven host-maintenance improvements: setup and Update warnings now stay visible across restarts
until a clean run, Adopt, or Dismiss clears them (without repeating inside an open host row for a completed run); failed
and uncertain uninstalls now show on the host's indicator and in the attention list even when Hosts is closed; Adopt
clears the pause on automatic updates that a failed uninstall leaves behind; manual Update and Setup refresh Adopt and
Take over offers right away; adding or re-running setup on a stopped SSH host refuses to downgrade a newer copy of
Farhelm already installed there; on container hosts, a warning that sessions may end at logout stays visible while
Farhelm is running even if a later check cannot read the setting, and the button to keep sessions running checks that
the host still reaches the shown machine and account; and Mac manual-removal refusals now include the step to restart
the Mac before deleting the app. Four follow-up questions came up afterward:

1. **Re-running setup on a stopped SSH host does not search the host's command search path again for a newer Farhelm
   installed elsewhere:** When you first add an SSH host without entering a custom program location, Farhelm searches
   the server's command search path and records the location it finds (or its standard install destination if nothing is
   found). If that first setup fails, you later install a newer copy of Farhelm in a different folder on the server's
   command search path and leave it stopped, and then click Re-run setup, Farhelm checks only the recorded location and
   its standard install destination (matching Update) rather than searching the command search path again. As a result,
   it can miss the newer copy elsewhere and install the older build at its install destination. Searching the command
   search path unconditionally on Re-run setup would risk running an unintended program for someone who explicitly typed
   a custom location. Should Farhelm leave Re-run setup as is, remember whether the location was user-supplied or
   discovered automatically so Re-run setup can search again when it was discovered automatically, or set this aside for
   later review?
2. **Three Mac manual-removal refusals tell users to delete the Terminal command link unconditionally, even if it is a
   custom wrapper script:** Ordinary Mac uninstall checks whether Farhelm's Terminal command link actually belongs to
   Farhelm and leaves a user's own wrapper script alone, and the "too old to update" Mac refusal already tells users to
   delete that link only if it belongs to this Farhelm installation. However, the three other Mac manual-removal
   refusals — shown during install, update, or uninstall when Farhelm cannot lock its files on a volume that does not
   support file locks — still tell users to delete the Terminal command link unconditionally. Should Farhelm leave those
   three messages as is, add a short qualifier (such as "only if it belongs to Farhelm") to all three messages, or check
   automatically whether the link belongs to Farhelm before naming it and fall back to the qualified wording when it
   cannot be checked?
3. **An opened host row can show the same warning advice twice while a follow-up setup or Update is running or has
   failed:** When a host already has a saved warning (such as an administrator command for keeping sessions running
   after logout) and a later setup or Update is still running — or fails on a later step after hitting the exact same
   warning — the opened host row displays the identical warning paragraph twice: once in the saved-warning area at the
   top and again under that step in the run's step list. (Completed runs already avoid repeating it, and tuck dismissed
   warnings inside a collapsed details section.) Should Farhelm leave running and failed runs showing their own step
   warning text in full, suppress identical step warning text whenever the matching saved warning is visible above, or
   set this aside for later review?
4. **Anything else needed after these host setup, update, logout-warning, and uninstall updates:** Beyond items 1–3,
   does anything else in these changes need a fix, follow-up, or decision?

## As the user

1. I add an SSH server without entering a custom program location and setup fails. Before trying again, I place a newer
   copy of Farhelm on that server by hand in some other folder — not where Farhelm installs itself — leave it stopped,
   and click Re-run setup from my older Farhelm. Farhelm checks its recorded location and its standard install folder,
   misses the stopped newer copy elsewhere, and installs the older build. In ordinary use, though, I fix whatever failed
   and click Re-run setup, or another computer's Farhelm sets up the server in the standard location that Re-run setup
   already checks.
2. I replaced Farhelm's Terminal command link on my Mac with my own wrapper script. Later, an update or uninstall
   refuses because my Mac's disk does not support file locks, and Farhelm gives me step-by-step instructions to remove
   it by hand after restarting. Following Farhelm's instructions literally tells me to delete the Terminal command link
   unconditionally — deleting my own script.
3. My Linux server does not let sessions outlive logout, so its row shows a saved warning with a command for an
   administrator. When I open the row and click Update, partway through the exact same long warning paragraph appears a
   second time below, then vanishes when Update finishes so the row jumps. If Update fails on a later step, both
   identical paragraphs stay stacked in the row, making me compare them to confirm there are not two separate problems
   and making the real failure harder to spot.
4. Two further snags come up in practice:
   - Setup warns that my sessions may end at logout and gives me an administrator command to run on the server. I run it
     and it succeeds, yet the warning — along with the warning indicator that keeps the host out of **Update all** —
     stays unchanged. Nothing beside the warning tells me Farhelm will not recheck automatically and that I should
     choose **Dismiss** once it is fixed, so it looks like the command failed.
   - An Update hits that same logout warning (showing an administrator command for that server's account) and then fails
     on a later step. Later I replace that machine and choose **Adopt**. Adopt clears the saved warning, but opening the
     failed Update's details still shows the administrator command meant for the old machine.

## Decision

1. **Re-running setup on a stopped SSH host does not search the host's command search path again — confident:** Leave
   Re-run setup as it is, checking only the recorded program location and the standard install destination (matching
   Update) without searching the server's command search path again. Remembering how the location was chosen and
   repeating the search was turned down because the realistic case — another computer's Farhelm setting up the same
   server — installs to the standard location that Re-run setup already checks, Farhelm has no standalone Linux server
   installer, and adding extra saved host history (which existing hosts would not have) is not warranted for a
   hand-placed stopped copy of Farhelm in a non-standard folder. Even if someone hits that sequence, the newer copy
   itself is not overwritten, and if that newer copy had previously run and upgraded the server's saved data, the older
   copy refuses to open it rather than corrupting it.
   - _Limits:_ A stopped newer copy of Farhelm placed by hand in a non-standard folder on the server can be missed
     during Re-run setup; if that newer copy had previously upgraded the server's saved data, the older copy installed
     by Re-run setup refuses to open it, leaving the host unreachable until Farhelm on this computer and then the server
     are updated. This is avoidable (by saving whether the user typed a custom location and repeating the search when
     they did not), and small because no supported Farhelm setup route puts a copy there and no data or work is lost.
2. **Three Mac manual-removal refusals tell users to delete the Terminal command link unconditionally — confident:** Fix
   all three remaining Mac lock-refusal messages in a small follow-up by adding a short qualifier (such as "only if it
   belongs to this Farhelm installation") so users keep their own wrapper script or another installation's link,
   matching ordinary Mac uninstall and the fourth manual-removal refusal. Leaving them as is was turned down because
   following Farhelm's own instructions should never destroy a file the user wrote, and the fix is a few words.
   Automatically checking ownership of the link before printing the refusal was turned down because the volume already
   refused file locks, the instructions include restarting the Mac before deleting files (so an earlier check cannot
   guarantee what will be there afterward), and the qualified wording is still needed as a fallback.
   - _Limits:_ Someone removing Farhelm by hand on a Mac volume without file locking still has to verify that the
     Terminal command link belongs to Farhelm before deleting it. This is avoidable in many cases (by inspecting the
     link automatically when readable), and small because it applies only to manual removal on lockless volumes and
     someone who wrote a custom wrapper knows they replaced the link.
3. **An opened host row can show the same warning advice twice while a follow-up setup or Update is running or has
   failed — confident:** Fix this in a small follow-up so an opened host row shows identical warning advice only once
   across running, failed, and completed runs whenever the matching saved warning is currently visible above it. Keep
   the affected step's warning marker (and optionally a short note pointing to the warning above), always show any
   changed warning text or actual failure explanation, and show the step's full warning text if the saved warning above
   is dismissed and hidden (while keeping completed runs' dismissed warnings tucked inside the collapsed details section
   as before). Leaving running and failed runs untouched was turned down because on a server that refuses keeping
   sessions running after logout, the repetition happens on every watched Update (causing a layout jump when it
   finishes) and persists on failed runs, even though the identical advice is already visible directly above in the same
   row.
   - _Limits:_ If you dismiss the saved warning while a running or failed run with the same warning is still displayed
     below it, the warning text disappears from the top and reappears under that step below. This is avoidable (by
     hiding it in both places), and small because hiding it everywhere would leave a warned step with no explanation,
     dismissing at that moment is uncommon, and the text still appears only once.
4. **Anything else needed after these host setup, update, logout-warning, and uninstall updates — confident:** Schedule
   one small follow-up for two remaining snags: (1) add a brief sentence beside the saved logout warning explaining that
   Farhelm does not recheck automatically, so choose **Dismiss** once you have fixed it (or wait for a later clean setup
   or Update); and (2) make **Adopt** also clear old-machine step warning advice from failed setup and Update runs while
   keeping the failure explanation intact (preserving any newer setup or Update run if one starts before Adopt
   finishes). Doing nothing was turned down because running the suggested administrator command is the most ordinary
   response to the warning (and leaving it unexplained looks like failure while keeping the host out of **Update all**),
   and Adopt already strips obsolete administrator commands from completed runs for the exact same reason it should
   strip them from failed ones.
   - _Limits:_ Users who fix the logout setting outside Farhelm still need one click on **Dismiss** (or a later clean
     run) to clear the saved warning (avoidable by rechecking the server's logout setting automatically on reconnect,
     and small once the warning explains it). Two previously accepted rough edges also remain: a logout warning on a
     container host does not survive restarting Farhelm if the first check after restart cannot read the setting, and a
     successful uninstall can briefly flash "Uninstall status unknown" before the host list refreshes and clears it
     (both avoidable and small).

## Why

1. **Keeping Re-run setup aligned with Update (Q1):** Farhelm's own SSH setup always installs to
   `~/.local/lib/farhelm/farhelm` and records that path, which `silent_downgrade_refusal` already checks during both
   `probe_owned` and `revalidate` in `crates/farhelm-helm/src/provisioning/service.rs`. Farhelm's standalone installer
   (`install.sh`) refuses Linux, and remote setup refuses a Mac with the desktop app installed. That means the realistic
   downgrade scenario — another Farhelm setting up the same server — is already covered. Avoiding the remaining
   hand-placed stopped-binary edge case would require a new persisted flag and migration in `helm.db` (plus an "unknown"
   fallback for existing hosts and config-transfer handling) to remember whether `remote_farhelm` came from user input
   or `PATH` discovery, diverging from Update for negligible benefit. Even if hit, the newer binary is untouched and an
   older supervisor refuses to open a newer database schema.
2. **Qualifying the three Mac lock-refusal messages (Q2):** Ordinary Mac uninstall already checks whether
   `~/.local/bin/farhelm` belongs to Farhelm before removing it, and the fourth Mac manual-removal refusal
   (`check_upgrade_floor` in `crates/farhelm-supervisor/src/installation/install.rs`, line 625) already says "only if
   they belong to this installation." Adding the same brief qualifier to the three remaining lock-refusal strings
   (`unsupported_refusal` in `crates/farhelm-supervisor/src/installation/install.rs`, `unsupported_refusal` in
   `crates/farhelm/src/uninstall/locks.rs`, and `cannot_lock` in `crates/farhelm/src/uninstall.rs`) is a few words and
   honors the maintainer's ruling in `product-council/decisions/2026-12-24-messages-tell-the-truth.md` that instructions
   must stay accurate without risking a user's custom wrapper script. Inspecting `~/.local/bin/farhelm` ownership first
   (Option C) adds unlocked filesystem checks across two crates on a volume that already refused locks, cannot guarantee
   the symlink's state after the required Mac restart, and still needs the qualified wording as a fallback.
3. **Deduplicating identical step warnings on running and failed runs (Q3):** On a Linux server that refuses lingering,
   the `EnableLinger` step runs before the supervisor restarts on every Update, so the duplicate paragraph is routine
   during watched Updates (and jumps the row when the run finishes) and stays visible on failed Updates until another
   run replaces it. In `crates/gui/farhelm-gui/src/hosts/progress.rs`, `run_section` currently gates deduplication on
   `run.status == RunStatus::Completed` and receives saved warnings including dismissed ones (`hosts.rs`, lines
   1115–1140). Passing only currently visible saved warnings when suppressing exact matches on running and failed runs
   (while preserving `R-ADE27` so completed runs keep dismissed warnings under Details) is a tiny UI-only display change
   that keeps the recorded run, separate progress cards, failure explanations, and differing warnings intact.
4. **Two small follow-ups found in review (Q4):**
   - Adding a one-line Dismiss hint in the saved-warning UI (`warning_block`, rather than mutating stored warning text,
     so already-dismissed warnings do not re-trigger) directly fixes an everyday dead end for anyone who runs the
     administrator command Farhelm just gave them, without reopening the accepted plan decision not to auto-recheck
     lingering.
   - In `crates/farhelm-helm/src/provisioning/service.rs` (lines 3470–3503), `clear_on_adopt` strips
     `StepStatus::Degraded` messages only when
     `run.status == RunStatus::Completed && matches!(run.operation, Some(Add | Update))`. Because `EnableLinger` runs
     before restarting or attaching to the supervisor, a later failure leaves the previous machine's administrator
     command inside the failed run's step list even after Adopt. Extending `clear_on_adopt` to `Failed` Add/Update runs
     — while preserving `run.message` (the failure cause) and keeping the existing guard against clearing a newer run
     started during Adopt — closes the same gap in a few lines.

## Where the members differed

- **Q1 (Re-run setup `PATH` search):** Round 1 split 2–1 — Members A and C chose Option A (confident), while Member B
  chose Option B (confident), arguing that manually installing Farhelm is a reasonable response after a failed setup. In
  round 2, Member B moved to Option A (confident) after verifying that the standalone installer refuses Linux and remote
  setup refuses Macs with the desktop app, leaving only an unrealistic hand-placed stopped binary outside Farhelm's
  standard path. The best argument against leaving it as is is that someone who does install a newer Farhelm manually in
  a different `PATH` directory after a failed Add can have Re-run setup miss it and install an older build at the
  recorded path.
- **Q2 (Mac lock-refusal qualifier):** All three members agreed unanimously and confidently on Option B in round 1 with
  no debate needed. The best argument against Option B is that Option C (automatically checking ownership of
  `~/.local/bin/farhelm` when readable) would spare some users from inspecting the symlink themselves, though it cannot
  account for changes across the required restart and still needs Option B's qualified wording as a fallback.
- **Q3 (Duplicate warning text on running and failed runs):** Round 1 split 2–1 — Members A and B chose Option B
  (confident), while Member C chose Option A (confident), arguing that running and failed step lists belong to a newer
  run than the saved warning above and should stay self-contained so dismissing the older warning does not make text
  reappear below. In round 2, Member C moved to Option B (confident), persuaded that the duplication happens on every
  watched Update (with a visible layout jump) and persists on failed runs while the identical text is right above;
  Member A added the Dismiss reappearance behavior as a small limit, and Member B suggested adding a brief inline
  reference (such as "Same warning as above") next to the step's warning marker. The best argument against Option B is
  that it couples a failed run's step display to the visibility of an earlier run's saved warning.
- **Q4 (Anything else needed):** Round 1 was a three-way split — Member A chose Option B (unsure) for adding a Dismiss
  hint beside the saved logout warning, Member B chose Option B (confident) after finding the `clear_on_adopt` omission
  on failed runs, and Member C chose Option A (confident). After the chair verified `clear_on_adopt` in
  `crates/farhelm-helm/src/provisioning/service.rs` (lines 3470–3503), all three converged on Option B (confident) in
  round 2 to schedule both small fixes together. The best argument against scheduling them is that the maintainer
  already accepted during planning that fixing lingering outside Farhelm requires clicking Dismiss, and hitting the
  failed-run Adopt gap requires a narrow combination of lingering refusal, a later step failure, and replacing and
  adopting the machine.

## Members' answers

### Q1: A, first answer

#### As the user

I add a server and setup fails. Before retrying, I install a newer Farhelm there by hand, in some other folder, and
never start it. I can't picture doing that. Farhelm on a server normally arrives because a Farhelm app put it there, and
that always lands in the same place, which Re-run setup does check.

#### Decision

Leave it. Re-run setup keeps refusing when a newer Farhelm is in the place Farhelm uses, and doesn't go looking for
copies elsewhere.

#### Why

The realistic route is another computer's Farhelm setting up the same server while mine is waiting. It's covered. Setup
always installs to `~/.local/lib/farhelm/farhelm` and records that path, even if I typed another path when adding the
host. A Mac with the desktop app refuses remote setup entirely, and the installer refuses Linux. That leaves only a
hand-placed, stopped, newer copy.

If it did happen, the newer copy wouldn't be overwritten. The older one could refuse the newer data and leave the host
unreachable. Updating Farhelm on this computer and then the host would normally fix that.

Remembering how a path was chosen adds saved state for a case I can't make realistic.

#### What the user would still run into

A newer copy placed by hand elsewhere can be missed. Nothing fundamental requires this. Removing it would take one more
saved fact per host and an extra search. A typical user won't meet it, because Farhelm's own setup never puts a copy
there, and no work is lost.

#### Doubts

I read the code but didn't try the recovery after a missed copy.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

Setup of my server fails. I look at the error, fix it and press Re-run setup. To be affected, I'd have to put a newer
Farhelm on the server by hand instead, in a folder of my own choosing, and leave it stopped. Farhelm gives me no
instructions for doing that, so I still can't picture it as something ordinary.

#### Decision

Leave it. Re-run setup keeps checking the place where Farhelm installs itself, as Update does, and doesn't search for
copies elsewhere.

#### Why

A newer Farhelm normally reaches a server because another computer's Farhelm set it up, and that lands exactly where
Re-run looks. The Farhelm installer refuses Linux, and a Mac with the desktop app refuses remote setup.

If it did happen, the newer copy would stay untouched and no work would be lost. The host might be unreachable until I
update Farhelm on this computer and then the host.

Remembering how the path was chosen means a new saved fact per host, with an upgrade step and an "unknown" case for
older entries.

#### What the user would still run into

A stopped newer copy placed by hand elsewhere is missed. Nothing fundamental requires this. Removing it would take that
extra saved fact and a second search. A typical user won't meet it, because no supported route puts a copy there.

#### Doubts

I didn't test recovery after a missed copy.

#### What changed

Nothing. B's best point is that installing by hand is a reasonable response to a failed setup. It would be if Farhelm
offered a way to do it on a Linux server, but it doesn't.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

Adding my server failed, so I installed Farhelm there myself and clicked Re-run setup. I'd expect Farhelm to notice what
I installed. If my desktop version is too old, tell me to update it before changing anything on the server.

I'd also expect Farhelm to respect a particular program location I supplied.

#### Decision

Remember whether I let Farhelm find the program. When I did, repeat that search before installing during Re-run setup,
while still checking the installation destination.

#### Why

Installing Farhelm manually is a reasonable response to failed setup. The first attempt can record the planned
installation destination even when it found no program. That makes the second attempt less thorough precisely when I
might have fixed something myself.

The newer executable elsewhere would survive, but the older service Farhelm installs could refuse to open the newer
database. The maintainer already agreed that leaving a host unreachable this way warrants prevention.

Remembering the original choice costs some additional stored information. It preserves the distinction between automatic
discovery and an explicit instruction, without changing where Farhelm installs or running an unexpected program for
someone who supplied a path. Repeat the check at confirmation too.

#### What the user would still run into

Older entries whose original choice is unknown should keep their current behavior. An unfinished setup dating from
before the change could therefore still miss a newer copy installed elsewhere. Removing that limitation would require
asking about the original choice. Few users should encounter that combination during the transition.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

Setup fails on my server. I'd normally fix whatever Farhelm complained about and click Re-run setup. If another computer
had meanwhile installed a newer Farhelm there, I'd expect my older computer to leave it alone.

I can imagine installing Farhelm manually to troubleshoot, but putting a newer copy somewhere else and leaving it
stopped would be unusual.

#### Decision

Keep Re-run setup aligned with Update. Check the recorded program and intended installation destination without
searching for other copies again.

#### Why

Farhelm's own remote setup installs in the location already checked. The standalone installer currently refuses Linux,
and remote setup refuses a Mac with the desktop app installed.

That substantially narrows the circumstances in which another installation would escape detection. Even then, the
separate newer executable survives. If it previously upgraded the database, the older supervisor refuses to open it,
protecting the data.

Remembering how the path was chosen would prevent this particular failure, but would introduce another distinction
between installations for little practical benefit.

#### What the user would still run into

A manually placed newer copy elsewhere can go unnoticed, potentially leaving the host unreachable until Farhelm is
updated. Remembering the original discovery choice and repeating the search would prevent that. The combination of
circumstances is unusual, and the newer executable and data survive.

#### Doubts

None.

#### What changed

A identified the weakness in my original example. I treated manually installing a newer version as an ordinary recovery
route. Checking the installer and remote setup restrictions changed my assessment of how often that could actually
happen. The existing checks cover the ordinary installation routes.

Option: A Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I add an SSH host without entering a custom program path, and setup fails partway through. Later, I manually install a
newer Farhelm on that server in some other folder on `PATH`—not where Farhelm installs itself—leave that newer copy
stopped, and then click Re-run setup from my older Farhelm. Farhelm checks its recorded path and installs the older
build there instead of noticing the newer copy elsewhere on `PATH`. That requires three unusual events together; in
ordinary use, someone fixing a failed setup either fixes the error and clicks Re-run setup, or updates Farhelm on their
Mac.

#### Decision

Leave Re-run setup as it is: check the recorded path and planned install destination, matching Update, without searching
`PATH` again.

#### Why

The realistic exposure is vanishingly small. It requires a failed initial Add after host registration, a manual install
of a _newer_ Farhelm into a _different_ `PATH` folder while leaving it stopped, and a Re-run setup from an _older_
Farhelm. Even then, if the newer build had upgraded the host's database schema, the older supervisor refuses to open it
rather than corrupting data. Fixing this (`Option B`) would require a new persisted flag in `helm.db` (plus migration
and config-transfer handling) just to remember whether `remote_farhelm` came from user input or initial Add, and would
make Re-run setup diverge from Update's established behavior.

#### What the user would still run into

If someone hits that exact three-step sequence, Re-run setup can install an older build alongside the stopped newer one
elsewhere on `PATH`. This is avoidable by recording whether the path was user-supplied, but a typical user will not
encounter it.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I add a server without entering a custom program path and setup fails. For this gap to bite me, I would then have to
place a newer Farhelm binary on that server by hand in some _other_ folder—not where Farhelm installs itself—leave it
stopped, and click Re-run setup from my older Farhelm. In practice, Farhelm puts its server program in one standard
location, which Re-run setup already checks.

#### Decision

Leave Re-run setup as it is: check the recorded path and planned install destination, matching Update, without searching
`PATH` again.

#### Why

Remote Linux servers have no standalone installer (`install.sh` refuses Linux), and Farhelm's own SSH setup always
installs to `~/.local/lib/farhelm/farhelm`, which Re-run setup already checks. So the realistic case—another Farhelm
updating or setting up the same host—is already covered. Only a hand-placed, stopped, newer binary in a non-standard
`PATH` directory escapes, and even then no user data is corrupted because an older supervisor refuses to open a newer
database schema. Adding a new persisted column and migration in `helm.db` to remember whether `remote_farhelm` was
user-supplied (which still wouldn't cover pre-existing entries, as Member B noted) adds permanent state complexity for
an unrealistic edge case and diverges from Update.

#### What the user would still run into

A manually placed, stopped newer binary in a non-standard `PATH` directory can be missed during Re-run setup. This is
avoidable by persisting whether the path was user-supplied, but a typical user won't encounter it.

#### Doubts

None.

#### What changed

Nothing changed. Member B's strongest point—that installing Farhelm manually is a reasonable recovery after failed
setup—doesn't hold up for remote Linux hosts because there is no standalone Linux installer; Farhelm's own setup always
uses the standard path that Re-run setup already checks.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

Uninstall refuses on my Mac and gives me steps to remove Farhelm by hand. I'm already annoyed, so I copy them exactly.
If I had replaced the Terminal command with my own script, I've just deleted my script because Farhelm told me to. I'd
want the message to say "only if it's Farhelm's".

#### Decision

Add a short condition to all three messages: delete `~/.local/bin/farhelm` only if it is Farhelm's own link, and keep it
if you put your own file there.

#### Why

This is rare, since it needs a disk without file locking and a custom script. But the harm is losing something the user
made, on Farhelm's instruction, and the fix is a few words.

Farhelm already behaves this way everywhere else. Ordinary uninstall keeps such a file, the "too old to update" message
has the condition, and the written uninstall guide says to keep wrappers. These three messages are the exception.
Sharing one sentence between them would keep them from drifting apart again.

Checking the file first (C) adds a check that can itself fail, and the conditional wording would still be needed as a
fallback. Someone who wrote a wrapper knows they did.

#### What the user would still run into

They have to decide for themselves whether the file is Farhelm's. Nothing fundamental requires that, and C would remove
it in most cases. A typical user has never touched the file, and one who has will recognize it.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I replaced the Terminal command with a script that starts Farhelm with my own settings. Months later, uninstall fails
and gives me instructions for removing it by hand. I'd probably follow them, especially after restarting my Mac. I
wouldn't expect those instructions to delete something I wrote.

#### Decision

Correct all three messages. Tell me to remove `~/.local/bin/farhelm` only if it is a symbolic link to the copy of
Farhelm I'm removing. Leave a script or another installation's link alone.

#### Why

The normal uninstaller already makes precisely this distinction. Manual removal should preserve the same boundary.

Even someone who remembers writing a wrapper could reasonably think Farhelm inspected the file before naming it. Losing
that script is significant, and the correction is a sentence.

Checking the file automatically would spare some users the inspection. But these messages appear when Farhelm cannot
obtain the locks it needs, and the instructions include a restart before deletion. A check made before that restart
cannot establish what will be there afterwards. The qualification remains useful in every case.

#### What the user would still run into

Someone removing Farhelm manually may have to check where the link points. Farhelm could inspect it when possible and
tailor the message, although the user would still need to account for subsequent changes. This is a small inconvenience
confined to manual removal on volumes without file locking.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I'm on a Mac whose home or Applications volume doesn't support file locking. Farhelm refuses to update or uninstall
automatically and gives me step-by-step manual removal instructions, telling me to delete `~/Applications/Farhelm.app`
and `~/.local/bin/farhelm`. If I replaced `~/.local/bin/farhelm` with my own wrapper script—or placed another tool
there—and follow Farhelm's instructions literally, I delete my own script.

#### Decision

Add a short qualifier ("only if it belongs to Farhelm") to the three remaining Mac lock-refusal messages so all four Mac
manual-removal refusals warn users not to delete a custom file at `~/.local/bin/farhelm`.

#### Why

Following Farhelm's own error instructions should never destroy a file the user wrote, and the maintainer already ruled
in `2026-12-24-messages-tell-the-truth.md` that inaccurate guidance should be fixed with the smallest truthful
correction. The fourth Mac manual-removal refusal (`check_upgrade_floor` in `install.rs`) already uses this exact
phrasing ("only if they belong to this installation") without an extra filesystem check. Option B is a tiny,
zero-complexity edit to three string literals (`install.rs`, `uninstall/locks.rs`, and `uninstall.rs`) and their tests.
Option C—inspecting `~/.local/bin/farhelm` ownership before printing the refusal—adds unlocked filesystem reads and
fallback logic across two crates on a volume that already refused locks, while still needing Option B's qualified
wording whenever inspection fails.

#### What the user would still run into

On a lockless Mac volume, a user who isn't sure whether `~/.local/bin/farhelm` is Farhelm's symlink still has to check
before deleting it. Checking ownership automatically when readable (Option C) could avoid that prompt, but the scenario
is rare and the qualifier makes checking trivial.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

My server doesn't let sessions outlive logout, so its row carries a warning with a command for an administrator. I press
Update and watch. Partway through, the same long paragraph appears a second time below. When the update finishes, the
second copy vanishes and the row jumps. If the update fails, both stay, and I have to read them twice to see that
they're identical and neither is the reason for the failure.

I'd find it untidy, not harmful.

#### Decision

Show the paragraph once. While the saved warning is visible above, a running or failed run's step still shows that it
ended with a warning, but doesn't repeat the identical text. If the saved warning is dismissed and hidden, the step
keeps its text.

#### Why

The maintainer's original request was to stop repeating this paragraph inside an opened row, and the written rule says
the open row shows each warning once. Today that holds only for completed runs.

On such a server this can come up at every update I watch, because the step runs before Farhelm restarts there. The fix
is one more condition on a comparison that already exists, plus a test. A failed step's own reason is different text and
always stays.

The argument for A is that a failed run's steps should be complete on their own. The text is still right above, in the
same row.

#### What the user would still run into

None.

#### Doubts

It's cosmetic. It should be a tiny change bundled with other work, not a plan of its own.

Option: B Confidence: confident Limits: none

### Q3: A, final answer

#### As the user

My update failed and I open the host to see why. The same long paragraph about logout appears twice, and neither copy is
the reason. I have to compare them to be sure I'm not looking at two problems.

#### Decision

Show the paragraph once. While the saved warning is visible above, the step keeps its warning marker but not the
identical text. When the saved warning isn't visible, the step shows its text.

#### Why

The original request was to stop repeating this paragraph inside an opened row, and the written rule says each warning
is shown once there. A failed run stays until another run replaces it or Farhelm restarts, so this isn't always brief.

It takes one more condition on a comparison that already exists. The failure's own reason, and any warning with
different text, always stays.

#### What the user would still run into

If I press Dismiss while the failed run is still shown, the paragraph disappears above and appears under its step.
Nothing fundamental requires that. Hiding it in both places would remove it, but would leave a warning marker with no
explanation. A typical user would rarely press Dismiss at that moment, and would still see the text only once.

#### Doubts

It's cosmetic, and only worth doing as a tiny change alongside other work.

#### What changed

My decision is the same, but C is right that the text can reappear after Dismiss, so I now list that as a limit. C's
other point is that the saved warning belongs to an earlier run. That matters little to me as a reader, because the
advice and the command are the same and the marker shows that this run met the problem too.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I open a failed Update to see what went wrong. The same paragraph about sessions ending at logout appears twice,
complete with the administrator's command. I'd wonder whether there are two problems, and the repetition makes the
actual failure harder to find.

I'd still want to know that this attempt encountered the warning again.

#### Decision

Show identical advice once in an open host row. Keep the warning marker on the affected step, and show its full advice
there whenever the saved copy isn't visible.

#### Why

The original request explicitly asked to stop repeating warning paragraphs. A failed run can remain visible until
another run replaces it, so this isn't always a momentary distraction.

The interface already knows which warnings it is displaying and which step produced each message. It can suppress an
exact repetition in that particular view without changing the recorded run or the separate progress card.

Keep the failure explanation and any changed administrator command. If I dismiss the saved warning while another run is
in progress, the current step must remain understandable. Merely removing the existing completed-run condition would get
that case wrong because the step list currently receives dismissed warnings too.

#### What the user would still run into

None. The step can retain its warning status and refer to the advice above. Opening the run somewhere without that
advice should still show the full text.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q3: B, final answer

#### As the user

I open a failed Update and see the same administrator command twice. I have to read both paragraphs to establish that
they're identical and that neither explains why the Update failed.

I still want to know whether the latest attempt encountered that warning again.

#### Decision

Show identical advice once. Keep the current step's warning marker and briefly refer to the warning above. Show the full
step explanation whenever the matching saved advice isn't visible.

#### Why

The original request explicitly covered repeated warning paragraphs inside an open row. A failed Update can leave both
copies visible indefinitely.

C correctly distinguishes the earlier saved warning from the current run's result. The step's warning marker and a short
reference such as “Same warning as above” preserve that distinction without making me compare two paragraphs.

This should remain a display choice. The recorded step retains its full explanation, as does a progress card shown
separately. Only exact matches qualify, and the actual failure explanation always stays.

#### What the user would still run into

None. Dismissing the earlier warning leaves the current run's own explanation available. The warning still belongs to
that run.

#### Doubts

None.

#### What changed

C persuaded me that a warning marker alone could leave the relationship between the two runs unclear. I'd add the short
reference. Restoring the full explanation when the earlier warning disappears is appropriate because the user dismissed
the saved reminder, while the current attempt still encountered the problem.

Option: B Confidence: confident Limits: none

### Q3: C, first answer

#### As the user

I have a Linux host with a saved setup warning about sessions ending at logout. I open the host's row and click Update.
While Update is running—or if it fails on a later step after hitting the same logout warning—I see the warning in the
saved-warning block at the top of the row and again under the warned step in Update's step list. While running, that
overlap lasts only a few seconds until Update finishes; if Update fails, seeing why that specific step has a warning
marker keeps the failed run's step list understandable on its own.

#### Decision

Leave running and failed runs showing their own step warnings in full, even when an earlier saved warning with the same
text is visible above them.

#### Why

For a completed run, the saved warning at the top _is_ that run's warning, so suppressing identical step text avoids
repeating one run's output twice. For a running or failed run, however, the saved block at the top belongs to an
_earlier_ run (for example, "Set up with a warning" while you inspect "Update provisioning Failed"), and a failed run
never overwrites it. Suppressing the step text there (Option B) would leave a warned step in a failed run with a warning
marker and no explanation, and clicking Dismiss on the older saved warning would unexpectedly make text pop back into
the failed run's step list below. Keeping running and failed step lists self-contained is both clearer and avoids
fragile coupling between saved-warning visibility and live step rendering.

#### What the user would still run into

While a follow-up setup or Update is in progress or has failed on a later step, the same warning paragraph can appear
twice in the open host row. This is avoidable by suppressing matching step text whenever the saved warning is visible,
but it is brief while running and helpful context when a run fails.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

My Linux server refuses to keep sessions running after logout, so its row shows a saved warning with an administrator
command. Every time I click Update and watch it run, that exact same paragraph pops in a second time partway through,
then vanishes when Update finishes so the row jumps. If Update fails on a later step, both identical paragraphs stay
stacked in the same row, making the actual failure harder to spot.

#### Decision

Show identical warning advice only once in an open host row across running, failed, and completed runs. Keep the warning
marker on the affected step, and show the step's text there whenever the saved warning above is dismissed and hidden.

#### Why

On a server that refuses lingering, the linger step runs before the supervisor restarts on every Update, so this
repetition happens routinely—not just rarely—and on a failed Update it stays until another run replaces it. The fix is
tiny: pass only the _currently visible_ saved warnings to `run_section` when suppressing identical step text on running
and failed runs (while preserving `R-ADE27`'s rule that a completed run keeps dismissed warnings under Details only).
The warning text remains right above in the same row, changed warnings still appear, and dismissing the saved warning
during a running or failed run leaves the step's text visible so nothing is lost.

#### What the user would still run into

None.

#### Doubts

None.

#### What changed

Changed from Option A to Option B. Member A's observation that this happens on every watched Update (with a jarring
layout jump at completion) and Member B's point that a failed run persists while keeping the warning marker intact
outweighed my Round 1 concern about step-list self-containment, since the identical text is right above in the same row
and reappears if the saved warning is dismissed.

Option: B Confidence: confident Limits: none

### Q4: A, first answer

#### As the user

Setup warns that my sessions may end at logout and gives me a command for an administrator. It's my server, so I run it,
and it works. The warning stays, and so does the mark on the host. I'd assume the command had failed and run it again.
Nothing tells me that Farhelm won't notice and that I should press Dismiss.

#### Decision

Add one sentence to the saved warning: Farhelm doesn't recheck this by itself, so choose Dismiss once it's fixed.
Nothing else in these changes needs action.

#### Why

Following Farhelm's own advice is the most ordinary thing to do here, and the result looks like failure. The warning
also keeps the host out of **Update all** in the attention list until it clears.

The plan accepted that Farhelm doesn't notice the fix, and the draft release note says so. I'm not reopening that. But
the app doesn't say it where I'd be looking. The warning shows only the advice and a Dismiss button, whose hover text
says it hides the warning.

The rest looks sound. The remaining gaps in the website's pages belong to the next docs refresh.

#### What the user would still run into

They still have to press Dismiss after fixing the cause. Nothing fundamental requires that. Removing it would take a
recheck of the setting when the host connects. With the sentence in place it's one press, and only on servers that
refused the setting.

#### Doubts

The maintainer approved a plan that included this gap, so leaving it is also reasonable. I read the main code paths, not
every line of the six changes.

Option: B Confidence: unsure Limits: small

### Q4: A, final answer

#### As the user

Farhelm warns that my sessions may end at logout and gives me a command. I run it, and it works, but the warning stays.
I'd think the command had failed and run it again.

Much more rarely, an update fails after showing that command, I replace the machine and choose Adopt. The failed update
still shows me a command meant for the old machine.

#### Decision

Do both in one small change. The saved warning says that Farhelm doesn't recheck this by itself, so choose Dismiss once
it's fixed. Adopt also removes the old machine's advice from a failed setup or update, and keeps the reason for the
failure.

#### Why

The first is what happens to anyone who follows Farhelm's own advice. It needs one sentence. It doesn't reopen the
accepted gap that Farhelm doesn't notice the fix. It only tells the user about it.

The second is real. Adopt clears this advice from completed runs only, although the reason for clearing it is the same
for failed ones. I wouldn't schedule it alone, because it needs a refused setting, a later failure and a replaced
machine, and the command would do little harm. But it's a very small extension of cleanup that already exists.

#### What the user would still run into

They still have to press Dismiss after fixing the cause. Nothing fundamental requires that, and rechecking the setting
at each connection would remove it. It's one press, and only on servers that refused the setting.

#### Doubts

The maintainer approved a plan that included the first gap, and may think the Dismiss button is enough.

#### What changed

I added B's item after confirming it in the code. I'm also more certain of mine. C's answer is that Dismiss is one
click, which is true, but it doesn't help someone who believes the command failed.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

An Update warns that sessions might end at logout, then fails while restarting the service. Later I replace that machine
and choose Adopt. When I open its details, I can still see an administrator command naming the previous machine's
account.

I'd expect Adopt to retire instructions for the old machine. I'd want to keep the explanation of why the Update failed.

#### Decision

After Adopt, retire the previous installation's administrator advice from failed setup and Update attempts too. Preserve
the failure history and identify it as belonging to the previous installation.

#### Why

The implementation already handles this for completed runs. The same reasoning applies to failed ones.

On Linux, enabling lingering happens before the final connection and, during Update, before restarting the supervisor.
The warning can therefore be present when a subsequent step fails. Adoption clears the saved warning, but
`clear_on_adopt` removes warning messages from completed setup and Update runs only. The failed run's steps remain
readable.

This matters because the advice includes a command an administrator could act on. The replacement machine might even
have a different person using that account name.

Keep the existing protection against clearing a newer run that started during adoption. Include this distinction in the
next Manage hosts documentation refresh alongside the new warning lifetimes.

#### What the user would still run into

Farhelm cannot tell me whether the replacement machine needs the same remedy until it checks that machine. The old
machine's failure history remains useful in the meantime.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: B, final answer

#### As the user

I run the suggested administrator command and the warning stays. I'd wonder whether the command worked, especially if
the host also disappears from the attention list's Update all action.

Separately, I replace a server after an Update failed. Having chosen Adopt, I wouldn't expect its details to suggest
running a command for the previous server's account.

#### Decision

Schedule both corrections. Explain that a saved logout warning can remain after the cause is fixed and that I can
dismiss it. On Adopt, retire the previous machine's administrator advice from failed setup and Update attempts too.

#### Why

The first correction helps someone following Farhelm's own instructions. A sentence beside the warning would suffice,
such as “If you've already fixed this, choose Dismiss. This reminder stays until you dismiss it or a later setup or
update clears it.”

The second correction addresses misleading instructions about a different machine. Enabling lingering precedes
restarting or attaching to the supervisor, so a later failure can leave an administrator command in the failed run.
Adoption currently removes that advice from completed runs only.

Retain the failed step's actual diagnostic and protect any newer run that started during adoption.

#### What the user would still run into

Someone who fixes lingering independently may still need one Dismiss click. Automatic clearing would require identifying
the warning's cause and confirming the setting for the same account. The explained extra click is a small inconvenience.

#### Doubts

None.

#### What changed

A identified a convincing ordinary situation I overlooked. Accepting that Farhelm doesn't automatically clear the
reminder leaves room to explain its behavior. That inexpensive explanation belongs alongside the correction for obsolete
administrator commands.

Option: B Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

After these changes, setup and Update warnings stay visible across restarts until fixed, adopted, or dismissed; failed
and uncertain uninstalls surface outside Hosts; Adopt clears a failed uninstall's update pause; manual Update and Setup
refresh Adopt and Take over offers right away; stopped-host setup refuses downgrades; container logout warnings survive
unreadable checks and bind **Keep sessions running** to the shown machine and account; and Mac manual-removal refusals
include the restart step. Everything works coherently together without leaving any dead end.

#### Decision

Nothing else needs to happen beyond Q1–Q3.

#### Why

Reviewing all six landed commits (`cc7987978`, `ca60f013b`, `b9979d92e`, `99390b724`, `184571053`, `bbf7aa772`) and
their interaction with `credential-delivery-follow-ups` turns up no correctness bugs, security gaps, or missing user
actions. The remaining rough edges noted in the plan and report—docs refresh notes, the brief transient flash during
host-deletion teardown, container logout warnings not surviving a restart into an unreadable first check, and fixing
lingering outside setup not auto-clearing a saved setup warning—were consciously weighed and fit the product's rules
cleanly.

#### What the user would still run into

- Fixing lingering directly (by running the admin command or clicking **Keep sessions running** on a container host)
  does not automatically clear a saved Setup/Update warning in Hosts, so the user still clicks **Dismiss** once (or
  waits for the next clean Update). Avoidable by tagging warning kinds, but small since **Dismiss** is one click and
  non-container hosts need it anyway.
- A confirmed container logout warning doesn't survive a restart if the first check after restart is unreadable, and a
  successful uninstall can briefly flash "Uninstall status unknown" before the next host-list update clears it. Both are
  avoidable and small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

Two real snags remain. First, setup tells me an administrator can run a command so sessions survive logout; I run it on
my server, it succeeds, and the warning—plus the mark keeping that host out of **Update all**—stays with nothing telling
me Farhelm won't recheck automatically and I should press **Dismiss**. Second, if an Update warns with that
administrator command and then fails on a later step, and I later replace the machine and choose **Adopt**, the failed
run's details still display the old machine's administrator command.

#### Decision

Schedule a small follow-up for both: (1) add a brief line beside the saved warning's **Dismiss** button noting that
Farhelm doesn't recheck automatically, so choose **Dismiss** once fixed; and (2) make **Adopt** also clear degraded step
warnings from failed setup and Update runs while keeping the failure reason intact.

#### Why

Both are tiny, clear wins with real user impact. Running the administrator command Farhelm just gave is the most
ordinary follow-through; without a one-line hint in `warning_block` (putting it in the UI avoids changing stored warning
text or re-triggering already-dismissed warnings), the lingering mark looks like the command failed and quietly keeps
the host out of **Update all**. On the second item, `clear_on_adopt` in `service.rs` already strips
`StepStatus::Degraded` messages from `Completed` runs specifically to avoid showing the old machine's account command
after Adopt, but checks `run.status == RunStatus::Completed`, missing `Failed` runs where `EnableLinger` degraded before
a later step failed. Extending it to `Failed` runs (without clearing `run.message`, which holds the failure cause)
closes the exact same gap in a few lines.

#### What the user would still run into

- Users still have to press **Dismiss** after fixing lingering outside Farhelm (avoidable by adding a live recheck on
  reconnect, but small once the UI tells them).
- Confirmed container logout warnings still don't survive a restart into an unreadable first check, and a successful
  uninstall can briefly flash "Uninstall status unknown" before the next host-list update clears it (both avoidable and
  small).

#### Doubts

None.

#### What changed

Changed from Option A to Option B. Member A identified a genuine, everyday UX dead end when following Farhelm's own
linger advice, and Member B caught a verified oversight in `clear_on_adopt` that leaves the replaced machine's admin
command visible in failed runs.

Option: B Confidence: confident Limits: small
