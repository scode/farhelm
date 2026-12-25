# A slowly deleted leftover container stays listed until Refresh

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In Settings, Containers, a Delete of a leftover container that takes longer than 20 seconds answers that it is still
running. When the deletion then finishes, nothing reads the list again. The container that is gone stays listed with a
working Delete, and the message stays under the list, until the user presses Refresh.

## Details

Bucket: `other`. Nothing is lost, and Refresh corrects both.

This is what remains of a finding whose first part, a message that stayed even after Refresh showed the container gone,
was triaged and fixed (the triage outcome with this file's name). The whole-product user-experience review at the
reviewed commit added this part after that triage, and nobody has decided it.

When the reply is an error, `Containers::delete` (`crates/gui/farhelm-gui/src/settings/containers.rs`) only keeps the
reason. It calls `read_leftovers` only after a successful reply. The helm announces a change on its host feed when the
removal completes, but `follow` answers such changes by checking hosts, never by reading the leftovers. Refresh stands
beside the other heading, 'Container hosts', and only its hover help mentions this list, while the message says that the
list shows whether the container is gone 'when it is read again'.

A fix could read the list again when the helm's feed changes while such a message is shown; the message now knows its
container and goes by itself once a listing no longer has it. R-TV9YX describes the reading that is needed and does not
say that the user must start it. `docs/gpui/parity/settings-and-hosts.md`, 'Containers', records the missing automatic
read as a known difference from the old app.

Confidence: confirmed from source, not observed running.
