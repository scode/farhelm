# The host list's contract test leaves out five of fourteen connection states

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The test meant to catch accidental changes to how a host's state is described to the app does not cover hosts that need
SSH sign-in, belong to another helm, are starting or suspending, are stopped, or are being deleted. A change to those
descriptions would pass a test that says it covers all of them.

## Details

Bucket: `other`. A test gap; the helm and the app share the type, so nothing is wrong for users.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-http-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/http_contract_tests.rs:131`.

`host_list_body`'s docstring (`crates/farhelm-helm/src/http_contract_tests.rs:131-132`) says 'one host per connection
phase, so every HostStateView variant's payload is pinned', and `host_list_serializes_to_the_shared_fixture` repeats
'one host per connection phase'. HostStateView (`crates/farhelm-proto/src/ui_channel.rs:1382`) has 14 variants. The body
builds nine: Connected, Connecting, Unreachable, VersionSkew, IdentityMismatch, IdentityUnverified, Duplicate, Retired
and Suspended. SignInNeeded, OwnedElsewhere, EnvironmentChanging, Stopped and Deleting are absent. The module doc
(:14-15) also says values are fully populated because a field left at None would let a rename slip through, yet
`connection_failure` is None on every host, as are Suspended.resume_failed and the environment view's `place_name` and
tunnels. Nothing makes a new variant fail this test.

How to verify: compare the enum's variants with the constructors in `host_list_body`.

Fix: add a host for each missing phase and set the omitted options somewhere, with an exhaustive match over
HostStateView so a new variant does not compile until the fixture has it.

Confidence: confirmed from source.

Possible cover: none for the payloads. `phase_matches_the_serialized_tag` (`crates/farhelm-helm/src/hosts.rs:2034`)
lists all 14 variants but compares only encoded["phase"] with phase(), so a renamed payload field passes it.
