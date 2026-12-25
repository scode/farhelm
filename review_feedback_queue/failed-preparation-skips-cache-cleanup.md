# A repository's cache is never tidied while preparing a ready checkout keeps failing

Reviewed commit: 938d65a9637a02e21af0f13df8500d18aa3c87ba

## TLDR

Farhelm keeps a cached clone of each GitHub repository on a host and tidies it in the background after launches. If it
can't prepare the ready checkout for the next launch, it skips the tidying too. On a host where preparing always fails,
the cached clone of a repository in regular use keeps growing, and only the supervisor's log says so.

## Details

Bucket: `other`. It costs disk space and probably some speed on unusual hosts, and no user work is involved. The related
`old-checkout-folder-gone-stops-spares.md` is `high` because an ordinary settings change leads to it. No such ordinary
route is established here.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: not covered. `old-checkout-folder-gone-stops-spares.md` and
`undeletable-spare-blocks-preparation.md` are about the step before this one, the cleanup of old copies, whose failure
also ends the attempt. The plan `checkout-spares-never-block` fixes those two and leaves this one: it would add to
R-MYDGV that when preparation refuses, "the attempt ends without consolidating the cache". That describes the behavior
without accepting it. No accepted gap, TODO.md entry or BUGS.md entry covers it.

Location: `crates/farhelm-supervisor/src/service/spare_builder.rs:347`

`attempt` calls `spare_checkouts::prepare` inside a closure whose error it returns with `?` (line 354). The helper that
runs Git starts only after that (`run_guard`, line 377). That helper is the only place where a cache is consolidated: in
the refresh before a background clone, or with `gc --auto` when no clone is needed (`spare_build.rs:91` and `:99`).
Visible launches turn Git's own cleanup off and leave it to this attempt (`CacheCleanup::Defer`, `launch.rs:3197`;
R-PY7ND). A failed attempt is logged as "background spare failed" (`spare_builder.rs:211`) and is not retried until the
next launch, where it fails the same way.

Preparations that fail every time, from reading `prepare` (`spare_checkouts.rs:398`):

- Linux without `openat2`, or where it is denied. `prepare` opens its folders through `ensure_child` with
  `confined: true`, and `open_child_dir` (`checkout_trash.rs:165`) has no fallback in that case.
- A folder at the ready checkout's place that Farhelm has no record of: "occupied spare has no recorded identity" (line
  440).
- A shared folder that was deleted and created again: "spare namespace was replaced" (line 425). The plan
  `checkout-spares-never-block` removes this one.

With **Keep a checkout ready for faster launches** turned off, the closure returns before `prepare` (line 344), so the
cache is tidied. The 30-day removal of unused caches doesn't help a repository that is still in use.

What the rules say: R-3FFNQ (`CONTRACT/checkouts.md`): "When a spare is needed, the background attempt's cache refresh
consolidates accumulated packs before cloning, otherwise it only consolidates the cache". R-4PYXC promises one
background cache and spare attempt after each clone stage. R-YVD31 says that a failed attempt is logged and leaves no
spare. It doesn't say that the cache goes without cleanup.

Verify: a `spare_builder` test with an unrecorded folder in the ready place and a cache with more than ten packs. Run an
attempt and check that the packs were consolidated.

Fix: when `prepare` fails, log it and go on with no target, so that the helper only consolidates the cache, as it does
when a ready checkout already exists. Still report the preparation's error at the end. If `checkout-spares-never-block`
has landed, change its sentence in R-MYDGV as well.

Confidence: confirmed from source that a failed preparation skips the cleanup; not executed. How often preparation fails
for good, and how large a cache gets, is not known. I did not establish an ordinary way for an unrecorded folder to get
into the ready place.

Possible cover: R-AT4SS accepts that folders put into Farhelm's hidden folder may be adopted and deleted. It doesn't
accept that they stop the cache cleanup, and it doesn't touch the `openat2` case.
