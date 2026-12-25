# The Running and Waiting filters list sessions on machines that are switched off

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A desktop machine was switched off with two agents running and one waiting. Days later the user picks Running on a
laptop to see what is working now, and the two sessions on the switched-off machine are in the list and in its count.
Under Waiting they find a session that needs their attention but cannot be answered. Each row has a mark that its
machine is unavailable, but as long as the machine is off these sessions never leave the two filters.

## Details

The helm's status filter compares only the recorded status (`crates/farhelm-helm/src/store.rs:2478-2499`,
`SessionFilter::matches`), and the app's own rule does the same
(`crates/gui/farhelm-gui/src/session_list/filters.rs:164-175`, `Status::shows`). The helm treats such rows differently
when it sorts: `is_active` (`crates/farhelm-helm/src/aggregate.rs:249-254`) puts a row from an unconnected host among
the inactive ones. The hover help reads "Show sessions whose agents are working" and "Show sessions that need your
attention" (`filters.rs:131-145`).

Verify by disconnecting a host with a running session and choosing Running.

A fix leaves sessions on unconnected hosts out of Running and Waiting. If they should stay, list them last and say in
the help that the last known status counts.

Confidence: confirmed from source. Suggested bucket: `other`; every such row is marked.

Possible cover: R-13BRV (`CONTRACT/session-list.md`) says that filters match the real status and is about mute and
blocked sessions. R-MYHGM keeps sessions of unreachable hosts listed instead of vanishing and says nothing about
filters. Triage may decide that seeing them under Waiting is wanted.

This comes from the whole-product user-experience review.
