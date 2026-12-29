# Clear cache promises sessions and Trash are untouched even for older nested working copies

Reviewed commit: 1579132bb0cf9e3004ed4e252eee601a08ea2aa7

## TLDR

Settings assures users that clearing a host's cache leaves sessions and Trash alone. On upgrades a working checkout made
by an earlier Farhelm inside a ready checkout can still be removed with it.

## Details

This report concerns the assurance given before cleanup. R-B9MTB explicitly accepts removal of older nested working
copies. It does not address what the app promises to preserve.

Review hosts-11/l4 at 1579132bb0cf9e3004ed4e252eee601a08ea2aa7

Source only. crates/gui/farhelm-gui/src/settings/checkouts.rs:128-132,264-270 gives an unconditional assurance and no
warning. The one-click action sends the All sweep via crates/farhelm-helm/src/checkout_config.rs:128-146,
crates/farhelm-supervisor/src/service/handlers.rs:3300-3311 and service/spare_builder.rs:331-346.
crates/farhelm-supervisor/src/spare_checkouts.rs:192-201,576-591 removes the ready tree based on its recorded identity.
CONTRACT/checkouts.md:479-487 explicitly identifies earlier Farhelm-created working copies nested there and their loss,
and R-457RG cites this exception. Compare the displayed note to this upgrade case. Qualify the note or state only what
is removed and warn for old nested checkouts. No change to accepted sweep behavior requested.

Suggested bucket: highest because reliance on an unconditional assurance can cost user work. Confidence: confirmed
mismatch by source, prevalence of legacy layouts unknown.

Possible coverage: CONTRACT/checkouts.md R-B9MTB “Accepted gap: the refusal covers new checkouts only. One that an
earlier Farhelm already made in such a folder gets no further protection, so permanently deleting the trashed checkout
around it, or cleaning up the ready checkout around it, can still delete it too.” R-457RG explicitly permits that
deletion but neither rule accepts telling users it cannot happen.

Synthesis extends the route. In 2ed2a85ff^ the shipped Settings field accepts an explicit folder
(crates/gui/farhelm-gui/src/settings/checkout_field.rs:17-27), the builder publishes a recorded ready tree
(crates/farhelm-supervisor/src/service/spare_builder.rs:475-492), and service/core.rs:10321 onward, 2881-2914,
6216,10599 accepts a folder inside it for a different repository. The outer ready slot is neither an active working copy
nor its trash. 2ed2a85ff added a prospective refusal only. With the ready slot still unused and its lock recent, age
cleanup does not evict it. The new All route does, even with the switch on (repo_cache.rs:325-364). Live claim
protection applies to claimed names, not the recorded ready directory (spare_checkouts.rs:576-604,665-703). No adoption
or concurrent action needed. Stable release evidence follows. R-765KA (CONTRACT/global.md:128) allows ordinary
generalizations in documentation and spec. The issue here is the specific assurance beside a one-click removal control.
R-457RG expressly allows no confirmation. Keep that policy. Related ReadyCheckoutsOnly discard on switching off
(crates/farhelm-helm/src/checkout_config.rs:75-120) shares removal but predates this UI change. R-A8EQ9's regenerability
rationale needs the same exception when interpreting host adoption. No independent adoption loss claimed. Discovery 1
supersedes the earlier stable-tag uncertainty. Local stable v0.47.0 (d959991b2) includes
crates/farhelm-helm/src/checkout_config.rs:1680-1706,1787-1790 SetRoot,
crates/farhelm-supervisor/src/service/spare_builder.rs:483-489 recorded publication, and
service/core.rs:10198-10281,2794-2828,6059,10476 where a ready slot does not meet the managed or archive exclusion.
Stable v0.48.0 contains both 2ed2a85ff and 1579132bb by local git tag ancestry. No user incidence inferred.
Cross-reference misc-6/l7 and environment-6/l4 only for background removal, not this button's wording.

Possible overlap with CONTRACT/checkouts.md — R-B9MTB: Resolving the root path. Cleanup of an older nested checkout is
accepted. The unconditional assurance about sessions and Trash is a separate consent issue.
