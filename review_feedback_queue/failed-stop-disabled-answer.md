# A failed Stop can leave a live chat unable to answer its permission request until reconnect

Reviewed commit: 81aab9ef70c17357b3e9a8cd85108678a2c03434

## TLDR

Answering a permission request during Stop can leave the agent waiting with the answer controls disabled even after Stop
fails and the chat remains connected.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review messages/l6 at `crates/farhelm-supervisor/src/direct_agent/runtime.rs:5420`.

Under crates/farhelm-supervisor/src, service/handlers.rs:944-950 reserves input. direct_agent/runtime.rs:5420-5427
rejects RespondPermission while reserved. service/direct_stream.rs:139-141,167-169,416-425 returns an uncorrelated
refusal. A failed intent write releases the block at service/handlers.rs:1150-1157 without changing the request. Under
crates/gui/farhelm-gui/src, direct_agent/view.rs:5879-5890 sets answering, :4058-4072 only reports the refusal,
:5100-5103 retains the matching ID and :6023 blocks retry. Compare :4218-4222 and :4715 for resolution and connection
changes. service/core/tests/direct_agents.rs:6813 tests sending after failure instead of answering during it. Correlate
a refused answer with the request or force a clean reattach after that refusal. Do not clear unrelated answers on
arbitrary input errors.

Reviewer priority — other, a narrow race blocks a choice until recovery. Confidence: confirmed by source.

Possible overlap — crates/farhelm-supervisor/src/direct_agent/INTERNALS.md:609-610 R-BYFGV says “Accepted gap — if Stop
blocks a permission answer and then fails before the agent exits, the permission buttons can stay disabled until the
chat reconnects.” This names the exact behavior but gives no reason for accepting it. Rechecked the adjacent rationale.
Lines 601-607 specify runtime admission and release, 612-636 concern process identity and teardown.
service/sweep/CONTRACT.md:621-627 explains “This refuses a racing prompt before it can start work that Stop would
immediately end.” That justifies blocking input during Stop, without explaining why the GUI may keep a permission
request disabled after the block is released. Retained under the brief’s two-part acceptance criterion.
