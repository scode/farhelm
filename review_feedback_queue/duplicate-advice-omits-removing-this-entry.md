# A duplicate host entry advises removing the working entry and never mentions removing itself

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Two entries in Hosts reach the same computer, for example because a server was reinstalled and added again while its old
entry was still listed. The leftover entry turns red and says to remove the other one, or to change its own SSH
destination. The other entry is always the one that is connected and holds the nickname, permissions and settings. A
user who follows the first instruction deletes the good entry and keeps the leftover, which then has to go through the
changed-ID question again. The usual answer, removing the leftover entry itself, is not mentioned.

## Details

Suggested bucket: `other`. The state is uncommon and no session is lost, but following the first instruction throws away
the good entry with its settings.

The advice is the Duplicate arm of `remedy` (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:724-732`): "Remove
<other> or change this host's SSH destination, then choose Retry." The entry named is always the established one,
because the helm refuses the later claimant of an ID (`record_first_contact` in `crates/farhelm-helm/src/store.rs`). The
route after a reinstall is ordinary: `adopt` (`crates/farhelm-helm/src/manager.rs:3565-3630`) handles an ID that another
entry already holds by starting a new attempt, which settles as Duplicate (5274-5303). The refusal texts in
`crates/farhelm-helm/src/sessions.rs` and `crates/farhelm-helm/src/provisioning/service.rs` give the same two choices.

Fix: lead with "Remove this host, or change its SSH destination if it should reach another machine", and offer removing
the other entry second. `crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs` pins today's wording.

Confidence: confirmed from source.

Possible cover: R-JWFRY asks the row to say remove that entry or change this one's destination, without a reason for
leaving out the third choice. `duplicate-host-advice-removes-local-host.md` covers the case where the other entry is
this computer, and the plan `host-settings-keep-edits` changes the words only when the other entry cannot simply be
forgotten: "Another SSH entry, and an entry that isn't listed, keep today's words." The case of two ordinary SSH entries
therefore remains.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
