# Follow-ups after keeping ready checkouts from blocking session launches

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of checkout-spares-never-block
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

To speed up launching sessions from GitHub repositories, Farhelm keeps two hidden cached copies of a repository on each
host:

- a **ready checkout** (called a "cached clone" in the **Keep a checkout ready for faster launches** setting), which is
  a full pre-cloned checkout waiting in a hidden folder for the next session; and
- a **shared repository cache**, a second hidden copy of the repository's Git history that even ordinary clones reuse so
  they do not re-download everything from GitHub.

A set of fixes just landed so moved tags, Git signature rules, hook-changed files, missing checkout folders, old copies
that cannot be deleted, and repeated session-creation requests from agents stop breaking launches or dropping sessions,
and so the setting's help better matches when cached clones are discarded. Four follow-up questions came out of
reviewing what landed:

1. **Leftover declined ready checkouts on long-running hosts:** When Farhelm turns down a ready checkout during a launch
   and falls back to an ordinary clone (for example, because a repository's Git hooks modified a file that new commits
   also touch), Farhelm leaves that turned-down copy aside and prepares a fresh ready checkout for the next launch. Each
   declined full copy stays on disk until the host's Farhelm service restarts, so copies pile up one per fallback on
   servers that rarely restart. Should Farhelm leave cleanup at service startup, delete a declined ready checkout
   promptly after falling back, or bundle it into a broader cleanup follow-up?
2. **30-day cached-clone cleanup and the hidden shared repository cache:** The help for **Keep a checkout ready for
   faster launches** says that after turning the setting off, each repository's cached clone is discarded after the next
   checkout of that repository on that host, or after 30 days unused. In practice, Farhelm only runs the 30-day age
   cleanup when the host's Farhelm service starts, so unused ready checkouts and unused shared repository caches can
   linger for months on servers that rarely restart. Settings also never mentions the shared repository cache, and
   turning ready checkouts off does not clear either copy right away. Should Farhelm leave both as they are, change the
   help text to say cleanup waits for the next host-service start, or plan a follow-up to run the 30-day cleanup
   periodically while disclosing and managing both cached copies?
