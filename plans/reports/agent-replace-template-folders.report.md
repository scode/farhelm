# Template folders in `farhelm agent replace`

## What this was about

A template could say `~/src/project` and point to exactly the folder shown for the session, yet `farhelm agent replace`
would refuse it because the paths were spelled differently. The suggested workaround also assumed you could supply every
template setting on the command line. Custom permission flags require a template.

## Things you should know

At planning the maintainer adopted the council's confident recommendation to limit the change to the CLI. The CLI can
ask the host before approval, at the cost of an extra round trip per alternate spelling. A home-relative path or a
symlink now works if it resolves to the same folder. The replacement still uses the session's verified folder. The
desktop app's **Replace with…** and **Restart with…** dialogs still compare paths literally, ignoring trailing slashes.
They apply templates immediately without waiting for the host.

Every template has to match, even if a later one sets the folder again. A different folder or a failed lookup stops the
request before approval. If the host can't resolve a template folder, the refusal names the template and keeps the
host's reason. All folder checks share 20 seconds. If that time runs out, nothing has started and you can retry.

## Open questions and possible follow-ups

None.

## PRs

- [#7593](https://github.com/scode/farhelm/pull/7593/changes) Accept matching template folder aliases in
  `farhelm agent replace`.

## Checks run, reused and skipped

- On Ubuntu 24.04 x86_64, the test recorder ran
  `cargo nextest run --locked -p farhelm-helm --lib -E 'test(agent_requests::)'` with four slots and no retries. All 236
  selected tests passed each time. The 2,861 filtered tests were outside the selection. No runtime skips. Runs
  `f45faca0-a824-48c9-947a-7d5b84c7601b`, `77f46732-d110-42bb-abd7-4d32ef879f2a` and
  `046501ca-7d8e-4720-b6e1-fea6aa2a07b5` cover the initial change and both wording revisions. The tests script host
  replies for aliases, errors and timeouts. Two transport cases use the error classifier directly because the scripted
  host can't force a failed send or an invalid directory listing.
- `cargo clippy --locked -p farhelm-helm --all-targets -- -D warnings` passed with unrelated Cargo manifest warnings.
  Rust formatting, dprint, whitespace, test delays, spec structure, TODO assignments and changelog format passed. The
  spec checker reported 378 warnings, none new in the wording fixes.
- No earlier results reused. Skipped the full workspace and desktop suites because only the helm's CLI checks changed.
  The host's existing path resolution and the desktop dialogs are unchanged.

## Review

Opus found one misleading remedy for templates that specify a host. The two-part spec review then called for naming the
field at fault and clarifying the shared deadline, overwritten folders and host errors in the summary. Reviewed, then
corrected locally with stronger assertions for the refusal reasons. Gemini reviewed the CLI text. The final wording
avoids repeating the folder check, uses “managed checkout” and distinguishes an empty path from an empty folder on disk.
