# Session refusals can give the local and remote entries the same name

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A remote alias matching the expanded local label makes a conflict look like a host conflicts with itself. The agent can
also see the name of a different registered host in place of the local one.

## Details

Review report identity-2/l1 on 28be901a6d80ed70d82694ea6382bad807dcb07d

Compare crates/farhelm-helm/src/aggregate.rs:125-139 and store.rs:10835-10872. The registry compares aliases with “this
machine”, allowing a remote alias “Local (this machine)”. manager.rs:878-901 now expands the local name for session
errors as well as Uninstall. sessions.rs:830-861 supplies both names and crates/gui/farhelm-gui/src/host_text.rs:388-405
quotes them without kind or other distinguishing context. Previously session errors used the registry names. Check a
remote entry with that alias reporting the local ID. Disambiguate matching labels by kind and preserve the registry name
on the agent path.

Synthesis: crates/farhelm-helm/src/agent_requests.rs:5872,6912 uses “this machine” for discovery, while 11669 explicitly
expects “Local (this machine)” in the refusal. That assertion would need updating to distinguish both entries. This is
separate from identity-1/l2. The ID in this refusal already uses escaped_identity (corrected reference manager.rs:943),
while the ambiguous text is the host name.

Suggested bucket: other, a diagnostic ambiguity with no change to action routing.

Confidence: confirmed by source, no execution.

Discovery 1: Cross-reference hosts-1/l9 for the shared mismatch between registry and displayed names. The refusal here
expands Local with only two entries. The separate GUI expansion in crates/gui/farhelm-gui/src/hosts/identity.rs:86-98
requires a third short-name collision for filters and attention. Check both sites independently when changing the naming
policy.

Discovery 2: identity-1/l7 additionally tracks the GUI remedy at hosts/identity/phase.rs:905-912. That instruction uses
a holder label without the session's two-name sentence and needs separate coverage.

Possible cover: identity-1/l7, hosts-1/l9 (related cause, separate display sites), R-SD8RV, R-JWFRY, R-M0J81

Proposed drop: none