3. **Skipped cache maintenance when ready-checkout preparation fails:** After a checkout launch, Farhelm runs a
   background pass that both prepares the next ready checkout and compacts and cleans up the shared repository cache
   (Git's automatic maintenance, skipped during the launch itself to stay fast). When preparing the ready checkout
   fails—such as in a restricted Linux container that blocks a filesystem safety check Farhelm requires before deleting
   hidden folders, or when an unrecognized folder is sitting where Farhelm puts a repository's ready checkout—the
   background pass stops early and skips maintaining the shared repository cache too. Should Farhelm leave this as is,
   fix it directly so failed preparation is logged while cache maintenance still runs, or plan a larger decoupling
   follow-up?
4. **Anything else needed now that this has landed:** Beyond items 1 through 3, does anything else in what landed need a
   fix or follow-up?

## As the user

1. I work on a large GitHub repository on a server that stays up for months without restarting, starting several
   sessions a day. A Git hook in the repository touches a file that incoming commits also change, so Farhelm declines
   the ready checkout and falls back to an ordinary clone. Every session starts fine, just more slowly, and nothing
   tells me that each fallback leaves a full extra copy of the repository sitting in a hidden folder while a new ready
   checkout is prepared for next time. Weeks later the disk fills up and I have no idea why. I expect Farhelm to throw
   away a copy it decided not to use, without making my launch wait.
2. Disk space is getting tight on a server that runs for months. Settings tells me unused cached clones go away after 30
   days, so I trust that and look elsewhere—or I turn off **Keep a checkout ready for faster launches** expecting to
   free space. Months later, clones of repositories I stopped using are still on disk, turning the switch off frees
   nothing right away, and the shared repository cache for every repository is still being kept without Settings ever
   mentioning it or giving me a way to clear it.
3. I keep launching sessions in the same repository over months on a host where Farhelm cannot prepare ready checkouts.
   My launches still succeed through ordinary clones, and nothing in the app warns me anything is wrong. Meanwhile,
   because preparing a ready checkout fails first every time, Farhelm never runs background maintenance on the shared
   repository cache, letting it grow and slowing down ordinary clones. I expect Farhelm to keep maintaining its own
   cache even when its ready-checkout speedup is unavailable.
4. Two surprises remain. First, I work in a very large repository—tens or hundreds of thousands of files, where ready
   checkouts matter most—and launch another session before anyone pushes new commits to the repository's default branch.
   Even though the ready checkout is already at the latest commit on the default branch, Farhelm still scans the whole
   repository to check whether an update would overwrite hook-changed files, adding up to a couple of seconds to every
   launch and risking a ten-second timeout that throws away an already current copy for a full clone. Second, an agent
   can ask Farhelm to start a new titled session with an idempotency key so it can safely retry the request if something
   interrupts it. If the retry arrives with different details than the session currently has (such as a different
   folder, or a title that no longer matches), Farhelm refuses it—and if Farhelm has no record that the new session ever
   started running, it deletes the interrupted session so unstarted sessions do not pile up in the list. If the host
   restarts while creation is underway—or right after the session starts, before Farhelm saves that fact—and I see the
   interrupted session in my list and rename it so I remember what it was for, Farhelm compares the requesting agent's
   original title against the session's current title and refuses the retry _because_ I renamed it, then deletes the
   session I just renamed.

## Decision

1. **Declined ready checkouts — confident:** Fix this directly (or in a small standalone change) by deleting a declined
   ready checkout in the background right after the launch falls back to an ordinary clone, and doing the same when
   updating a ready checkout from GitHub fails before Farhelm hands the checkout over to the new session. The launch
   hands the declined copy to the background cleanup that already runs after each clone, so the launch itself does not
   wait. Leaving cleanup until service startup lets ordinary deletable copies pile up on long-running hosts, and tying
   this to item 2 would hold up a small fix.
   - _Limits:_
     - The ordinary fallback clone temporarily needs disk space alongside the declined copy until background deletion
       finishes (avoidable by waiting to delete before cloning, which would slow the launch; small).
     - A launch abruptly killed before it can hand off the declined copy, or failing partway through handing the
       checkout over to the session, still leaves that copy until the host's Farhelm service restarts (avoidable by
       checking periodically for abandoned copies during normal operation; small because it takes a crash or disk error,
       and item 2's periodic cleanup can collect abandoned copies too).
     - Copies the operating system refuses to delete—such as deeply nested or write-protected folders—still stay on disk
       (avoidable only with riskier forced removal; small, and already accepted as a known tradeoff).
2. **30-day cleanup and the hidden shared repository cache — confident:** Plan a follow-up to run the 30-day cleanup of
   unused ready checkouts and unused shared repository caches periodically on each host (roughly once a day) rather than
   only at service startup, disclose both cached copies in Settings, discard ready checkouts promptly when **Keep a
   checkout ready for faster launches** is turned off, and let the user clear a host's cached repositories from Settings
   (updating the help text in the meantime if the follow-up waits, and not letting immediate switch-off cleanup delay
   the daily sweep and accurate help if notifying hosts right when the switch is turned off turns out to be complex).
   Only rewriting the help text to say "when the host's service next starts" would describe an internal restart detail
   users cannot plan around, leave unused copies piling up for months, and keep the shared repository cache undisclosed.
   - _Limits:_
     - A daily check can leave an unused copy on disk for up to a day past 30 days, and a repository currently in use
       waits for a later pass (avoidable with tighter scheduling; small).
     - A host that is powered off or suspended cannot run its daily cleanup until it starts again, and a disconnected
       host cannot receive a switch-off or manual clear request until it reconnects (necessary).
     - Clearing a repository's cache makes the next clone of that repository slower while Farhelm rebuilds it
       (necessary).
3. **Cache maintenance after failed preparation — confident:** Fix this directly in a small change: whenever preparing
   or updating a ready checkout fails for any reason, log the failure and still run background maintenance on the shared
   repository cache. A failing speedup should not stall maintenance that the ordinary fallback path depends on, and no
   larger redesign is needed because Farhelm already has a cache-only maintenance pass for when ready checkouts are off
   or a ready checkout is already prepared.
   - _Limits:_
     - On a host where ready-checkout preparation keeps failing, launches stay slower and the cause only appears in the
       host service's log rather than in the app (avoidable by surfacing persistent background errors in the app; small
       because launches still succeed and few hosts hit this; skipping ready checkouts in a restricted Linux container
       that blocks Farhelm's filesystem safety check is necessary for safe deletion).
     - If cache maintenance itself fails, only the host service's log reports it (avoidable by warning in the app; small
       because a broken cache or full disk already surfaces during launches).
     - Another launch of the same repository can briefly wait for an active cache-maintenance pass, and an active
       repository's cache still grows naturally as its commit history grows (necessary under how Git shares the cache).
4. **Anything else — tentative:** Recommend two small follow-ups:
   - Skip the file-overwrite scan whenever the ready checkout is already at the latest commit on the default branch.
   - Protect an interrupted session that the user has renamed from being deleted when a requesting agent's retry is
     refused, while still refusing the mismatched retry. (A broader alternative would keep _any_ interrupted session on
     a refused retry—so even an unrenamed session that actually started running before a crash, before Farhelm could
     save that fact, is never deleted—which would revisit the earlier decision to remove unstarted interrupted sessions
     and therefore needs a product call.)

   Leave the rest of what landed unchanged.
   - _Limits:_
     - When new commits have arrived since the ready checkout was prepared, the overwrite check still scans the
       repository (up to ten seconds) and may run Git content filters configured in the repository (such as Git LFS) on
       changed files to compare them, falling back to an ordinary clone on timeout (necessary for Git to detect
       collisions before handing files to the session).
     - Under the narrower protection (keeping renamed sessions only), an unrenamed interrupted session that actually
       started running before a crash without Farhelm saving that fact can still be deleted if the requesting agent
       retries with different details (avoidable by keeping all interrupted sessions on a refused retry, at the cost of
       leaving unstarted interrupted sessions in the list until the user deletes them).
     - A renamed interrupted session that never started stays in the list until the user deletes it (necessary to avoid
       dropping a session the user edited).
     - Leaving the rest of what landed unchanged keeps two minor accepted caveats: when a ready checkout is updated from
       GitHub and then turned down, Git may prompt for credentials a second time during the fallback clone (avoidable
       only by holding onto credentials or skipping the update; small because ready checkouts are normally prepared only
       where Git needs no prompting), and the documentation page about starting a session stays slightly inaccurate in
       two places until the next docs refresh—saying unused copies are cleaned up after 30 days without excepting
       undeletable ones, and saying Git filters run at launch only for incoming updates when the overwrite check can run
       them too (avoidable by editing docs now; small because few users would notice).

