# Resume edit test cannot distinguish keeping the stored YOLO answer from resetting it to no

Reviewed commit: a0074f6bfa0191327f5153bc9e35a56e26375e58

## TLDR

A regression that silently resets a template’s answer when the resume command is cleared would pass the new test.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `warnings-2/f3` at `crates/farhelm-helm/src/agent_requests.rs:16060-16083`.

At crates/farhelm-helm/src/agent_requests.rs:15988-16013 the test promises retention and starts with false. At
:16060-16083 it restores false before both omission cases, inspects the card and checks successful completion but never
reads the resulting template. A constant false for blank and removal would satisfy both assertions even if it replaced a
stored yes. Exercise both cases from an explicit true as well and check the saved fields after approval. Source analysis
only, no production reset observed.

Suggested bucket: other, test coverage only.

Confidence: confirmed.

Possible cover: R-HC4R4, R-6W088.

Proposed drop: none.
