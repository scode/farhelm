# After the other duplicate is removed, the remaining entry still blames "host 3"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Two entries reach the same machine, and one of them says to remove the other and then choose Retry. The user removes the
other entry. The remaining row does not react. It still reads "Duplicate", and its details now say that the address
points to the same machine as "host 3" and to remove "the other host". The user has never seen that number and has just
removed the other host, so it looks as if the removal failed or a hidden third host exists. Only the last words, "then
choose Retry", are still useful.

## Details

Suggested bucket: `other`. The case is uncommon and the word Retry is still in the text.

The evidence and remedy fall back to an internal number and to "the other host" when the other entry is no longer listed
(`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:586-598` and 724-732). The lookup runs over all listed hosts
(`crates/gui/farhelm-gui/src/hosts.rs`, about 570), so a missing entry means that it was removed. The state waits for a
press or an edit (`crates/farhelm-helm/src/manager.rs:5274-5303`), and the test
`retry_clears_a_duplicate_once_the_other_entry_is_gone` pins that nothing changes until Retry.

Fix: when the other entry is gone, say "The other entry was removed. Choose Retry to connect this one." Starting the
attempt automatically when the entry that held the ID is removed would be better still.

Confidence: confirmed from source.

Possible cover: R-JWFRY and R-Y54PP specify waiting for Retry and do not cover the text after the other entry is gone.
The plan `host-settings-keep-edits` says that "an entry that isn't listed" keeps today's words.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.

Keep Retry explicit. Check both the explanation and the remedy in Hosts, the session card and setup progress.
`duplicate_remedy` still handles SSH before checking whether the other row is gone. Give SSH the same Retry-only advice
as setup and Update once that row is gone, and align R-JWFRY. Check this alongside
`helm-refusal-names-destination-of-environments.md`.
