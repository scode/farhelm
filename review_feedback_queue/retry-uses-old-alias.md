# Version advice can still name a host by its old alias on a later automatic retry

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Rename an unavailable host while it is reconnecting and a later connection can tell you to update a host under the old
name, even one now used for another entry.

## Details

### Source from `ssh/l8`

Change under review: 438916b3c59cb5251b28eb11d3c93e62835abf4c

Location: `crates/farhelm-helm/src/manager.rs:5338-5342`

Confirmed by source. Under crates/farhelm-helm/src/, hosts.rs:1673-1683 commits and reconciles an alias.
manager.rs:2381-2398 updates the handle without restarting the actor. That actor loads the row at :5064 and passes it to
the whole retry ladder at :5163-5172. After the first failure, an alias change can finish during backoff before the next
numbered dial at :5682-5731. If that dial finds a version mismatch, :5338-5342 and :8161 use the old row to compose new
advice. CONTRACT/hosts-connection.md:318-320 R-SD8RV permits retaining text from earlier attempts, not newly composed
advice on the next attempt. Capture the current alias by entry at each dial using :2634-2637. The direct wording tests
at :9546 do not change the row between dials.

Suggested bucket: other, misleading diagnosis under narrow timing. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
