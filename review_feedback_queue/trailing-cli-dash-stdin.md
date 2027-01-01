# A non-file dash path reads stdin instead of failing before dispatch

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A mistaken directory argument can make the CLI wait for input, consume piped text as a prompt, or proceed with empty
text at EOF instead of reporting the file error.

## Details

Review report cli-1/l2 on 22d49096a173ffd4b2008401275557fe35df8e41 (exact-path promise, underlying comparison predates
the range).

Clarification for synthesis. This does not redirect an existing regular file. The argument -/ (accepted in the equals
form per crates/farhelm/src/agent_instructions.rs:393-395) requires a directory, so normal Unix file open or read must
fail. Rust Path equality ignores trailing separators and trailing dot components. crates/farhelm/src/main.rs:1306-1319
therefore takes stdin and reads until EOF or the limit. At 1324-1326 and crates/farhelm-proto/src/launcher.rs:710-724
valid input including empty text passes initial validation. main.rs:1347-1379,2118 then allows normal dispatch checks
for create, spawn and template writes. A launch still needs its usual permissions and validation. The disabled
running-agent verb separately rejects empty text. CONTRACT/agent-cli-launch.md:102-105 reserves a lone dash and
CONTRACT/global.md:83-86 promises exact paths. Compare the raw path.as_os_str() with OsStr::new("-") instead. Source
only.

Suggested bucket: other, uncommon non-file input, no demonstrated loss of user work. Confidence: confirmed.

Possible cover: none

Proposed drop: none