## Why

1. Declined ready checkouts hold no user work and can accumulate without bound on repositories whose Git hooks collide
   with incoming commits (or when updating fails while GitHub is unreachable). Unlike the undeletable folders the
   maintainer accepted on 2026-12-24 (`R-RAE6N`, `R-MYDGV`), declined copies are ordinary deletable directories. In
   `crates/farhelm-supervisor/src/spare_take.rs`, the launch shim already holds the confined owner directory handle and
   knows the exact `claimed-*` copy it just declined; atomically renaming that copy into the existing private `trash-*`
   namespace takes microseconds, keeps recursive-delete authority out of the shim, leaves `R-2RM31` protecting copies
   still in use by concurrent launches, and lets the post-launch background cleanup (`discard_except`) delete it
   immediately without delaying launches or waiting on Q2.
2. Thirty days is a sound retention promise, and servers running for months without a supervisor restart are normal
   operation. Only rewriting `SPARE_HELP` in `crates/gui/farhelm-gui/src/settings/checkouts.rs` would expose an internal
   startup detail, push against the minimum-window wrap limit, and still leave the second hidden repository cache
   undisclosed. `repo_cache::sweep` (currently called only at startup in
   `crates/farhelm-supervisor/src/service/core.rs`) already uses nonblocking per-repository locks; running its age check
   periodically inside the serial `spare_builder` worker avoids racing with `spare.json` writes while protecting
   in-flight claims. Combining this with triaging `review_feedback_queue/hidden-repository-cache-never-disclosed.md`
   handles periodic cleanup, disclosing both copies, freeing spares on switch-off, and cache clearing together (without
   letting switch-off propagation block the daily sweep and help fix if it proves costly).
3. Visible checkout launches skip `git gc --auto` because the background pass is expected to perform it. When
   `spare_checkouts::prepare` fails in `crates/farhelm-supervisor/src/service/spare_builder.rs` (`clean_up_and_prepare`
   returning early before `run_guard`), or when a background update fails because GitHub requires interactive
   credentials, cache tidying never runs on actively used repositories—especially on Linux hosts blocking `openat2`.
   `BuildSpec` and `attempt()` in `spare_builder.rs` already support cache-only tidying (`target: None`), and PR 4
   (#6329) just applied the same log-and-continue pattern to `discard_except` right above `prepare`. Logging the
   preparation or build error and still running the cache-only pass is roughly a dozen lines plus a test and a short
   `R-MYDGV` update.
4. Both follow-ups are small and target concrete gaps inside what landed:
   - _Skipping the overwrite scan when already current:_ In `crates/farhelm-supervisor/src/spare_take.rs`,
     `take_with_rename` already runs `rev-parse --verify <tracking>^{commit}`, discards the commit hash, and
     unconditionally runs `merge-base --is-ancestor` and `read-tree -n -m -u HEAD <tracking>` even when `HEAD^{commit}`
     already equals `<tracking>` and `git merge --ff-only` would touch nothing. The plan measured `read-tree` at 0.5 to
     2.5 seconds on 60k–200k files (on a heavily loaded machine). Comparing the two commit hashes is roughly 10–15 lines
     and adds no state.
   - _Protecting user-renamed interrupted sessions:_ Verified in `crates/farhelm-supervisor/src/service/core.rs` and
     `store.rs`: when an agent requests a titled session, the host restarts before launch evidence is saved, and the
     user renames the interrupted row, `validate_retry` compares the agent's supplied title against the current row
     title and refuses the repeat, and `delete_untouched_retry` checks only launch evidence—so the user's own rename
     triggers the refusal and then gets deleted. The successful retry path already preserves user renames. Recording a
     durable user-rename flag in `set_session_title` and checking it in `delete_untouched_retry` protects an
     acknowledged user edit without reversing the 2026-12-24 maintainer ruling (`R-DS43B`) on unstarted sessions with no
     launch evidence. Member A's broader alternative—keeping any interrupted session on a refused repeat—avoids new
     rename-tracking state and also protects unrecorded launched sessions, at the cost of leaving unstarted rows until
     deleted and changing that ruling.
   - The remaining reported items (the queued docs note for the next docs refresh, the untested log line, and minor
     layout notes) need no separate follow-up; if Q1 lands before release, it updates PR 3's unreleased changelog entry.

## Where the members differed

- **Q1:** All three members agreed unanimously and confidently on Option B from round 1, converging on renaming a
  declined copy into the existing private trash namespace so post-launch background cleanup deletes it without delaying
  launches. A and C explicitly noted covering failed updates before files move as well; B also noted testing concurrent
  launches and a failed ordinary clone.
- **Q2:** All three members agreed unanimously and confidently on Option C from round 1. They differed only on secondary
  scope details: B and C included an explicit way to clear a host's repository caches (and B noted updating the help in
  the meantime), whereas A considered documenting the cache folder sufficient without a clear button and noted that
  switch-off cleanup should not delay the daily sweep and help update if it proves expensive.
- **Q3:** All three members agreed unanimously and confidently on Option B from round 1. A additionally noticed from the
  code that an interactive GitHub password prompt makes background ready-checkout updates fail before Git tidies the
  cache, and recommended covering build and update failures alongside `prepare` failures.
