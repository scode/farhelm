# Opening an extensionless download sends users to a setting that cannot enable it

Reviewed commit: 18e828cf4c10ed5fc229ba1f45077a62a32b2361

## TLDR

A modifier-click on a file like ./README saves it but directs the user to an extension list that cannot open it.

## Details

Review misc-5/l3 at 18e828cf4c10ed5fc229ba1f45077a62a32b2361

Source only. CONTRACT/file-links.md:151,477-482 includes paths with slashes and requires a final extension to open.
crates/farhelm-helm/src/downloads.rs:79-82,139-145 denies opening without an extension, also for extensions that
crates/farhelm-proto/src/open_extensions.rs:44-61 cannot accept.
crates/gui/farhelm-gui/src/terminal/files/download.rs:164,492 maps these to NotOffered. src/notices.rs:826-827 then
attributes the result to configuration. Compare the data.bin test in terminal/files/tests.rs with the extensionless case
in downloads.rs:1485-1486. Offer opening manually from Downloads for nonconfigurable cases or use conditional advice.
Synthesis: crates/gui/farhelm-grid-model/src/paths.rs:180-185 admits slash-bearing paths independently of extension
(R-57YR9). CONTRACT/file-links.md:477-483 R-EDXZZ requires an explanation for not opening. The changed data.bin test
exercises a configurable type and can catch the lost setting hint there but cannot establish that every refusal is
configurable.

Suggested bucket: other, misleading remedy only. Confidence: confirmed by source.

Possible coverage: none
