# Expanding Local can give two different hosts the same filter and attention label

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A third host can make the current computer and a remote host read identically, even if their labels were distinct
before.

## Details

Review report hosts-1/l9 on 8cbbc923ce3c0d2a9cbb2c4cf8637ab7306d6fe1

Source only. crates/farhelm-helm/src/store.rs:2979-2998,27244-27282 checks registry names, including “this machine”. A
remote alias “Local (this machine)” differs from it. With another host whose short name is “Local”,
crates/farhelm-proto/src/host_name.rs:21-27 and crates/gui/farhelm-gui/src/hosts/identity.rs:86-98,221-226 expand the
built-in Local into that exact alias without checking the resulting labels. session_list/filters.rs:674,784 and
session_list/attention.rs:302 consume this projection. Verify by tracing the three names through the registry comparison
and both labeling passes. Add an explicit discriminator for colliding final labels while preserving the required full
names.

Suggested bucket: other, rare presentation ambiguity, IDs remain distinct. Confidence: confirmed by source. Revision
resolves the last premise. hosts/settings.rs:535-545 forwards the alias, store.rs:10868-10883 compares against
aggregate.rs:125-141, which returns “this machine”. The remote aliases “Local” and “Local (this machine)” both pass. The
earlier chip used the short name directly, so the local and second remote chip previously differed.

Synthesis: Same registry-versus-rendered name mismatch as identity-2/l1. That path expands Local unconditionally in
manager.rs:878-901 and needs only two entries. Filters require a third colliding short name and use independent GUI
formatting. Coordinate a common naming policy and check both consumers, including existing aliases. A session-only fix
leaves this regression.

Possible cover: identity-2/l1, R-57D90, R-S7722 require expansion but do not address secondary collisions.

Proposed drop: none
