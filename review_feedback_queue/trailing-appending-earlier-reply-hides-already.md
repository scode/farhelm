# Appending to an earlier reply hides its already revealed links

Reviewed commit: dbdbb4828acdc21740a8394d151285b196eade9f

## TLDR

An address revealed in chat can disappear when the agent adds more text to that reply after other output. Copying the
unchanged line then omits the address.

## Details

Review chat-9/l6 at dbdbb4828acdc21740a8394d151285b196eade9f

Synthesis confirms the occurrence lifetime covers both table and prose reveals. TableId also uses this occurrence at
transcript.rs:3606-3610, but the reveal map uses RowIdentity even outside tables. A fix confined to retaining horizontal
offsets would miss this symptom. In crates/gui/farhelm-gui/src/direct_agent/, transcript.rs:1144-1156,1220-1224 rotates
the occurrence on a non-tail reply append to reset table measurements. The same token supplies row.source at 2464 and
RowIdentity at geometry.rs:65-76. view.rs:7865-7874 therefore fails to recover any revealed target in that reply, even
on a finished, unchanged first line. Compare INTERNALS.md:1520-1524 (R-NFHM0) and
crates/farhelm-proto/src/direct_agent/CONTRACT.md:239-247 (R-5B6V2). Verify by tracing two appends for the same ID with
another item between them through crates/farhelm-supervisor/src/direct_agent/codex/projection.rs:302-319,599-602,673 and
the viewer. Give reveals an item identity stable across appends, retiring it on replacement or removal separately from
table invalidation.

Suggested bucket: other — The user can reveal the URL again. Confidence: confirmed for permitted interleaved delta
streams by static inspection, frequency in vendor output unknown.

Possible coverage: Codex-7 l1 reports the related scroll reset. Coordinate a shared identity fix.
