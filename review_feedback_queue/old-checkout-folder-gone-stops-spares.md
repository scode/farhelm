# Removing the old checkout folder after changing it stops ready checkouts and cache cleanup for good

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Someone changes Farhelm's checkout folder and removes the old one, or unplugs the drive it was on. For every repository
that had a ready checkout there, Farhelm never prepares another one, so each launch does the slow full clone. The shared
repository cache is also no longer tidied. Nothing in the app says so.

## Details

Bucket: `high`. Between high and other. Every launch of an affected repository is a slow full clone and its cache keeps
growing, for good and with no word in the app, after an ordinary settings change plus removing the old folder. Nothing
fails or is lost, which argues for other.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `checkouts-3/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-9D0NT covers keeping the record of an unreachable location, not stopping work at the
current folder. R-NCW8M and R-AT4SS say that out-of-band changes are not detected and may be adopted. Neither accepts
that work for a repository stops for good.

attempt() first calls spare_checkouts::discard_except(...)? and only then prepare() (spare_builder.rs:337-354), so any
error from cleaning an OLD location ends the attempt. discard_except -> sweep_locations -> sweep_namespace ->
open_namespace opens the recorded checkout root with OpenOptions...open(root)? outside the closure whose NotFound means
'absent' (spare_checkouts.rs, open_namespace). A missing root is therefore an error, not absence. sweep_locations keeps
that location and bails 'spare cleanup retained uncertain folders'. Nothing removes the entry later: startup's
repo_cache::sweep_owner (repo_cache.rs:251-259) calls the same sweep, which hits the same error and keeps the record
even when the 30-day eviction applies. So the state is permanent until the old root exists again. Because the failure is
before the guarded helper runs, neither the spare build nor the consolidation happens, with spares on or off. Visible
launches turn Git's automatic cleanup off and rely on this attempt (NO_AUTO_GIT_CLEANUP, launch.rs:3212; R-PY7ND).
Keeping the evidence for an unreachable root is right (R-9D0NT, it may be an unmounted drive); making it block work at
the current, healthy root is not. The same happens for any other uncertain old location, for example a replaced
namespace.

The cache effect in detail: outside tests, CacheCleanup::Run and consolidate_repo_cache are used only by the background
helper (spare_build.rs:91 and :99). Visible refreshes pass CacheCleanup::Defer (launch.rs:3195, :3285). So for an
affected repository nothing consolidates its cache again until the 30-day unused eviction, and a repository in use never
reaches that.

Route: launch repository A with checkout folder X, so a spare is recorded under X; change the default checkout folder to
Y in Settings; delete X; launch A again. Every later attempt logs 'background spare failed'.

Second route, at the current checkout folder: spares for repositories A and B of the same GitHub owner exist under one
checkout folder. Each repository has its own record, and both name the shared folder .farhelm-spares/\<owner> with its
identity. The user deletes the whole checkout folder, or only .farhelm-spares to free space. The next launch of A finds
the shared folder absent, forgets its old location and creates the shared folder again (spare_checkouts.rs:499-507, then
prepare at 412-432). B's record still holds the old identity for the same path, so from then on every attempt for B
fails at 'spare namespace was replaced' (508-511) before any work, and startup keeps the record for the same reason
(sweep_locations, 200-206). prepare() makes the same check (417-425).

Verify: a spare_checkouts test with a record naming a missing old root, then attempt or discard_except(Some(new root))
followed by prepare.

Fix: log and keep failures for locations other than the current root, and continue to prepare/consolidate; fail only
when the current root's own location is uncertain.

That fix does not cover the second route: a location whose shared folder was created again has to be adopted again or
dropped.

Confidence: confirmed by source reading; not run.

Possible cover: R-NCW8M accepts undetected out-of-band changes to Farhelm-owned paths and R-CAKMB counts checkout roots
as owned, but the examples there are snapshot restores and unusual filesystems, and an unavailable drive is not a
manipulation. R-9D0NT covers keeping the record only.
