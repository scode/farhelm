# Trash still hides the last deleting hosts in long visible tooltips

Reviewed commit: dbacc49e85dc725eb51865934360f72fbe727479

## TLDR

Delete all can still leave some machines out of the help a sighted user sees, especially when a previous failure also
needs attention.

## Details

Review hosts-3/l2 at dbacc49e85dc725eb51865934360f72fbe727479

Under crates/gui/farhelm-gui/src, trash/listing.rs:710-736 builds the full list but now prefixes the failure advice,
pushing more names past the cut. trash.rs:934 selects components/mod.rs:281-282's Help::Line.
layers/tooltip.rs:1098-1103 clamps that form to eight lines even in a tall window. R-E07VN
(session_list/CONTRACT.md:416-419) requires both disclosures. trash/listing/tests.rs:759 checks only the accessible name
with two short names. Check the layout for a list taller than eight lines but shorter than the window. Use unclamped
paragraph help for long lists and keep the failure first. The clamp predates this change, which fixes enumeration but
can newly hide names by moving the failure ahead of them. Synthesis check: host_text.rs:1653-1709 combines the entire
sentence into one StyledText, despite the older comment in components/mod.rs describing separate elements. All names
share the clamp. The help builder itself describes the cut at trash/listing.rs:708-709.

Suggested bucket: other, a display omission with details available by opening Trash. Confidence: likely, inferred from
the GPUI clamp and R-AVV1M, no rendering observed.

Possible coverage: R-AVV1M specifies the cut for short help, R-VVCRW describes unclamped help. Neither explicitly
accepts missing hosts.
