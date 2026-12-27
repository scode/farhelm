# Schema 115 test misses records where only the Claude launch stamp is known

Reviewed commit: 5ece02f30c63e222fd0371531ec18a09aca98e96

## TLDR

The upgrade check could miss a regression that skips refreshing a host after an interrupted GitHub delivery.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `credentials-1/l11` at `crates/farhelm-helm/src/store.rs:20194`.

crates/farhelm-helm/src/store.rs:20186-20286 promises single-known-stamp coverage. All records expected to change
contain a known github value, so the Claude arm of the OR at 6194 could disappear without failing that test.
provisioning/credential_delivery_tests.rs:1940-1966 also starts with both known, while 1584-1588 shows a real partially
settled state. The superficially matching row at credentials_tests.rs:533–541 starts at schema 106. Schema 109
(store.rs:6108–6123) already invalidates that known Claude stamp before 115 can see it. Add that state to the upgrade
table and assert both stamps end unknown and other fields survive.

Suggested bucket: other, test coverage only. The current SQL handles the case.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
