# Failed deletions with the same title look alike

Reviewed commit: 97fc9400835393a1c13b82d7d4d20a466192b50b

## TLDR

A notice can still show only a session title. If several sessions share that title, you may be unable to tell which
deletion failed or lost its reply.

## Details

Later fix stores the full reference, but late_entry still renders the title alone. R-1E95E permits identical titles and
R-BBMQG does not accept ambiguity. See `crates/farhelm-helm/src/notices/CONTRACT.md` (R-068V0),
`crates/gui/farhelm-gui/src/rail_notices.rs` (late_entry).

### Evidence at the reviewed revision

Later fix stores the full reference, but late_entry still renders the title alone. R-1E95E permits identical titles and
R-BBMQG does not accept ambiguity. See `crates/farhelm-helm/src/notices/CONTRACT.md` (R-068V0),
`crates/gui/farhelm-gui/src/rail_notices.rs` (late_entry).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `delete-2/l6` at `crates/gui/farhelm-gui/src/rail_notices.rs:683`.

R-1E95E allows duplicate titles and R-FHFW5 copies them. crates/farhelm-helm/src/sessions.rs:4354-4374 substitutes a
nonempty title for the ID. notices.rs:644-656 retains the ID only inside the database key.
crates/farhelm-proto/src/notices.rs:10-20 and crates/gui/farhelm-gui/src/rail_notices.rs:683-688,752-761 give only
title, host and reason. Generic failures such as sessions/sandbox.rs:289-293 do not identify the session. Compare two
same-host sessions with the same title and different outcomes. Include the stable reference alongside title, optional
for prior rows. Partial Replace errors that include both IDs already avoid this.

Suggested bucket: other, impairs diagnosis without changing the target.

Confidence: confirmed from source.

Possible cover: R-BBMQG requires naming, no explicit uniqueness requirement.

Proposed drop: none.
