# The promised saved refusal can be absent from the very first checkpoint after rejection

Reviewed commit: 88d4fd3346988017f7e2ef337539e8392c5fb834

## TLDR

A rejected queued message can be reported as possibly delivered after reconnect, even though Codex conclusively refused
it. Its text remains available under Up.

## Details

Review codex-5/l11 at 88d4fd3346988017f7e2ef337539e8392c5fb834

crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:2947-2953 requires acceptance-order retention of 64 settled IDs
but :2963-2967 requires a checkpoint holding the refusal and promises the saved record will tell the sender. Queue a new
start and let 64 later steers join the current turn sequentially (codex/input.rs:356-382,625-630). The queued ID stays
open until rejection of its eventual start. With the sending attachment still present, runtime.rs:2595-2605 selects
private refusal, but prompts.rs:166-179,229-244 immediately trims that oldest ID. No checkpoint now contains the
refusal. If the private reply is missed, crates/gui/farhelm-gui/src/direct_agent/outbox.rs:512-524 correctly follows
R-A70GF's missing-ID fallback. The stronger guarantee in R-ACCKR and
crates/farhelm-proto/src/direct_agent/CONTRACT.md:384-388 is unsound. Qualify it by the retention window or retain
durable refusal evidence separately until returned.

Suggested bucket: other, contradictory guarantee and uncertain feedback without demonstrated loss. Confidence: confirmed
by static source.

Possible coverage: R-A70GF explicitly covers the missing-ID fallback. The issue is the incompatible host promise,
independent of quitting the app.
