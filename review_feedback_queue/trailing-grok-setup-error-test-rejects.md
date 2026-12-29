# Grok’s setup-error test rejects valid temporary folder names containing 2.x

Reviewed commit: e19001c9c36380862da84cc9db7d895093fcade4

## TLDR

The Grok test can fail solely because of the name of the folder used for test files.

## Details

Review misc-4/f1 at e19001c9c36380862da84cc9db7d895093fcade4

crates/farhelm-supervisor/src/launch.rs:6505-6527 requires the displayed error to contain the full temporary path and
also forbids “2.x” anywhere in the same string. Both parent paths derive from the system temporary directory. If an
ancestor contains that literal substring, the assertions contradict each other even though the Setup variant correctly
names the directory. Inspect the message template at launch.rs:2530-2536 and the two assertions together. Check for the
specific upgrade advice or check the fixed prose separately from the path.

Suggested bucket: other, maintainer test portability only. Confidence: confirmed by source, no execution.

Possible coverage: none.
