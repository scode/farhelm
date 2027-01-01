# Settings counts a delivery warning obscured by an approval card as seen

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

A pending approval can hide the missed hosts while Settings clears the warning marker and lets Escape close the report.

## Details

Source only. In crates/gui/farhelm-gui/src/, layers.rs:115-120,257-258,2144-2151,2820-2836 separates the approval region
from the layers and draws it over ordinary dialogs. approvals/region.rs:132-155,1027-1075 centers the card on the main
pane, capped in width even when it can use the full window height. A long Replace card can overlap the Credentials
column (settings.rs:213, settings/frame.rs:206,521), even if the sidebar remains visible. Arrival leaves focus alone
(approvals/region_tests.rs:383-387). With an ordinary Save finishing on Credentials, settings/editing.rs:1518-1532
checks only top_layer, settings/credentials.rs:360-365 clears unseen, and Escape via layers.rs:2056-2064 and
settings/editing.rs:1885-1890 can close without exposing the warning. R-JTP60 calls for an uncovered overview. Defer
acknowledgement during coverage and reconsider on uncover. Check actual approval bounds over the warning and missed host
before Escape. settings/credential_tests.rs:792-823 tests a separate dialog opened from a card, which does participate
in top_layer.

Suggested bucket: other, a missed diagnostic during overlap. Confidence: confirmed from source for the missing coverage
check, exact extent depends on layout.

Possible cover: R-JTP60 and R-6EQWQ detail mention dialogs and editors but do not explicitly accept obscured warnings.

Introduced in 525f59d7d53384f225f32f26f41e73e0c218b42f.

Trailing review listing/l3.
