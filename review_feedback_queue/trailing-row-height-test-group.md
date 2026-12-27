# The row-height test opens a group of six reads instead of a single call

Reviewed commit: aeac294cb7b3604f8cb313bb552dce5fe66928be

## TLDR

A change that mismeasures an individual expanded call could pass the test that promises to check it.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `render-1/l10` at `crates/gui/farhelm-gui/src/direct_agent/tests/geometry.rs:159`.

Under crates/gui/farhelm-gui/src/direct_agent/, tests/geometry.rs:133-165 toggles the first child of an opened work
group and checks only that some rows appeared and how many heights were learned. tests/rendering.rs:234-258 creates six
consecutive completed reads. transcript.rs:1920-1929,2193-2225 collects them under a folded FoldKey::Group heading. That
heading occupies group + 1, so the second toggle reveals call headings without opening an individual body. Check the
drawer key before the toggle and use one standalone call or exercise an individual drawer after opening the exploration
group. Assert that its body appeared.

Suggested bucket: other, regression coverage only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
