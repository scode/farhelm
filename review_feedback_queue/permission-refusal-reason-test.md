# The late permission refusal test accepts any refusal text in place of the host’s reason

Reviewed commit: 9aa187205d56180c4874c5069033aee1b120e79d

## TLDR

The reconnect test would miss the app replacing the actual reason a permission choice or clear failed with a generic
warning.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review codex/l13 at `crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs:1407`.

Attribution confirmed by end blame. The assigned commit adds both the stated test guarantee at
tests/slash_menu.rs:1350-1351 and the assertion at :1406-1410. Under crates/gui/farhelm-gui/src/direct_agent/,
tests/slash_menu.rs:1334-1339,1350-1351 promises the refusal words. Lines 1399-1410 assert only label presence and
1413-1423 check only the separate uncertainty note. view.rs:1346,1391-1394 shares that label across generic, slash and
permission errors. Keeping the settlement at 7306 but substituting a generic static line at 7311 would satisfy every
check despite CONTRACT/direct-agents.md:1268-1274 and GUI direct_agent/CONTRACT.md:321-325. Assert a distinctive
returned reason in the rendered label for both late 409 cases and retain the absence check for uncertain responses.

Reviewer priority — other, test gap. Confidence: confirmed by source only, no observed runtime failure.

Possible overlap — l12 concerns eviction, while this test keeps the original editor alive.
