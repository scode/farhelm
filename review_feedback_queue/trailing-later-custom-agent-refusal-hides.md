# A later custom agent refusal hides missed deliveries from a credential save dispatched by Close

Reviewed commit: ee8ef7294a6638d7905fca7dd27083d0d0bb45c9

## TLDR

When Settings saves a credential but cannot deliver it to some hosts, a subsequent failed custom agent registration can
leave the user unaware of those hosts even through the next close.

## Details

Review settings-4/l6 at ee8ef7294a6638d7905fca7dd27083d0d0bb45c9 (pre-existing sequence), reviewed at
15cb208d8d0a210010c1269da05a4d7abaabf75d which adds the moved-on notice.

Under crates/gui/farhelm-gui/src, settings/editing.rs:774-786 orders the credential before Add, as
settings/credential_tests.rs:326-365 illustrates. Start from another section with both dirty, choose Save on closing,
then search. The loop itself receives the delivery warning at editing.rs:1067-1074 and advances. A refused Add takes the
loop at 1235-1238, reporting only Add at 1252-1259 without reaching 1087-1095. Credentials retains its list
(credentials.rs:483-490), but neither 1262-1265 nor 1734-1741 protects that unseen success warning on the next close.
Discard of Add can therefore close without ever identifying missed hosts. Preserve this report separately from the later
failure and identify both in search, or defer the unseen report until the next close. Trace the credential test ordering
with Add refused and no intervening credential editor. Unlike l3, no independent save or missed receipt is involved.

Suggested bucket: other, uncommon hidden delivery report. Confidence: confirmed from source only.

Possible coverage: R-MBG7X requires a failed form and a missed-host report without specifying precedence between them.
Neither it nor R-FCTN5 accepts silently losing the report.
