# A refused tunnel consent save is no longer announced as an alert (R-R6TZG)

Reviewed commit: 22f84c4b71d7f15b181d626d50a799b202325de6

## TLDR

When saving tunnel consent fails inside the Mac tunnel warning, a screen reader can read the reason, but nothing
announces it when it appears, so a user may press Allow and not learn that it failed.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

The review also found the reason itself silent. That part is fixed: a plain label now exposes its name as the text a
screen reader reads. What remains: commit 22f84c4b (#5580) moved the report of a failed consent save out of Settings'
tunnel failure line and the terminal's tunnel notice, both `Role::Alert`, into the warning dialog. There `refusal_line`
(`crates/gui/farhelm-gui/src/terminal/tunnels.rs`) is a `HostSentence`, a `Role::Label`, and `Prompt::reason`
(`crates/gui/farhelm-gui/src/prompt.rs`) draws it inside a `div` with no role. No alert or live region holds it.

How to verify: in any consent refusal test, the node `tunnel-consent-refused` has `Role::Label` and no `Role::Alert`
ancestor.

Fix: consider giving `Prompt::reason` `Role::Alert`. Every question that can be refused draws its reason there, so that
decides for all of them what interrupts the user.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `tunnels-notices-and-consent/f1` (finding), group `tunnels-notices-and-consent`, findings log line 11
