# Refusals tell sandboxes and containers to fix a destination they don't have

Reviewed commit: affc0f2aa40ec2f016bef5e6e69967426ef97296

## TLDR

A sandbox or container comes back with a different Farhelm ID, for example because Farhelm's data inside it was wiped.
Anything the user or an agent then tries on its sessions is refused with advice to "adopt the new identity or fix the
destination". Only ordinary SSH hosts have a destination to edit, so half of the advice leads nowhere.

## Details

Bucket: `other`. The state is rare, adopting is still named and works, and nothing is lost.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: not covered. `sandbox-identity-advice-names-ssh-settings.md` (`fix code`) is about the
app's own advice in Hosts. Its plan `host-settings-keep-edits` corrects that, and says that the helm's refusals keep the
old words. No accepted gap, TODO.md entry or BUGS.md entry covers it.

Location: `crates/farhelm-helm/src/sessions.rs:884` (`refusal_text`)

`refusal_text` words the refusal of an operation on a session whose host isn't connected. It gets the host's provider,
but uses it only for stopped and suspended environments. Two other states name a destination for every kind of host:

- changed ID (906): "adopt the new identity or fix the destination";
- no ID reported (914): "fix the host so it reports its identity, or retarget or remove this entry".

A third, the duplicate, did so too until `host-settings-keep-edits` changed it to point to Hosts.

The refusals of a setup or update say the same for these two states (`attach_refusal`, `changed_identity_refusal` and
`unverified_identity_remedy` in `crates/farhelm-helm/src/provisioning/service.rs`). That plan's reviewers found them.

In the app, `edits_destination` (`crates/gui/farhelm-gui/src/hosts/offers.rs`) offers a destination for SSH hosts only.
The address of a sandbox or container is Farhelm's to manage, and the helm's own machine has none.

What the rules say: R-85V5V (`crates/farhelm-helm/src/sessions/CONTRACT.md`) wants the refusal to name the state, which
it does. R-0GZCQ asks for an actionable error. R-NEN0F (`CONTRACT/hosts-connection.md`) itself says "fix the
destination" without telling kinds of host apart. The plan above changes it to do so.

Verify: a unit test of `refusal_text` with a provider and each of the two states, checking that the text doesn't mention
a destination or retargeting.

Fix: word the two states by kind of host, using the provider the function already gets and matching what the app says
after the plan above. A test in `sessions_tests.rs` already calls the function with six states and no provider, so SSH
hosts keep their words.

Confidence: confirmed from source; not executed. How a sandbox reaches a changed ID is taken from
`sandbox-identity-advice-names-ssh-settings.md`. I did not establish that one can reach the other state.

Possible cover: R-NEN0F as worded today, though it doesn't say why such advice would be right for a host without a
destination.

Check this computer too. Distinguish a changed identity from a missing one in session actions, setup and Update. Match
the remedies Hosts actually offers for each kind of host and extend R-NEN0F to cover those refusals. In
`sessions_tests.rs`, tighten `refusal_text_names_every_non_connected_state` to check the duplicate’s advice too. Pair
this with `removed-duplicate-named-by-number.md`.