- **Q4:** In round 1, the members split three ways: A chose Option A (nothing else needed), while B and C both chose
  Option B for completely different items (B for protecting a user-renamed interrupted session on a refused repeat; C
  for skipping the `read-tree` overwrite scan when the ready checkout is already at the latest commit). Note that the
  script's letter-only comparison reported B and C as a two-vote majority on Option B after round 1 even though they
  proposed different fixes; the chair treated Q4 as open and verified both code paths for round 2. In round 2, all three
  chose Option B: B and C confidently endorsed both small follow-ups, while A moved from A to B (`unsure`), agreeing on
  skipping the overwrite scan (though viewing C's latency and timeout concern as overstated) and going further than B
  and C on interrupted sessions by recommending keeping _any_ interrupted session on a refused repeat—flagging that this
  reverses the maintainer's 2026-12-24 ruling (`R-DS43B`). The best argument against the two follow-ups is that each
  hits a narrow case (the scan delay matters mainly on very large repositories, and a crash mid-create followed by a
  user rename and refused agent repeat is rare); the best argument for A's broader rule is that it avoids new
  rename-tracking state and also protects unrecorded launched sessions, costing only an extra row the user can delete.

## Members' answers

### Q1: A, first answer

#### As the user

I run Farhelm on a small server that stays up for months, and I start several sessions a day on one big, busy
repository. A Git hook in it touches files that new commits also touch. Each launch works, just more slowly. I'm told
nothing about the full copy each one leaves in a hidden folder. Weeks later the disk is full, my agents fail, and I have
no idea why. I'd expect Farhelm to throw away what it decided not to use.

#### Decision

Farhelm deletes a ready checkout it turned down in the background, right after that launch's clone step. It does the
same when updating the ready checkout from GitHub failed the launch before anything was moved into the session's folder.

#### Why

A copy per launch, repeating for the same repository, can fill a disk, and nothing in the app points to the cause. The
copy holds none of my work.

It is also cheap. Cleanup leaves these copies alone because a launch might still be using them. But the launch itself
knows when it is done with one. It can rename the copy to the "trash" name that the background cleanup after every
launch already deletes. That needs no guessing, no new background work and no delay for the user. R-2RM31 can keep
protecting copies still in use.

I checked the failed update too: launching while GitHub is unreachable leaves a full copy the same way.

C would tie a small fix to a larger one.

#### What the user would still run into

- Copies that can't be deleted still add up. The maintainer accepted this. Removing it means deleting deeper or
  write-protected folders. Few repositories have them.
- A launch that is killed midway, or fails after files started moving, leaves its copy until the service restarts.
  Startup checks could run periodically instead, but this takes a crash or disk error each time.

#### Doubts

How often hooks and new commits collide is unknown.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I start several sessions a day on a large repository. A Git hook regenerates a file that the team also updates
regularly. Some launches take longer, but they work. Weeks later the server runs out of space, even though I’ve deleted
old sessions and emptied the trash. I’d never think to look for a whole extra checkout for each slower launch.

#### Decision

Delete a declined ready checkout promptly in the background, without making the launch wait. Keep the existing recovery
for interrupted launches.

#### Why

Once Farhelm has decided against using that copy, it has no further value. The same hook can cause the same problem
repeatedly. The maintainer accepted accumulation when deletion fails, which is different from never attempting deletion.

The launch itself knows exactly which copy it declined. It could rename that copy into the existing private trash
namespace before falling back, leaving the supervisor’s existing confined remover to do the expensive work. That avoids
guessing which other launches are still using their copies. The cache lock alone cannot answer that question.

I’d do this independently of the broader cache work in Q2.

#### What the user would still run into

The ordinary clone temporarily needs space alongside the declined copy. Waiting for deletion first could reduce peak
usage but would slow launches.

An interrupted handoff, overlapping launches that share a cleanup pass, or a failed removal can leave a copy behind. The
periodic cleanup in Q2 should also collect parked copies. The previously accepted problem of genuinely undeletable
copies remains.

#### Doubts

None about the decision. The handoff needs a test with concurrent launches and a failed ordinary clone.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I launch coding sessions into a GitHub repository on a remote dev server that stays up for months. If my repository's
Git hooks touch files that new commits also modify, Farhelm declines the ready checkout and falls back to an ordinary
clone. My session starts fine and I see nothing wrong—but each time this happens, Farhelm prepares a fresh ready
checkout while leaving the declined full copy sitting on disk until the host's Farhelm service restarts. On a large
repository over weeks, dead full copies can quietly fill the disk. I want Farhelm to clean up a copy it just decided not
to use, without slowing down my launch.

#### Decision

Delete a declined ready checkout right after the launch falls back to an ordinary clone (and after an update failure
before files are moved), doing the actual removal in the background so the launch itself is not delayed.

#### Why

Unlike undeletable folders that the OS refuses to remove, declined ready checkouts are ordinary deletable directories
that grow without bound on actively used repositories. Fixing this is small and low-risk: in `spare_take.rs`, when the
shim declines a claimed copy before moving content, it already holds the confined owner directory handle and can
atomically rename its own `claimed-*` folder to a private `trash-*` name before returning. That takes microseconds,
keeps recursive-delete authority out of the shim, and lets the post-launch background cleanup (`discard_except`, which
already runs after every clone stage) delete it immediately—even when multiple launches coalesce. Declined copies are
dead right away and should not wait for Q2's broader cache-management work.

#### What the user would still run into

If a launch is abruptly killed mid-check before it can mark the declined copy for cleanup, that copy waits until the
host service restarts (avoidable only by adding periodic runtime liveness sweeping, which is unnecessary complexity for
a rare crash). Undeletable copies—such as deeply nested or write-protected trees—still stay on disk, as already
accepted.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

My server is low on disk, so I open Settings and read that unused clones go after 30 days. I believe it and look
elsewhere. Months later, clones of repositories I tried once are still there. Or I turn the switch off to free space,
nothing is freed, and I never learn that a second copy of every repository exists.

#### Decision

Make the 30 days true: Farhelm looks for unused copies about once a day while it runs, not only when it starts. In the
same follow-up, the help says that Farhelm also keeps a shared cache of each repository, and turning the switch off
frees the ready checkouts soon afterwards.

#### Why

The promise is reasonable and the behavior is wrong, so fix the behavior. B would make the help accurate by telling me
about "the host's service next starts", which I can't see or plan around. It would also be thrown away once the cleanup
runs regularly.

The daily look is small. The existing cleanup already skips repositories in use, and it can leave copies claimed by a
launch alone. It should run in the same background worker that prepares ready checkouts, so that two cleanups never
change the same records.

Freeing space at switch-off costs more, because hosts only learn the setting with the next launch. It belongs in the
plan because saving space is the main reason to turn the switch off. If it proves expensive, the daily cleanup and the
help shouldn't wait for it.

#### What the user would still run into

- The shared cache stays while a repository is in use, and there is no button to clear it. A button would remove this.
  Once the linked docs name the folder, someone short on space can delete it safely, so few would be bothered.
- An unused copy can stay a day past the 30.

#### Doubts

Nobody measured how large these copies get. The maintainer kept the 30-day wording earlier, which fits making it true.

Option: C Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I turn off ready checkouts to save space on a small server. I understand that the copies won’t disappear immediately. A
month later I expect the unused ones to be gone. Instead, I find two kinds of cached repository data, and even turning
the setting off leaves one of them in regular use. Restarting the desktop app makes no difference.

#### Decision

Clean up both kinds of unused copies periodically on each host. Explain both in Settings, discard ready checkouts
promptly when the switch goes off, and let me clear a host’s repository caches explicitly.

#### Why

Thirty days is a useful retention policy. A server staying up for months is ordinary operation. Correcting the wording
alone would leave users with no practical way to reclaim space without waiting for or arranging a service restart.

The ordinary clone uses a separate cache of branches and tags even with the switch off. Existing checkouts are
independent of it, so clearing it need only cost time on the next clone.

This deserves a planned follow-up. The existing startup sweep also removes unfinished builds and abandoned claims.
Running it unchanged while launches and background builds are active would be unsafe. Reuse the age check and removal
safeguards, coordinate with the worker, and skip busy repositories.

Correct the help in the meantime.

#### What the user would still run into

A disconnected host cannot receive a new cleanup request until it reconnects. A busy repository may wait for a later
pass. Checking daily would ordinarily add less than a day to retention. Exact expiry would require more scheduling for
little benefit.

Clearing a cache makes a later clone slower, and that clone rebuilds the cache.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I use Farhelm on a remote dev server that stays up for months, checking out various repositories over time. Settings
tells me Farhelm keeps one cached clone per repository and host and discards unused ones after 30 days. When disk space
gets tight, I expect repositories I stopped using months ago to be gone—and if I turn the switch off to save space, I
expect Farhelm to stop keeping cached copies. Instead, unused ready checkouts sit on disk for months because nothing
checks them until the host's service restarts, and a second hidden copy of every repository remains with no mention or
way to clear it.

#### Decision

Plan a follow-up to run the 30-day cleanup periodically on long-running hosts while disclosing and managing the hidden
repository cache, including freeing copies when the setting is turned off or cleared.

#### Why

Adjusting the help text to say "when the host's service next starts" (Option B) documents an internal implementation
quirk instead of fixing a real disk-space problem, adds words to help text already right at the minimum-window wrap
limit, and still leaves the help untrue about keeping only "one" cached clone. Nothing fundamental limits
`repo_cache::sweep` to startup: it already uses nonblocking per-repository locks, and running it periodically through
the existing serial `spare_builder` worker avoids racing with `spare.json` record writes while passing uncertain
live-claim protection so in-flight takes stay safe. Combining this with triaging
`hidden-repository-cache-never-disclosed.md` fixes the entire cache-lifecycle and disclosure gap coherently.

#### What the user would still run into

On a host that is powered off or suspended, cleanup waits until the host runs again, which is necessary because Farhelm
cannot clean a machine that is offline.

#### Doubts

Pairing the periodic sweep with `hidden-repository-cache-never-disclosed.md` ties a small supervisor change to broader
Settings design; if that finding is deferred, the periodic sweep itself is small enough to land separately.

Option: C Confidence: confident Limits: necessary

### Q3: A, first answer

#### As the user

I wouldn't notice this directly. I work in one repository for months on a host where Farhelm can't prepare ready
checkouts. Launches are ordinary clones, which I may accept as normal. Meanwhile a hidden cache grows and may slow those
clones. I'd want Farhelm to look after its own files whether or not its shortcut works.

#### Decision

Farhelm tidies a repository's cache after each launch even when it couldn't prepare the next ready checkout, whatever
the reason. The failed preparation is still logged.

#### Why

The two jobs are unrelated for the user, and launches skip tidying only because the background step is supposed to do
it. If that step gives up, nobody does it. This plan already fixed the same pattern one step earlier, for failed
cleanups of old copies.

The brief's examples are unusual hosts, but I found a more ordinary route. If I type my GitHub password at each launch,
the background step can't ask for it, so its update from GitHub fails. Git tidies only after a successful update, so
that cache is never tidied either. The fix should cover this too, not only the early stop in the queued finding.

Tidying needs no network or password, and it already exists as a separate job for when a ready checkout is already
waiting or the switch is off. The change is to run that job whenever preparation or the build fails, within the same
time limit. That is small enough to do now, and planning it separately would cost more than the fix.

#### What the user would still run into

- If tidying itself fails, only the log says so and the cache keeps growing. A message in the app would remove this, but
  it needs a broken cache or a full disk, which shows up in launches anyway.

#### Doubts

I read the password case in the code and did not run it. The growth is probably slow.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I keep launching sessions on the same repository. They work, although they always seem to start from scratch. I
eventually notice the server using more disk space. I have no reason to suspect that turning off a speed setting might
improve how Farhelm looks after its other copy of the repository.

#### Decision

When Farhelm can’t prepare a ready checkout, record the failure and still try the ordinary background cache cleanup.

#### Why

A problem making a folder for a future checkout says nothing about whether Git can tidy an existing cache. A host that
consistently refuses the folder operation can skip every cleanup, and regular use keeps that repository from aging out.

Farhelm already has a guarded cleanup-only operation for when ready checkouts are disabled or one is already available.
Use it when preparation fails too. Keep the preparation error visible in the log even when cleanup succeeds, and report
a separate cleanup failure if both fail.

This is a small change to the existing attempt. A second worker, a retry schedule and another round of Git operations
after every successful build would add complexity without helping this case.

#### What the user would still run into

The next checkout can still be slower because no ready copy was prepared. A launch of that same repository can briefly
wait for cleanup, as it already can when preparation succeeds. Avoiding that wait would require changing how Git and
concurrent checkouts share the cache.

Git decides whether enough has accumulated to warrant cleanup. An active repository can still grow as its history grows.

#### Doubts

The evidence establishes skipped maintenance, not how much disk space it wastes. The fix is worthwhile even if the
savings are modest.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I launch sessions in a GitHub repository over weeks on a host where Farhelm cannot prepare ready checkouts—for example,
a restricted Linux container or a host with an unexpected folder stuck in Farhelm's hidden ready-checkouts folder.
Launches still work through ordinary clones, and nothing in the app warns me anything is wrong. Behind the scenes,
Farhelm skips tidying the repository cache during launches to keep them fast, relying on a background pass afterward—but
because ready-checkout preparation fails first, cache tidying is skipped too. Over time the cache grows and launches
slow down. I want Farhelm to keep tidying its cache even when ready-checkout preparation fails.

#### Decision

Fix this now in a small change: log a failed ready-checkout preparation and still run background cache tidying.

#### Why

A failing speed optimization should never stall the maintenance that the ordinary fallback path relies on. On a Linux
host blocking `openat2`, ready-checkout preparation fails on every launch while 100% of launches use the repository
cache, so `git gc --auto` never runs on actively used repositories. No larger decoupling plan (Option C) is needed:
`BuildSpec` and `attempt()` in `spare_builder.rs` already support cache-only consolidation (`target: None`), and PR 4
just applied this exact log-and-continue pattern to `discard_except` immediately above `prepare`. Logging a `prepare`
error (and a missing root identity in `next()`) and returning `Ok(None)` is roughly 10 lines of code plus a test and a
one-sentence update to `R-MYDGV`.

#### What the user would still run into

On a host where ready-checkout preparation keeps failing, launches remain slower and the cause only appears in the host
service's log. Skipping ready checkouts where Linux blocks `openat2` is necessary for safe confined deletion; showing
persistent background-prep failures in the app is avoidable (it would need new status plumbing), but typical users
rarely hit it and launches still succeed.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I launch sessions from repositories with moving tags, signature rules or hooks, and they start. I change my checkout
folder, and later launches are still fast. A session I used stays in the list. Going through these in different orders,
I found nothing else in this work that would stop or surprise me beyond Q1–Q3.

#### Decision

Nothing else needs to happen beyond Q1–Q3. The two small inaccuracies on the docs page are fixed at the next docs
refresh, for which a note is already filed.

#### Why

I read the code for the ready-checkout update, the cleanup, the preparation and the refused repeat. It matches what the
plan promised. When the check for changed files fails or takes too long, the result is a slower launch and not a broken
one. The refused repeat now asks the same question about signs of use as the similar path beside it.

The untested log line and the possibly long error text in a small window are too minor to plan. If Q1 is accepted, its
fix should also correct the unreleased changelog entry, which says the unused copy stays until a restart.

#### What the user would still run into

- A session that ran can still vanish if the machine rebooted before Farhelm recorded the start and an agent's repeat is
  then refused. Farhelm has no record that it ran, so this is necessary. The maintainer approved this rule.
- After a turned-down ready checkout, Git may ask for credentials twice. Avoiding that means holding on to the user's
  credentials or skipping the update. It is rare, because ready checkouts are normally prepared only where Git needs no
  typing.
- The docs page is slightly off until its refresh. Few would notice.

#### Doubts

I read the code and ran nothing. Nobody tried this on a Mac or with older Git versions, though the likely result there
is a slower clone.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

My machine reboots just after an agent asked for a new session. The session shows as interrupted, and I rename it so I
remember what it was for. The agent repeats its request with the original title. Farhelm refuses because the title no
longer matches, then removes the session I just named. I'd be annoyed: I can restart or delete it myself.

Separately, I start several sessions in a row on a very large repository with nothing new on GitHub. Each waits up to a
second or two for a check that can't find anything. I might not notice, but speed is the whole point of a ready
checkout.

#### Decision

Two small follow-ups:

- When Farhelm refuses an agent's repeat, it keeps the interrupted session in the list and lets the user restart or
  delete it.
- When a ready checkout is already up to date, Farhelm skips the check for files an update would overwrite.

#### Why

**Keeping the session:** the approved rule removes sessions with no sign of having run, because "nothing else would ever
remove them from the list". But the user can delete them. Keeping one that never ran costs a leftover row, while
removing one can lose a title, settings and a session that did run. Farhelm already keeps the session for some refused
checkout requests, so there is a path to reuse. Protecting only renamed sessions would need a new record of who set the
title.

**Skipping the check:** with no new commits, the update changes nothing. Comparing two commits takes a few lines and
adds no new state. It also rules out a needless full clone if the check times out.

#### What the user would still run into

- An interrupted session that never started stays until the user deletes it. Farhelm can't know whether it ran, and one
  extra row is harmless.
- With new commits, the check still takes time on large repositories. Git has to look before files move.
- Git may ask for credentials twice after a ready checkout is turned down. Avoiding that means holding on to
  credentials. It is rare.
- The docs page is slightly off until its next refresh, which already has a note.

#### Doubts

The first follow-up changes a rule the maintainer approved on 2026-12-24, including this gap, so the maintainer should
decide it. It is also rare: it takes a crash during creation, then a refused repeat. I read the code and ran nothing.

#### What changed

I moved from A to B.

Member B's case holds up in the code: the rename itself can cause the refusal, and the removal then ignores it. It also
showed that I was wrong to call the remaining loss necessary. Farhelm doesn't need to know whether a session ran if it
keeps the session when in doubt. I go further than B because protecting only renames leaves the same loss for a session
that ran.

Member C is right that the check is pointless when nothing is new. I think C overstates the harm. The 0.5 to 2.5 seconds
were measured on a heavily loaded machine, a ten-second timeout is unlikely, and Git probably runs no filters when no
files differ between the two commits. Alone it is a cheap improvement, not a problem, but it is simple enough to do.

Option: B Confidence: unsure Limits: small

### Q4: B, first answer

#### As the user

An agent asked Farhelm to start a session in an existing folder. The server restarted during creation. I see the
interrupted session in the list and rename it to remember what I wanted it for. The agent repeats its original request
with the original title. Farhelm refuses the repeat, and the session I just renamed disappears.

I’d expect to keep the session and decide whether to restart or delete it myself.

#### Decision

Protect a session the user has renamed from deletion by a refused repeat, even when Farhelm can’t tell whether its agent
ever started. Keep refusing a repeat whose launch details disagree.

#### Why

The maintainer accepted that a launch can leave no evidence. A saved rename is separate evidence that someone used the
session.

The successful retry path explicitly preserves a rename. The refusal path compares an agent’s supplied title with the
current title, so the rename itself can cause the refusal. The new deletion check examines launch evidence alone. An
interrupted session without that evidence can still be removed along with its new title.

Record user edits durably and check them in the deletion transaction, or retain ambiguous sessions already shown to the
user as interrupted. Test the same titled request after a rename and a service restart.

The existing docs note covers the filter and cleanup wording. I see no further action needed on the other reported
leftovers.

#### What the user would still run into

A retained session may never have started. It can remain in the list until the user deletes it. That is preferable to
losing an acknowledged edit, and Farhelm cannot always reconstruct what ran before a crash.

#### Doubts

I verified the paths by reading them. I couldn’t reproduce the sequence under the read-only review instructions.

Option: B Confidence: confident Limits: necessary

### Q4: B, final answer

#### As the user

An agent starts a session, but the server restarts during creation. I rename the interrupted session to remember what it
was for. The agent repeats its request with the original title, and the session I renamed disappears.

Separately, I start several sessions in a large repository before anyone pushes another commit. I expect these to be the
fastest launches, since the ready checkout is already current.

#### Decision

Protect a session I’ve renamed from deletion when an agent’s repeated request is refused. Also skip the check for files
an update might overwrite when the ready checkout is already at the latest commit.

#### Why

A saved rename proves someone used the session even when Farhelm cannot establish that its agent ran. The rename itself
can cause the refusal. Record that edit durably and check it before deletion, while retaining the refusal of mismatched
requests.

The plan measured half a second to 2.5 seconds for the overwrite check on large repositories, even without incoming
changes. Comparing the two commit IDs after verifying the upstream branch would avoid that work and the risk of an
unnecessary ordinary clone on timeout.

#### What the user would still run into

A renamed session that never started may need deleting by hand. That seems appropriate for something the user
deliberately named.

Incoming changes still require checking for collisions and can trigger a slower clone. The existing docs note covers the
wording corrections.

#### Doubts

None.

#### What changed

C convinced me that the unnecessary scan deserves a follow-up. A correctly identifies the maintainer’s acceptance of
missing launch evidence. That decision leaves a separate question about evidence of user edits. Farhelm already
preserves a rename when a retry succeeds. A refusal deserves the same protection.

Option: B Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I work in a large repository—tens or hundreds of thousands of files—the exact kind of repository where ready checkouts
matter most. I launch a session, Farhelm prepares the next ready checkout, and soon after I launch another session
before any new commits are pushed. Nothing upstream changed, so the ready checkout is already up to date. Yet Farhelm
still scans the whole repository to check whether an update would overwrite hook-modified files, adding up to a couple
of seconds to every launch, potentially running configured Git filters in the hidden folder, and on a very large
repository or slow disk risking the 10-second timeout and discarding an already up-to-date checkout for a full clone.

#### Decision

In a small follow-up, skip the check for files an update would overwrite whenever the ready checkout is already at the
latest commit on the default branch.

#### Why

Ready checkouts exist to make launches feel fast. When `HEAD` and the tracking branch already point to the same commit,
`git merge --ff-only` does nothing and cannot overwrite any file, even if hooks left changes behind. Yet
`take_with_rename` in `spare_take.rs` already queries `rev-parse --verify <tracking>^{commit}`, discards the commit
hash, and unconditionally runs `read-tree -n -m -u HEAD <tracking>` (which the plan measured at 0.5–2.5 seconds on
60k–200k files even with nothing to update). Comparing `HEAD^{commit}` against that hash takes ~10 lines and a trivial
ref lookup, skipping both `merge-base` and `read-tree` on every up-to-date launch. Everything else that landed—including
the queued docs note for the next docs refresh and the minor log and layout leftovers—needs no separate action.

#### What the user would still run into

When new commits have arrived since the ready checkout was prepared, the overwrite check still scans the repository (up
to 10 seconds) and can run a clean filter on changed files, falling back to an ordinary clone on timeout. That cost is
necessary for Git to detect colliding hook changes before files move into the session folder.

#### Doubts

On small repositories the scan is fast enough to go unnoticed, so someone could treat this as a minor optimization
rather than a needed follow-up; on large repositories, though, it directly undercuts the speedup ready checkouts exist
to deliver, and the fix is tiny.

Option: B Confidence: confident Limits: necessary

### Q4: C, final answer

#### As the user

Two things can still surprise me. First, when I work in a large repository—tens or hundreds of thousands of files, where
ready checkouts matter most—and launch another session before new commits are pushed, the ready checkout is already up
to date. Yet Farhelm still scans the whole repository for file collisions, adding up to a couple of seconds, potentially
running Git filters in the hidden folder, and risking a timeout that throws away an up-to-date copy for a full clone.
Second, if an agent starts a titled session, the host restarts mid-create, and I rename that interrupted session in my
list, the agent's repeat with the original title is refused—and Farhelm deletes the session I just renamed.

#### Decision

Do two small follow-ups: skip the file-overwrite check when the ready checkout is already at the latest commit on the
default branch, and protect a user-renamed session from being deleted by a refused repeat.

#### Why

When `HEAD` already equals the tracking commit, `git merge --ff-only` touches nothing, yet `take_with_rename` in
`spare_take.rs` discards `rev-parse --verify <tracking>^{commit}` and runs `merge-base` and `read-tree` anyway—costing
0.5–2.5 s on 60k–200k files (per the plan) on every up-to-date launch. Comparing `HEAD^{commit}` takes ~10–15 lines.
Separately, `core.rs:10853-10873` and `store.rs` confirm that renaming an interrupted session causes `validate_retry` to
refuse the agent's repeat and `delete_untouched_retry` to delete the row whenever no launch evidence was recorded—losing
an acknowledged edit inside PR 6's scope. Recording a `user_renamed` flag in `set_session_title` and checking it in
`delete_untouched_retry` closes that cleanly. The queued docs note and minor log/layout leftovers need no separate
action (if Q1 lands before release, it updates PR 3's unreleased changelog entry as usual).

#### What the user would still run into

When new commits have arrived, the overwrite check still scans the repository (up to 10 s) and may run a clean filter
(necessary for Git to detect collisions before moving files). A crashed session with neither launch evidence nor a user
rename can still be removed on a refused repeat (necessary: Farhelm has no record it ran or was edited). The docs page
keeps two minor inaccuracies until its next refresh (avoidable by editing docs now, but small: a note is filed and few
would notice).

#### Doubts

A sensible person could view the up-to-date scan as minor on small repositories, or the renamed-interrupted-retry path
as rare, though both fixes are small and losing an acknowledged rename is real user loss.

#### What changed

Kept my `Option: B` fix to skip the overwrite check when the ready checkout is already up to date, and added Member B's
fix to protect user-renamed interrupted sessions after verifying the rename-triggers-deletion path in `core.rs` and
`store.rs`. Member A's case for `A` did not address the repeated latency on up-to-date large repositories or the silent
loss of an acknowledged rename.

Option: B Confidence: confident Limits: small
