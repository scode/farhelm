# The two-name listing test checks for the visible directory only after listing

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test does not independently establish both choices are present when Trash decides which path to show.

## Details

Review report trash-1/f3 on 04cf5d8dd04aa2e077d0c872eba17c6b3eecf9e8

crates/farhelm-supervisor/src/checkout_trash.rs:1645-1655 checks the parked work file before list but relies on
create_dir success for the visible directory. The two-directory assertion is only after the action. Under the supplied
fixture-premise checklist, assert both directories immediately before list too, retaining the postcondition.

Suggested bucket: other, test premise only. Confidence: confirmed by source.

Possible cover: none.

Proposed drop: none
