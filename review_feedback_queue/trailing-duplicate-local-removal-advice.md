# Duplicate recovery can explicitly tell a user to remove “Local (this machine)” when the holder is SSH

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A container sharing an ID with a remote entry can appear to require removing the built-in local host, which has no
Remove command.

## Details

Review report identity-1/l7 on 6375f55ee296edae4d76d567fd0341072da31d5c (extends advice to progress and current
replacement holders, existing label collision)

CONTRACT/hosts-connection.md:568-581 R-JWFRY requires advice specific to the current holder and excludes local removal.
Compare the default registry name at crates/farhelm-helm/src/aggregate.rs:125-139 with alias checks at
store.rs:10835-10883. A remote alias “Local (this machine)” is distinct there.
crates/gui/farhelm-gui/src/hosts/identity.rs:221-226 expands the default local label into that exact alias. Trace this
SSH holder through hosts/identity/phase.rs:648-654,905-912 with a refused disposable entry. The instruction names only
the ambiguous label. It is now also appended at phase.rs:395-399 via hosts/progress/card.rs:288. Include the holder's
SSH kind or destination in ambiguous recovery text. The raw holder lookup and action routing remain correct.

Discovery pass 2 verified the common GUI projection and separate callers. hosts/identity.rs:39-41,221-226 supplies both
this instruction and the fallback at :86-98 for hosts-1/l9. Only the latter depends on a second short name matching. The
helm independently implements the expansion at crates/farhelm-helm/src/manager.rs:878-882,893-900 for identity-2/l1. A
filter-only or helm-only change would leave the explicit removal instruction untouched. Preserve this evidence
separately.

Suggested bucket: other. Confusing guidance, no automatic removal.

Confidence: confirmed by source.

Possible cover: identity-2/l1 and hosts-1/l9 share the naming problem. This site uses display_name directly, without a
short-name comparison or a session refusal.

Proposed drop: none
