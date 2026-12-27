# Farhelm shows a form with an unknown null-valued rule instead of declining it

Reviewed commit: 9796af8970b0245b8712e00e93d5182b02efb93e

## TLDR

Farhelm shows a form with an unknown null-valued rule instead of declining it.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-2/l2` at `crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs:216`.

Confirmed l2. crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs:214-216 exempts every null value from the
keyword allowlist, including unknown names at schema (413), field (501) and option (645) level. R-FW5K0 at
crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:1534-1542 exempts _meta, not unknown rules set to null. A null
constant constraint, for instance, does not mean unrestricted text. Keep null-as-absent for known optional members in
get, and check keys independently of value in only. The null title and schema type tests concern known members.

Suggested bucket: other, wrong admission for uncommon schemas

Confidence: confirmed by source inspection only.

Possible cover: none

Proposed drop: none
