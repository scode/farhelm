# Add host for an agent shows an empty space when the agent gave no alias

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks to add a host by its address only. The user opens "Review host…". The summary of what Add approves reads
"Destination to add" with the address, then "Alias to add" with nothing under it, then "Tailscale host: No". The user
wonders whether a value is missing, and is not told what the host will be called in the list.

## Details

Bucket: `other`. A puzzling blank with no further effect.

`approved_fields` (`crates/gui/farhelm-gui/src/approvals/host_add.rs:183-196`) draws the alias field's text directly,
and it is empty when the agent gave none. The card itself leaves the row out when there is no alias
(`approvals/model.rs:683-685`), and a host edit card writes "None". A fix shows "None" and says that the host will be
listed by its address. In the same dialog an asking session without a title is called "Unknown" (`host_add.rs:163-165`),
where the card says that the title is unknown; use the same words in both.

Confidence: confirmed from source.

Coverage: no rule or queue item found.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
