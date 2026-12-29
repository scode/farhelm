# Closing from a scrolled Credentials page can leave the two-key conflict message above the viewport

Reviewed commit: ee8ef7294a6638d7905fca7dd27083d0d0bb45c9

## TLDR

With different Tensorlake keys entered on two pages, Save on closing can leave Settings open with no visible explanation
and nothing saved.

## Details

Review settings-4/l8 at ee8ef7294a6638d7905fca7dd27083d0d0bb45c9 (pre-existing in the closing flow reviewed at
15cb208d8d0a210010c1269da05a4d7abaabf75d).

Under crates/gui/farhelm-gui/src, settings/editing.rs:981-984 stops the entire sequence. At 1182-1186 it selects
Credentials without scheduling a scroll. When already on Credentials, show_page at 1483-1494 preserves the offset. The
warning is the very first scrolling item (settings.rs:2137-2158, settings/frame.rs:245-281,443-453). The two credential
lists below the key can extend far past the viewport (settings/credentials.rs:710-772). A user at the bottom pressing
the pinned Close with both drafts dirty stays on that section through the question (editing.rs:1750-1754). The warning
can be entirely above them. Compare show_delivery_reports at editing.rs:1604-1608 and reset the scroll there and on
conflict. Check the alert bounds against settings-body when starting from the bottom of Credentials.
settings/tensorlake_tests.rs:383-429 switches back to Tensorlake before Close, so it takes the section-change reset in
settings.rs:1145-1147.

Suggested bucket: other, uncommon blocked save with both edits retained. Confidence: confirmed by static source
analysis.

Possible coverage: R-MBG7X requires the message when the user waits. No acceptance found.
