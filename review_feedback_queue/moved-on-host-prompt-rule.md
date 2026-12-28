# The general prompt rule instructs replacing a host question even after the user has moved on

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Following the general confirmation rule alone would open a second question while the user is doing something else.

## Details

### Source from `key-ui/f1`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/gui/farhelm-gui/src/prompt/CONTRACT.md:97-98`

crates/gui/farhelm-gui/src/prompt/CONTRACT.md:94-98,436 (R-GYPW2) says an offer replaces the original question. The
parenthetical cites R-TRBNN but neither statement mentions the moved-on exception or signals a condition. At
:99-101,444-446 that exception reverses the decision. For a Tab after Delete, hosts/remove.rs:524-532 suppresses
replacement and hosts/environment_tests.rs:521-544 expects the original question to stay. See
.agents/spec-compliance-review.md, Checks beyond the verdicts, summary lines must be safe on their own. Qualify both
statements with “unless the user has moved on” and retain the specific reference. No code change indicated.

Suggested bucket: other, contradictory instructions for future changes with no current runtime defect.

Confidence: confirmed from source and rule text.

Possible cover: R-TRBNN gives the correct behavior separately.

Proposed drop: none
