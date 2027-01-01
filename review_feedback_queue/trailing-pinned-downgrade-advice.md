# A repeated pinned downgrade omits the restart advice for the newer app still running

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Users repeating an install while a newer app is still open are told to reopen only if the app shows an older version.

## Details

Review report update-1/l5 on 8b7ed1c607b3a2c20c1f41d8641760983433ac29

Confirmed by tracing two Terminal installs of the same supported lower release while the newer app stays open (R-W63AJ,
R-19ZMS). scripts/install.sh:1263-1265 and crates/farhelm-supervisor/src/installation/install.rs:400-410,628-640 reserve
the downgrade refusal for updater runs. The second install has a complete matching Installed record and intact files
(install.rs:763-772). scripts/install.sh:1315-1321,1341-1343 compares only disk versions. The running app still needs
reopening for the pin to take effect. Say 'a different version' and adjust scripts/test-install-sh.sh:865. No database
downgrade compatibility is implied (R-X436N).

Suggested bucket: other because misleading recovery guidance. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
