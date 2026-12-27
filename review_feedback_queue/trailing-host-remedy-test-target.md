# Host remedy test passes if the button opens the wrong SSH host

Reviewed commit: 0cdcd20bca4440821787f03766bbcc84810d8e0d

## TLDR

A regression sending the user to another host's settings would pass the test meant to check which host opens.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `settings-2/l5` at `crates/gui/farhelm-gui/src/hosts/remedies/tests.rs:344-378`.

crates/gui/farhelm-gui/src/hosts/remedies/tests.rs:34-39,334-378 uses reference_hosts with SSH hosts 2 and 3. It checks
the link name before opening, then the common Edit ID, GET methods and focus return. hosts/settings.rs:184-196 selects
Destination for either host. Passing host 3 instead of 2 while retaining opener and label would satisfy those checks.
Assert the host-specific title (hosts/settings.rs:1590) or the actual host route. The production row passes its own id
at hosts.rs:1021-1025. This resolves the lead as test coverage only.

Suggested bucket: other, no observed wrong routing.

Confidence: confirmed by source.

Possible cover: none.

Proposed drop: none.
