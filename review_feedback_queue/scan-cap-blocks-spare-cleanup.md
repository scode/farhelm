# An owner folder at the scan limit keeps accumulating even removable failed builds across repositories

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

At the very high folder limit, ordinary leftover copies stop being cleaned up for every repository under the same owner.
New failed builds keep adding more, even across restarts.

## Details

### Source from `checkouts/l4`

Change under review: a92cccbaac7b07ed01373336acea96450d3ae13c, with accumulation described in
647d23c289c80b89e77bc4b7f1261ba9ac810b3f.

Location: `crates/farhelm-supervisor/src/service/spare_builder.rs:432`

Source only. Under crates/farhelm-supervisor/src/, spare_checkouts.rs:32–34,414–16,540,617–632 counts the entire shared
owner directory before processing even one selected name. Deep copies that survive removal (test :840–859) can
accumulate to that bound over many launches, as can declined claims retained until restart (:149–167). At exhaustion
both startup (repo_cache.rs:252) and runtime stop before removing any entry. service/spare_builder.rs:432–448 now treats
that as an ordinary cleanup failure. spare_checkouts.rs:439–476 checks the slot but not scan capacity before adding
another building, so even an otherwise removable failed build for a second repository stays forever. The final discard
at service/spare_builder.rs:401–412 needs the same full scan. Compare the bounded scan test at
spare_checkouts.rs:1565–71 with the absence of a producer capacity check. Reserve headroom for a new entry at the
current root, declining the build on scan exhaustion while still tolerating individual removal failures or missing old
roots.

Suggested bucket: other, extreme scale cleanup issue.

Confidence: confirmed from source for a saturated namespace, no runtime observation.

Possible cover: R-RX9VA requires refusing cleanup, R-RAE6N accepts accumulation of unremovable copies for the affected
repository. Neither explicitly accepts continuing to create ordinary removable leftovers indefinitely for unrelated
repositories sharing its owner. R-CH45P distinguishes unbounded ordinary accumulation.

Proposed drop: none.
