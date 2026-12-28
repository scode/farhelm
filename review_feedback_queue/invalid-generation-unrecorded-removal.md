# Mac uninstall can start removal without recording it when the receipt’s generation is invalid

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A damaged Mac receipt can let uninstall remove files without leaving the marker that tells the app an uninstall was
interrupted.

## Details

### Source from `uninstall/l13`

Change under review: a5d5e4d298b57030f0c9e3330fd29fe95e7f1da6 (pre-existing parser mismatch retained in the revised
preparation boundary)

Location: `crates/farhelm/src/uninstall.rs:284-297`

crates/farhelm/src/uninstall/app.rs:198-223 and ownership.rs:294-306 accept five fields without validating the
generation or state. A nonnumeric generation passes both preflights.
crates/farhelm-supervisor/src/installation/mod.rs:510-518 rejects it, but mark_removing at 589-599 returns success
without writing. uninstall.rs:204-208,284-297 then proceeds, contrary to R-QZ6WA. After an early partial failure
read_contents at installation/mod.rs:671-680 reports a bad receipt instead of Removing. Use the shared parser before
confirmation and refuse if the transition cannot be recorded. app.rs:729-744 tests field count but not invalid
generation.

Suggested bucket: other, incorrect recovery status on already damaged metadata. Confidence: confirmed by source.

Possible cover: R-YFVCG and R-QZ6WA require recording before removal. No accepted exception found.

Proposed drop: none
