# Recovery card test cannot detect a direct-agent attach while copying a draft

Reviewed commit: 1c09beda5c7eedbb01c6675a2bd1525471982762

## TLDR

The test could pass if recovering text unnecessarily opened a chat connection.

## Details

Review composer-6/l4 at 1c09beda5c7eedbb01c6675a2bd1525471982762

Correcting the assertion line to 1331. crates/gui/farhelm-gui/src/session.rs:721-734 calls the independent direct_agents
opener. crates/gui/farhelm-gui/src/session_pane/card_tests.rs:1269-1338 uses missing_chat and checks streams after
copying. Its helper at 103-109 reads only MainWindow.terminals. crates/gui/farhelm-gui/src/test_support.rs:990-1001
fills this vector exclusively via serve_terminals. crates/gui/farhelm-gui/src/session.rs:618-636 separates
serve_direct_agents. An attempted chat attach cannot add an entry to this vector. Instrument both before opening the
window as crates/gui/farhelm-gui/src/terminal/set/tests.rs:8287-8300 does and assert no direct-agent attach, as required
by R-S4T8H. Other assertions still exercise cancellation, copy and the guarded Replace. The default fake opener at
crates/gui/farhelm-gui/src/session.rs:171-182 returns a closed direct-agent stream without logging or failing the call.
A separate assertion on the direct-agent requests is needed even when the test sees no terminal requests.

Suggested bucket: other, test coverage only. Confidence: confirmed by source. No production attach observed or claimed.

Possible coverage: none
