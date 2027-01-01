# An otherwise valid ntfy URL over the encoded limit gets an unrelated correction

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Settings can reject a server address and tell users to remove parts it does not contain, leaving them guessing what to
shorten.

## Details

Review report credentials-1/l1 on 91f24dd362377b525dbfaff60439ee49b888f843

crates/farhelm-helm/src/ntfy.rs:71-91 adds an encoded length check that returns the same refusal as credentials, query
or fragment. An otherwise valid path can fit the input limit but exceed 2048 bytes once encoded. The tooltip in
crates/gui/farhelm-gui/src/settings/ntfy.rs:506 names the limit, but the actual error never identifies length (R-0GZCQ).
Inspect server_url_must_fit_after_encoding in crates/farhelm-helm/src/ntfy_tests.rs:950 and the generic message
assertion at :979-985 (corrected end-revision references). Assert a dedicated fixed length error for both checks,
including the encoding qualification.

Suggested bucket: other, uncommon diagnostic error. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
